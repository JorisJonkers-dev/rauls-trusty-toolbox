// SPDX-License-Identifier: GPL-3.0-only
//! The LOD page (UI-RULES P3, T5, K3, G6): the plan, the blocks with their status and progress, Generate, Stop, and
//! the output folder.
//!
//! The plan comes from `raul lod plan` and says what a run reads and writes; nothing is run for it. Generate starts
//! `raul lod generate`, which runs lodwright and keeps its output as one Mod of the Instance, enabled in the
//! Profile; a new run replaces that Mod. The run keeps going when the page is left, and Stop asks it to end, which
//! leaves the Instance as it was. The output folder is shown read only; its home is Settings.

use super::home::{Mark, icon, mark};
use super::settings::{
    NO_ANSWER, Pending, READ_TIMEOUT, Visits, error_block, failure_of, read_timed_out, start,
    waiting,
};
use super::{Fixture, Page, PageCx, ShellState, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobError, JobId, JobState};
use raul_ui_model::pages::lod::{
    BlockStatus, Estimate, Freshness, Outcome, Phase, Plan, Problem, Progress, STAGES, State,
    Written, estimate_command, generate_command, masters_command, masters_words, parse_estimate,
    parse_plan, plan_command, read_result, stage_of,
};
use raul_ui_model::pages::lod_quality::{
    PRESETS, Preset, custom_texture, preset_commands, preset_of,
};
use raul_ui_model::pages::lod_settings::{Doc, parse as parse_settings, show_command};
use raul_ui_model::pages::mods::{GeneratedRow, generated_command, parse_generated};
use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::{Attention, Flow, PageId, Severity, View};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_PLANNING = "Reading the plan";
    CHECKING_HINT = "Checking";
    STATE_FAILED = "The last run did not finish";
    STATE_STOPPING = "Stopping";
    GENERATE = "Generate";
    CONFIRM_TITLE = "Generate LOD?";
    CONFIRM_COST = "Reads {n} active plugins and writes LOD for them. This can take a long time; you can leave the page while it runs. The result replaces the Mod LOD. Stop leaves the Mod LOD as it was and keeps a checkpoint: the next run with the same settings continues from it.";
    CONFIRM_COST_ONE = "Reads 1 active plugin and writes LOD for it. This can take a long time; you can leave the page while it runs. The result replaces the Mod LOD. Stop leaves the Mod LOD as it was and keeps a checkpoint: the next run with the same settings continues from it.";
    STOP = "Cancel…";
    STOP_TITLE = "Cancel the LOD build?";
    STOP_COST = "The LOD Mod stays as it was. A checkpoint is kept: the next build with the same settings continues from it.";
    STOP_ACTION = "Stop the build";
    GENERATE_HOVER = "Generates LOD for the Instance.";
    OPEN_SETTINGS = "Settings";
    NO_INSTANCE = "LOD is generated for the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    STATUS_BUILDING = "Building";
    STATUS_NEVER = "Not built";
    STATUS_STALE = "Out of date";
    STATUS_UNFINISHED = "Not finished";
    STATUS_STOPPING = "Stopping";
    STOP_AGAIN = "Stop again";
    SUB_NEVER = "Far away looks flat until you build it.";
    SUB_MATCHES = "Matches your {n} active plugins.";
    SUB_MATCHES_ONE = "Matches your 1 active plugin.";
    SUB_STALE_MUST = "Mods changed since the last build.";
    SUB_STALE_MAY = "Something changed since the last build that may show.";
    SUB_UNFINISHED = "The last run stopped with a problem. The LOD Mod was not touched.";
    HERO_NEAR = "Near · full detail";
    HERO_NO_LOD = "No LOD yet";
    HERO_FAR = "LOD";
    HERO_FAR_NEVER = "LOD · not built";
    HERO_FAR_BUILDING = "LOD · building";
    HERO_FAR_STALE = "LOD · out of date";
    HERO_FAR_OK = "LOD · matches your mods";
    STATUS_CURRENT = "Up to date";
    PROGRESS_WAITING = "Starting";
    DONE_BUILT = "LOD generated: {n} files in the Mod.";
    DONE_CURRENT = "Nothing changed: the LOD output is current.";
    DONE_STATUS = "LOD generated.";
    CURRENT_STATUS = "LOD is up to date.";
    STOPPED_STATUS = "LOD generation stopped. The LOD Mod was not touched; a checkpoint is kept for the next run.";
    STEP_READ_PLUGINS = "Reading the plugins";
    STEP_TERRAIN = "Building distant land";
    STEP_OBJECTS = "Building distant objects";
    STEP_TREES = "Building distant trees";
    STEP_PACK = "Packing the archive";
    STEP_MANIFEST = "Listing the files written";
    STAGE_OF = "step {n} of {m}";
    ESTIMATE = "With these settings: {words}";
    LAST_BUILD = "Last build: {size}";
    MASTERS_LOAD_ORDER = "Load order";
    MASTERS_COLLECTIONS = "Collections";
    ESTIMATE_HOVER = "Worked out from the LOD builds made on this computer, scaled to these settings.";
    ESTIMATE_HOVER_FIRST = "A first estimate: no LOD build has been made here yet, so this is a typical figure for these settings. After the first build it comes from how long that build really took.";
    STEP_ADD_MOD = "Adding the LOD Mod";
    STEP_WORKING = "Working";
    UNREADABLE = "The command finished, but what it printed could not be read.";
    BUILD_LOD = "Build LOD";
    REBUILD_LOD = "Rebuild LOD";
    FINE_TUNE = "Fine-tune";
    SECTION_QUALITY = "Quality";
    SECTION_DETAILS = "Details";
    DETAIL_PROFILE = "Profile";
    DETAIL_PROFILE_VALUE = "{name} · each profile keeps its own LOD";
    DETAIL_BUILT = "Built";
    DETAIL_QUALITY = "Quality";
    DETAIL_SIZE = "Size";
    DETAIL_WORLDS = "Worlds";
    DETAIL_WORLDS_ALL = "Every world with terrain";
    DETAIL_MODS = "Mods in it";
    DETAIL_MODS_VALUE = "{n} plugins";
    DETAIL_MODS_ONE = "1 plugin";
    DETAIL_NONE = "–";
    DETAIL_NEVER = "Never";
    QUALITY_PERFORMANCE = "Textures of 256 pixels: the smallest and quickest.";
    QUALITY_BALANCED = "Textures of 512 pixels: sharper, still moderate.";
    QUALITY_HIGH = "Textures of 1024 pixels: the sharpest.";
    QUALITY_CUSTOM = "Your own values from Fine-tune.";
    QUALITY_UNKNOWN = "Reading the quality settings.";
    SUB_STALE_QUALITY = "Quality changed since the last build.";
    WHEN_JUST_NOW = "just now";
    BUILT_AT = "Built {when}";
    CUSTOM = "Custom";
    PRESET_TITLE = "Replace your fine-tune settings?";
    PRESET_COST = "Your own texture size is replaced by the {name} preset. Fine-tune shows it again; the next build uses it.";
    PRESET_ACTION = "Replace";
    PRESET_SET = "Quality set to {name}. Rebuild LOD to use it.";
    RETRY = "Try again";
    QUALITY_FAILED = "The quality settings could not be read.";
    APPLYING = "Applying…";
    MANAGE = "Manage in Installed";
    COST_UNKNOWN = "The cost is not known.";
    LOD_BUSY = "The LOD is busy. Try again when it is done.";
    BUILD_NOT_NOW = "The LOD cannot be built right now.";
});

crate::errors!(ERRORS {
    PRESET_FAILED = (
        "The quality was not changed",
        "Some settings may have changed. The line below says why."
    );
    PLAN_FAILED = (
        "The LOD plan could not be read",
        "Nothing changed. The line below says why."
    );
    GENERATE_FAILED = (
        "LOD was not generated",
        "The Instance is as it was. The line below says why."
    );
    GENERATE_REFUSED = (
        "LOD generation was refused",
        "Nothing changed. The line below says why."
    );
    GENERATE_STOPPED = (
        "LOD generation was stopped",
        "The LOD Mod was not touched. The checkpoint is kept: the next Generate with the same settings continues from it, and changed settings start again."
    );
    STOP_FAILED = (
        "The run could not be stopped",
        "It keeps going. Try again, or wait for it to end."
    );
});

const GENERATE_DIALOG: &str = "lod-generate";
const PRESET_DIALOG: &str = "lod-preset";
const STOP_DIALOG: &str = "lod-stop";

/// What the hover of the estimate says: that it is a first estimate, or what the figures were scaled from.
fn estimate_hover(estimate: Option<&Estimate>) -> &'static str {
    if estimate.is_some_and(Estimate::is_first_estimate) {
        ESTIMATE_HOVER_FIRST
    } else {
        ESTIMATE_HOVER
    }
}

/// The reads a return to the page runs again: the plan, the mod list, the settings and the estimate, so a change
/// made on another page (Fine-tune, the Installed page) shows when the person comes back.
const REFRESH: [Job; 5] = [
    Job::Plan,
    Job::Existing,
    Job::Settings,
    Job::Estimate,
    Job::Masters,
];

/// The least width of the Details card at which "Manage in Installed" fits beside the plugin count.
const MANAGE_BESIDE_WIDTH: f32 = 520.0;

/// What one run built with: the words of its quality and the count of plugins it read, where they were known.
#[derive(Debug, Clone, Default)]
struct Build {
    quality: Option<&'static str>,
    plugins: Option<usize>,
}

/// A line the person has to see: in the status bar, and as a toast, because the bar shows the running job instead
/// while one runs.
fn say(cx: &mut PageCx<'_>, text: &str) {
    cx.shell.status = Some(text.to_owned());
    cx.shell.toast(text);
}

/// The LOD page.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // each is a separate fact about what the page has read or shown
pub struct Lod {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    generate: Option<JobId>,
    /// The Instance the open Generate dialog names.
    asked: Option<String>,
    /// The Profile's own generated LOD Mod as the mod list has it, read with each plan.
    existing: Option<GeneratedRow>,
    /// When the running Generate started, for the time it has taken.
    started: Option<std::time::Instant>,
    /// The smoothed prediction of how long the running Generate takes.
    eta: std::cell::Cell<raul_ui_model::progress::Smoother>,
    /// The LOD settings of the Profile as last read: what the quality row shows.
    settings: Option<Doc>,
    /// The settings still to write for the preset being applied, in order.
    queue: std::collections::VecDeque<Command>,
    /// The preset being applied.
    applying: Option<Preset>,
    /// The preset the open dialog asks about.
    asked_preset: Option<Preset>,
    /// The preset the settings stood for when the running Generate started, and the one the last run of this
    /// session built with.
    run_preset: Option<Preset>,
    built_preset: Option<Preset>,
    /// What the running Generate was started with, and the record of the last build of this session. The Details
    /// and the quality chip read the build from it, never from the plan or settings as they stand now.
    run_build: Build,
    built: Option<Build>,
    /// The Details section is open.
    details_open: bool,
    /// The size and time lodwright's plan expects, once it has been read; `None` while it is being read or when it
    /// cannot be (terrain switched off, no plan).
    estimate: Option<Estimate>,
    /// Why the quality settings could not be read, when they could not; `None` while they load and once they are
    /// read.
    settings_problem: Option<String>,
    /// Set when the last read of the mod list failed, so how up to date the built LOD is is not known.
    existing_stale: bool,
    /// The plugins the LOD leaves out because a master they need is not installed.
    left_out: Vec<raul_drivers::lod::masters::LeftOut>,
    /// When the wait for the plan's read started, so a read that never answers becomes the error state instead
    /// of an endless spinner.
    waiting_since: Option<std::time::Instant>,
    /// When the latest read of the quality settings started, while none has answered since, so a read that never
    /// does becomes the failed read with its Try again.
    settings_since: Option<std::time::Instant>,
    /// The profile whose data the page holds, so a switch of profile drops what belongs to the old one.
    profile: Option<String>,
    /// Set by [`Lod::restore`] when the profile changed: the next frame reads the new profile's plan and mod list.
    switched: bool,
    /// The mod setup (mods, their order, the plugins) the LOD was last checked against, so a change of it is seen.
    seen: Option<raul_core::stability::Setup>,
    /// When the check after a change of the mods starts, on the shell's clock; a burst of changes (an install that
    /// enables ten mods) is checked once, after the last of them.
    recheck_at: Option<f64>,
    /// The change events that also make the LOD out of date (ADR-0032): the load order, which the mod setup above
    /// does not carry, and a LOD built or set elsewhere.
    live: crate::live::Live,
    /// The plan was read for a new Instance while the page had never been shown, so a failure of that read was not
    /// seen: the first look at the page reads the plan again.
    unseen_read: bool,
}

/// What the LOD's freshness depends on beyond the mod setup the Mods page shares.
const LIVE: &[raul_ui_service::Topic] =
    &[raul_ui_service::Topic::Plugins, raul_ui_service::Topic::Lod];

/// How long the mods and the load order stay as they are before the LOD is checked again, in seconds.
const RECHECK_AFTER: f64 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Plan,
    /// The plan read again while the last one stays shown; only an answer replaces it, a failed one changes nothing.
    Recheck,
    Generate,
    Existing,
    Settings,
    Apply,
    Estimate,
    /// The plugins a run leaves out because a master they need is not installed.
    Masters,
}

impl Lod {
    /// The profile changed while the page stayed open: what the last one built is gone, so the new one's is read.
    fn read_after_switch(&mut self, cx: &mut PageCx<'_>) {
        // A switch while a read is out waits for it: the flag stays until the page can read again.
        if self.switched && self.state.instance.is_some() && !self.state.busy() {
            self.switched = false;
            self.refresh(cx);
        }
    }

    /// Reads the plan, the mod list, the settings and the estimate again. What the page shows stays until the new
    /// answers are in: the plan is read without leaving the Planned phase, and the others replace theirs on arrival.
    fn refresh(&mut self, cx: &mut PageCx<'_>) {
        for job in REFRESH {
            if job == Job::Plan && self.state.plan.is_some() {
                self.run(cx, Job::Recheck);
            } else {
                self.run(cx, job);
            }
        }
    }

    /// Whether the LOD is being checked against the mods now, or soon.
    fn checking(&self) -> bool {
        self.recheck_at.is_some()
            || self.pending.has(Job::Recheck)
            || self.pending.has(Job::Existing)
    }

