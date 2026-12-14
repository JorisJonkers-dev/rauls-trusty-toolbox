// SPDX-License-Identifier: GPL-3.0-only
//! Jobs: `raul` commands running in the background while the window stays responsive (UI-RULES K3).
//!
//! A page starts a job with [`Jobs::start`]; the command runs on a thread of its own through
//! `raul_ui_service::CliService`, which starts `raul` only through the streaming Runner. Its events arrive in the
//! job table of `raul-ui-model` on the next frame, and the window is asked to repaint as each arrives. A crash or an
//! out-of-memory of the command ends that job, never the window.

use eframe::egui;
use raul_ui_model::ViewError;
use raul_ui_model::job::{JobError, JobEvent, JobId, JobTable};
use raul_ui_service::registry::Action;
use raul_ui_service::{
    CancelHandle, CliService, DirectJob, Exec, JobSpec, Output, ServiceError, cancel_job,
    run_direct,
};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

/// How many results (outputs and failures) nobody has taken yet are kept. A result is evicted once it has been
/// taken; this only bounds the ones of jobs nobody asks about again.
const KEPT_RESULTS: usize = 64;

/// What the failure of a job whose result was dropped unread says.
const GONE: &str = "The result of this command is no longer kept.";

/// An [`Exec`] that threads can share.
#[derive(Clone)]
pub struct SharedExec(pub Arc<dyn Exec + Send + Sync>);

impl Exec for SharedExec {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.0.run(args)
    }

    fn run_streaming(
        &self,
        args: &[String],
        on_line: &mut dyn FnMut(&str),
    ) -> Result<Output, String> {
        self.0.run_streaming(args, on_line)
    }

    fn run_cancellable(
        &self,
        args: &[String],
        on_line: &mut dyn FnMut(&str),
        cancel: &CancelHandle,
    ) -> Result<Output, String> {
        self.0.run_cancellable(args, on_line, cancel)
    }
}

/// What a job thread reports.
enum Report {
    Event(JobEvent),
    Done(JobId, Result<Output, ServiceError>),
}

/// The jobs of this window.
pub struct Jobs {
    exec: SharedExec,
    table: JobTable,
    tx: Sender<Report>,
    rx: Receiver<Report>,
    next: u64,
    cancels: HashMap<JobId, CancelHandle>,
    /// The running jobs [`Jobs::in_flight`] leaves out: see [`Jobs::quieten`].
    quiet: HashSet<JobId>,
    /// The running jobs that start the game: a picture run, a benchmark and a stability test.
    game_runs: HashMap<JobId, Action>,
    /// Cancels asked before the table knew the job: it learns of a job only when its first event is polled, so the
    /// Cancel is kept here and applied once the table has the job.
    early_cancels: HashSet<JobId>,
    outputs: HashMap<JobId, Output>,
    failures: HashMap<JobId, ViewError>,
    /// The finished jobs whose result is kept, oldest first, so the oldest over [`KEPT_RESULTS`] can be dropped.
    results_order: Vec<JobId>,
    /// The results read since the last poll, which the next one evicts. A cell, because a read takes `&self`.
    taken: RefCell<HashSet<JobId>>,
    /// The jobs whose result was dropped before anybody took it: their failure is `gone`.
    forgotten: HashSet<JobId>,
    /// What [`Jobs::failure`] answers for a forgotten job, so whoever waits for it does not wait for ever.
    gone: ViewError,
    /// The writing job started but not ended yet; the table learns of it only when its first event arrives.
    writer: Option<JobId>,
    repaint: Option<egui::Context>,
    /// Registry ids that a test scripts as command lines through the runner instead of running them in process.
    scripted: Vec<&'static str>,
    /// The folders and switches the in-process runs use; the default is the person's own.
    context: raul_core::context::Context,
    /// A latch a test puts on the TTW install, so it stands still at a known line.
    hold_ttw: Option<Arc<raul_ui_service::Hold>>,
    /// What the Nexus key jobs read from outside; `None` is the real keyring, `curl` and environment.
    nexus: Option<raul_ui_service::nexus::NexusDeps>,
    /// What runs the stability sweeps; `None` is the engine's own tool, linked into this program.
    sweep: Option<Arc<dyn raul_ui_service::stability::SweepRunner>>,
    /// What runs the benchmark; `None` is the engine's own tool, linked into this program.
    bench: Option<Arc<dyn raul_ui_service::benchmark::BenchRunner>>,
    /// What takes the location pictures; `None` is the engine's own tool, linked into this program.
    pictures: Option<Arc<dyn raul_ui_service::pictures::PictureRunner>>,
    /// Raul's data folder, where the engine keeps the pictures; `None` is the person's own.
    data_folder: Option<std::path::PathBuf>,
    /// The app-wide change events (ADR-0032): a job that changed the Instance publishes here when it ends.
    bus: raul_ui_service::Bus,
    /// Whether the Instance's folders are watched for changes made outside the app; only the real window does.
    watching: bool,
    /// The watch of the Instance the shell knows, while [`Jobs::watching`] is on.
    watch: Option<raul_ui_service::watch::Watch>,
}