    /// Sees a change of the mod set or the load order (an install, enabling, disabling, moving, a switch of profile)
    /// and, once it has stayed so for a moment, checks the LOD again, whichever page is open.
    fn watch_mods(&mut self, cx: &mut PageCx<'_>) {
        if let Some(setup) = cx.shell.mod_setup.as_ref() {
            if self.seen.as_ref().is_some_and(|seen| seen != setup) {
                self.recheck_at = Some(cx.shell.now + RECHECK_AFTER);
            }
            if self.seen.as_ref() != Some(setup) {
                self.seen = Some(setup.clone());
            }
        }
        if self.live.poll(cx, LIVE, true).is_some() && self.seen.is_some() {
            self.recheck_at = Some(cx.shell.now + RECHECK_AFTER);
        }
        let Some(at) = self.recheck_at else {
            return;
        };
        if cx.shell.now < at {
            if let Some(ctx) = &cx.repaint {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(at - cx.shell.now));
            }
            return;
        }
        // A check waits while a plan read or a build runs, and while the last quiet check is out: its answer must not
        // land after a newer one.
        if self.state.instance.is_some()
            && self.state.phase == Phase::Planned
            && !self.applying_now()
            && !self.pending.has(Job::Recheck)
        {
            self.recheck_at = None;
            self.refresh(cx);
        }
    }

    /// Shares how up to date the built LOD is with the pages that show it. Where it is not known (a read under way
    /// for another profile, a build running) what they show stays; a LOD never built is shared as none.
    fn publish(&self, shell: &mut ShellState) {
        shell.lod_checking = self.checking();
        shell.lod_left_out = self.left_out.len();
        if self.state.instance.is_none() {
            shell.lod_freshness = None;
            return;
        }
        // The other profile's Mod is gone and the new one's is being read: what the pages show stays until it lands.
        if self.switched || (self.existing.is_none() && self.pending.has(Job::Existing)) {
            return;
        }
        if self.state.plan.is_none()
            || !matches!(self.state.phase, Phase::Planned | Phase::Planning)
        {
            return;
        }
        match self.far_state() {
            FarState::Done => shell.lod_freshness = Some(Freshness::Current),
            FarState::MayBeStale => shell.lod_freshness = Some(Freshness::MayBeStale),
            FarState::Stale => shell.lod_freshness = Some(Freshness::Stale),
            FarState::Never => shell.lod_freshness = None,
            // A build or an unfinished run says nothing about the last one: the answer shown stays.
            FarState::Building | FarState::Unfinished => {}
        }
    }

    /// The words of the header's state.
    fn state_word(&self) -> &'static str {
        match self.state.phase {
            Phase::NoInstance => STATE_NO_INSTANCE,
            Phase::Planning if self.state.plan.is_none() => STATE_PLANNING,
            Phase::Stopping => STATE_STOPPING,
            Phase::Generating | Phase::Planned | Phase::Planning => match self.far_state() {
                FarState::Never => STATUS_NEVER,
                FarState::Building => STATUS_BUILDING,
                FarState::Done => STATUS_CURRENT,
                FarState::Stale | FarState::MayBeStale => STATUS_STALE,
                FarState::Unfinished => STATUS_UNFINISHED,
            },
        }
    }

    /// The page in `state`, as a fixture shows it; it reads nothing by itself until its Instance changes.
    pub fn with(state: State) -> Lod {
        Lod {
            state,
            ..Lod::default()
        }
    }

    fn command(&self, job: Job) -> Option<Command> {
        let i = self.state.instance.as_deref();
        match job {
            Job::Plan | Job::Recheck => i.map(plan_command),
            Job::Generate => i.map(generate_command),
            Job::Existing => i.map(generated_command),
            Job::Settings => i.map(show_command),
            Job::Estimate => i.map(estimate_command),
            Job::Masters => i.map(masters_command),
            Job::Apply => None,
        }
    }

    fn run(&mut self, cx: &mut PageCx<'_>, job: Job) {
        // One Generate at a time: a second would lose the first one's Stop.
        if job == Job::Generate && self.generate.is_some() {
            return;
        }
        let Some(command) = self.command(job) else {
            return;
        };
        match job {
            Job::Plan => {
                self.state.planning();
                self.waiting_since = Some(std::time::Instant::now());
            }
            Job::Generate => {
                self.state.generating();
                self.run_preset = self.settings.as_ref().and_then(preset_of);
                self.run_build = Build {
                    quality: self
                        .settings
                        .as_ref()
                        .map(|d| preset_of(d).map_or(CUSTOM, Preset::name)),
                    plugins: self.state.plan.as_ref().map(|p| p.plugins),
                };
                self.started = Some(std::time::Instant::now());
                self.eta.set(raul_ui_model::progress::Smoother::new());
            }
            Job::Recheck
            | Job::Existing
            | Job::Settings
            | Job::Estimate
            | Job::Masters
            | Job::Apply => {}
        }
        if matches!(
            job,
            Job::Recheck | Job::Existing | Job::Settings | Job::Estimate | Job::Masters
        ) {
            // A read for the page's note: when it cannot be made the note is simply not shown. The settings are
            // the exception: their failure the quality card shows, with a way to try again.
            match start(cx, &command) {
                Ok(id) => {
                    if job == Job::Settings {
                        self.settings_since = Some(std::time::Instant::now());
                    }
                    self.pending.add(job, id);
                }
                Err(e) if job == Job::Settings => self.settings_problem = Some(e.what.to_owned()),
                Err(_) => {}
            }
            return;
        }
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(job, id);
                if job == Job::Generate {
                    self.generate = Some(id);
                    cx.shell.lod_job = Some(id);
                }
            }
            Err(e) => self.state.failed(Problem {
                id: e.id,
                cause: e.what.to_owned(),
                command: Some(command.shown()),
            }),
        }
    }

    /// Generate is long and replaces the Mod, so it asks once and states the cost (UI-RULES T4).
    fn ask_generate(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        self.asked = Some(instance.to_owned());
        let plugins = self.state.plan.as_ref().map_or(0, |p| p.plugins);
        let cost = if plugins == 1 {
            CONFIRM_COST_ONE.to_owned()
        } else {
            CONFIRM_COST.replace("{n}", &plugins.to_string())
        };
        cx.dialogs.open(
            Dialog::confirm(GENERATE_DIALOG, CONFIRM_TITLE, cost, GENERATE)
                .with_command(generate_command(instance).shown()),
        );
    }

    fn stop(&mut self, cx: &mut PageCx<'_>) {
        let Some(id) = self.generate else {
            return;
        };
        // Already stopping or over: the answer arrives on its own, and a second ask would only report a failure
        // for a run there is nothing left to stop.
        if matches!(
            cx.jobs.table().get(id).map(|j| j.state),
            Some(JobState::Cancelling | JobState::Finished(_))
        ) {
            return;
        }
        match cx.jobs.cancel(id) {
            Ok(()) => self.state.stopping(),
            Err(e) => {
                self.state.problem = Some(Problem {
                    id: STOP_FAILED.id,
                    cause: stop_failed_cause(&e),
                    command: None,
                });
            }
        }
    }

    /// Whether the problem on the page is a plan that could not be read.
    fn plan_unread(&self) -> bool {
        self.state
            .problem
            .as_ref()
            .is_some_and(|p| p.id == PLAN_FAILED.id)
    }

    /// A plan read that outlives [`READ_TIMEOUT`] becomes the error state, whose Try again starts a new read;
    /// a late answer still lands and mends the page. Reports whether the timeout fired just now.
    fn plan_timeout(&mut self, instance: &str, now: std::time::Instant) -> bool {
        let Some(started) = self.waiting_since else {
            return false;
        };
        if !read_timed_out(started, now) {
            return false;
        }
        self.waiting_since = None;
        self.state.failed(Problem {
            id: PLAN_FAILED.id,
            cause: NO_ANSWER.to_owned(),
            command: Some(plan_command(instance).shown()),
        });
        true
    }

    /// A settings read that outlives [`READ_TIMEOUT`] counts as failed: the quality card says so and offers Try
    /// again; a late answer still lands and mends the card. Reports whether the timeout fired just now.
    fn settings_timeout(&mut self, now: std::time::Instant) -> bool {
        let Some(started) = self.settings_since else {
            return false;
        };
        if !read_timed_out(started, now) {
            return false;
        }
        self.settings_since = None;
        self.settings_problem = Some(NO_ANSWER.to_owned());
        true
    }

    /// Follows the Instance the shell knows: a new one is planned, none clears the page. A running command ends
    /// first.
    fn follow_instance(&mut self, cx: &mut PageCx<'_>) {
        if cx.shell.instance == self.state.instance || self.state.busy() {
            return;
        }
        self.state = State {
            instance: cx.shell.instance.clone(),
            ..State::default()
        };
        self.settings = None;
        self.estimate = None;
        self.built_preset = None;
        self.built = None;
        self.waiting_since = None;
        self.settings_since = None;
        for job in REFRESH {
            self.run(cx, job);
        }
    }

    /// Whether the quality settings are being written.
    fn applying_now(&self) -> bool {
        self.applying.is_some()
    }

    /// Writes `preset`: the settings of its row, one command after the other.
    fn apply_preset(&mut self, cx: &mut PageCx<'_>, preset: Preset) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        if self.state.busy() || self.applying_now() {
            // Said, not dropped: a click that slips through in the frame a change starts.
            say(cx, LOD_BUSY);
            return;
        }
        self.queue = preset_commands(&instance, preset).into();
        self.applying = Some(preset);
        self.next_apply(cx);
    }

    fn next_apply(&mut self, cx: &mut PageCx<'_>) {
        let Some(command) = self.queue.pop_front() else {
            return;
        };
        match start(cx, &command) {
            Ok(id) => self.pending.add(Job::Apply, id),
            Err(e) => {
                self.queue.clear();
                self.applying = None;
                self.state.problem = Some(Problem {
                    id: PRESET_FAILED.id,
                    cause: e.what.to_owned(),
                    command: Some(command.shown()),
                });
            }
        }
    }

    /// A preset was chosen: written at once, or after a question when it would replace a custom texture size.
    fn choose_preset(&mut self, cx: &mut PageCx<'_>, preset: Preset) {
        if self.settings.as_ref().is_some_and(custom_texture) {
            self.asked_preset = Some(preset);
            cx.dialogs.open(Dialog::confirm(
                PRESET_DIALOG,
                PRESET_TITLE,
                PRESET_COST.replace("{name}", preset.name()),
                PRESET_ACTION,
            ));
        } else {
            self.apply_preset(cx, preset);
        }
    }

    fn track_progress(&mut self, cx: &PageCx<'_>) {
        let Some(job) = self.generate.and_then(|id| cx.jobs.table().get(id)) else {
            return;
        };
        if job.state == JobState::Running || job.state == JobState::Cancelling {
            self.state.progress = Progress {
                phase: job.phase.clone(),
                done: job.done,
                total: job.total,
                minutes_left: job.minutes_left,
            };
        }
    }

    /// What the mod list says about the generated LOD Mod: the Mod itself, or that it is gone. A read that failed
    /// leaves the last Mod standing, but marks it: how up to date it is is not known until a read succeeds.
    fn read_existing(&mut self, result: &Result<Output, String>) {
        let read = result
            .as_ref()
            .ok()
            .and_then(|out| parse_generated(&out.stdout).ok());
        let Some(list) = read else {
            self.existing_stale = true;
            return;
        };
        self.existing_stale = false;
        self.existing = list
            .mods
            .iter()
            .find(|m| m.own)
            .or_else(|| list.mods.first())
            .cloned();
        // A Mod deleted on the Mods page takes the result of this session's run with it.
        if self.existing.is_none() {
            self.state.mod_gone();
            self.built = None;
            self.built_preset = None;
        }
    }

    /// What a quiet re-read of the plan answered: a plan replaces the one shown, anything else leaves it as it was.
    fn read_recheck(&mut self, result: &Result<Output, String>) {
        if self.state.phase == Phase::Planned
            && let Ok(plan) = plan_answer(result)
        {
            self.state.planned(plan);
        }
    }

    /// What a plan read answered. One that timed out and answers during a run must not end the run on screen.
    fn read_plan(&mut self, result: &Result<Output, String>, command: Option<String>) {
        if matches!(self.state.phase, Phase::Generating | Phase::Stopping) {
            return;
        }
        match plan_answer(result) {
            Ok(plan) => {
                // A late answer mends the page: the timeout it outlived is over.
                if self.plan_unread() {
                    self.state.problem = None;
                }
                self.state.planned(plan);
            }
            Err(cause) => self.state.failed(Problem {
                id: PLAN_FAILED.id,
                cause,
                command,
            }),
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            let command = self.command(job).map(|c| c.shown());
            match job {
                Job::Existing => self.read_existing(&result),
                Job::Recheck => self.read_recheck(&result),
                Job::Settings => {
                    self.settings_since = None;
                    let read = match &result {
                        Ok(out) => parse_settings(&out.stdout)
                            .map_err(|_| failure_of(out))
                            .and_then(|doc| match doc.error {
                                None => Ok(doc),
                                Some(e) => Err(e.said()),
                            }),
                        Err(why) => Err(why.clone()),
                    };
                    match read {
                        Ok(doc) => {
                            self.settings = Some(doc);
                            self.settings_problem = None;
                        }
                        Err(why) => self.settings_problem = Some(why),
                    }
                }
                Job::Estimate => {
                    self.estimate = match &result {
                        Ok(out) if out.code == Some(0) => parse_estimate(&out.stdout).ok(),
                        _ => None,
                    };
                }
                Job::Masters => {
                    // A read that failed leaves what was shown: the note is about the plugins, not about the read.
                    if let Some(left) = left_out_of(&result) {
                        self.left_out = left;
                    }
                }
                Job::Apply => match &result {
                    Ok(out) if out.code == Some(0) => {
                        if self.queue.is_empty() {
                            if let Some(p) = self.applying.take() {
                                cx.shell.status = Some(PRESET_SET.replace("{name}", p.name()));
                            }
                            self.run(cx, Job::Settings);
                            self.run(cx, Job::Existing);
                            self.run(cx, Job::Estimate);
                        } else {
                            self.next_apply(cx);
                        }
                    }
                    other => {
                        self.queue.clear();
                        self.applying = None;
                        let cause = match other {
                            Ok(out) => failure_of(out),
                            Err(why) => why.clone(),
                        };
                        self.state.problem = Some(Problem {
                            id: PRESET_FAILED.id,
                            cause,
                            command: None,
                        });
                        self.run(cx, Job::Settings);
                    }
                },
                Job::Plan => self.read_plan(&result, command),
                Job::Generate => {
                    self.generate = None;
                    let stopped = self.state.phase == Phase::Stopping;
                    let outcome = match &result {
                        Ok(out) => read_result(&out.stdout).map_err(|why| {
                            if out.code == Some(0) {
                                why
                            } else {
                                failure_of(out)
                            }
                        }),
                        Err(why) => Err(why.clone()),
                    };
                    self.run(cx, Job::Existing);
                    match outcome {
                        Ok(o) => self.finished(cx, o, command),
                        Err(cause) => {
                            if stopped {
                                cx.shell.status = Some(STOPPED_STATUS.to_owned());
                            }
                            self.state.failed(Problem {
                                id: if stopped {
                                    GENERATE_STOPPED.id
                                } else {
                                    GENERATE_FAILED.id
                                },
                                cause,
                                command,
                            });
                        }
                    }
                }
            }
        }
    }

    fn finished(&mut self, cx: &mut PageCx<'_>, o: Outcome, command: Option<String>) {
        let problem = match o.status {
            Status::Success => {
                cx.shell.status = Some(
                    if o.up_to_date {
                        CURRENT_STATUS
                    } else {
                        DONE_STATUS
                    }
                    .to_owned(),
                );
                None
            }
            Status::Cancelled => {
                cx.shell.status = Some(STOPPED_STATUS.to_owned());
                Some(GENERATE_STOPPED)
            }
            Status::Refused | Status::Unsupported | Status::Unverifiable => Some(GENERATE_REFUSED),
            Status::Failed => Some(GENERATE_FAILED),
        };
        let cause = o
            .error
            .as_ref()
            .map_or_else(String::new, |(_, message)| message.clone());
        if o.status == Status::Success && !o.dry_run && !o.up_to_date {
            self.built_preset = self.run_preset;
            self.built = Some(self.run_build.clone());
        }
        self.state.generated(o);
        if let Some(e) = problem {
            self.state.problem = Some(Problem {
                id: e.id,
                cause,
                command,
            });
        }
    }

    /// The Quality card: the presets as one segmented control with what the chosen one means. Settings that stand
    /// for no preset show as Custom, with none selected. A read that failed says so, with a way to try again, and
    /// the presets stay usable: the last build's quality stands in for the one that could not be read.
    fn quality(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let chosen = self
            .settings
            .as_ref()
            .map(preset_of)
            .or(Some(self.built_preset));
        let mut clicked = None;
        let mut retry = false;
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_QUALITY);
            ui.add_space(6.0);
            let labels: Vec<String> = PRESETS.iter().map(|r| r.name.to_owned()).collect();
            let at = chosen
                .flatten()
                .and_then(|p| PRESETS.iter().position(|r| r.preset == p))
                .unwrap_or(usize::MAX);
            let enabled = !self.state.busy() && !self.applying_now();
            // The demo's one line: the choice, what the chosen quality costs, and Fine-tune at the right. A narrow
            // window stacks them.
            let estimate = self
                .estimate
                .as_ref()
                .map(|e| ESTIMATE.replace("{words}", &e.words()));
            let applying = self.applying_now();
            let problem = self.settings_problem.clone();
            let loading = self.settings.is_none() && problem.is_none();
            let choose = |ui: &mut egui::Ui| {
                ui.add_enabled_ui(enabled, |ui| widgets::segmented(ui, &labels, at))
                    .inner
            };
            let tune = |ui: &mut egui::Ui, cx: &mut PageCx<'_>| {
                if widgets::small_button(ui, ButtonKind::Quiet, FINE_TUNE).clicked() {
                    cx.shell.go_to = Some(View::Flow(Flow::LodSettings));
                }
            };
            let cost = |ui: &mut egui::Ui| {
                // The size of the last build stands beside the size these settings would make: the estimate is about
                // the settings alone, never about what was built (C8).
                if let Some(size) = self.facts().size {
                    ui.label(
                        RichText::new(LAST_BUILD.replace("{size}", &size)).color(t.muted.color()),
                    );
                }
                if let Some(text) = &estimate {
                    ui.label(RichText::new(text).color(t.muted.color()))
                        .on_hover_text(estimate_hover(self.estimate.as_ref()));
                } else {
                    ui.label(RichText::new(COST_UNKNOWN).color(t.muted.color()));
                }
                if chosen == Some(None) {
                    widgets::tag(ui, Tone::Info, CUSTOM);
                }
            };
            if ui.available_width() >= 640.0 {
                ui.horizontal(|ui| {
                    clicked = choose(ui);
                    cost(ui);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        tune(ui, cx);
                    });
                });
            } else {
                clicked = choose(ui);
                // Fine-tune stays at the right end, as in the wide row.
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        tune(ui, cx);
                        cost(ui);
                    });
                });
            }
            ui.add_space(6.0);
            if applying {
                mark(ui, t, Mark::Working, APPLYING);
            } else if let Some(why) = &problem {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(QUALITY_FAILED).color(t.muted.color()));
                    if widgets::small_button(ui, ButtonKind::Quiet, RETRY).clicked() {
                        retry = true;
                    }
                });
                crate::widgets::copyable(ui, RichText::new(why.as_str()).color(t.muted.color()));
            } else if loading {
                ui.label(RichText::new(QUALITY_UNKNOWN).color(t.muted.color()));
            } else {
                let blurb = match chosen.flatten() {
                    None => QUALITY_CUSTOM,
                    Some(Preset::Performance) => QUALITY_PERFORMANCE,
                    Some(Preset::Balanced) => QUALITY_BALANCED,
                    Some(Preset::High) => QUALITY_HIGH,
                };
                ui.label(RichText::new(blurb).color(t.muted.color()));
            }
        });
        if retry {
            self.settings_problem = None;
            self.run(cx, Job::Settings);
        }
        if let Some(i) = clicked
            && let Some(row) = PRESETS.get(i)
            && chosen != Some(Some(row.preset))
        {
            self.choose_preset(cx, row.preset);
        }
    }

    /// The Details section: one card whose header folds the rows open, as the demo's Details.
    fn details(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, profile: &str) {
        let open = self.details_open;
        let mut toggled = false;
        widgets::card(ui, |ui| {
            toggled = widgets::section_header_open(ui, SECTION_DETAILS, Some(open)).clicked();
            if open {
                self.detail_rows(ui, cx, t, profile);
            }
        });
        if toggled {
            self.details_open = !open;
        }
    }

    /// The facts of the built LOD (`dl.kv`): which profile it is for, when it was built, with what quality, how big
    /// it is, which worlds it covers and how many plugins went in.
    fn detail_rows(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, profile: &str) {
        let facts = self.facts();
        let dash = |v: Option<String>| v.unwrap_or_else(|| DETAIL_NONE.to_owned());
        let built = facts.built.clone().unwrap_or_else(|| {
            if self.existing.is_none() {
                DETAIL_NEVER.to_owned()
            } else {
                DETAIL_NONE.to_owned()
            }
        });
        let worlds = match self.state.plan.as_ref().map(|p| p.worlds.join(", ")) {
            Some(w) if !w.is_empty() => w,
            _ => DETAIL_WORLDS_ALL.to_owned(),
        };
        // "Mods in it" describes the build, not the plan as it stands now: the count the last build read, a dash
        // when none is on record (the demo's Details).
        let mods = match self.built.as_ref().and_then(|b| b.plugins) {
            Some(1) => DETAIL_MODS_ONE.to_owned(),
            Some(n) => DETAIL_MODS_VALUE.replace("{n}", &n.to_string()),
            None => DETAIL_NONE.to_owned(),
        };
        let mod_name = self.built_mod();
        let mut opened = false;
        let rows = [
            (
                DETAIL_PROFILE,
                DETAIL_PROFILE_VALUE.replace("{name}", profile),
            ),
            (DETAIL_BUILT, built),
            (DETAIL_QUALITY, dash(facts.quality.map(str::to_owned))),
            (DETAIL_SIZE, dash(facts.size)),
            (DETAIL_WORLDS, worlds),
        ];
        // Beside the count the button needs more width than a narrow card has: there it goes under the rows.
        let narrow = ui.available_width() < MANAGE_BESIDE_WIDTH;
        let manageable = mod_name.is_some();
        let manage_button = |ui: &mut egui::Ui| {
            widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Mods), MANAGE).clicked()
        };
        ui.horizontal(|ui| {
            ui.add_space(crate::layout::DETAILS_INSET);
            egui::Grid::new("lod-details")
                .num_columns(2)
                .min_col_width(crate::layout::DETAILS_LABEL_WIDTH)
                .spacing([0.0, widgets::sizes::ROWS_GAP])
                .show(ui, |ui| {
                    for (label, value) in rows {
                        ui.label(RichText::new(label).color(t.muted.color()));
                        ui.add(egui::Label::new(value).wrap().selectable(true));
                        ui.end_row();
                    }
                    ui.label(RichText::new(DETAIL_MODS).color(t.muted.color()));
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(mods).wrap().selectable(true));
                        if manageable && !narrow && manage_button(ui) {
                            opened = true;
                        }
                    });
                    ui.end_row();
                });
        });
        if manageable && narrow {
            ui.horizontal(|ui| {
                ui.add_space(crate::layout::DETAILS_INSET);
                opened |= manage_button(ui);
            });
        }
        if opened && let Some(name) = mod_name {
            manage(cx, &name);
        }
    }
}

impl Page for Lod {
    fn running_jobs(&self) -> Vec<super::RunningJob> {
        self.generate
            .filter(|_| self.state.phase != Phase::Stopping)
            .map(|id| super::RunningJob {
                id,
                label: msg::BUILDING_LOD,
            })
            .into_iter()
            .collect()
    }

    fn cancel_running(&mut self, id: JobId, cx: &mut PageCx<'_>) {
        if self.generate == Some(id) {
            self.stop(cx);
        }
    }

    /// A plan, a build or a read in flight belongs to the profile it started on: the switch waits until it ends, so
    /// its answer never lands on the next profile's page (C8).
    fn holds_profile(&self) -> bool {
        self.state.busy() || self.applying_now()
    }

    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        if *task == Task::BuildLod {
            if self.state.phase == Phase::Planned
                && self.state.plan.is_some()
                && !self.applying_now()
                && let Some(instance) = self.state.instance.clone()
            {
                self.ask_generate(cx, &instance);
                return true;
            }
            // Said, not dropped: the palette asked for something the page cannot do right now.
            say(cx, BUILD_NOT_NOW);
        }
        false
    }

    /// A profile switch takes the built facts with it: the size, the quality and the record of this session's run
    /// are the other profile's, and the page stays open across the switch, so nothing would re-read them. What is
    /// left is dropped; the next frame reads the new profile's plan and mod list, as a change of Instance does (C8).
    fn restore(&mut self, state: &crate::store::AppState) {
        let active = state.active_profile();
        if self.profile.as_deref() == Some(active) {
            return;
        }
        self.profile = Some(active.to_owned());
        self.built = None;
        self.built_preset = None;
        self.settings = None;
        self.estimate = None;
        self.state.outcome = None;
        self.existing = None;
        self.existing_stale = false;
        // The reads are started by the next frame: this one carries no way to start a command.
        self.switched = true;
    }

    fn view(&self) -> View {
        View::Page(PageId::Lod)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_LOD
    }

    fn state_line(&self) -> String {
        self.state_word().to_owned()
    }

    /// The colour of the mark before the status: orange until it is built, teal while it builds, green when it is
    /// current, red when a run did not finish.
    fn state_tone(&self) -> Option<Tone> {
        match self.state.phase {
            Phase::NoInstance => None,
            Phase::Planning if self.state.plan.is_none() => None,
            Phase::Generating | Phase::Stopping | Phase::Planned | Phase::Planning => {
                Some(match self.far_state() {
                    FarState::Never | FarState::Stale | FarState::MayBeStale => Tone::Warn,
                    FarState::Building => Tone::Accent,
                    FarState::Done => Tone::Ok,
                    FarState::Unfinished => Tone::Err,
                })
            }
        }
    }

    fn state_parts(&self) -> Vec<widgets::SubPart<'_>> {
        // The state in the colour of its mark, as the demo's header: the words are the state, nothing else.
        // While the mods are checked again the last state stays, with a small hint beside it.
        let Some(tone) = self.state_tone() else {
            return Vec::new();
        };
        let mut parts = vec![widgets::SubPart {
            text: self.state_word(),
            tone: Some(tone),
        }];
        if self.checking() {
            parts.push(widgets::SubPart {
                text: CHECKING_HINT,
                tone: None,
            });
        }
        parts
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        // The check of the LOD does not wait for its page: the Instance is followed, the answers taken and the mods
        // watched whichever page is open, and the result is shared for Home's row and the others.
        let followed = self.state.instance.clone();
        self.follow_instance(cx);
        if !self.visits.loaded && self.state.instance != followed {
            self.unseen_read = true;
        }
        self.read_after_switch(cx);
        self.take_answers(cx);
        self.watch_mods(cx);
        self.publish(cx.shell);
    }

    fn attention(&self) -> Option<Attention> {
        // The demo's LOD badge: one, in orange, while the LOD was never built or is out of date. A build in progress
        // shows none.
        (!matches!(self.state.phase, Phase::Generating | Phase::Stopping)
            && matches!(self.far_state(), FarState::Never | FarState::Stale))
        .then_some(Attention {
            severity: Severity::Warning,
            count: 1,
        })
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        // The layout runs right to left: the primary button comes first, Fine-tune beside it.
        match self.state.phase {
            Phase::Generating => {
                if widgets::bar_button(ui, true, ButtonKind::Ghost, None, STOP).clicked() {
                    cx.dialogs.open(Dialog::confirm(
                        STOP_DIALOG,
                        STOP_TITLE,
                        STOP_COST,
                        STOP_ACTION,
                    ));
                }
            }
            Phase::Stopping => {
                // The run ends at its next safe point; until it does, the ask can be repeated.
                if widgets::bar_button(ui, true, ButtonKind::Ghost, None, STOP_AGAIN).clicked() {
                    self.stop(cx);
                    // A run already asked to stop takes no second ask: the click is answered in words.
                    say(cx, STATUS_STOPPING);
                }
            }
            Phase::Planning | Phase::Planned if self.state.plan.is_some() => {
                let never = self.far_state() == FarState::Never;
                let current = self.far_state() == FarState::Done;
                let (label, icon) = if never {
                    (BUILD_LOD, Icon::Play)
                } else {
                    (REBUILD_LOD, Icon::Refresh)
                };
                let kind = if current {
                    ButtonKind::Ghost
                } else {
                    ButtonKind::Primary
                };
                // While the page re-plans (on a return) the last plan still stands: the button stays, disabled,
                // instead of blinking out with the old numbers still showing.
                let enabled = self.state.phase == Phase::Planned && !self.applying_now();
                if widgets::bar_button(ui, enabled, kind, Some(icon), label)
                    .on_hover_text(GENERATE_HOVER)
                    .clicked()
                {
                    self.ask_generate(cx, &instance);
                }
            }
            _ => {}
        }
        if widgets::bar_button(ui, true, ButtonKind::Quiet, Some(Icon::Sliders), FINE_TUNE)
            .clicked()
        {
            cx.shell.go_to = Some(View::Flow(Flow::LodSettings));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let back = self.visits.returned(ui.ctx());
        self.follow_instance(cx);
        self.read_after_switch(cx);
        // A plan read in the background before the page was ever opened may have failed (the Profile did not allow
        // the LOD yet). The first look at the page reads it again, as a return does.
        self.visits.loaded = true;
        let failed_unseen = std::mem::take(&mut self.unseen_read) && self.state.plan.is_none();
        if (back || failed_unseen) && self.state.phase == Phase::Planned {
            self.refresh(cx);
        }
        self.take_answers(cx);
        if self.settings_timeout(std::time::Instant::now()) {
            ui.ctx().request_repaint();
        } else if let Some(started) = self.settings_since {
            ui.ctx()
                .request_repaint_after(READ_TIMEOUT.saturating_sub(started.elapsed()));
        }
        // Every plan read is timed, the first one and a re-read over an earlier plan alike.
        match self.state.instance.clone() {
            Some(instance) if self.state.phase == Phase::Planning => {
                let started = *self
                    .waiting_since
                    .get_or_insert_with(std::time::Instant::now);
                if self.plan_timeout(&instance, std::time::Instant::now()) {
                    ui.ctx().request_repaint();
                } else {
                    ui.ctx()
                        .request_repaint_after(READ_TIMEOUT.saturating_sub(started.elapsed()));
                }
            }
            _ => self.waiting_since = None,
        }
        // The answer counts only for the Instance the dialog named, and only while nothing runs.
        if let Some(answer) = cx.dialogs.take_answer(GENERATE_DIALOG) {
            let asked = self.asked.take();
            if answer == Answer::Confirmed {
                if self.state.phase == Phase::Planned
                    && asked.is_some()
                    && asked == self.state.instance
                {
                    self.run(cx, Job::Generate);
                } else if asked.is_some() {
                    // The page re-plans or changed Instance while the dialog was open: said, not dropped.
                    say(cx, BUILD_NOT_NOW);
                }
            }
        }
        if cx.dialogs.take_answer(STOP_DIALOG) == Some(Answer::Confirmed)
            && self.state.phase == Phase::Generating
        {
            self.stop(cx);
        }
        if cx.dialogs.take_answer(PRESET_DIALOG) == Some(Answer::Confirmed)
            && let Some(preset) = self.asked_preset.take()
        {
            self.apply_preset(cx, preset);
        }
        self.track_progress(cx);
        let Some(instance) = self.state.instance.clone() else {
            crate::blocks::notice_card(ui, &t, Mark::Info, STATE_NO_INSTANCE, NO_INSTANCE, |ui| {
                if widgets::button(ui, ButtonKind::Ghost, OPEN_SETTINGS).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::Settings));
                }
            });
            return;
        };
        if let Some(p) = &self.state.problem {
            let e = ERRORS
                .iter()
                .chain(msg::SHELL_ERRORS)
                .chain(super::settings::ERRORS)
                .find(|e| e.id == p.id)
                .copied()
                .unwrap_or(GENERATE_FAILED);
            error_block(
                ui,
                &t,
                &e,
                (!p.cause.is_empty()).then_some(p.cause.as_str()),
            );
        }
        if self.state.phase == Phase::Planned && (self.state.plan.is_none() || self.plan_unread()) {
            // A plan that could not be read is not a dead end: the page reads it again.
            if widgets::button(ui, ButtonKind::Ghost, RETRY).clicked() {
                self.run(cx, Job::Plan);
            }
        }
        if self.state.phase == Phase::Planning && self.state.plan.is_none() {
            waiting(ui, &t, STATE_PLANNING, &plan_command(&instance));
            return;
        }
        let running = matches!(self.state.phase, Phase::Generating | Phase::Stopping);
        if running || self.state.problem.is_none() {
            self.status_card(ui, cx, &t);
        }
        if running {
            // The time on screen moves once a second.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));
        }
        if self.state.plan.is_some() {
            self.masters_note(ui, cx, &t);
            self.quality(ui, cx, &t);
            let profile = cx.shell.active_profile.clone();
            self.details(ui, cx, &t, &profile);
        }
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Lod {
    /// Which of the demo's four states the LOD is in: never built, building, up to date, or out of date (and the
    /// last run that did not finish).
    fn far_state(&self) -> FarState {
        let s = &self.state;
        if matches!(s.phase, Phase::Generating | Phase::Stopping) {
            return FarState::Building;
        }
        if s.blocks().iter().any(|b| b.status == BlockStatus::Failed) {
            return FarState::Unfinished;
        }
        // A LOD built before this session has no block of this session's to show: the mod list's own check speaks for
        // it, the same one the builder agrees with, instead of the blocks that were not generated here.
        if s.not_current() == 0 || (s.outcome.is_none() && self.existing.is_some()) {
            return match self
                .existing
                .as_ref()
                .and_then(|e| e.stale.as_ref())
                .map(|st| st.state.as_str())
            {
                Some("must") => FarState::Stale,
                Some("may") => FarState::MayBeStale,
                // The last read of the mod list failed: whether the build is current is not known.
                _ if self.existing_stale => FarState::MayBeStale,
                _ => FarState::Done,
            };
        }
        if self.existing.is_none() && s.outcome.is_none() {
            FarState::Never
        } else {
            FarState::Stale
        }
    }

    /// The plugins left out because a master they need is not installed: how many, which and what each needs, before
    /// the build, with the places that fix it.
    fn masters_note(&self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        if self.left_out.is_empty() {
            return;
        }
        widgets::card(ui, |ui| {
            mark(
                ui,
                t,
                Mark::Warning,
                &format!(
                    "{}. The LOD is built without them.",
                    masters_words(self.left_out.len())
                ),
            );
            for left in &self.left_out {
                ui.label(RichText::new(left.words()).color(t.muted.color()));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if widgets::small_button(ui, ButtonKind::Quiet, MASTERS_LOAD_ORDER).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::LoadOrder));
                }
                if widgets::small_button(ui, ButtonKind::Quiet, MASTERS_COLLECTIONS).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::Collections));
                }
            });
        });
    }

    /// The status card (`.card.farhero`): the picture of near detail and the LOD on the left, the state, why, and
    /// the build or its progress on the right.
    fn status_card(&self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let state = self.far_state();
        // The picture draws more trees for a better quality: the settings now, else the last build's.
        let quality = self
            .settings
            .as_ref()
            .and_then(preset_of)
            .or(self.built_preset)
            .unwrap_or(Preset::Balanced);
        widgets::card(ui, |ui| {
            let wide = ui.available_width() >= 560.0;
            if wide {
                ui.columns(2, |cols| {
                    hero_with(&mut cols[0], t, state, quality);
                    self.status_text(&mut cols[1], cx, t, state);
                });
            } else {
                hero_with(ui, t, state, quality);
                ui.add_space(8.0);
                self.status_text(ui, cx, t, state);
            }
        });
    }

    /// What the shared progress widget shows for the running build: the step, the time taken and the smoothed time
    /// left, which lodwright's own estimate feeds when it has one.
    fn job_progress(&self) -> raul_ui_model::progress::JobProgress {
        let p = &self.state.progress;
        let seconds = self.started.map(|at| at.elapsed().as_secs_f64());
        let fraction = overall_fraction(p);
        let mut eta = self.eta.get();
        if let Some(now) = seconds {
            eta.observe(now, fraction);
            if let Some(minutes) = p.minutes_left {
                #[allow(clippy::cast_precision_loss)]
                eta.observe_left(now, minutes as f64 * 60.0);
            }
            self.eta.set(eta);
        }
        raul_ui_model::progress::JobProgress {
            fraction: fraction.or(Some(0.0)),
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            elapsed: seconds.map(|s| s as u64),
            left: seconds.map_or(raul_ui_model::progress::Left::Estimating, |now| {
                eta.left(now)
            }),
            step: step_line(p),
            counts: None,
        }
    }

    fn status_text(&self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, state: FarState) {
        let s = &self.state;
        let stopping = s.phase == Phase::Stopping;
        let (mark, title) = match state {
            FarState::Never => (Mark::Warning, STATUS_NEVER),
            FarState::Building if stopping => (Mark::Working, STATUS_STOPPING),
            FarState::Building => (Mark::Working, STATUS_BUILDING),
            FarState::Done => (Mark::Ok, STATUS_CURRENT),
            FarState::Stale | FarState::MayBeStale => (Mark::Warning, STATUS_STALE),
            FarState::Unfinished => (Mark::Problem, STATUS_UNFINISHED),
        };
        ui.horizontal(|ui| {
            icon(ui, t, mark);
            // The title names what is built once; the step line under it only counts the steps.
            let text = if state == FarState::Building && !stopping && !s.progress.phase.is_empty() {
                step_text(&s.progress.phase)
            } else {
                title
            };
            ui.label(
                RichText::new(text)
                    .size(theme_base(ui) * 1.4)
                    .strong()
                    .color(mark.colour(t)),
            );
        });
        if state == FarState::Building {
            ui.add_space(4.0);
            widgets::job_progress(ui, &self.job_progress());
            return;
        }
        let plugins = s.plan.as_ref().map(|p| p.plugins);
        let sub = match state {
            FarState::Never => SUB_NEVER.to_owned(),
            FarState::Done => match (
                s.outcome.as_ref().filter(|o| o.status == Status::Success),
                plugins,
            ) {
                (Some(o), _) if o.up_to_date => DONE_CURRENT.to_owned(),
                (Some(o), _) => done_line(o),
                (None, Some(1)) => SUB_MATCHES_ONE.to_owned(),
                (None, Some(n)) => SUB_MATCHES.replace("{n}", &n.to_string()),
                (None, None) => CURRENT_STATUS.to_owned(),
            },
            FarState::Stale => self.stale_line(),
            FarState::MayBeStale => SUB_STALE_MAY.to_owned(),
            FarState::Unfinished => SUB_UNFINISHED.to_owned(),
            FarState::Building => String::new(),
        };
        ui.add(egui::Label::new(RichText::new(sub).color(t.muted.color())).wrap());
        self.chips(ui);
        // The demo's "Manage in Installed": the way to the Mod the built LOD lives in, once there is one.
        if let Some(name) = self.built_mod() {
            ui.add_space(10.0);
            if widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Mods), MANAGE).clicked()
            {
                manage(cx, &name);
            }
        }
    }

    /// The Mod the built LOD lives in, when there is one: the Mod this session's run made, else the one the mod
    /// list holds.
    fn built_mod(&self) -> Option<String> {
        self.state
            .outcome
            .as_ref()
            .filter(|o| o.status == Status::Success && !o.dry_run)
            .and_then(|o| o.mod_name.clone())
            .or_else(|| self.existing.as_ref().map(|e| e.name.clone()))
    }

    /// The line under the title of a stale LOD: the quality when the settings or the worlds changed, the plain
    /// words otherwise.
    fn stale_line(&self) -> String {
        if self
            .existing
            .as_ref()
            .and_then(|e| e.stale.as_ref())
            .is_some_and(stale_from_settings)
        {
            SUB_STALE_QUALITY.to_owned()
        } else {
            SUB_STALE_MUST.to_owned()
        }
    }

    /// What is known of the built LOD: when it was built, how big it is and the quality it was built with. What is
    /// not known is left out: lodwright gives no estimate and the mod list no size.
    fn facts(&self) -> Facts {
        let s = &self.state;
        let run = s
            .outcome
            .as_ref()
            .filter(|o| o.status == Status::Success && !o.dry_run);
        let built = match (run.filter(|o| !o.up_to_date), self.existing.as_ref()) {
            (Some(_), _) => Some(WHEN_JUST_NOW.to_owned()),
            (None, Some(e)) => e.generated_at.map(raul_drivers::lod::utc_minute),
            (None, None) => None,
        };
        // The size is the bytes the run wrote, and nothing else: a file count is not a size, so a build known only by
        // the mod list's `files` (after a restart, or an up-to-date or failed run) has none to show (C8).
        let bytes: u64 = run.map_or(0, |o| o.written.iter().map(|w| w.bytes).sum());
        let size = (bytes > 0).then(|| size_words(bytes));
        // The quality the LOD was built with, from the record of the build: the settings as they stand now say
        // nothing about a LOD already built, and the mod list does not hold it.
        let quality = self.built.as_ref().and_then(|b| b.quality);
        Facts {
            built,
            size,
            quality,
        }
    }

    /// The chips under the status: a clock before when it was built, a box before its size, then the quality.
    fn chips(&self, ui: &mut egui::Ui) {
        let facts = self.facts();
        let chips: Vec<(Option<Icon>, String)> = facts
            .built
            .into_iter()
            .map(|b| (Some(Icon::Clock), BUILT_AT.replace("{when}", &b)))
            .chain(facts.size.map(|s| (Some(Icon::Box), s)))
            .chain(facts.quality.map(|q| (None, q.to_owned())))
            .collect();
        if !chips.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (icon, c) in &chips {
                    widgets::tag_icon(ui, Tone::Neutral, *icon, c);
                }
            });
        }
    }
}