impl std::fmt::Debug for Jobs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Jobs")
            .field("jobs", &self.table.jobs().len())
            .finish_non_exhaustive()
    }
}

impl Jobs {
    /// Jobs that run their commands through `exec`.
    pub fn new(exec: Arc<dyn Exec + Send + Sync>) -> Jobs {
        let (tx, rx) = channel();
        Jobs {
            exec: SharedExec(exec),
            table: JobTable::default(),
            tx,
            rx,
            next: 1,
            cancels: HashMap::new(),
            quiet: HashSet::new(),
            game_runs: HashMap::new(),
            early_cancels: HashSet::new(),
            outputs: HashMap::new(),
            failures: HashMap::new(),
            results_order: Vec::new(),
            taken: RefCell::default(),
            forgotten: HashSet::new(),
            gone: ViewError::new(
                raul_ui_model::ExitClass::Internal,
                GONE,
                "The state is not known; run it again",
            ),
            writer: None,
            repaint: None,
            scripted: Vec::new(),
            context: raul_core::context::Context::default(),
            hold_ttw: None,
            nexus: None,
            sweep: None,
            bench: None,
            pictures: None,
            data_folder: None,
            bus: raul_ui_service::Bus::new(),
            watching: false,
            watch: None,
        }
    }

    /// The channel of change events every job of this window publishes to (ADR-0032).
    pub fn bus(&self) -> &raul_ui_service::Bus {
        &self.bus
    }

    /// Jobs that also watch the Instance's folders for changes made outside the app, once
    /// [`Jobs::watch_instance`] names one.
    #[must_use]
    pub fn watching(mut self) -> Jobs {
        self.watching = true;
        self
    }

    /// Watches `instance` (the one the shell knows) when [`Jobs::watching`] is on: another one replaces the watch, none
    /// stops it.
    pub fn watch_instance(&mut self, instance: Option<&str>) {
        if !self.watching {
            return;
        }
        let wanted = instance.map(std::path::Path::new);
        if self
            .watch
            .as_ref()
            .map(raul_ui_service::watch::Watch::instance)
            == wanted
        {
            return;
        }
        self.watch = wanted.map(|folder| {
            raul_ui_service::watch::Watch::start(
                folder.to_path_buf(),
                self.bus.clone(),
                raul_ui_service::watch::EVERY,
            )
        });
    }

    /// Whether a watch runs, and on which Instance.
    pub fn watched(&self) -> Option<&std::path::Path> {
        self.watch
            .as_ref()
            .map(raul_ui_service::watch::Watch::instance)
    }

    /// Jobs that run in this process with the folders and switches of `context` instead of the person's own: every
    /// command line goes through `raul_cli::run_in` with it, and so does every typed job that reads `raul config`. How
    /// a test gives a window a configuration of its own without an environment variable and without a `raul` program.
    pub fn in_context(context: raul_core::context::Context) -> Jobs {
        let exec = raul_ui_service::InProcessExec::with_context(context.clone());
        Jobs::new(Arc::new(exec)).with_context(context)
    }

    /// Reads `raul config` and the settings from `context` in the typed jobs; the `exec` the jobs were made with decides
    /// where the command lines run (give it the same context).
    #[must_use]
    pub fn with_context(mut self, context: raul_core::context::Context) -> Jobs {
        self.context = context;
        self
    }

    /// Gives the Nexus key jobs a keyring, a transport and an environment of their own, so a test reaches neither the
    /// person's keyring nor Nexus.
    #[must_use]
    pub fn with_nexus(mut self, deps: raul_ui_service::nexus::NexusDeps) -> Jobs {
        self.nexus = Some(deps);
        self
    }

    /// Gives the stability test a sweep of its own, so a test runs it with no game.
    #[must_use]
    pub fn with_sweep(mut self, runner: Arc<dyn raul_ui_service::stability::SweepRunner>) -> Jobs {
        self.sweep = Some(runner);
        self
    }

    /// Gives the benchmark a run of its own, so a test runs it with no game.
    #[must_use]
    pub fn with_bench(mut self, runner: Arc<dyn raul_ui_service::benchmark::BenchRunner>) -> Jobs {
        self.bench = Some(runner);
        self
    }

    /// Gives the location pictures a run of their own, so a test takes them with no game.
    #[must_use]
    pub fn with_pictures(
        mut self,
        runner: Arc<dyn raul_ui_service::pictures::PictureRunner>,
    ) -> Jobs {
        self.pictures = Some(runner);
        self
    }

    /// Gives the window a data folder of its own, where it looks for the pictures the engine took, so a test reaches
    /// nothing of the person's.
    #[must_use]
    pub fn with_data_folder(mut self, folder: std::path::PathBuf) -> Jobs {
        self.data_folder = Some(folder);
        self
    }

    /// The data folder the window was given (`Jobs::real` gives the person's own). `None` when none was given, so a
    /// job that writes there is not run.
    pub fn data_folder(&self) -> Option<std::path::PathBuf> {
        self.data_folder.clone()
    }