/// What the page knows of the built LOD.
struct Facts {
    built: Option<String>,
    size: Option<String>,
    quality: Option<&'static str>,
}

/// A size in plain words: `2.2 GB`, `640 MB`.
#[allow(clippy::cast_precision_loss)] // a figure for people, rounded to a tenth
fn size_words(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

/// The states of the status card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FarState {
    Never,
    Building,
    Done,
    Stale,
    MayBeStale,
    Unfinished,
}

fn theme_base(ui: &egui::Ui) -> f32 {
    crate::theme::base(ui.ctx())
}

/// The picture of the status card (`farHero`): near objects at full detail on the left, the LOD on the right,
/// drawn in the colour of the state (dashed and bare when nothing is built).
#[allow(clippy::many_single_char_names, clippy::too_many_lines)] // one drawing in the demo's own coordinates
pub(crate) fn hero(ui: &mut egui::Ui, t: &Tokens, state: FarState) {
    hero_with(ui, t, state, Preset::Balanced);
}

/// The picture of the status card for a LOD built with `quality`: the better the quality, the more trees.
#[allow(clippy::many_single_char_names, clippy::too_many_lines)] // one drawing in the demo's own coordinates
pub(crate) fn hero_with(ui: &mut egui::Ui, t: &Tokens, state: FarState, quality: Preset) {
    const W: f32 = 560.0;
    const H: f32 = 140.0;
    /// The narrowest picture drawn with the full line widths.
    const FULL_STROKES: f32 = 450.0;
    let width = ui.available_width().min(W);
    let k = width / W;
    // Below that the lines thin with the drawing.
    let thin = (width / FULL_STROKES).min(1.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, H * k), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let at = |x: f32, y: f32| rect.min + egui::vec2(x * k, y * k);
    let line = |pts: &[(f32, f32)], stroke: egui::Stroke| {
        let pts: Vec<egui::Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        p.add(egui::Shape::line(pts, stroke));
    };
    let near = egui::Stroke::new(2.0 * thin, t.text.color());
    let far_colour = match state {
        FarState::Done => t.accent,
        FarState::Never => t.ctl,
        FarState::Building => t.info,
        _ => t.warn,
    }
    .color();
    let far = egui::Stroke::new(2.0 * thin, far_colour);
    // The labels shrink with the drawing, down to half its full size.
    let small = egui::FontId::proportional(12.0 * k.max(0.5));
    p.text(
        at(22.0, 22.0),
        egui::Align2::LEFT_CENTER,
        HERO_NEAR,
        small.clone(),
        t.muted.color(),
    );
    let label = match state {
        FarState::Done => HERO_FAR_OK,
        FarState::Never => HERO_FAR_NEVER,
        FarState::Building => HERO_FAR_BUILDING,
        _ => HERO_FAR_STALE,
    };
    p.text(
        at(300.0, 22.0),
        egui::Align2::LEFT_CENTER,
        label,
        small.clone(),
        t.text.color(),
    );
    // Near: a person, a pole and a house.
    p.circle_stroke(at(40.0, 80.0), 6.0 * k, near);
    line(&[(40.0, 86.0), (40.0, 104.0)], near);
    line(&[(33.0, 118.0), (40.0, 104.0), (47.0, 118.0)], near);
    line(&[(31.0, 98.0), (40.0, 92.0), (52.0, 88.0)], near);
    line(&[(86.0, 118.0), (86.0, 80.0)], near);
    line(
        &[(78.0, 84.0), (78.0, 92.0), (94.0, 92.0), (94.0, 84.0)],
        near,
    );
    line(
        &[
            (124.0, 118.0),
            (124.0, 90.0),
            (156.0, 66.0),
            (188.0, 90.0),
            (188.0, 118.0),
        ],
        near,
    );
    line(
        &[
            (142.0, 118.0),
            (142.0, 100.0),
            (156.0, 100.0),
            (156.0, 118.0),
        ],
        near,
    );
    line(
        &[
            (166.0, 92.0),
            (178.0, 92.0),
            (178.0, 102.0),
            (166.0, 102.0),
            (166.0, 92.0),
        ],
        near,
    );
    // The divide.
    let mut y = 32.0;
    while y < 128.0 {
        line(
            &[(276.0, y), (276.0, (y + 4.0).min(128.0))],
            egui::Stroke::new(thin, t.muted.color()),
        );
        y += 9.0;
    }
    // The LOD.
    if state == FarState::Never {
        let mut x = 300.0;
        while x < 540.0 {
            line(&[(x, 118.0), ((x + 4.0).min(540.0), 118.0)], far);
            x += 9.0;
        }
        p.text(
            at(420.0, 96.0),
            egui::Align2::CENTER_CENTER,
            HERO_NO_LOD,
            small.clone(),
            t.muted.color(),
        );
    } else {
        line(
            &[(300.0, 118.0), (330.0, 84.0), (372.0, 84.0), (396.0, 118.0)],
            far,
        );
        line(
            &[
                (412.0, 118.0),
                (412.0, 92.0),
                (424.0, 92.0),
                (424.0, 82.0),
                (434.0, 82.0),
                (434.0, 118.0),
            ],
            far,
        );
        line(
            &[(440.0, 118.0), (440.0, 96.0), (452.0, 96.0), (452.0, 118.0)],
            far,
        );
        // Two rounded hills: `q18 -22 36 0` and `q16 -16 30 0`.
        for (from, control, to) in [
            ((462.0, 118.0), (480.0, 96.0), (498.0, 118.0)),
            ((498.0, 118.0), (514.0, 102.0), (528.0, 118.0)),
        ] {
            let hill: Vec<(f32, f32)> = (0..=12_u8)
                .map(|i| {
                    let u = f32::from(i) / 12.0;
                    let w = |a: f32, b: f32, c: f32| {
                        (1.0 - u) * (1.0 - u) * a + 2.0 * (1.0 - u) * u * b + u * u * c
                    };
                    (w(from.0, control.0, to.0), w(from.1, control.1, to.1))
                })
                .collect();
            line(&hill, far);
        }
        // Trees: a short trunk with a small arrowhead, more of them at higher quality.
        let dense: u8 = match quality {
            Preset::High => 3,
            Preset::Balanced => 2,
            Preset::Performance => 1,
        };
        let count = dense * 3;
        let tree = egui::Stroke::new(2.0 * thin, far_colour.gamma_multiply(0.8));
        for i in 0..count {
            let x = 306.0 + f32::from(i) * (210.0 / f32::from(count));
            let lift = f32::from(i % 3);
            line(&[(x, 118.0), (x, 118.0 - (6.0 + lift * 2.0))], tree);
            line(
                &[
                    (x - 3.0, 113.0 - lift),
                    (x, 109.0 - lift),
                    (x + 3.0, 113.0 - lift),
                ],
                tree,
            );
        }
    }
    line(
        &[(14.0, 120.0), (546.0, 120.0)],
        egui::Stroke::new(2.0 * thin, t.line.color()),
    );
}