    /// Takes the location pictures (`raul scene run` over the built-in places) as a job that runs in this process. Its
    /// result is read with [`raul_ui_service::pictures::parse_result`] from [`Jobs::output`]. It holds no Instance lock
    /// itself, so it is no writing job.
    ///
    /// # Errors
    /// Never in practice; the signature is the one of the other starts.
    pub fn start_pictures(
        &mut self,
        request: &raul_ui_service::pictures::PicturesRequest,
    ) -> Result<JobId, JobError> {
        let runner = self.pictures.clone().unwrap_or_else(|| {
            Arc::new(raul_ui_service::pictures::EnginePictures::new(
                self.context.clone(),
            ))
        });
        let job = raul_ui_service::pictures::job(request.clone(), runner);
        self.start_direct(Action::Scene, job, false)
    }

    /// Starts the benchmark (`raul bench game` over the route suite) as a job that runs in this process. Its result is
    /// read with [`raul_ui_service::benchmark::parse_result`] from [`Jobs::output`]. It holds no Instance lock itself, so
    /// it is no writing job.
    ///
    /// # Errors
    /// Never in practice; the signature is the one of the other starts.
    pub fn start_benchmark(
        &mut self,
        request: &raul_ui_service::benchmark::BenchmarkRequest,
    ) -> Result<JobId, JobError> {
        let runner = self.bench.clone().unwrap_or_else(|| {
            Arc::new(raul_ui_service::benchmark::EngineBench::new(
                self.context.clone(),
                request,
            ))
        });
        let job = raul_ui_service::benchmark::job(runner, raul_ui_service::benchmark::now_secs);
        self.start_direct(Action::Bench, job, false)
    }

    /// Starts the stability test (`raul stability` over the place lists nv-rs keeps) as a job that runs in this
    /// process. Its progress is the place it is at; its result is read with [`raul_ui_service::stability::parse_result`]
    /// from [`Jobs::output`]. It reads the Profile and holds no Instance lock itself, so it is no writing job.
    ///
    /// # Errors
    /// Never in practice; the signature is the one of the other starts.
    pub fn start_stability(
        &mut self,
        request: raul_ui_service::stability::StabilityRequest,
    ) -> Result<JobId, JobError> {
        let runner = self.sweep.clone().unwrap_or_else(|| {
            Arc::new(raul_ui_service::stability::EngineSweep::new(
                self.context.clone(),
                &request,
            ))
        });
        let job = raul_ui_service::stability::job(request, runner);
        self.start_direct(Action::Stability, job, false)
    }

    /// Starts `op` on the Nexus API key as a job that runs in this process (docs/adr/0024). The key of a save is held
    /// inside the job: it is no argument of any command, and the job table never sees it. It is no writing job, so it
    /// neither waits for the Instance lock nor blocks one.
    ///
    /// # Errors
    /// Never in practice; the signature is the one of the other starts.
    pub fn start_nexus(&mut self, op: raul_ui_service::nexus::NexusOp) -> Result<JobId, JobError> {
        let deps = self
            .nexus
            .clone()
            .unwrap_or_else(raul_ui_service::nexus::NexusDeps::real);
        let job = raul_ui_service::nexus::job(op, &self.context, deps);
        self.start_direct(Action::Nexus, job, false)
    }

    /// The context the in-process runs use.
    pub fn context(&self) -> &raul_core::context::Context {
        &self.context
    }