/// The plan a finished `raul lod plan` printed, or why there is none: the command failed, or its answer is not a
/// plan.
/// The plugins a `lod masters` read named, when it answered.
fn left_out_of(
    result: &Result<Output, String>,
) -> Option<Vec<raul_drivers::lod::masters::LeftOut>> {
    #[derive(serde::Deserialize)]
    struct Doc {
        left_out: Vec<raul_drivers::lod::masters::LeftOut>,
    }
    let out = result.as_ref().ok().filter(|o| o.code == Some(0))?;
    serde_json::from_str::<Doc>(out.stdout.trim())
        .ok()
        .map(|d| d.left_out)
}

fn plan_answer(result: &Result<Output, String>) -> Result<Plan, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse_plan(&out.stdout).map_err(|_| UNREADABLE.to_owned())
}

/// The sub line of a finished run: what it wrote, counted from the result and, when it said no count, from the
/// files it wrote; never a "0 files" for a run that said nothing.
fn done_line(o: &Outcome) -> String {
    let files = o
        .files
        .or_else(|| Some(o.written.iter().map(|w| w.files).sum()));
    match files {
        Some(n) if n > 0 => DONE_BUILT.replace("{n}", &n.to_string()),
        _ => DONE_STATUS.to_owned(),
    }
}

/// Why a stop could not be asked for, in the words of the job table's refusal.
fn stop_failed_cause(e: &JobError) -> String {
    match e {
        JobError::Busy(_) => "Another command that writes to the Instance is running.".to_owned(),
        JobError::Unknown(_) | JobError::NotCancellable(_) => {
            "The run is already stopping or has ended.".to_owned()
        }
    }
}

/// Whether the mod list's staleness is the one a change of the settings or the worlds is reported with: the
/// driver's own words for it, matched whole, so a rewording cannot pass for it.
fn stale_from_settings(st: &raul_ui_model::pages::mods::StaleRow) -> bool {
    st.state == "must" && st.reason == raul_drivers::lod::stale::REASON_SETTINGS
}

/// Opens the Installed page on the Mod the built LOD lives in (the demo's "Manage in Installed"); the shell hands
/// the Mod to that page once it is open.
fn manage(cx: &mut PageCx<'_>, mod_name: &str) {
    cx.shell.go_to = Some(View::Page(PageId::Mods));
    cx.shell.task = Some(Task::OpenMod(mod_name.to_owned()));
}

const INSTANCE: &str = "/users/player/raul-storage/instance";

fn plan(worlds: &[&str]) -> Plan {
    Plan {
        plugins: 14,
        worlds: worlds.iter().map(|w| (*w).to_owned()).collect(),
        data_folder: format!("{INSTANCE}/.raul/staging/Default/Data"),
        output_dir: format!("{INSTANCE}/.raul/lod/out"),
        terrain: true,
        objects: true,
        trees: true,
    }
}

fn fixture(name: &'static str, state: State) -> Fixture {
    Fixture {
        name,
        page: Box::new(Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })),
        shell: ShellState {
            instance: Some(INSTANCE.to_owned()),
            new_vegas: Some("/games/steamapps/common/Fallout New Vegas".to_owned()),
            ..ShellState::default()
        },
    }
}

fn planned(worlds: &[&str]) -> State {
    let mut s = State::default();
    s.planned(plan(worlds));
    s
}

/// The LOD Mod of the fixture Profile, as `raul lod generate` names it.
const FIXTURE_MOD: &str = "Generated LOD (Default)";

fn outcome(status: Status, up_to_date: bool, worlds: &[&str]) -> Outcome {
    Outcome {
        status,
        up_to_date,
        dry_run: false,
        mod_name: (status == Status::Success).then(|| FIXTURE_MOD.to_owned()),
        files: (status == Status::Success).then_some(26),
        worlds: worlds.iter().map(|w| (*w).to_owned()).collect(),
        written: if up_to_date || status != Status::Success {
            Vec::new()
        } else {
            worlds
                .iter()
                .map(|w| Written {
                    world: (*w).to_owned(),
                    kind: "terrain_mesh".to_owned(),
                    files: 13,
                    bytes: 1_100_000_000,
                })
                .collect()
        },
        error: (status != Status::Success).then(|| {
            (
                "lodwright_failed".to_owned(),
                "Could not read a terrain record of a synthetic plugin".to_owned(),
            )
        }),
    }
}

/// The sub line of a running build, as the demo words it: the step, which one of five it is, the time left lodwright
/// estimates (once it does), and the time the run has taken.
fn step_line(progress: &Progress) -> String {
    match stage_of(&progress.phase) {
        Some(stage) => STAGE_OF
            .replace("{n}", &(stage + 1).to_string())
            .replace("{m}", &STAGES.to_string()),
        None if progress.phase.is_empty() => PROGRESS_WAITING.to_owned(),
        None => String::new(),
    }
}

/// How far a build is as a whole: the finished stages and the share of the one it is in, over the five stages. A
/// phase of no stage has only its own share.
#[allow(clippy::cast_precision_loss)]
fn overall_fraction(progress: &Progress) -> Option<f32> {
    let within = progress.percent().map(|p| f32::from(p) / 100.0);
    match (stage_of(&progress.phase), within) {
        (Some(stage), within) => Some((stage as f32 + within.unwrap_or(0.0)) / STAGES as f32),
        (None, within) => within,
    }
}

pub(crate) fn step_text(phase: &str) -> &'static str {
    match phase {
        "read_plugins" => STEP_READ_PLUGINS,
        "terrain" => STEP_TERRAIN,
        "objects" => STEP_OBJECTS,
        "trees" => STEP_TREES,
        "pack" => STEP_PACK,
        "manifest" => STEP_MANIFEST,
        "add_mod" => STEP_ADD_MOD,
        _ => STEP_WORKING,
    }
}

/// The LOD settings of a fixture Profile: every terrain level at `texture` pixels (set when it is not 256).
fn quality_doc(texture: u32) -> Doc {
    use raul_ui_model::pages::lod_quality::texture_keys;
    use raul_ui_model::pages::lod_settings::{Kind, OptionRow};
    Doc {
        options: texture_keys()
            .into_iter()
            .map(|key| OptionRow {
                key,
                tier: 2,
                kind: Kind::TextureSize,
                value: texture.into(),
                default: 256.into(),
                overridden: texture != 256,
                restores: true,
            })
            .collect(),
        restore_point: None,
        warnings: Vec::new(),
        run_in_progress: false,
        change: None,
        error: None,
    }
}

/// What `raul lod estimate` prints for the fixture Instance: 2.2 GB and about 15 minutes.
fn fixture_estimate() -> Estimate {
    parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8,"basis":"measured","runs":3}"#)
        .expect("a synthetic estimate")
}

/// The record of the fixture's build: the Balanced quality over the plan's 14 plugins.
fn fixture_build() -> Build {
    Build {
        quality: Some(Preset::Balanced.name()),
        plugins: Some(14),
    }
}

/// A fixture page whose Profile has LOD settings and a generated LOD Mod in the state `stale`.
fn with_mod(state: State, texture: u32, freshness: Option<(&str, &str)>) -> Lod {
    Lod {
        settings: Some(quality_doc(texture)),
        estimate: Some(fixture_estimate()),
        existing: Some(GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: Some("0.21.0".to_owned()),
            stale: freshness.map(|(word, reason)| raul_ui_model::pages::mods::StaleRow {
                state: word.to_owned(),
                reason: reason.to_owned(),
            }),
            generated_at: Some(1_795_221_599),
            files: Some(26_921),
        }),
        ..Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })
    }
}