    /// Lets a test script the registry commands `ids` as command lines through the runner, where they would run in
    /// process: an action that creates or installs things on a real filesystem has nothing to run against in a
    /// page test.
    #[must_use]
    pub fn scripted(mut self, ids: &[&'static str]) -> Jobs {
        self.scripted.extend_from_slice(ids);
        self
    }

    /// Holds the TTW install at the line `hold` names, so a test acts while the install stands still instead of racing it.
    #[must_use]
    pub fn holding_ttw(mut self, hold: Arc<raul_ui_service::Hold>) -> Jobs {
        self.hold_ttw = Some(hold);
        self
    }

    /// The in-process job that does what the registry command `id` does, if it is converted and not scripted.
    pub fn direct_job(&self, id: &str, rest: &[String]) -> Option<raul_ui_service::DirectJob> {
        if self.scripted.contains(&id) {
            return None;
        }
        let job = raul_ui_service::direct::for_command_in(id, rest, &self.context)?;
        Some(match (&self.hold_ttw, id) {
            (Some(hold), "ttw") if !rest.iter().any(|a| a == "--dry-run") => {
                job.held_by(Arc::clone(hold))
            }
            _ => job,
        })
    }

    /// Jobs that run inside this process (ADR-0016): the actions with an nvmod job call it directly, and every other
    /// command line is run by `raul`'s own entry point. No `raul` or nvmod process is started; the game, which the
    /// launcher starts, is the only program a job leaves running.
    pub fn real() -> Jobs {
        let mut jobs = Jobs::new(Arc::new(raul_ui_service::InProcessExec::new())).watching();
        // Only the program's own window reads the person's data folder; a test or an example reaches it only when it
        // names a folder with `with_data_folder`.
        jobs.data_folder = raul_core::data::folder();
        jobs
    }

    /// Asks `ctx` to repaint whenever a job reports.
    pub fn repaint_with(&mut self, ctx: &egui::Context) {
        self.repaint = Some(ctx.clone());
        let ctx = ctx.clone();
        self.bus.on_publish(move || ctx.request_repaint());
    }

    /// Starts `raul <action> <args> --json`, then `<then> --json` when `then` is given and the first went through.
    /// A job that `writes` is refused while another writing job runs.
    ///
    /// # Errors
    /// [`JobError::Busy`] when another writing job runs.
    pub fn start(
        &mut self,
        action: Action,
        args: Vec<String>,
        writes: bool,
    ) -> Result<JobId, JobError> {
        self.start_then(action, args, None, writes)
    }

    /// [`Jobs::start`] with a second command run as part of the same job.
    ///
    /// # Errors
    /// As [`Jobs::start`].
    pub fn start_then(
        &mut self,
        action: Action,
        args: Vec<String>,
        then: Option<Vec<String>>,
        writes: bool,
    ) -> Result<JobId, JobError> {
        let id = self.begin(writes)?;
        let mut spec = JobSpec::new(id, action, args);
        if let Some(then) = then {
            spec = spec.then(then);
        }
        if writes {
            spec = spec.writing();
        }
        let exec = self.exec.clone();
        self.spawn(spec, move |spec, sink, cancel| {
            CliService::new(exec).run_job_cancellable(spec, sink, cancel)
        });
        Ok(id)
    }

    /// Starts a typed job of a Component that runs in this process (see `raul_ui_service::direct`) as a job of the
    /// same table: its events, its Cancel and its writer slot are the ones of a command line, and a writing job
    /// holds the Instance lock while it runs. Its result is read like the output of a command (`output`, `failure`).
    ///
    /// # Errors
    /// [`JobError::Busy`] when another writing job runs.
    pub fn start_direct(
        &mut self,
        action: Action,
        job: DirectJob,
        writes: bool,
    ) -> Result<JobId, JobError> {
        self.start_direct_as(action, job, writes, Vec::new())
    }

    /// [`Jobs::start_direct`] of the job that does what the command line `action` `args` does: the words say what the
    /// job changes when it ends (ADR-0032), as they do for a command line.
    ///
    /// # Errors
    /// As [`Jobs::start_direct`].
    pub fn start_direct_as(
        &mut self,
        action: Action,
        job: DirectJob,
        writes: bool,
        args: Vec<String>,
    ) -> Result<JobId, JobError> {
        let id = self.begin(writes)?;
        if matches!(action, Action::Scene | Action::Bench | Action::Stability) {
            self.game_runs.insert(id, action);
        }
        let mut spec = JobSpec::new(id, action, Vec::new());
        if writes {
            spec = spec.writing();
        }
        // Only for the change events: a typed job reads its own request, not these words.
        spec.args = args;
        self.spawn(spec, move |spec, sink, cancel| {
            Ok(run_direct(spec, job, sink, cancel))
        });
        Ok(id)
    }

    /// Takes the next job id, after refusing a writing job while another writes.
    fn begin(&mut self, writes: bool) -> Result<JobId, JobError> {
        if writes {
            if let Some(busy) = self.writer {
                return Err(JobError::Busy(busy));
            }
            self.table.check_can_start_writer()?;
        }
        let id = JobId(self.next);
        self.next += 1;
        if writes {
            self.writer = Some(id);
        }
        Ok(id)
    }

    /// Runs `work` for `spec` on a thread of its own and reports its events and its end.
    fn spawn<W>(&mut self, spec: JobSpec, work: W)
    where
        W: FnOnce(
                &JobSpec,
                &mut dyn FnMut(JobEvent),
                &CancelHandle,
            ) -> Result<Output, ServiceError>
            + Send
            + 'static,
    {
        let cancel = CancelHandle::new();
        self.cancels.insert(spec.id, cancel.clone());
        let (tx, repaint, bus) = (self.tx.clone(), self.repaint.clone(), self.bus.clone());
        let writes = spec.writes;
        std::thread::spawn(move || {
            let wake = || {
                if let Some(ctx) = &repaint {
                    ctx.request_repaint();
                }
            };
            // A panic in the command's handling ends this job, never the window, and its end is still reported.
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                work(
                    &spec,
                    &mut |event| {
                        bus.publish_all(raul_ui_service::bus::changes_of_event(&spec, &event));
                        // A stream cannot make a read a writer: only the command's own flag does.
                        let _ = tx.send(Report::Event(event.of_command(writes)));
                        wake();
                    },
                    &cancel,
                )
            }))
            .unwrap_or_else(|_| {
                Err(ServiceError::Failed(ViewError::new(
                    raul_ui_model::ExitClass::Internal,
                    "the job stopped unexpectedly",
                    "The state is not known; run the Doctor",
                )))
            });
            // What the job changed is published before its end is reported, so a page that reads again on that end
            // can skip it (`Subscription::catch_up`). A job that failed may have changed part of what it set out to.
            bus.publish_all(raul_ui_service::bus::changes_of(&spec));
            let _ = tx.send(Report::Done(spec.id, result));
            wake();
        });
    }

    /// Asks the job `id` to stop: it is asked to end and forced to after a grace period.
    ///
    /// # Errors
    /// The job is unknown, not offered Cancel, or not running.
    pub fn cancel(&mut self, id: JobId) -> Result<(), JobError> {
        self.poll();
        if self.table.get(id).is_none() && self.cancels.contains_key(&id) {
            // The job runs on its thread, but its first event is not polled yet. Refusing here would leave the job
            // running with nobody asking it to stop, so the Cancel is applied once the table has the job.
            self.early_cancels.insert(id);
            return Ok(());
        }
        let handle = self.cancels.get(&id).cloned().unwrap_or_default();
        cancel_job(&mut self.table, id, &handle)
    }

    /// Takes in what the job threads reported since the last call, after evicting the results taken since then.
    /// The shell calls it once per frame.
    pub fn poll(&mut self) {
        self.evict_taken();
        while let Ok(report) = self.rx.try_recv() {
            match report {
                Report::Event(event) => {
                    self.table.apply(event);
                }
                Report::Done(id, result) => {
                    self.cancels.remove(&id);
                    self.quiet.remove(&id);
                    self.game_runs.remove(&id);
                    self.early_cancels.remove(&id);
                    if self.writer == Some(id) {
                        self.writer = None;
                    }
                    self.results_order.push(id);
                    match result {
                        Ok(out) => {
                            self.outputs.insert(id, out);
                        }
                        Err(e) => {
                            self.failures.insert(id, e.view_error());
                        }
                    }
                    self.forget_old_results();
                }
            }
        }
        let known: Vec<JobId> = self
            .early_cancels
            .iter()
            .copied()
            .filter(|id| self.table.get(*id).is_some())
            .collect();
        for id in known {
            self.early_cancels.remove(&id);
            if let Some(handle) = self.cancels.get(&id).cloned() {
                let _ = cancel_job(&mut self.table, id, &handle);
            }
        }
    }

    /// How many jobs have started and not ended yet, without the quiet ones ([`Jobs::quieten`]).
    pub fn in_flight(&self) -> usize {
        self.cancels
            .keys()
            .filter(|id| !self.quiet.contains(id))
            .count()
    }

    /// The kind of a running job that starts the game (pictures, benchmark, stability test), if one runs: only these
    /// conflict with another run of the game, and any other job in flight is no reason to wait.
    pub fn game_run(&self) -> Option<Action> {
        self.game_runs.values().min().copied()
    }

    /// Leaves the running job `id` out of [`Jobs::in_flight`]: a follow-up that its page shows itself, so the status
    /// bar keeps saying what the action before it did instead of "Working…". The job is otherwise like any other.
    pub fn quieten(&mut self, id: JobId) {
        if self.cancels.contains_key(&id) {
            self.quiet.insert(id);
        }
    }

    /// Evicts the results that were read since the last poll: whoever asked has them, so a long session's memory
    /// stays flat.
    fn evict_taken(&mut self) {
        let taken = std::mem::take(self.taken.get_mut());
        if taken.is_empty() {
            return;
        }
        for id in &taken {
            self.outputs.remove(id);
            self.failures.remove(id);
            self.forgotten.remove(id);
        }
        self.results_order.retain(|id| !taken.contains(id));
    }

    /// Drops the oldest results nobody has taken over [`KEPT_RESULTS`]; such a job stays over, and its failure says
    /// the result is gone.
    fn forget_old_results(&mut self) {
        while self.results_order.len() > KEPT_RESULTS {
            let old = self.results_order.remove(0);
            self.outputs.remove(&old);
            self.failures.remove(&old);
            self.forgotten.insert(old);
        }
    }

    /// The table of the jobs' reported state.
    pub fn table(&self) -> &JobTable {
        &self.table
    }

    /// What the finished job `id` printed, once it has ended. Reading it takes it: it stays until the next
    /// [`Jobs::poll`], which evicts it.
    pub fn output(&self, id: JobId) -> Option<&Output> {
        let out = self.outputs.get(&id);
        if out.is_some() {
            self.taken.borrow_mut().insert(id);
        }
        out
    }

    /// Why the job `id` could not be started, if it could not, or that its result was dropped unread. Taken and
    /// evicted like [`Jobs::output`].
    pub fn failure(&self, id: JobId) -> Option<&ViewError> {
        let why = self
            .failures
            .get(&id)
            .or_else(|| self.forgotten.contains(&id).then_some(&self.gone));
        if why.is_some() {
            self.taken.borrow_mut().insert(id);
        }
        why
    }

    /// Whether the job `id` has ended: it finished, or it could not be started. It stays so after its result was
    /// evicted, so an ended job never reads as running again.
    pub fn is_over(&self, id: JobId) -> bool {
        (1..self.next).contains(&id.0) && !self.cancels.contains_key(&id)
    }

    /// Waits until every started job has reported its end; for tests.
    pub fn wait_all(&mut self, timeout: std::time::Duration) -> bool {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            self.poll();
            if self.cancels.is_empty() {
                return true;
            }
            if std::time::Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::job::{JobState, Outcome};
    use std::sync::Mutex;
    use std::time::Duration;

    /// Answers every command with `code` and records what it was asked.
    #[derive(Default)]
    struct Answering {
        code: i64,
        calls: Mutex<Vec<Vec<String>>>,
        fail_start: bool,
    }

    impl Exec for Answering {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if self.fail_start {
                return Err("could not start raul".into());
            }
            Ok(Output {
                code: Some(self.code),
                stdout: "{}".into(),
                stderr: String::new(),
            })
        }
    }

    #[test]
    fn an_install_publishes_its_changes_before_its_end_is_reported() {
        use raul_ui_service::bus::{Subscription, Topic, Topics};
        let mut jobs = Jobs::new(Arc::new(Answering::default()));
        let mut sub = Subscription::new(&[Topic::Mods, Topic::Plugins, Topic::Archives]);
        sub.catch_up(jobs.bus());
        let read = jobs
            .start(Action::Mods, vec!["list".into()], false)
            .unwrap();
        let install = jobs
            .start(
                Action::InstallMod,
                ["/d/A.7z", "--instance", "/i", "--profile", "P"]
                    .map(str::to_owned)
                    .to_vec(),
                true,
            )
            .unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.is_over(read) && jobs.is_over(install));
        assert_eq!(
            sub.poll(jobs.bus(), "P", 0.0, true),
            Some(Topics::of(&[Topic::Mods, Topic::Plugins])),
            "the read published nothing, the install its Mods and Plugins"
        );
        assert_eq!(
            sub.poll(jobs.bus(), "Other", 10.0, true),
            None,
            "nothing more"
        );
    }

    #[test]
    fn a_window_that_watches_follows_the_instance_the_shell_knows() {
        let mut quiet = Jobs::new(Arc::new(Answering::default()));
        quiet.watch_instance(Some("/i"));
        assert_eq!(quiet.watched(), None, "a test window watches nothing");
        let mut jobs = Jobs::new(Arc::new(Answering::default())).watching();
        jobs.watch_instance(Some("/i"));
        assert_eq!(jobs.watched(), Some(std::path::Path::new("/i")));
        jobs.watch_instance(Some("/j"));
        assert_eq!(jobs.watched(), Some(std::path::Path::new("/j")));
        jobs.watch_instance(None);
        assert_eq!(jobs.watched(), None);
    }

    #[test]
    fn a_job_runs_in_the_background_and_lands_in_the_table() {
        let exec = Arc::new(Answering::default());
        let mut jobs = Jobs::new(exec.clone());
        let id = jobs
            .start(
                Action::Doctor,
                vec!["--instance".into(), "/i".into()],
                false,
            )
            .unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.is_over(id));
        assert_eq!(
            jobs.table().get(id).map(|j| j.state),
            Some(JobState::Finished(Outcome::Completed))
        );
        assert_eq!(jobs.output(id).and_then(|o| o.code), Some(0));
        assert_eq!(
            exec.calls.lock().unwrap()[0],
            ["doctor", "--instance", "/i", "--json"]
        );
    }

    #[test]
    fn a_command_that_cannot_start_is_a_failure_not_a_crash() {
        let exec = Arc::new(Answering {
            fail_start: true,
            ..Answering::default()
        });
        let mut jobs = Jobs::new(exec);
        let id = jobs.start(Action::Doctor, vec![], false).unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        let why = jobs.failure(id).unwrap();
        assert!(why.what.contains("could not start raul"), "{why:?}");
    }

    #[test]
    fn a_second_writer_is_refused_before_the_first_reports() {
        let mut jobs = Jobs::new(Arc::new(Answering::default()));
        let first = jobs.start(Action::Sort, vec![], true).unwrap();
        assert_eq!(
            jobs.start(Action::Rollback, vec![], true),
            Err(JobError::Busy(first))
        );
        assert!(jobs.start(Action::Doctor, vec![], false).is_ok());
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.start(Action::Rollback, vec![], true).is_ok());
        assert!(jobs.wait_all(Duration::from_secs(10)));
    }

    /// Panics on every command.
    struct Panicking;

    impl Exec for Panicking {
        fn run(&self, _args: &[String]) -> Result<Output, String> {
            panic!("a bug in the command's handling")
        }
    }

    #[test]
    fn a_panicking_job_still_ends() {
        let mut jobs = Jobs::new(Arc::new(Panicking));
        let id = jobs.start(Action::Sort, vec![], true).unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.failure(id).is_some());
        assert!(
            jobs.start(Action::Sort, vec![], true).is_ok(),
            "the writer slot was freed"
        );
    }

    #[test]
    fn ids_count_up_and_an_unknown_job_cannot_be_cancelled() {
        let mut jobs = Jobs::new(Arc::new(Answering::default()));
        let a = jobs.start(Action::Doctor, vec![], false).unwrap();
        let b = jobs.start(Action::Verify, vec![], false).unwrap();
        assert!(b.0 > a.0);
        assert!(jobs.cancel(JobId(999)).is_err());
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(format!("{jobs:?}").contains("Jobs"));
    }

    /// A job that runs until it is asked to stop, as the location pictures do between their start and a Cancel.
    fn running_until_stopped() -> DirectJob {
        DirectJob::streaming(None, |_sink, cancel| {
            while !cancel.is_cancelled() {
                std::thread::sleep(Duration::from_millis(1));
            }
            (4, Some("cancelled".to_owned()))
        })
    }

    #[test]
    fn a_cancel_before_the_table_has_the_job_still_stops_it() {
        let mut jobs = Jobs::new(Arc::new(Panicking));
        let id = jobs
            .start_direct(Action::Scene, running_until_stopped(), false)
            .unwrap();
        // Nothing has been polled since the start, so the table does not know the job yet: the Cancel must still reach
        // the job, or it runs on until its own end.
        assert!(jobs.cancel(id).is_ok());
        assert!(
            jobs.wait_all(Duration::from_secs(10)),
            "the job was never asked to stop"
        );
        assert!(jobs.is_over(id));
    }

    #[test]
    fn a_cancel_of_an_unknown_job_is_refused() {
        let mut jobs = Jobs::new(Arc::new(Panicking));
        assert!(jobs.cancel(JobId(999)).is_err());
    }

    #[test]
    fn a_direct_job_lands_in_the_table_and_holds_the_writer_slot() {
        let mut jobs = Jobs::new(Arc::new(Panicking));
        let job = DirectJob::reading(
            |_, _| -> Result<nvmod_api::Outcome<u8>, nvmod_api::JobError> {
                Ok(nvmod_api::Outcome::Done(7))
            },
        );
        let id = jobs.start_direct(Action::Rollback, job, true).unwrap();
        assert_eq!(
            jobs.start_direct(
                Action::Rollback,
                DirectJob::reading(
                    |_, _| -> Result<nvmod_api::Outcome<u8>, nvmod_api::JobError> {
                        Ok(nvmod_api::Outcome::Done(0))
                    }
                ),
                true
            ),
            Err(JobError::Busy(id)),
            "a direct writer is a writer"
        );
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert_eq!(
            jobs.table().get(id).map(|j| j.state),
            Some(JobState::Finished(Outcome::Completed))
        );
        assert_eq!(
            jobs.output(id).map(|o| o.stdout.trim().to_owned()),
            Some("7".into())
        );
    }

    #[test]
    fn a_panicking_direct_job_still_ends_and_frees_the_slot() {
        let mut jobs = Jobs::new(Arc::new(Panicking));
        let job = DirectJob::reading(
            |_, _| -> Result<nvmod_api::Outcome<u8>, nvmod_api::JobError> {
                panic!("a bug in the job")
            },
        );
        let id = jobs.start_direct(Action::Rollback, job, true).unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert_eq!(jobs.output(id).and_then(|o| o.code), None);
        assert_eq!(
            jobs.table().get(id).map(|j| j.state),
            Some(JobState::Finished(Outcome::Failed))
        );
        let again = DirectJob::reading(
            |_, _| -> Result<nvmod_api::Outcome<u8>, nvmod_api::JobError> {
                Ok(nvmod_api::Outcome::Done(1))
            },
        );
        assert!(
            jobs.start_direct(Action::Rollback, again, true).is_ok(),
            "the writer slot was freed"
        );
        assert!(jobs.wait_all(Duration::from_secs(10)));
    }

    /// A benchmark that cannot run, so nothing starts a game.
    struct NoGame;

    impl raul_ui_service::benchmark::BenchRunner for NoGame {
        fn bench(
            &self,
            _stop: &(dyn Fn() -> bool + Sync),
        ) -> Result<raul_cli::scene::BenchEnd, String> {
            Err("no game".to_owned())
        }
    }

    #[test]
    fn a_benchmark_is_its_own_action_and_not_the_stability_test() {
        let mut jobs = Jobs::new(Arc::new(Panicking)).with_bench(Arc::new(NoGame));
        let id = jobs
            .start_benchmark(&raul_ui_service::benchmark::BenchmarkRequest::default())
            .unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert_eq!(jobs.table().get(id).map(|j| j.op.as_str()), Some("bench"));
        assert_ne!(Action::Bench.command(), Action::Scene.command());
        assert!(
            Action::Bench.cancellable(),
            "a benchmark can still be stopped"
        );
    }

    /// A stability sweep that cannot run, so nothing starts a game.
    struct NoSweep;

    impl raul_ui_service::stability::SweepRunner for NoSweep {
        fn sweep(
            &self,
            _list: raul_cli::scene::SweepList,
            _stop: &(dyn Fn() -> bool + Sync),
            _on_place: &mut dyn FnMut(&raul_cli::scene::SweepWhere),
            _on_line: &mut dyn FnMut(&raul_cli::scene::StreamLine),
        ) -> Result<raul_cli::scene::SweepEnd, String> {
            Err("no game".to_owned())
        }
    }

    #[test]
    fn the_stability_test_is_its_own_action_and_not_the_location_pictures() {
        let mut jobs = Jobs::new(Arc::new(Panicking)).with_sweep(Arc::new(NoSweep));
        let id = jobs
            .start_stability(raul_ui_service::stability::StabilityRequest::default())
            .unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert_eq!(
            jobs.table().get(id).map(|j| j.op.as_str()),
            Some("stability"),
            "the job table names the stability test by its own command word"
        );
    }

    #[test]
    fn a_quiet_job_runs_without_counting_as_work_the_status_bar_speaks_of() {
        let mut jobs = Jobs::new(Arc::new(Panicking));
        let id = jobs
            .start_direct(Action::Scene, running_until_stopped(), false)
            .unwrap();
        assert_eq!(jobs.in_flight(), 1);
        jobs.quieten(id);
        assert_eq!(jobs.in_flight(), 0);
        assert!(!jobs.is_over(id), "it still runs");
        assert!(!jobs.wait_all(Duration::ZERO), "and is still waited for");
        assert!(jobs.cancel(id).is_ok());
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.is_over(id));
    }

    /// Streams the `started` line of a driver that is no dry run for `raul lod`, then stays on it until released.
    #[derive(Default)]
    struct StreamingRead {
        release: std::sync::atomic::AtomicBool,
    }

    impl Exec for StreamingRead {
        fn run(&self, _args: &[String]) -> Result<Output, String> {
            Ok(Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })
        }

        fn run_streaming(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
        ) -> Result<Output, String> {
            if args.first().is_some_and(|w| w == "lod") {
                on_line(
                    r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"started","dry_run":false,"resume":false,"instance":"/i","profile":"Default","tool":{"name":"lodwright","path":"/t","sha256":"abc","version":"1"}}"#,
                );
                while !self.release.load(std::sync::atomic::Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            self.run(args)
        }
    }

    #[test]
    fn a_streamed_read_beside_a_write_does_not_take_the_writer_slot() {
        let exec = Arc::new(StreamingRead::default());
        let mut jobs = Jobs::new(exec.clone());
        let read = jobs.start(Action::Lod, vec![], false).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while jobs.table().get(read).is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "the read never reported"
            );
            std::thread::sleep(Duration::from_millis(1));
            jobs.poll();
        }
        assert_eq!(
            jobs.table().get(read).map(|j| (j.state, j.writes)),
            Some((JobState::Running, false)),
            "the read runs and is no writer"
        );
        let write = jobs.start(Action::Sort, vec![], true);
        exec.release
            .store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(write.is_ok(), "no 'another command is writing': {write:?}");
        assert!(jobs.wait_all(Duration::from_secs(10)));
    }

    #[test]
    fn a_consumed_failure_is_evicted_and_the_job_stays_over() {
        let mut jobs = Jobs::new(Arc::new(Answering {
            fail_start: true,
            ..Answering::default()
        }));
        let id = jobs.start(Action::Doctor, vec![], false).unwrap();
        assert!(!jobs.is_over(id), "not ended before its end is polled");
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.failure(id).is_some());
        jobs.poll();
        assert!(jobs.failures.is_empty(), "the taken failure is evicted");
        assert!(jobs.failure(id).is_none());
        assert!(jobs.is_over(id), "an evicted job never reads as running");
        assert!(!jobs.is_over(JobId(0)) && !jobs.is_over(JobId(999)));
    }

    #[test]
    fn a_consumed_output_is_evicted_and_an_unread_one_stays() {
        let mut jobs = Jobs::new(Arc::new(Answering::default()));
        let unread = jobs.start(Action::Doctor, vec![], false).unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        // More jobs than are kept unread, each read as it ends: what was taken does not count against the rest.
        for _ in 0..=KEPT_RESULTS {
            let id = jobs.start(Action::Doctor, vec![], false).unwrap();
            assert!(jobs.wait_all(Duration::from_secs(10)));
            assert!(jobs.output(id).is_some());
            jobs.poll();
            assert!(jobs.output(id).is_none(), "the taken output is evicted");
            assert!(jobs.is_over(id));
        }
        assert_eq!(jobs.outputs.len(), 1);
        assert!(jobs.output(unread).is_some(), "nobody had taken it");
    }

    #[test]
    fn a_result_dropped_unread_is_over_and_says_it_is_gone() {
        let mut jobs = Jobs::new(Arc::new(Answering::default()));
        let first = jobs.start(Action::Doctor, vec![], false).unwrap();
        assert!(jobs.wait_all(Duration::from_secs(10)));
        for _ in 0..KEPT_RESULTS {
            jobs.start(Action::Doctor, vec![], false).unwrap();
        }
        assert!(jobs.wait_all(Duration::from_secs(10)));
        assert!(jobs.is_over(first));
        assert!(jobs.output(first).is_none());
        assert_eq!(jobs.failure(first).map(|f| f.what.as_str()), Some(GONE));
        jobs.poll();
        assert!(
            jobs.forgotten.is_empty(),
            "once said, it is not kept either"
        );
    }

    #[test]
    fn the_results_of_old_jobs_are_forgotten_so_the_memory_stays_flat() {
        let mut jobs = Jobs::new(Arc::new(Answering::default()));
        let mut ids = Vec::new();
        for _ in 0..KEPT_RESULTS + 8 {
            ids.push(jobs.start(Action::Doctor, vec![], false).unwrap());
        }
        assert!(jobs.wait_all(Duration::from_secs(10)));
        let kept = ids.iter().filter(|id| jobs.output(**id).is_some()).count();
        assert_eq!(kept, KEPT_RESULTS, "only the most recent results are kept");
        let last = *ids.last().unwrap();
        assert!(jobs.output(last).is_some(), "the newest results are kept");
        assert!(jobs.is_over(last));
    }
}