/// The states the tests run.
#[allow(clippy::too_many_lines)] // one list of states
pub fn fixtures() -> Vec<Fixture> {
    const WORLDS: &[&str] = &["NorthRidge", "OldHighway"];
    let mut generating = planned(WORLDS);
    generating.generating();
    generating.progress = Progress {
        phase: "terrain".to_owned(),
        done: 3,
        total: Some(8),
        minutes_left: Some(12),
    };
    let mut objects = planned(WORLDS);
    objects.generating();
    objects.progress = Progress {
        phase: "objects".to_owned(),
        done: 5,
        total: Some(12),
        minutes_left: None,
    };
    let mut built = planned(WORLDS);
    built.generated(outcome(Status::Success, false, WORLDS));
    let mut current = planned(WORLDS);
    current.generated(outcome(Status::Success, true, WORLDS));
    let mut failed = planned(WORLDS);
    let o = outcome(Status::Failed, false, WORLDS);
    let command = Some(generate_command(INSTANCE).shown());
    failed.generated(o.clone());
    failed.problem = Some(Problem {
        id: GENERATE_FAILED.id,
        cause: o.error.map_or_else(String::new, |(_, m)| m),
        command,
    });
    let long: Vec<String> = (1..=3)
        .map(|i| format!("ASyntheticWorldWithAVeryLongEditorIdThatKeepsGoing{i:02}"))
        .collect();
    let long: Vec<&str> = long.iter().map(String::as_str).collect();
    let mut long_state = planned(&long);
    if let Some(p) = &mut long_state.plan {
        p.output_dir = format!(
            "{INSTANCE}/a/very/long/folder/name/that/keeps/going/and/going/until/it/cannot/fit/.raul/lod/out"
        );
    }
    let many: Vec<String> = (1..=24).map(|i| format!("SyntheticWorld{i:02}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let mut plan_failed = State::default();
    plan_failed.planning();
    plan_failed.failed(Problem {
        id: PLAN_FAILED.id,
        cause: "There is no staging tree yet.".to_owned(),
        command: Some(plan_command(INSTANCE).shown()),
    });
    vec![
        Fixture {
            name: "no-instance",
            page: Box::new(Lod::with(State::default())),
            shell: ShellState::default(),
        },
        fixture(
            "loading",
            State {
                phase: Phase::Planning,
                ..State::default()
            },
        ),
        fixture("planned", planned(&[])),
        {
            let mut f = fixture("never-built", planned(&["NorthRidge"]));
            f.page = Box::new(Lod {
                settings: Some(quality_doc(1024)),
                estimate: Some(fixture_estimate()),
                ..Lod::with(State {
                    instance: Some(INSTANCE.to_owned()),
                    ..planned(&["NorthRidge"])
                })
            });
            f
        },
        {
            let mut f = fixture("far-current", planned(&["NorthRidge"]));
            let mut s = planned(&["NorthRidge"]);
            s.generated(outcome(Status::Success, false, &["NorthRidge"]));
            let mut page = with_mod(s, 512, Some(("current", "nothing changed")));
            page.built = Some(fixture_build());
            f.page = Box::new(page);
            f
        },
        {
            let mut f = fixture("far-stale-quality", planned(&["NorthRidge"]));
            f.page = Box::new(with_mod(
                planned(&["NorthRidge"]),
                1024,
                Some(("must", "The LOD settings changed since the last run.")),
            ));
            f
        },
        {
            let mut f = fixture("existing-mod", planned(&["NorthRidge"]));
            f.page = Box::new(Lod {
                existing: Some(GeneratedRow {
                    name: FIXTURE_MOD.to_owned(),
                    own: true,
                    legacy: false,
                    lodwright_version: Some("0.8.0".to_owned()),
                    stale: Some(raul_ui_model::pages::mods::StaleRow {
                        state: "may".to_owned(),
                        reason: "the load order changed".to_owned(),
                    }),
                    generated_at: Some(1_795_221_599),
                    files: Some(26_921),
                }),
                ..Lod::with(State {
                    instance: Some(INSTANCE.to_owned()),
                    ..planned(&["NorthRidge"])
                })
            });
            f
        },
        {
            let mut f = fixture("far-details", planned(&["NorthRidge"]));
            let mut s = planned(&["NorthRidge"]);
            s.generated(outcome(Status::Success, false, &["NorthRidge"]));
            let mut page = with_mod(s, 512, Some(("current", "nothing changed")));
            page.details_open = true;
            page.built = Some(fixture_build());
            "Beautiful".clone_into(&mut f.shell.active_profile);
            f.page = Box::new(page);
            f
        },
        {
            let mut f = fixture("generating", planned(WORLDS));
            f.page = Box::new(Lod {
                settings: Some(quality_doc(512)),
                estimate: Some(fixture_estimate()),
                ..Lod::with(State {
                    instance: Some(INSTANCE.to_owned()),
                    ..generating
                })
            });
            f
        },
        fixture("generating-objects", objects),
        // A settled page: the settings are read, the estimate is known and the Mod is in the mod list.
        {
            let mut f = fixture("generated", planned(&["NorthRidge"]));
            let mut page = with_mod(built, 512, Some(("current", "nothing changed")));
            page.built = Some(fixture_build());
            f.page = Box::new(page);
            f
        },
        {
            let mut f = fixture("up-to-date", planned(&["NorthRidge"]));
            f.page = Box::new(with_mod(current, 512, Some(("current", "nothing changed"))));
            f
        },
        fixture("error", failed),
        fixture("plan-error", plan_failed),
        fixture("long-text", long_state),
        fixture("large-list", planned(&many)),
    ]
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;

    /// A runner that answers nothing: the page shows what it was given.
    struct Silent;

    impl raul_ui_service::Exec for Silent {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            Err("no answer".to_owned())
        }
    }

    use super::*;

    #[test]
    fn a_mod_list_without_the_generated_mod_clears_the_result_of_the_run() {
        let list = |mods: &str| {
            Ok(Output {
                code: Some(0),
                stdout: format!(
                    r#"{{"contract":"raul-lod-mods","schema_version":1,"own_name":"Generated LOD (Default)","mods":[{mods}]}}"#
                ),
                stderr: String::new(),
            })
        };
        let mut s = planned(&["A"]);
        s.generated(outcome(Status::Success, false, &["A"]));
        let mut page = Lod::with(s);
        let mod_row = r#"{"name":"Generated LOD (Default)","own":true,"legacy":false,"lodwright_version":"0.8.0"}"#;
        page.read_existing(&list(mod_row));
        assert!(page.existing.is_some() && page.state.outcome.is_some());
        page.read_existing(&Err("no answer".to_owned()));
        assert!(
            page.state.outcome.is_some(),
            "an unreadable answer changes nothing"
        );
        page.read_existing(&list(""));
        assert!(page.existing.is_none() && page.state.outcome.is_none());
        assert_eq!(page.state_line(), STATUS_NEVER);
    }

    #[test]
    fn a_running_build_counts_its_step_of_five_and_the_title_names_it_once() {
        let at = |phase: &str, done| Progress {
            phase: phase.to_owned(),
            done,
            total: Some(4),
            minutes_left: None,
        };
        assert_eq!(step_line(&at("terrain", 1)), "step 2 of 5");
        assert_eq!(step_line(&at("read_plugins", 1)), "step 1 of 5");
        assert_eq!(step_line(&at("manifest", 1)), "step 5 of 5");
        assert_eq!(step_line(&at("", 0)), "Starting");
        assert_eq!(
            step_line(&at("water_outline", 1)),
            "",
            "a phase this build does not know is named no step"
        );
        // Stage 2 of 5 with a quarter of it done is a quarter of the whole build.
        let whole = overall_fraction(&at("terrain", 1)).expect("a fraction");
        assert!((whole - 0.25).abs() < 1e-6, "{whole}");
        assert_eq!(overall_fraction(&at("water_outline", 2)), Some(0.5));
    }

    #[test]
    fn the_quality_card_shows_the_estimate_once_it_has_one_and_says_when_it_is_a_first_estimate() {
        let mut page = with_mod(
            State {
                instance: Some(INSTANCE.to_owned()),
                ..planned(&["SyntheticWorld"])
            },
            512,
            None,
        );
        page.estimate = Some(
            parse_estimate(
                r#"{"output_bytes":1900000000,"expected_seconds":900,"threads":8,"worlds":["A"],"covers":["terrain"]}"#,
            )
            .unwrap(),
        );
        let mut fixture = Fixture::new("lod-estimate", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(
            h.query_by_label("With these settings: about 1.9 GB · about 15 min · first estimate")
                .is_some(),
            "no recorded build is behind it, and the card says so"
        );
    }

    /// The size of the last build stands beside the size these settings would make, and a page without a build has
    /// only the second (C8): the estimate is about the settings, never about what was built.
    #[test]
    fn the_quality_card_shows_the_last_builds_size_beside_the_size_these_settings_would_make() {
        let mut built = window(
            named("far-current"),
            std::sync::Arc::new(Silent),
            [1280.0, 1400.0],
        );
        built.run_steps(4);
        let last = built.get_by_label("Last build: 1.1 GB").rect();
        let settings = built
            .get_by_label("With these settings: about 2.2 GB · about 15 min")
            .rect();
        assert!(
            last.right() <= settings.left(),
            "the last build stands before the size these settings would make: {last:?} {settings:?}"
        );
        assert!(
            (last.center().y - settings.center().y).abs() < 8.0,
            "the two sizes stand side by side: {last:?} {settings:?}"
        );

        let mut none = window(
            named("never-built"),
            std::sync::Arc::new(Silent),
            [1280.0, 1400.0],
        );
        none.run_steps(4);
        assert!(
            none.query_by_label("With these settings: about 2.2 GB · about 15 min")
                .is_some(),
            "the settings' estimate is shown without a build"
        );
        assert!(
            none.query_by_label_contains("Last build").is_none(),
            "and no last build is named when there is none"
        );
    }

    /// The Mod list says how many files the LOD Mod has and nothing of their size. That count is not a size, so the
    /// line of the last build is left out rather than reading "26 files": a run whose outcome is gone (after a
    /// restart), or one that was up to date or failed, has no bytes to show (C8).
    #[test]
    fn a_mod_list_with_only_a_file_count_shows_no_last_build_line() {
        // The Mod list after a restart: the LOD Mod is there, its file count with it, and no run on record.
        let page = with_mod(
            planned(&["NorthRidge"]),
            1024,
            Some(("current", "nothing changed")),
        );
        let facts = page.facts();
        assert!(facts.built.is_some(), "when it was built is known");
        assert_eq!(facts.size, None, "a file count is not a size");

        let mut h = window(
            named("existing-mod"),
            std::sync::Arc::new(Silent),
            [1280.0, 1400.0],
        );
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("Last build").is_none(),
            "a build known only by its file count names no last build"
        );
        assert!(
            h.query_by_label_contains("26,921 files").is_none(),
            "and its file count is not shown as a size"
        );
    }

    /// The size, the quality and the run on record belong to the profile they were read in. A switch of profile
    /// leaves the page open, and the shell calls `restore` for it: the old profile's size must not stand beside the
    /// new one's settings (C8).
    #[test]
    fn a_switch_of_profile_takes_the_last_build_of_the_old_one_with_it() {
        let state_of = |active: &str| {
            let profile = |id: &str| raul_ui_model::profiles::Profile {
                id: id.to_owned(),
                name: id.to_owned(),
                copied_from: None,
            };
            crate::store::AppState {
                shared: crate::store::Shared {
                    profiles: Some(raul_ui_model::profiles::Profiles::new(
                        vec![profile("alpha"), profile("beta")],
                        active.to_owned(),
                    )),
                    ..crate::store::Shared::default()
                },
                ..crate::store::AppState::default()
            }
        };
        // Profile alpha's run: 1.1 GB over one world, with the quality and the Mod list it read.
        let mut s = planned(&["A"]);
        s.generated(outcome(Status::Success, false, &["A"]));
        let mut page = with_mod(s, 512, Some(("current", "nothing changed")));
        page.built = Some(fixture_build());
        page.profile = Some("alpha".to_owned());
        assert_eq!(page.facts().size.as_deref(), Some("1.1 GB"));
        assert!(page.facts().quality.is_some(), "alpha's quality is known");

        // A frame in alpha leaves it alone.
        page.restore(&state_of("alpha"));
        assert_eq!(page.facts().size.as_deref(), Some("1.1 GB"));

        // Beta becomes active: nothing of alpha's build stands.
        page.restore(&state_of("beta"));
        let facts = page.facts();
        assert_eq!(facts.size, None, "alpha's size is gone");
        assert_eq!(facts.quality, None, "and so is its quality");
        assert_eq!(facts.built, None, "and when it was built");
        assert!(page.existing.is_none(), "and its Mod");
        assert!(
            page.switched,
            "the next frame reads beta's plan and Mod list"
        );
    }

    /// A switch of profile while a plan or a build is out would let its answer land on the next profile's page: the
    /// page holds the profile until the command ends, and the shell switches then (C8).
    #[test]
    fn a_plan_or_a_build_in_flight_holds_the_profile_until_it_ends() {
        let mut page = with_mod(planned(&["A"]), 512, None);
        assert!(!page.holds_profile(), "an idle page lets a switch through");
        for phase in [Phase::Planning, Phase::Generating, Phase::Stopping] {
            page.state.phase = phase;
            assert!(page.holds_profile(), "{phase:?} holds the profile");
        }
        page.state.phase = Phase::Planned;
        assert!(!page.holds_profile(), "and lets go when it ends");
    }

    #[test]
    fn each_phase_of_a_run_has_its_words_and_an_unknown_one_is_a_step_not_an_error() {
        assert_eq!(step_text("terrain"), STEP_TERRAIN);
        assert_eq!(step_text("objects"), STEP_OBJECTS);
        assert_eq!(step_text("trees"), STEP_TREES);
        assert_eq!(step_text("add_mod"), STEP_ADD_MOD);
        assert_eq!(step_text("pack"), STEP_PACK);
        assert_eq!(step_text("water_outline"), STEP_WORKING);
    }

    #[test]
    fn the_header_names_the_state_of_the_lod_and_colours_it() {
        let mut s = planned(&["A", "B"]);
        let page = Lod::with(s.clone());
        assert_eq!(page.state_line(), STATUS_NEVER);
        assert_eq!(page.state_tone(), Some(Tone::Warn));
        s.generating();
        let page = Lod::with(s.clone());
        assert_eq!(page.state_line(), STATUS_BUILDING);
        assert_eq!(page.state_tone(), Some(Tone::Accent));
        assert!(page.attention().is_none());
        s.generated(outcome(Status::Success, false, &["A", "B"]));
        let page = Lod::with(s.clone());
        assert_eq!(page.state_line(), STATUS_CURRENT);
        assert_eq!(page.state_tone(), Some(Tone::Ok));
        assert!(page.attention().is_none());
        s.generated(outcome(Status::Failed, false, &["A", "B"]));
        let page = Lod::with(s);
        assert_eq!(page.state_line(), STATUS_UNFINISHED);
        assert_eq!(page.state_tone(), Some(Tone::Err));
        assert_eq!(Lod::default().state_tone(), None);
        let never = Lod::with(State::default());
        assert_eq!(never.state_line(), STATE_NO_INSTANCE);
    }

    #[test]
    fn a_plan_counts_only_when_it_exits_0_and_reads() {
        let p = plan(&["A"]);
        let document = serde_json::json!({
            "contract": "lodwright-request",
            "schema_version": 1,
            "data_folder": p.data_folder,
            "plugins": ["A.esp"],
            "worlds": p.worlds,
            "output_dir": p.output_dir,
            "terrain": { "enabled": true },
            "objects": { "enabled": true },
            "trees": { "enabled": true },
        });
        let ok = Ok(Output {
            code: Some(0),
            stdout: document.to_string(),
            stderr: String::new(),
        });
        assert_eq!(plan_answer(&ok).unwrap().plugins, 1);
        let unreadable = Ok(Output {
            code: Some(0),
            stdout: "not a plan".into(),
            stderr: String::new(),
        });
        assert_eq!(plan_answer(&unreadable).unwrap_err(), UNREADABLE);
        let refused = Ok(Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul lod plan: refused: no Instance\n".into(),
        });
        assert!(plan_answer(&refused).unwrap_err().contains("no Instance"));
    }

    #[test]
    fn the_header_does_not_say_up_to_date_when_the_mod_is_out_of_date() {
        let row = |state: Option<&str>| GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: None,
            stale: state.map(|s| raul_ui_model::pages::mods::StaleRow {
                state: s.to_owned(),
                reason: String::new(),
            }),
            generated_at: None,
            files: None,
        };
        let mut s = planned(&["A", "B"]);
        s.generated(outcome(Status::Success, false, &["A", "B"]));
        let mut page = Lod::with(s);
        assert_eq!(
            page.state_line(),
            STATUS_CURRENT,
            "no existing Mod read yet"
        );
        for (state, line) in [
            (Some("current"), STATUS_CURRENT),
            (None, STATUS_CURRENT),
            (Some("may"), STATUS_STALE),
            (Some("must"), STATUS_STALE),
        ] {
            page.existing = Some(row(state));
            assert_eq!(page.state_line(), line, "{state:?}");
        }
    }

    /// Records what it was asked and fails every command, so a page's reads are visible and fail.
    #[derive(Default)]
    struct Recording {
        calls: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            Err("no answer".to_owned())
        }
    }

    /// Answers `lod plan` with the fixture plan and fails every other command, so the settings read is the one
    /// that fails.
    #[derive(Default)]
    struct PlanButNoSettings {
        calls: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for PlanButNoSettings {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if args.get(1).is_some_and(|w| w == "plan") {
                let p = plan(&["NorthRidge"]);
                let document = serde_json::json!({
                    "contract": "lodwright-request",
                    "schema_version": 1,
                    "data_folder": p.data_folder,
                    "plugins": vec!["A"; 14],
                    "worlds": p.worlds,
                    "output_dir": p.output_dir,
                    "terrain": { "enabled": true },
                    "objects": { "enabled": true },
                    "trees": { "enabled": true },
                });
                return Ok(Output {
                    code: Some(0),
                    stdout: document.to_string(),
                    stderr: String::new(),
                });
            }
            Err("no answer".to_owned())
        }
    }

    /// The jobs of a page test: the page's commands run as command lines through `exec`, so the test sees and
    /// answers them.
    fn scripted(
        exec: std::sync::Arc<impl raul_ui_service::Exec + Send + Sync + 'static>,
    ) -> crate::jobs::Jobs {
        crate::jobs::Jobs::new(exec).scripted(&[
            "lod-plan",
            "lod-mods",
            "lod-estimate",
            "lod-settings-show",
            "lod-settings-set",
        ])
    }

    /// Steps the window until `found` says the thing waited for has happened (a job answers from a thread of its
    /// own, and the page takes the answer on a later frame), for up to about ten seconds.
    fn wait_for(
        h: &mut egui_kittest::Harness<'static, crate::shell::App>,
        found: impl Fn(&egui_kittest::Harness<'static, crate::shell::App>) -> bool,
    ) -> bool {
        for _ in 0..500 {
            if found(h) {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            h.run_steps(1);
        }
        found(h)
    }

    #[test]
    fn a_failed_settings_read_says_so_and_keeps_the_presets_usable() {
        let rec = std::sync::Arc::new(PlanButNoSettings::default());
        // The page's own Instance is not set, so its first frame reads everything; the plan arrives, the
        // settings read fails.
        let mut fixture = Fixture::new("lod-quality-failed", Lod::with(planned(&["NorthRidge"])));
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(fixture, scripted(rec.clone()));
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        let shown = wait_for(&mut h, |h| h.query_by_label(QUALITY_FAILED).is_some());
        assert!(
            shown,
            "the failed read is named, not an endless 'Reading the quality settings.'"
        );
        assert!(
            h.query_by_label(RETRY).is_some(),
            "there is a way to try again"
        );
        assert!(
            h.query_by_label(COST_UNKNOWN).is_some(),
            "without an estimate the cost line says so"
        );
        // The presets stay usable: choosing one starts its writes, which fail here and are reported.
        h.get_by_label("Balanced").click();
        let called = wait_for(&mut h, |_| {
            rec.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(2).is_some_and(|w| w == "set"))
        });
        assert!(
            called,
            "the presets stay usable: {:?}",
            rec.calls.lock().unwrap()
        );
    }

    #[test]
    fn returning_to_the_page_reads_the_estimate_again() {
        let rec = std::sync::Arc::new(Recording::default());
        let app = crate::shell::App::fixture(
            fixtures()
                .into_iter()
                .find(|f| f.name == "never-built")
                .unwrap(),
            scripted(rec.clone()),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        // Away to another page and back (the number keys of the sidebar order): the page re-reads.
        h.key_press(egui::Key::Num1);
        h.run_steps(3);
        h.key_press(egui::Key::Num9);
        let called = wait_for(&mut h, |_| {
            rec.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(1).is_some_and(|w| w == "estimate"))
        });
        assert!(
            called,
            "the estimate is read again on the return: {:?}",
            rec.calls.lock().unwrap()
        );
    }

    #[test]
    fn a_failed_plan_read_offers_try_again() {
        let rec = std::sync::Arc::new(Recording::default());
        let app = crate::shell::App::fixture(
            fixtures()
                .into_iter()
                .find(|f| f.name == "plan-error")
                .unwrap(),
            scripted(rec.clone()),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        h.get_by_label(RETRY).click();
        let called = wait_for(&mut h, |_| {
            rec.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(1).is_some_and(|w| w == "plan"))
        });
        assert!(
            called,
            "the plan is read again: {:?}",
            rec.calls.lock().unwrap()
        );
    }

    #[test]
    fn a_built_lod_offers_manage_in_installed_and_a_never_built_one_does_not() {
        let built = crate::shell::App::fixture(
            fixtures()
                .into_iter()
                .find(|f| f.name == "generated")
                .unwrap(),
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                built
            });
        h.run_steps(3);
        assert!(
            h.query_by_label(MANAGE).is_some(),
            "the built LOD offers Manage in Installed"
        );
        h.get_by_label(MANAGE).click();
        h.run_steps(3);
        assert!(
            h.query_by_label(MANAGE).is_none(),
            "the app moved to the Installed page"
        );

        let never = crate::shell::App::fixture(
            fixtures()
                .into_iter()
                .find(|f| f.name == "never-built")
                .unwrap(),
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                never
            });
        h.run_steps(3);
        assert!(
            h.query_by_label(MANAGE).is_none(),
            "nothing built, nothing to manage"
        );
    }

    #[test]
    fn the_details_count_the_plugins_of_a_current_build_only() {
        let app = crate::shell::App::fixture(
            fixtures()
                .into_iter()
                .find(|f| f.name == "far-details")
                .unwrap(),
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(
            h.query_by_label("14 plugins").is_some(),
            "the current build's count comes from the plan it was built with"
        );

        // The same plan with nothing built: no count.
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..planned(&["NorthRidge"])
        });
        page.details_open = true;
        let mut fixture = Fixture::new("lod-details-nothing-built", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(
            h.query_by_label("14 plugins").is_none(),
            "nothing built, no count"
        );
    }

    #[test]
    fn applying_a_preset_says_so() {
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..planned(&["NorthRidge"])
        });
        page.applying = Some(Preset::Balanced);
        let mut fixture = Fixture::new("lod-applying", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(h.query_by_label(APPLYING).is_some(), "the apply is named");
    }

    #[test]
    fn a_failed_mod_list_read_is_not_known_to_be_current() {
        let list = |mods: &str| {
            Ok(Output {
                code: Some(0),
                stdout: format!(
                    r#"{{"contract":"raul-lod-mods","schema_version":1,"own_name":"{FIXTURE_MOD}","mods":[{mods}]}}"#
                ),
                stderr: String::new(),
            })
        };
        let mod_row = r#"{"name":"Generated LOD (Default)","own":true,"legacy":false,"lodwright_version":"0.8.0","stale":{"state":"current","reason":""}}"#;
        let mut s = planned(&["A"]);
        s.generated(outcome(Status::Success, false, &["A"]));
        let mut page = Lod::with(s);
        page.read_existing(&list(mod_row));
        assert_eq!(page.state_line(), STATUS_CURRENT);
        page.read_existing(&Err("no answer".to_owned()));
        assert_eq!(
            page.state_line(),
            STATUS_STALE,
            "a read that failed is not 'Up to date'"
        );
        page.read_existing(&list(mod_row));
        assert_eq!(
            page.state_line(),
            STATUS_CURRENT,
            "a read that works clears it"
        );
    }

    #[test]
    fn the_build_button_stays_disabled_while_the_page_re_plans() {
        let mut state = planned(&["NorthRidge"]);
        state.phase = Phase::Planning;
        let mut fixture = Fixture::new(
            "lod-replanning",
            Lod::with(State {
                instance: Some(INSTANCE.to_owned()),
                ..state
            }),
        );
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(
            h.query_by_label(BUILD_LOD).is_some(),
            "the build button stays while the page re-plans"
        );
        h.get_by_label(BUILD_LOD).click();
        h.run_steps(2);
        assert!(
            h.query_by_label(CONFIRM_TITLE).is_none(),
            "the button is disabled while the page re-plans"
        );
    }

    #[test]
    fn a_failed_stop_says_why() {
        assert_eq!(
            stop_failed_cause(&JobError::Unknown(JobId(7))),
            "The run is already stopping or has ended."
        );
        assert_eq!(
            stop_failed_cause(&JobError::NotCancellable(JobId(7))),
            "The run is already stopping or has ended."
        );
        assert_eq!(
            stop_failed_cause(&JobError::Busy(JobId(7))),
            "Another command that writes to the Instance is running."
        );
    }

    #[test]
    fn the_done_line_never_counts_zero_files_when_the_run_said_none() {
        let mut o = outcome(Status::Success, false, &["A"]);
        assert_eq!(done_line(&o), "LOD generated: 26 files in the Mod.");
        o.files = None;
        assert_eq!(
            done_line(&o),
            "LOD generated: 13 files in the Mod.",
            "the files the run wrote stand in"
        );
        o.written.clear();
        assert_eq!(done_line(&o), DONE_STATUS, "no count anywhere, no number");
    }

    #[test]
    fn a_stopping_run_names_its_state_and_keeps_a_way_to_ask_again() {
        let mut state = planned(&["NorthRidge"]);
        state.generating();
        state.stopping();
        assert_eq!(state.phase, Phase::Stopping);
        let mut fixture = Fixture::new(
            "lod-stopping",
            Lod::with(State {
                instance: Some(INSTANCE.to_owned()),
                ..state
            }),
        );
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(
            h.query_by_label(STOP_AGAIN).is_some(),
            "a stopping run keeps a way to ask again"
        );
    }

    #[test]
    fn a_preset_click_while_a_quality_change_is_running_says_so() {
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..planned(&["NorthRidge"])
        });
        page.applying = Some(Preset::Balanced);
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = crate::jobs::Jobs::new(std::sync::Arc::new(Silent));
        let mut cx = PageCx {
            tokens: &crate::theme::DARK,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.apply_preset(&mut cx, Preset::High);
        assert_eq!(
            cx.shell.status.as_deref(),
            Some(LOD_BUSY),
            "said, not dropped"
        );
    }

    /// Answers `lod plan` with the fixture plan and `lod mods` with the generated Mod in the freshness it is told,
    /// after a pause, so a check is visibly under way for a while.
    struct Checks {
        state: std::sync::Mutex<&'static str>,
    }

    impl raul_ui_service::Exec for Checks {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            std::thread::sleep(std::time::Duration::from_millis(60));
            let stdout = if args.get(1).is_some_and(|w| w == "plan") {
                let p = plan(&["NorthRidge"]);
                serde_json::json!({
                    "contract": "lodwright-request",
                    "schema_version": 1,
                    "data_folder": p.data_folder,
                    "plugins": vec!["A"; 14],
                    "worlds": p.worlds,
                    "output_dir": p.output_dir,
                    "terrain": { "enabled": true },
                    "objects": { "enabled": true },
                    "trees": { "enabled": true },
                })
                .to_string()
            } else if args.get(1).is_some_and(|w| w == "mods") {
                let state = *self.state.lock().unwrap();
                format!(
                    r#"{{"contract":"raul-lod-mods","schema_version":1,"own_name":"{FIXTURE_MOD}","mods":[{{"name":"{FIXTURE_MOD}","own":true,"legacy":false,"lodwright_version":"0.8.0","stale":{{"state":"{state}","reason":""}}}}]}}"#
                )
            } else {
                return Err("no answer".to_owned());
            };
            Ok(Output {
                code: Some(0),
                stdout,
                stderr: String::new(),
            })
        }
    }

    fn setup_of(mods: &[(&str, bool)]) -> raul_core::stability::Setup {
        raul_core::stability::Setup {
            mods: mods.iter().map(|(m, on)| ((*m).to_owned(), *on)).collect(),
            plugins: vec!["A.esp".to_owned()],
            ttw: false,
        }
    }

    #[test]
    fn enabling_a_mod_marks_the_lod_out_of_date_without_the_page_being_open() {
        let exec = std::sync::Arc::new(Checks {
            state: std::sync::Mutex::new("current"),
        });
        let mut s = planned(&["NorthRidge"]);
        s.generated(outcome(Status::Success, false, &["NorthRidge"]));
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..s
        });
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            active_profile: "Default".to_owned(),
            mod_setup: Some(setup_of(&[("Base", true), ("Trees", false)])),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = scripted(exec.clone());
        // Only `background` runs: the page is never drawn.
        let mut frame = |page: &mut Lod, shell: &mut ShellState, jobs: &mut crate::jobs::Jobs| {
            jobs.poll();
            page.background(&mut PageCx {
                tokens: &crate::theme::DARK,
                shell,
                dialogs: &mut dialogs,
                jobs,
                repaint: None,
            });
        };
        // The first read: the Mod is current.
        page.run(
            &mut PageCx {
                tokens: &crate::theme::DARK,
                shell: &mut shell,
                dialogs: &mut crate::dialog::Dialogs::default(),
                jobs: &mut jobs,
                repaint: None,
            },
            Job::Existing,
        );
        let mut waited = 0;
        while shell.lod_freshness.is_none() && waited < 500 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            frame(&mut page, &mut shell, &mut jobs);
            waited += 1;
        }
        assert_eq!(shell.lod_freshness, Some(Freshness::Current));
        // Enabling a mod: the setup changes; the check says the LOD is out of date.
        *exec.state.lock().unwrap() = "must";
        shell.mod_setup = Some(setup_of(&[("Base", true), ("Trees", true)]));
        let mut seen = Vec::new();
        for _ in 0..600 {
            shell.now += 0.05;
            std::thread::sleep(std::time::Duration::from_millis(10));
            frame(&mut page, &mut shell, &mut jobs);
            seen.push((shell.lod_freshness, page.state_line(), shell.lod_checking));
            if shell.lod_freshness == Some(Freshness::Stale) && !shell.lod_checking {
                break;
            }
        }
        assert_eq!(shell.lod_freshness, Some(Freshness::Stale), "{seen:?}");
        assert_eq!(page.state_line(), STATUS_STALE);
        // Home's row says so, on a page that never opened the LOD page.
        let mut home = super::super::home::Home::default();
        home.state.lod_generated = Some(true);
        home.state.lod_freshness = shell.lod_freshness;
        let lod = home
            .state
            .rows()
            .into_iter()
            .find(|r| r.id == raul_ui_model::pages::home::RowId::Lod)
            .unwrap();
        assert_eq!(lod.level, raul_ui_model::pages::home::Level::Warning);
        // The checking run is announced beside the last state, which stays in place throughout.
        assert!(seen.iter().any(|(_, _, checking)| *checking), "{seen:?}");
        assert!(
            seen.iter().all(|(fresh, _, _)| fresh.is_some()),
            "the answer never went missing while it was checked: {seen:?}"
        );
    }

    #[test]
    fn the_last_answer_stays_shown_while_the_check_runs() {
        let exec = std::sync::Arc::new(Checks {
            state: std::sync::Mutex::new("current"),
        });
        let mut s = planned(&["NorthRidge"]);
        s.generated(outcome(Status::Success, false, &["NorthRidge"]));
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..s
        });
        page.existing = Some(GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: None,
            stale: Some(raul_ui_model::pages::mods::StaleRow {
                state: "must".to_owned(),
                reason: String::new(),
            }),
            generated_at: None,
            files: None,
        });
        let before = page.state_line();
        assert_eq!(before, STATUS_STALE);
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            active_profile: "Default".to_owned(),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = scripted(exec);
        // The page comes back: the read starts, and until its answer lands nothing on the page changes.
        page.refresh(&mut PageCx {
            tokens: &crate::theme::DARK,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        });
        assert!(page.checking(), "the check is under way");
        assert_eq!(page.state.phase, Phase::Planned, "no 'Reading the plan'");
        assert_eq!(page.state_line(), before);
        assert!(page.existing.is_some(), "the Mod is not blanked");
        let hint = page.state_parts();
        assert_eq!(
            hint.iter().map(|p| p.text).collect::<Vec<_>>(),
            vec![STATUS_STALE, CHECKING_HINT],
            "the state stays, a small hint beside it"
        );
        // The answer swaps it in: current now.
        let mut waited = 0;
        while page.checking() && waited < 500 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            jobs.poll();
            page.take_answers(&mut PageCx {
                tokens: &crate::theme::DARK,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            });
            assert!(
                page.state.phase == Phase::Planned && page.state_line() != STATE_PLANNING,
                "no loading frame between the two states"
            );
            waited += 1;
        }
        assert_eq!(page.state_line(), STATUS_CURRENT);
        assert_eq!(page.state_parts().len(), 1, "the hint is gone");
    }

    /// Records what it was asked and never answers.
    #[derive(Default)]
    struct Hung {
        calls: std::sync::Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for Hung {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            loop {
                std::thread::park();
            }
        }
    }

    #[test]
    fn a_hung_settings_read_times_out_to_try_again() {
        let exec = std::sync::Arc::new(Hung::default());
        let reads = |exec: &Hung| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.get(2).is_some_and(|w| w == "show"))
                .count()
        };
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..planned(&["NorthRidge"])
        });
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = scripted(exec.clone());
        page.run(
            &mut PageCx {
                tokens: &crate::theme::DARK,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            },
            Job::Settings,
        );
        assert!(
            page.settings_since.is_some(),
            "the read is timed from its start"
        );
        // As if it had started half a minute ago.
        page.settings_since = std::time::Instant::now().checked_sub(READ_TIMEOUT);
        let mut fixture = Fixture::new("lod-settings-hung", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(fixture, jobs);
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        assert!(
            wait_for(&mut h, |h| h.query_by_label(QUALITY_FAILED).is_some()),
            "the hung read is named"
        );
        assert!(h.query_by_label(NO_ANSWER).is_some(), "and why");
        h.get_by_label(RETRY).click();
        assert!(
            wait_for(&mut h, |_| reads(&exec) == 2),
            "Try again reads the settings again: {:?}",
            exec.calls.lock().unwrap()
        );
        assert!(
            wait_for(&mut h, |h| h.query_by_label(QUALITY_UNKNOWN).is_some()),
            "and the card is reading again"
        );
    }

    /// The line widths and the size of the near label of the status picture drawn `width` points wide.
    fn hero_drawn(width: f32) -> (Vec<f32>, f32) {
        fn walk(shape: &egui::Shape, strokes: &mut Vec<f32>, font: &mut Option<f32>) {
            match shape {
                egui::Shape::Vec(inner) => {
                    for s in inner {
                        walk(s, strokes, font);
                    }
                }
                egui::Shape::Path(p) => strokes.push(p.stroke.width),
                egui::Shape::Circle(c) => strokes.push(c.stroke.width),
                egui::Shape::Text(text) if text.galley.job.text == HERO_NEAR => {
                    *font = Some(text.galley.job.sections[0].format.font_id.size);
                }
                _ => {}
            }
        }
        let mut h = egui_kittest::Harness::builder()
            .with_size([800.0, 300.0])
            .build_ui(move |ui| {
                ui.set_max_width(width);
                hero_with(ui, &crate::theme::DARK, FarState::Done, Preset::Balanced);
            });
        h.run_steps(2);
        let (mut strokes, mut font) = (Vec::new(), None);
        for clipped in &h.output().shapes {
            walk(&clipped.shape, &mut strokes, &mut font);
        }
        (strokes, font.expect("the near label is drawn"))
    }

    #[test]
    fn a_narrow_status_picture_draws_thinner_lines_and_smaller_labels() {
        let (strokes, font) = hero_drawn(560.0);
        assert!((font - 12.0).abs() < 0.01, "{font}");
        assert!(
            strokes.iter().any(|w| (w - 2.0).abs() < 0.01),
            "{strokes:?}"
        );
        let (strokes, font) = hero_drawn(280.0);
        assert!(
            (font - 6.0).abs() < 0.01,
            "half the width, half the label: {font}"
        );
        let thinned = 2.0 * 280.0 / 450.0;
        assert!(
            strokes.iter().any(|w| (w - thinned).abs() < 0.01),
            "{strokes:?}"
        );
        assert!(strokes.iter().all(|w| *w <= thinned + 0.01), "{strokes:?}");
    }

    #[test]
    fn a_plan_read_that_never_answers_becomes_the_error_state_after_the_timeout() {
        let mut page = Lod::with(planned(&["NorthRidge"]));
        page.state.phase = Phase::Planning;
        let now = std::time::Instant::now();
        // A fresh wait keeps the page waiting.
        page.waiting_since = Some(now);
        assert!(!page.plan_timeout(INSTANCE, now));
        assert_eq!(page.state.phase, Phase::Planning);
        assert!(page.state.problem.is_none());
        // A read that outlives the timeout becomes the error state, whose Try again starts a new read.
        page.waiting_since = Some(
            now.checked_sub(READ_TIMEOUT)
                .expect("an instant half a minute back"),
        );
        assert!(page.plan_timeout(INSTANCE, now));
        assert_eq!(page.state.phase, Phase::Planned);
        let problem = page.state.problem.as_ref().unwrap();
        assert_eq!(problem.cause, NO_ANSWER);
        assert_eq!(problem.command, Some(plan_command(INSTANCE).shown()));
        assert!(page.waiting_since.is_none());
    }

    #[test]
    fn a_hung_plan_re_read_over_an_earlier_plan_times_out_to_try_again() {
        let exec = std::sync::Arc::new(Hung::default());
        let reads = |exec: &Hung| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.get(1).is_some_and(|w| w == "plan"))
                .count()
        };
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..planned(&["NorthRidge"])
        });
        // The window names its active Profile on every command, so the first read names it too.
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            active_profile: "Default".to_owned(),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = scripted(exec.clone());
        page.run(
            &mut PageCx {
                tokens: &crate::theme::DARK,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            },
            Job::Plan,
        );
        assert!(page.state.plan.is_some(), "the earlier plan is on record");
        // As if it had started half a minute ago.
        page.waiting_since = std::time::Instant::now().checked_sub(READ_TIMEOUT);
        let mut fixture = Fixture::new("lod-replan-hung", page);
        fixture.shell = shell;
        let app = crate::shell::App::fixture(fixture, jobs);
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        assert!(
            wait_for(&mut h, |h| h.query_by_label(PLAN_FAILED.what).is_some()),
            "the hung re-read is named"
        );
        assert!(h.query_by_label(NO_ANSWER).is_some(), "and why");
        h.get_by_label(RETRY).click();
        assert!(
            wait_for(&mut h, |h| {
                reads(&exec) == 2 && h.query_by_label(PLAN_FAILED.what).is_none()
            }),
            "Try again reads the plan again: {:?}",
            exec.calls.lock().unwrap()
        );
        let plans: Vec<Vec<String>> = exec
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.get(1).is_some_and(|w| w == "plan"))
            .cloned()
            .collect();
        assert_eq!(plans[0], plans[1], "the same command");
    }

    #[test]
    fn a_late_plan_answer_mends_the_page_and_never_ends_a_run() {
        let rec = std::sync::Arc::new(PlanButNoSettings::default());
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = scripted(rec);
        let mut cx = PageCx {
            tokens: &crate::theme::DARK,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        for generating in [false, true] {
            let mut page = Lod::with(State {
                instance: Some(INSTANCE.to_owned()),
                ..planned(&["NorthRidge"])
            });
            page.run(&mut cx, Job::Plan);
            let later = std::time::Instant::now() + READ_TIMEOUT;
            assert!(page.plan_timeout(INSTANCE, later));
            if generating {
                page.state.generating();
            }
            for _ in 0..500 {
                page.take_answers(&mut cx);
                if page.pending.is_empty() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
                cx.jobs.poll();
            }
            assert!(page.pending.is_empty(), "the late answer arrived");
            let expected = if generating {
                Phase::Generating
            } else {
                Phase::Planned
            };
            assert_eq!(page.state.phase, expected);
            assert!(page.state.problem.is_none(), "{generating}");
        }
    }

    /// The window of `page` at `size`, its commands scripted through `exec`.
    fn window(
        page: Fixture,
        exec: std::sync::Arc<impl raul_ui_service::Exec + Send + Sync + 'static>,
        size: [f32; 2],
    ) -> egui_kittest::Harness<'static, crate::shell::App> {
        let app = crate::shell::App::fixture(page, scripted(exec).scripted(&["lod-generate"]));
        egui_kittest::Harness::builder()
            .with_size(size)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    fn named(name: &str) -> Fixture {
        fixtures()
            .into_iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("the {name} fixture"))
    }

    /// Never answers, so a read or a run stays on its way.
    struct Held;

    impl raul_ui_service::Exec for Held {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            loop {
                std::thread::park();
            }
        }
    }

    fn says(h: &egui_kittest::Harness<'static, crate::shell::App>, text: &str) -> bool {
        h.query_all_by_label(text).next().is_some()
    }

    #[test]
    fn changing_the_quality_does_not_relabel_an_existing_build() {
        // A build of an earlier session, current, while the settings stand for High: nothing on record says High.
        let mut page = with_mod(planned(&["A"]), 1024, Some(("current", "")));
        page.state.generated(outcome(Status::Success, true, &["A"]));
        assert_eq!(page.facts().quality, None);

        // A build of this session keeps what it was built with when the settings change.
        let mut page = with_mod(
            State {
                instance: Some(INSTANCE.to_owned()),
                ..planned(&["A"])
            },
            512,
            Some(("current", "")),
        );
        let mut shell = ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = scripted(std::sync::Arc::new(Silent)).scripted(&["lod-generate"]);
        let mut cx = PageCx {
            tokens: &crate::theme::DARK,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.run(&mut cx, Job::Generate);
        page.finished(&mut cx, outcome(Status::Success, false, &["A"]), None);
        page.settings = Some(quality_doc(1024));
        assert_eq!(page.facts().quality, Some(Preset::Balanced.name()));
        assert_eq!(page.built.as_ref().and_then(|b| b.plugins), Some(14));
    }

    #[test]
    fn the_details_show_a_dash_for_what_no_build_record_holds() {
        // Current with its Mod, so the plan and the settings would both have something to say.
        let mut state = planned(&["A"]);
        state.instance = Some(INSTANCE.to_owned());
        state.generated(outcome(Status::Success, true, &["A"]));
        let mut page = with_mod(state, 1024, Some(("current", "")));
        page.details_open = true;
        let mut fixture = Fixture::new("lod-no-record", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let mut h = window(fixture, std::sync::Arc::new(Held), [1280.0, 1400.0]);
        h.run_steps(3);
        assert!(
            !says(&h, "14 plugins"),
            "the plan's count is not the build's"
        );
        assert_eq!(
            h.query_all_by_label("High").count(),
            1,
            "only the quality control says High, no chip or detail"
        );
    }

    #[test]
    fn a_stopping_run_shows_the_time_it_has_taken() {
        let mut state = planned(&["NorthRidge"]);
        state.generating();
        state.stopping();
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        });
        page.started = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(125));
        let mut fixture = Fixture::new("lod-stopping-time", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let mut h = window(fixture, std::sync::Arc::new(Held), [1280.0, 900.0]);
        h.run_steps(3);
        assert!(h.query_by_label("2:05").is_some());
        h.get_by_label(STOP_AGAIN).click();
        h.run_steps(3);
        assert_eq!(
            h.state_mut().shell_mut().status.as_deref(),
            Some(STATUS_STOPPING),
            "the second ask is answered"
        );
    }

    #[test]
    fn a_running_build_names_what_it_builds_once_and_keeps_the_percentage_out_of_the_title() {
        let mut state = planned(&["NorthRidge"]);
        state.generating();
        state.progress = Progress {
            phase: "terrain".to_owned(),
            done: 1,
            total: Some(4),
            minutes_left: Some(9),
        };
        let mut page = Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        });
        page.started = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(87));
        let mut fixture = Fixture::new("lod-running-title", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let mut h = window(fixture, std::sync::Arc::new(Held), [1280.0, 900.0]);
        h.run_steps(3);
        assert!(h.query_by_label("Building distant land").is_some());
        assert!(h.query_by_label("step 2 of 5").is_some());
        assert!(h.query_by_label("1:27").is_some(), "the time taken");
        assert!(
            h.query_by_label("estimating").is_none(),
            "lodwright's own time left gives the estimate at once"
        );
        assert!(h.query_by_label_contains("25 %").is_some());
        assert!(
            h.query_by_label_contains("Building ·").is_none()
                && h.query_by_label_contains("Building distant land ·")
                    .is_none(),
            "the title carries neither the percentage nor the step again"
        );
    }

    #[test]
    fn the_palette_build_in_another_phase_says_why_nothing_happens() {
        let mut h = window(
            named("generating"),
            std::sync::Arc::new(Held),
            [1280.0, 900.0],
        );
        h.run_steps(3);
        h.state_mut().shell_mut().task = Some(Task::BuildLod);
        h.run_steps(3);
        assert_eq!(
            h.state_mut().shell_mut().status.as_deref(),
            Some(BUILD_NOT_NOW)
        );
        assert!(says(&h, BUILD_NOT_NOW), "and the person can read it");
        assert!(!says(&h, CONFIRM_TITLE));
    }

    #[test]
    fn confirming_generate_while_the_plan_is_read_quietly_goes_ahead_on_the_last_plan() {
        let mut h = window(
            named("never-built"),
            std::sync::Arc::new(Held),
            [1280.0, 900.0],
        );
        h.run_steps(3);
        h.get_by_label(BUILD_LOD).click();
        h.run_steps(3);
        assert!(says(&h, CONFIRM_TITLE));
        // Away and back: the page reads the plan again without leaving its last one, and that read does not answer.
        h.state_mut().open(View::Page(PageId::Home));
        h.run_steps(3);
        h.state_mut().open(View::Page(PageId::Lod));
        h.run_steps(3);
        h.get_by_label(GENERATE).click();
        h.run_steps(3);
        assert_ne!(
            h.state_mut().shell_mut().status.as_deref(),
            Some(BUILD_NOT_NOW),
            "the last plan stands, so the build is not refused"
        );
        assert!(!says(&h, BUILD_NOT_NOW));
    }

    #[test]
    fn at_600_points_fine_tune_sits_at_the_right_of_the_estimate() {
        let mut h = window(
            named("never-built"),
            std::sync::Arc::new(Held),
            [600.0, 1400.0],
        );
        h.run_steps(4);
        let estimate = h
            .get_by_label("With these settings: about 2.2 GB · about 15 min")
            .rect();
        let details = h.get_by_label(SECTION_DETAILS).rect();
        let tune = h
            .query_all_by_label(FINE_TUNE)
            .map(|n| n.rect())
            .find(|r| (r.center().y - estimate.center().y).abs() < 20.0)
            .expect("a Fine-tune on the estimate's line");
        assert!(tune.left() >= estimate.right(), "{tune:?} {estimate:?}");
        assert!(
            (tune.right() - details.right()).abs() < 4.0,
            "{tune:?} {details:?}"
        );
        assert!(
            details.top() - estimate.bottom() < 150.0,
            "the row takes one line"
        );
    }

    #[test]
    fn a_lod_built_before_this_session_is_as_current_as_the_mod_list_says() {
        // Nothing was built in this window, so every block is "not generated here": the check of the mod list decides.
        for (state, far) in [
            ("current", FarState::Done),
            ("may", FarState::MayBeStale),
            ("must", FarState::Stale),
        ] {
            let page = with_mod(planned(&["NorthRidge"]), 512, Some((state, "why")));
            assert_eq!(page.far_state(), far, "{state}");
        }
    }

    #[test]
    fn a_stale_lod_names_the_quality_only_when_the_settings_changed() {
        let row = |reason: &str| GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: None,
            stale: Some(raul_ui_model::pages::mods::StaleRow {
                state: "must".to_owned(),
                reason: reason.to_owned(),
            }),
            generated_at: None,
            files: None,
        };
        let mut page = Lod::with(planned(&["A"]));
        page.existing = Some(row(raul_drivers::lod::stale::REASON_SETTINGS));
        assert_eq!(page.stale_line(), SUB_STALE_QUALITY);
        page.existing = Some(row("A plugin with world data changed: a.esm."));
        assert_eq!(
            page.stale_line(),
            SUB_STALE_MUST,
            "another must keeps the plain words"
        );
    }
}
