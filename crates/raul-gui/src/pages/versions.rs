// SPDX-License-Identifier: GPL-3.0-only
//! About and Update (the Versions page): raul's own version, the update check and a block of details to copy
//! (UI-RULES P3, P5, T4).
//!
//! It shows the one version a person sees, the Toolbox's own, as plain text, with the one update action beside it as
//! a real button: Check for updates, or Update once a newer release is known. It runs `raul update check`, which
//! reads the release list and downloads nothing. Every packaged Component comes with raul and changes only when raul
//! does, so no Component version and no per-Component action is shown. Nothing reaches the network before that
//! click.

use super::home::Mark;
use super::settings::{
    Pending, WAITING, error_block, failure_of, start, waiting, without_command_hints,
};
use super::{Fixture, Page, PageCx, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::icons::{self, Icon};
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Row, SubPart, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::versions::{
    Apply, Release, Shipped, State, Step, Update, UpdateStatus, download_command,
    install_update_command, parse_applied, parse_status, parse_update, parse_version,
    rollback_command, status_command, update_command, version_command,
};
use raul_ui_model::pages::{Attention, PageId, View};
use raul_ui_service::cli_parts::CliParts;
use raul_ui_service::parts::{EnginePart, FakeParts, Parts, PartsReport, Unavailable, demo_report};
use raul_ui_service::{InProcessExec, Output};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    STATE_CHECKING = "Checking for updates…";
    STATE_UPDATING = "Updating";
    STATE_NEWER = "Update available";
    STATE_NEWEST = "Up to date";
    STATE_IDLE = "Update check not run";
    STATE_FAILED = "The update check could not finish";
    STATE_READY = "Ready";
    STATE_ENGINE = "Updating the engine";
    STATE_LOOT = "Updating the LOOT rules";
    STATE_PERCENT = "{what} · {p} %";
    CHECKED_NOW = "Checked just now";
    CHECKED_MINUTES = "Checked {n} min ago";
    CHECKED_HOURS = "Checked {n} h ago";
    SECTION_TOOLBOX = "Toolbox and engine";
    ROLE_ENGINE = "Runs the game";
    ENGINE_LABEL = "Engine";
    ENGINE_UNAVAILABLE = "Not available in this build";
    DEV_BUILD = "Dev build";
    WHATS_NEW = "What's new";
    WITH_UPDATE = "With the update";
    IN_ENGINE_UPDATE = "In the engine update";
    INSTALLED_TAG = "Installed";
    TAG_FEATURE = "Feature";
    TAG_FIX = "Fix";
    SECTION_BUILDS = "Engine builds";
    IN_USE = "In use";
    USE_BUILD = "Use this build…";
    REMOVE_BUILD = "Remove…";
    BUILDS_NOTE = "Older builds stay so you can go back if a new one misbehaves.";
    SECTION_LOOT = "LOOT sorting rules";
    LOOT_ROW = "LOOT's community rules for sorting plugins";
    LOOT_USED = "Used by Sort on Load order";
    LOOT_UPDATED_ONE = "Updated 1 day ago";
    LOOT_UPDATED = "Updated {days} days ago";
    LOOT_NEVER = "Never updated";
    LOOT_UPDATING = "Updating…";
    LOOT_MESSAGES = "{n} new messages";
    UPDATE_LOOT = "Update LOOT rules";
    ROLE_TOOLBOX = "This app";
    UPDATE_TO = "Update to {version}";
    UPDATE_ALL = "Update all";
    TRY_AGAIN = "Try again";
    CHECK_AGAIN = "Check again";
    INSTALL = "Install update";
    RESTART = "Restart";
    TOOLBOX_LABEL = "Raul's Toolbox";
    TITLE_READY = "Ready to install";
    TITLE_UPDATED = "Updated to {version}";
    TITLE_WENT_BACK = "Went back";
    TITLE_NOT_HERE = "Updates come from elsewhere";
    TITLE_AVAILABLE = "Update available";
    TITLE_CHECKING = "Checking for updates…";
    AVAILABLE_TOOLBOX = "Raul's Toolbox {version}";
    AVAILABLE_ENGINE = "engine {version}";
    AVAILABLE_AND = "{first} and {second}";
    AVAILABLE_ONE = "{what} is ready";
    AVAILABLE_MANY = "{what} are ready";
    GO_BACK = "Go back to {version}…";
    UPDATING_TO = "Updating to {version}";
    UPDATING_TO_PERCENT = "Updating to {version} · {p}";
    ENGINE_UPDATING = "Updating the engine to {version}";
    ENGINE_UPDATING_PERCENT = "Updating the engine to {version} · {p}";
    ENGINE_KEEPS = "{stage}. The game keeps running on {current} until the next start.";
    STAGE_DOWNLOADING = "Downloading";
    STAGE_CHECKING = "Checking the download";
    STAGE_INSTALLING = "Installing the parts";
    STAGE_RESTARTING = "Restarting Raul's Toolbox";
    SUB_DOWNLOADING = "Downloading";
    SUB_INSTALLING = "Installing and checking that it works";
    DOWNLOADED = "Version {version} is downloaded and checked. Installing it replaces the version you run.";
    INSTALLED = "The change list is under Raul's Toolbox below. {previous} is kept, so you can go back.";
    INSTALLED_NOW = "Restart to use it.";
    ROLLING_BACK = "Going back to the version before.";
    WENT_BACK = "Version {version} is back. Restart to use it.";
    NOT_HERE = "{reason}";
    COPY_DETAILS = "Copy details";
    UPDATE_READING = "Reading the version";
    READING_PARTS = "Reading the engine and the LOOT rules";
    READ_STOPPED = "The read stopped. Try again.";
    RESTART_STAYS = "The Toolbox started again in a new window. Close this one.";
    RESTART_UNKNOWN = "The Toolbox cannot say where it runs from.";
    WAITING_NOTE = "This build cannot read it from the window yet.";
});

crate::errors!(ERRORS {
    UPDATE_FAILED = (
        "The check for updates did not finish",
        "Nothing changed. The line below says why."
    );
    APPLY_FAILED = (
        "The update did not finish",
        "Nothing is half done: the version you run is still in place. The line below says why."
    );
    PARTS_FAILED = (
        "The change did not happen",
        "Nothing changed. The line below says why."
    );
    VERSION_UNREADABLE = (
        "The version could not be read",
        "Nothing changed. The line below says why."
    );
    RESTART_FAILED = (
        "The Toolbox did not start again",
        "Nothing changed: this window stays open. The line below says why."
    );
});

/// The About and Update page.
#[derive(Debug, Default)]
pub struct Versions {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    loaded: bool,
    /// The parts the page reads besides the Toolbox's own version: the engine, its builds, the LOOT rules and the
    /// release notes. Read on a thread of its own when the page opens and after a change.
    parts: Fetch<PartsReport>,
    /// The source of those parts; a build without one says it cannot read them.
    source: PartsSource,
    /// The read of the parts that runs on a thread of its own, until its answer lands.
    reading: Option<Receiver<Answer>>,
    /// When that read started.
    reading_since: Option<Instant>,
    /// How long that read is waited for.
    limits: Limits,
    /// Why the last change to a part did not happen.
    parts_error: Option<String>,
    /// Why starting the Toolbox again did not work, when it did not.
    restart_error: Option<String>,
    /// The frame the page was last drawn on, so it knows it was shown again after another page was.
    last_frame: Option<u64>,
    /// The part whose change list is open: the demo opens one at a time.
    open: Option<Part>,
    /// Whether the engine builds are listed; they stay folded until they are opened.
    builds_open: bool,
    /// When the update check last answered; the header says how long ago.
    checked_at: Option<Instant>,
    /// The job of the Toolbox change under way: its progress and Cancel come from it.
    running: Option<JobId>,
    /// The Toolbox change under way, as the job reports it.
    toolbox: Pace,
    /// The engine, LOOT and build changes under way.
    under: Under,
    /// The kept build the build change under way is about: its row shows the change.
    changing_build: Option<String>,
    /// The header's status and the time since the check, computed once a frame for [`Page::state_parts`].
    header: Vec<(String, Option<Tone>)>,
}

/// How long a read of the parts is waited for: a `raul` that hangs must not hold the page's buttons for good.
const READ_TIMEOUT: Duration = Duration::from_mins(1);
/// How long a change to a part, with the read after it, is waited for: an engine update downloads the engine.
const CHANGE_TIMEOUT: Duration = Duration::from_mins(15);

/// The waits of the page: a test's own are short.
#[derive(Debug, Clone, Copy)]
struct Limits {
    read: Duration,
    change: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            read: READ_TIMEOUT,
            change: CHANGE_TIMEOUT,
        }
    }
}

/// A part of the page whose change list opens under its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Toolbox,
    Engine,
}

/// A change that runs now, or nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
enum Pace {
    /// Nothing runs.
    #[default]
    Idle,
    /// It runs, with its fraction when the job reports one.
    Running(Option<f32>),
}

/// The engine, LOOT and build changes under way. They run through the parts source, which reports no progress yet.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Under {
    /// The engine change.
    engine: Pace,
    /// The LOOT rules change.
    loot: Pace,
    /// The change to a kept build: using or removing it.
    build: Pace,
}

/// One change to a part, run before the parts are read again, on a thread of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Change {
    /// Install the engine version that is out.
    Engine(String),
    /// Make the kept build the one that runs.
    UseBuild(String),
    /// Remove a kept build.
    RemoveBuild(String),
    /// Update the LOOT sorting rules.
    Loot,
}

impl Change {
    /// Runs the change through `parts`.
    fn run(&self, parts: &(dyn Parts + Send + Sync)) -> Result<(), String> {
        match self {
            Self::Engine(to) => parts.update_engine(to),
            Self::UseBuild(version) => parts.use_build(version),
            Self::RemoveBuild(version) => parts.remove_build(version),
            Self::Loot => parts.update_loot(),
        }
    }

    /// The pace the page shows while it runs: the engine, the LOOT rules or a build.
    fn pace(&self) -> Under {
        let running = Pace::Running(None);
        match self {
            Self::Engine(_) => Under {
                engine: running,
                ..Under::default()
            },
            Self::Loot => Under {
                loot: running,
                ..Under::default()
            },
            Self::UseBuild(_) | Self::RemoveBuild(_) => Under {
                build: running,
                ..Under::default()
            },
        }
    }

    /// The kept build the change is about, when it is about one.
    fn build(&self) -> Option<&str> {
        match self {
            Self::UseBuild(version) | Self::RemoveBuild(version) => Some(version),
            Self::Engine(_) | Self::Loot => None,
        }
    }
}

/// What a read on a thread of its own answers: the change that ran before it with what it answered, when one ran,
/// and the parts as they read after it.
type Answer = (
    Option<(Change, Result<(), String>)>,
    Result<PartsReport, String>,
);

/// The parts source of the page, as a shared handle (a page is compared and shown, so it is not a bare trait object).
/// It moves to the thread that reads, so it is `Send + Sync` as well.
#[derive(Clone)]
pub struct PartsSource(Arc<dyn Parts + Send + Sync>);

/// The page's parts are read through the `raul` command line in this process: the real source.
impl Default for PartsSource {
    fn default() -> Self {
        // The real page is made at start: note where the install is before any update swaps its files.
        let _ = install_program();
        Self(Arc::new(CliParts::new(InProcessExec::new())))
    }
}

impl PartsSource {
    /// The parts read from `source`.
    pub fn new(source: Arc<dyn Parts + Send + Sync>) -> Self {
        Self(source)
    }

    /// The parts as they read now.
    ///
    /// # Errors
    /// The plain words of why they cannot be read.
    pub fn read(&self) -> Result<PartsReport, String> {
        self.0.read()
    }
}

impl std::fmt::Debug for PartsSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PartsSource")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Version,
    Update,
    Status,
    Download,
    Install,
    Rollback,
}

impl Versions {
    /// The page in `state`, as a fixture shows it.
    pub fn with(state: State) -> Versions {
        Versions {
            state,
            source: PartsSource(Arc::new(Unavailable)),
            ..Versions::default()
        }
    }

    /// The page with `source` for its parts, read now: a fixture shows the same picture every time.
    #[must_use]
    pub fn with_parts(mut self, source: Arc<dyn Parts + Send + Sync>) -> Versions {
        self.source = PartsSource(source);
        self.read_parts();
        self
    }

    /// Reads the parts now, on this thread: what a fixture does, so its picture does not change between two runs.
    /// The window reads them on a thread of its own instead ([`Versions::reread`]), so it keeps drawing.
    fn read_parts(&mut self) {
        self.parts = match self.source.0.read() {
            Ok(report) => Fetch::Ready(report),
            Err(why) => Fetch::Failed(why),
        };
    }

    /// Reads the parts again on a thread of its own, so the window keeps drawing while `raul` runs (UI-RULES K3).
    /// One read runs at a time: a press while one runs is taken when its answer has landed.
    fn reread(&mut self) {
        if self.reading.is_some() {
            return;
        }
        let source = Arc::clone(&self.source.0);
        let (tx, rx) = channel();
        self.reading = Some(rx);
        self.reading_since = Some(Instant::now());
        let _ = std::thread::spawn(move || {
            let _ = tx.send((None, source.read()));
        });
    }

    /// Runs one change to a part, then reads the parts again, on a thread of its own; the page shows it under way
    /// and the change's answer when it lands.
    fn change(&mut self, change: Change) {
        if self.reading.is_some() {
            return;
        }
        let source = Arc::clone(&self.source.0);
        let (tx, rx) = channel();
        self.parts_error = None;
        self.under = change.pace();
        self.changing_build = change.build().map(str::to_owned);
        self.reading = Some(rx);
        self.reading_since = Some(Instant::now());
        let _ = std::thread::spawn(move || {
            let done = change.run(source.as_ref());
            let _ = tx.send((Some((change, done)), source.read()));
        });
    }

    /// Takes the answer of the read that ran on a thread of its own, when it has landed.
    fn take_read(&mut self) {
        let Some(rx) = &self.reading else {
            return;
        };
        let answer = match rx.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => {
                let limit = if self.under == Under::default() {
                    self.limits.read
                } else {
                    self.limits.change
                };
                if self
                    .reading_since
                    .is_none_or(|since| since.elapsed() < limit)
                {
                    return;
                }
                // The wait is over: the thread is left behind and its answer goes nowhere. A press reads again.
                (None, Err(READ_STOPPED.to_owned()))
            }
            // The thread ended without an answer: it stopped unexpectedly, and the parts are read again on a press.
            Err(TryRecvError::Disconnected) => (None, Err(READ_STOPPED.to_owned())),
        };
        self.reading = None;
        self.under = Under::default();
        self.changing_build = None;
        let (change, parts) = answer;
        if let Some((change, done)) = change {
            match done {
                Ok(()) => {
                    self.parts_error = None;
                    // The engine's change list answers what the new version brings.
                    if matches!(change, Change::Engine(_)) {
                        self.open = Some(Part::Engine);
                    }
                }
                Err(why) => self.parts_error = Some(why),
            }
        }
        self.parts = match parts {
            Ok(report) => Fetch::Ready(report),
            Err(why) => Fetch::Failed(why),
        };
    }

    /// Whether the page was away for at least one frame: it is shown again after another page was.
    fn returned(&mut self, frame: u64) -> bool {
        let back = self.last_frame.is_some_and(|last| frame > last + 1);
        self.last_frame = Some(frame);
        back
    }

    /// Reads the parts when they have not been read yet, or reads them again when the page is shown anew after a
    /// read that failed: a failure is not for good, and the person coming back should see the parts.
    fn first_look(&mut self, frame: u64) {
        // Parts not read yet are read at once; the frames are only counted once a read has answered.
        if matches!(self.parts, Fetch::Idle) {
            self.reread();
            return;
        }
        // A read that failed is not for good: the page shown anew after being away reads the parts again.
        if self.returned(frame) && matches!(self.parts, Fetch::Failed(_)) {
            self.reread();
        }
    }

    fn read_version(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &version_command()) {
            Ok(id) => {
                self.pending.add(Job::Version, id);
                self.state.shipped = Fetch::Loading;
            }
            Err(e) => self.state.shipped = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Check for updates: `raul update check` reads the release list and downloads nothing.
    fn check_updates(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &update_command()) {
            Ok(id) => {
                self.pending.add(Job::Update, id);
                self.state.update = Update::Checking;
            }
            Err(e) => {
                self.checked_at = None;
                self.state.update = Update::Failed(e.what.to_owned());
            }
        }
    }

    /// Read what this install can do about updates; local, nothing is fetched.
    fn read_status(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &status_command()) {
            Ok(id) => {
                self.pending.add(Job::Status, id);
                self.state.status = Fetch::Loading;
            }
            Err(e) => self.state.status = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Run one step of applying the Toolbox update and note it as under way.
    fn run_step(&mut self, cx: &mut PageCx<'_>, step: &Step) {
        let (command, job, under_way) = match step {
            Step::Download(v) => (download_command(v), Job::Download, Apply::Downloading),
            Step::Install => (install_update_command(), Job::Install, Apply::Installing),
            Step::Restart => {
                // Starting the Toolbox again is the one step no job runs: it is a program of its own.
                self.restart_error = None;
                match restart(cx.repaint.as_ref()) {
                    Ok(true) => {}
                    Ok(false) => cx.shell.toast(RESTART_STAYS),
                    Err(why) => self.restart_error = Some(why),
                }
                return;
            }
        };
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(job, id);
                self.running = Some(id);
                self.state.apply = under_way;
            }
            Err(e) => self.state.apply = Apply::Failed(e.what.to_owned()),
        }
    }

    fn go_back(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &rollback_command()) {
            Ok(id) => {
                self.pending.add(Job::Rollback, id);
                self.running = Some(id);
                self.state.apply = Apply::RollingBack;
            }
            Err(e) => self.state.apply = Apply::Failed(e.what.to_owned()),
        }
    }

    /// Reads what a finished step answered: its version, or the one line that says why it did not work.
    fn take_step(result: &Result<Output, String>, key: &str) -> Result<String, String> {
        match result {
            Ok(out) if out.code == Some(0) => {
                parse_applied(&out.stdout, key).map_err(|_| APPLY_FAILED.detail.to_owned())
            }
            Ok(out) => Err(failure_of(out)),
            Err(why) => Err(why.clone()),
        }
    }

    /// Reads what the update check answered, or why there is none. The time of a check that answered is kept for the
    /// header; a check that failed stamps nothing and drops the time of an earlier one, so the header never shows an
    /// old check's age beside a failure.
    fn take_update(&mut self, result: &Result<Output, String>) {
        self.checked_at = None;
        self.state.update = match result {
            Ok(out) => match update_answer(out) {
                Ok((running, newer)) => {
                    self.checked_at = Some(Instant::now());
                    Update::Checked {
                        raul: running.raul,
                        newer,
                    }
                }
                Err(why) => Update::Failed(why),
            },
            Err(why) => Update::Failed(why.clone()),
        };
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            if matches!(job, Job::Download | Job::Install | Job::Rollback) {
                // The change has answered: nothing runs any more, so the pace is idle again (else the footer keeps Cancel).
                self.running = None;
                self.toolbox = Pace::Idle;
            }
            match job {
                Job::Version => {
                    self.state.shipped = match &result {
                        Ok(out) => parse_version(&out.stdout)
                            .map_or_else(|_| Fetch::Failed(failure_of(out)), Fetch::Ready),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                }
                Job::Update => self.take_update(&result),
                Job::Status => {
                    self.state.status = match &result {
                        Ok(out) if out.code == Some(0) => parse_status(&out.stdout)
                            .map_or_else(|_| Fetch::Failed(failure_of(out)), Fetch::Ready),
                        Ok(out) => Fetch::Failed(failure_of(out)),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                    self.state.settle_from_status();
                }
                Job::Download => {
                    self.state.apply = match Self::take_step(&result, "staged") {
                        Ok(v) => Apply::Ready(v),
                        Err(why) => Apply::Failed(why),
                    };
                    // Update all carries on to the install once the download is checked, without a press.
                    if matches!(self.state.apply, Apply::Ready(_)) {
                        self.run_step(cx, &Step::Install);
                    }
                }
                Job::Install => {
                    self.state.apply = match Self::take_step(&result, "installed") {
                        Ok(v) => Apply::Installed(v),
                        Err(why) => Apply::Failed(why),
                    };
                    self.open = Some(Part::Toolbox);
                    self.read_status(cx);
                }
                Job::Rollback => {
                    self.state.apply = match Self::take_step(&result, "back_to") {
                        Ok(v) => Apply::WentBack(v),
                        Err(why) => Apply::Failed(why),
                    };
                    self.read_status(cx);
                }
            }
        }
    }
}

impl Page for Versions {
    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        if *task == Task::CheckForUpdates && self.state.can_check_updates() && !self.state.busy() {
            self.check_updates(cx);
            return true;
        }
        false
    }

    fn view(&self) -> View {
        View::Page(PageId::Versions)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_VERSIONS
    }

    /// The status bar's line: what runs now, with its percentage when the job reports one; otherwise "Ready".
    fn state_line(&self) -> String {
        if self.toolbox_busy() {
            return match self.toolbox_fraction() {
                Some(f) => percent_line(STATE_UPDATING, f),
                None => STATE_UPDATING.to_owned(),
            };
        }
        if self.state.update == Update::Checking {
            return STATE_CHECKING.trim_end_matches('…').to_owned();
        }
        if let Pace::Running(f) = self.under.engine {
            return f.map_or_else(
                || STATE_ENGINE.to_owned(),
                |f| percent_line(STATE_ENGINE, f),
            );
        }
        if let Pace::Running(f) = self.under.loot {
            return f.map_or_else(|| STATE_LOOT.to_owned(), |f| percent_line(STATE_LOOT, f));
        }
        STATE_READY.to_owned()
    }

    /// The header's words: the status with its colour, then how long ago the check was (`.phdr` sub line).
    fn state_parts(&self) -> Vec<SubPart<'_>> {
        self.header
            .iter()
            .map(|(text, tone)| SubPart { text, tone: *tone })
            .collect()
    }

    fn background(&mut self, _cx: &mut PageCx<'_>) {
        self.header = self.header_words();
    }

    fn state_tone(&self) -> Option<widgets::Tone> {
        if self.toolbox_busy() || self.state.update == Update::Checking {
            return Some(widgets::Tone::Accent);
        }
        match self.state.update {
            Update::Checked { newer: Some(_), .. } if self.installed() => Some(widgets::Tone::Ok),
            Update::Checked { newer: Some(_), .. } => Some(widgets::Tone::Info),
            Update::Checked { newer: None, .. } => Some(widgets::Tone::Ok),
            _ => None,
        }
    }

    fn attention(&self) -> Option<Attention> {
        None
    }

    fn nav_facts(&self) -> super::NavFacts {
        super::NavFacts {
            update_available: !self.installed()
                && matches!(self.state.update, Update::Checked { newer: Some(_), .. }),
            ..super::NavFacts::default()
        }
    }

    /// The footer: Cancel while the Toolbox change runs; otherwise Check again, and Update all when an update is out.
    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.toolbox_busy() {
            let cancel = widgets::button_icon(ui, ButtonKind::Ghost, None, msg::CANCEL).clicked();
            if cancel && let Some(id) = self.running {
                let _ = cx.jobs.cancel(id);
            }
            return;
        }
        if self.state.update == Update::Checking {
            return;
        }
        // Right to left: the primary action is rightmost, Check again sits left of it.
        if let Some((label, _)) = self.primary() {
            // While a part is read or changed the engine update cannot start: the button waits, rather than take a
            // press and drop it.
            let ready = self.reading.is_none() || !self.engine_due();
            let clicked = ui
                .add_enabled_ui(ready, |ui| {
                    widgets::button_icon(ui, ButtonKind::Primary, Some(Icon::Dl), &label)
                })
                .inner
                .clicked();
            if clicked {
                self.do_primary(cx);
            }
        }
        let idle = self.state.can_check_updates();
        let again = ui
            .add_enabled_ui(idle, |ui| {
                widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Refresh), CHECK_AGAIN)
            })
            .inner
            .clicked();
        if again {
            self.check_updates(cx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The version never changes while the window is open: it is read when the page first opens.
        if !self.loaded {
            self.loaded = true;
            if matches!(self.state.shipped, Fetch::Idle) {
                self.read_version(cx);
            }
            if matches!(self.state.status, Fetch::Idle) {
                self.read_status(cx);
            }
        }
        self.take_answers(cx);
        if let Some(id) = self.running {
            self.toolbox = match cx.jobs.table().get(id) {
                Some(view) => Pace::Running(
                    view.total
                        .filter(|t| *t > 0)
                        .map(|t| fraction_of(view.done, t)),
                ),
                None => Pace::Idle,
            };
        }
        // The parts are read on a thread of its own, so the window keeps drawing while `raul` runs: at the first
        // look, and again when the page is shown anew after a read that failed, which is not for good.
        self.first_look(ui.ctx().cumulative_frame_nr());
        self.take_read();
        if self.reading.is_some()
            && let Some(ctx) = &cx.repaint
        {
            // A read that lands has to be seen: nothing else asks for the frame.
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        if self.state.update == Update::Failed(WAITING.what.to_owned()) {
            // The check cannot run from this window yet; it is not tried again on every frame.
            self.state.update = Update::Idle;
        }
        self.status_card(ui, cx);
        self.toolbox_card(ui, cx);
        self.parts_cards(ui, cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Versions {
    /// Whether the newer release is installed already: it needs a restart, and is no longer out.
    fn installed(&self) -> bool {
        matches!(self.state.apply, Apply::Installed(_))
    }

    /// Whether the Toolbox change runs now, from the apply state or from its job.
    fn toolbox_busy(&self) -> bool {
        self.state.busy() || matches!(self.toolbox, Pace::Running(_))
    }

    /// The Toolbox change's fraction, when its job reports one.
    fn toolbox_fraction(&self) -> Option<f32> {
        match self.toolbox {
            Pace::Running(f) => f,
            Pace::Idle => None,
        }
    }

    /// The Toolbox update is out and not installed yet.
    fn toolbox_due(&self) -> bool {
        self.state.newer().is_some() && !self.installed()
    }

    /// The engine update is out and nothing runs for it.
    fn engine_due(&self) -> bool {
        self.engine_line().is_some_and(|e| e.update_to.is_some()) && self.under.engine == Pace::Idle
    }

    /// The header: the status, then how long ago the check was (nothing while it runs).
    fn header_words(&self) -> Vec<(String, Option<Tone>)> {
        let (status, tone) = if self.state.update == Update::Checking {
            (STATE_CHECKING, Some(Tone::Accent))
        } else if self.toolbox_busy() {
            (STATE_UPDATING, Some(Tone::Accent))
        } else {
            match &self.state.update {
                Update::Checked { newer: Some(_), .. } if self.installed() => {
                    (STATE_NEWEST, Some(Tone::Ok))
                }
                Update::Checked { newer: Some(_), .. } => (STATE_NEWER, Some(Tone::Info)),
                Update::Checked { newer: None, .. } => (STATE_NEWEST, Some(Tone::Ok)),
                // This build cannot run the check at all: that is not a check that failed.
                Update::Failed(why) if why == WAITING.what => (STATE_IDLE, None),
                Update::Failed(_) => (STATE_FAILED, Some(Tone::Warn)),
                Update::Idle | Update::Checking => (STATE_IDLE, None),
            }
        };
        let mut words = vec![(status.to_owned(), tone)];
        if self.state.update != Update::Checking
            && let Some(since) = self.checked_at
        {
            words.push((checked_words(since.elapsed()), None));
        }
        words
    }

    /// Runs what the primary button does now: the Toolbox step and the engine update, both, as the demo's Update all.
    /// A restart waits until nothing else is due.
    fn do_primary(&mut self, cx: &mut PageCx<'_>) {
        match self.state.next_step() {
            Some(Step::Restart) if self.engine_due() => {}
            Some(step) => self.run_step(cx, &step),
            None => {}
        }
        if self.engine_due() {
            self.update_engine_now();
        }
    }

    /// The Toolbox's own row button: the update of the Toolbox alone.
    fn run_toolbox(&mut self, cx: &mut PageCx<'_>) {
        if let Some(step) = self.state.next_step() {
            self.run_step(cx, &step);
        }
    }

    /// Installs the engine update through the parts source, on a thread of its own; it takes effect at the next
    /// start of the game.
    fn update_engine_now(&mut self) {
        let Fetch::Ready(report) = &self.parts else {
            return;
        };
        let Some(to) = report.engine.update_to.clone() else {
            return;
        };
        self.change(Change::Engine(to));
    }

    /// The primary button now: its label and the step a press runs, when it runs one. None when nothing is due, and
    /// while a press would do nothing yet: the Toolbox's status is still on its way.
    fn primary(&self) -> Option<(String, Option<Step>)> {
        // An install that cannot update itself offers no step: the reason says where updates come from.
        if self.state.not_updatable().is_some() {
            return None;
        }
        // Nothing is due while the engine update runs: its job holds the button back.
        if matches!(self.under.engine, Pace::Running(_)) {
            return None;
        }
        let failed = matches!(self.state.apply, Apply::Failed(_));
        let step = self.state.next_step();
        match step {
            Some(Step::Install) => return Some((INSTALL.to_owned(), step)),
            Some(Step::Restart) if !self.engine_due() => return Some((RESTART.to_owned(), step)),
            _ => {}
        }
        if step.is_none() && !self.engine_due() {
            // The checks found a release, but what to do about it is not read yet: a press would run nothing.
            return None;
        }
        if self.toolbox_due() || self.engine_due() {
            let label = if failed { TRY_AGAIN } else { UPDATE_ALL };
            return Some((label.to_owned(), step));
        }
        None
    }

    /// The banners at the top, in the demo's order: what runs, what is out, and what has been installed.
    fn status_card(&self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if self.state.update == Update::Checking {
            banner(
                ui,
                &t,
                Mark::Working,
                TITLE_CHECKING,
                None,
                Some(None),
                |_| (),
            );
        }
        self.apply_card(ui, &t);
        if let Pace::Running(f) = self.under.engine {
            self.engine_banner(ui, &t, f);
        }
        if let Some(reason) = self.state.not_updatable() {
            banner(
                ui,
                &t,
                Mark::Info,
                TITLE_NOT_HERE,
                Some(reason),
                None,
                |_| (),
            );
        }
        match &self.state.update {
            Update::Idle | Update::Checking | Update::Checked { .. } => {}
            Update::Failed(why) if why == WAITING.what => {
                widgets::card(ui, |ui| card_note(ui, &t, WAITING_NOTE));
            }
            Update::Failed(why) => {
                widgets::card(ui, |ui| error_block(ui, &t, &UPDATE_FAILED, Some(why)));
            }
        }
        if let Some(why) = &self.restart_error {
            // The press was taken and the Toolbox did not start: the window stays, and says why (G4).
            widgets::card(ui, |ui| error_block(ui, &t, &RESTART_FAILED, Some(why)));
        }
        if let Some(line) = self.available_line()
            && !self.toolbox_busy()
        {
            banner(
                ui,
                &t,
                Mark::Info,
                TITLE_AVAILABLE,
                Some(&line),
                None,
                |_| (),
            );
        }
        if let Apply::Installed(v) = &self.state.apply {
            let previous = match &self.state.status {
                Fetch::Ready(s) => s.previous.clone(),
                _ => None,
            };
            let sub = match previous {
                Some(p) => INSTALLED.replace("{previous}", &p),
                None => INSTALLED_NOW.to_owned(),
            };
            let title = TITLE_UPDATED.replace("{version}", v);
            banner(ui, &t, Mark::Ok, &title, Some(&sub), None, |_| ());
        }
    }

    /// What is out and waits for a press: "Raul's Toolbox 0.6.0 and engine 0.25.0 are ready".
    fn available_line(&self) -> Option<String> {
        let mut parts = Vec::new();
        if let Some(r) = self
            .state
            .newer()
            .filter(|_| self.toolbox_due() && !self.toolbox_busy())
        {
            parts.push(AVAILABLE_TOOLBOX.replace("{version}", &r.version));
        }
        if let Some(e) = self
            .engine_line()
            .and_then(|e| e.update_to)
            .filter(|_| self.engine_due())
        {
            parts.push(AVAILABLE_ENGINE.replace("{version}", &e));
        }
        let what = match parts.as_slice() {
            [one] => one.clone(),
            [first, second] => AVAILABLE_AND
                .replace("{first}", first)
                .replace("{second}", second),
            _ => return None,
        };
        let verb = if parts.len() > 1 {
            AVAILABLE_MANY
        } else {
            AVAILABLE_ONE
        };
        Some(verb.replace("{what}", &what))
    }

    /// The banner while the engine update runs: its fraction when known, and the game keeps running until the next start.
    fn engine_banner(&self, ui: &mut egui::Ui, t: &Tokens, fraction: Option<f32>) {
        let to = self
            .engine_line()
            .and_then(|e| e.update_to)
            .unwrap_or_default();
        let current = self.engine_line().map_or_else(String::new, |e| e.version);
        let (title, progress) = match fraction {
            Some(f) => (
                ENGINE_UPDATING_PERCENT
                    .replace("{version}", &to)
                    .replace("{p}", &percent(f)),
                Some(Some(f)),
            ),
            None => (ENGINE_UPDATING.replace("{version}", &to), Some(None)),
        };
        let sub = ENGINE_KEEPS
            .replace("{stage}", stage_of(fraction))
            .replace("{current}", &current);
        banner(ui, t, Mark::Working, &title, Some(&sub), progress, |_| ());
    }

    /// The banner for a step that runs or ended: the download, the install, the way back.
    fn apply_card(&self, ui: &mut egui::Ui, t: &Tokens) {
        let newer = self
            .state
            .newer()
            .map_or(String::new(), |r| r.version.clone());
        let fraction = self.toolbox_fraction();
        match self.state.apply.clone() {
            Apply::Idle | Apply::Installed(_) => {}
            Apply::Downloading | Apply::Installing => {
                let (title, sub) = match fraction {
                    Some(f) => (
                        UPDATING_TO_PERCENT
                            .replace("{version}", &newer)
                            .replace("{p}", &percent(f)),
                        stage_of(fraction).to_owned(),
                    ),
                    None if matches!(self.state.apply, Apply::Downloading) => (
                        UPDATING_TO.replace("{version}", &newer),
                        SUB_DOWNLOADING.to_owned(),
                    ),
                    None => (
                        UPDATING_TO.replace("{version}", &newer),
                        SUB_INSTALLING.to_owned(),
                    ),
                };
                banner(
                    ui,
                    t,
                    Mark::Working,
                    &title,
                    Some(&sub),
                    Some(fraction),
                    |_| (),
                );
            }
            Apply::RollingBack => {
                banner(ui, t, Mark::Working, ROLLING_BACK, None, Some(None), |_| ());
            }
            Apply::Ready(v) => {
                let sub = DOWNLOADED.replace("{version}", &v);
                banner(ui, t, Mark::Ok, TITLE_READY, Some(&sub), None, |_| ());
            }
            Apply::WentBack(v) => {
                let sub = WENT_BACK.replace("{version}", &v);
                banner(ui, t, Mark::Ok, TITLE_WENT_BACK, Some(&sub), None, |_| ());
            }
            Apply::Failed(why) => {
                widgets::card(ui, |ui| error_block(ui, t, &APPLY_FAILED, Some(&why)));
            }
        }
    }

    /// The Toolbox's version and its update, the change list when it is open, the engine under the Toolbox, and the
    /// way back. The parts that ship inside the Toolbox update with it, so none is listed.
    fn toolbox_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let version = self.state.raul().map(toolbox_shown);
        let newer = self
            .state
            .newer()
            .filter(|_| !self.installed())
            .map(|r| r.version.clone());
        let previous = self.state.go_back_to().map(str::to_owned);
        let busy = self.toolbox_busy();
        let engine = self.engine_line();
        let notes = match &self.parts {
            Fetch::Ready(r) => r.notes.clone(),
            _ => Vec::new(),
        };
        let open = self.open == Some(Part::Toolbox);
        let engine_open = self.open == Some(Part::Engine);
        let parts_error = self.parts_error.clone();
        let idle = self.reading.is_none();
        let mut toggle = [false, false];
        let mut update = false;
        let mut back = false;
        let mut engine_update: Option<String> = None;
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_TOOLBOX);
            let toolbox_open = open && !notes.is_empty();
            let row = widgets::fold_row(
                ui,
                TOOLBOX_LABEL,
                toolbox_open,
                |ui| {
                    part_header(ui, &t, Icon::App, TOOLBOX_LABEL, ROLE_TOOLBOX, |ui| {
                        let pressed = toolbox_trailing(
                            ui,
                            &t,
                            open,
                            version.as_ref(),
                            newer.as_ref(),
                            previous.as_ref(),
                            busy,
                        );
                        back = pressed.0;
                        update = pressed.1;
                    });
                },
                |ui| indented(ui, |ui| whats_new(ui, &t, &notes)),
            );
            if row.clicked() && !notes.is_empty() {
                toggle[0] = true;
            }
            if let Some(e) = &engine {
                let (press, clicked) = engine_row(ui, &t, e, busy, idle, engine_open);
                engine_update = press;
                toggle[1] = clicked;
            }
            if let Some(why) = &parts_error {
                error_block(ui, &t, &PARTS_FAILED, Some(why));
            }
            if version.is_none() {
                match &self.state.shipped {
                    Fetch::Failed(why) if why == WAITING.what => card_note(ui, &t, WAITING_NOTE),
                    Fetch::Failed(why) => error_block(ui, &t, &VERSION_UNREADABLE, Some(why)),
                    Fetch::Idle | Fetch::Loading => {
                        waiting(ui, &t, UPDATE_READING, &version_command());
                    }
                    Fetch::Ready(_) => {}
                }
            }
        });
        if toggle[0] {
            self.open = toggled(self.open, Part::Toolbox);
        }
        if toggle[1] {
            self.open = toggled(self.open, Part::Engine);
        }
        if update {
            self.run_toolbox(cx);
        }
        if back {
            self.go_back(cx);
        }
        if engine_update.is_some() {
            self.update_engine_now();
        }
    }

    /// The engine row's data, when it needs a line: an update is out, or the engine cannot be read in this build.
    fn engine_line(&self) -> Option<EngineLine> {
        match &self.parts {
            Fetch::Ready(r) => Some(EngineLine {
                version: r.engine.version.clone(),
                update_to: r.engine.update_to.clone(),
                dev_build: r.engine.dev_build,
                built_from_source: r.engine.built_from_source,
                unavailable: false,
                notes: r.engine.notes.clone(),
            }),
            Fetch::Failed(_) => Some(EngineLine {
                version: String::new(),
                update_to: None,
                dev_build: false,
                built_from_source: false,
                unavailable: true,
                notes: Vec::new(),
            }),
            _ => None,
        }
    }

    /// The engine builds and the LOOT sorting rules, each a card of its own. Either shows the reason it cannot be
    /// read when the parts could not be read, and a press reads them again.
    #[allow(clippy::too_many_lines)]
    fn parts_cards(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let report = match self.parts.clone() {
            Fetch::Ready(report) => Some(report),
            _ => None,
        };
        let mut use_build: Option<String> = None;
        let mut remove_build: Option<String> = None;
        let failed = match &self.parts {
            Fetch::Failed(why) => Some(without_command_hints(why)),
            _ => None,
        };
        // A press while a part is read or changed could start nothing: the buttons wait for the answer.
        let idle = self.reading.is_none();
        let Some(report) = report else {
            let mut retry = false;
            if let Some(why) = failed {
                // The read did not happen: the row says why in its own words, and a press tries it again.
                widgets::card(ui, |ui| {
                    widgets::section_header(ui, SECTION_LOOT);
                    Row {
                        title: LOOT_ROW,
                        sub: None,
                        selected: false,
                    }
                    .show(ui, |ui| {
                        if !idle {
                            ui.disable();
                        }
                        retry = widgets::small_button_icon(
                            ui,
                            ButtonKind::Secondary,
                            Some(Icon::Refresh),
                            TRY_AGAIN,
                        )
                        .clicked();
                    });
                    // A label rather than the row's painted sub line, so the reason wraps and is read out.
                    note(ui, &t, &why);
                });
            } else {
                // The read is on its way: the builds and the rules show when it lands.
                waiting(ui, &t, READING_PARTS, &version_command());
            }
            if retry {
                self.reread();
            }
            return;
        };
        let builds_open = self.builds_open;
        let changing = self
            .changing_build
            .clone()
            .filter(|_| self.under.build != Pace::Idle);
        let mut toggle_builds = false;
        widgets::card(ui, |ui| {
            let count = report.builds.len().to_string();
            if section_with(ui, SECTION_BUILDS, Some(builds_open), &count).clicked() {
                toggle_builds = true;
            }
            if builds_open {
                for build in &report.builds {
                    Row {
                        title: &format!("{ENGINE_LABEL} {build}"),
                        sub: None,
                        selected: false,
                    }
                    .show_part(ui, Icon::Bolt, |ui| {
                        if *build == report.engine.version {
                            widgets::status_text(ui, Tone::Ok, IN_USE);
                            return;
                        }
                        if changing.as_ref() == Some(build) {
                            job_bar_cell(ui, ("engine-change", build), None);
                        }
                        if !idle {
                            ui.disable();
                        }
                        if widgets::small_button(ui, ButtonKind::Quiet, REMOVE_BUILD).clicked() {
                            remove_build = Some(build.clone());
                        }
                        if widgets::small_button(ui, ButtonKind::Secondary, USE_BUILD).clicked() {
                            use_build = Some(build.clone());
                        }
                    });
                }
                card_note(ui, &t, BUILDS_NOTE);
            }
        });
        let mut update_loot = false;
        let loot = self.under.loot;
        widgets::card(ui, |ui| {
            let updated = match report.loot.updated_days_ago {
                _ if loot != Pace::Idle => LOOT_UPDATING.to_owned(),
                None => LOOT_NEVER.to_owned(),
                Some(1) => LOOT_UPDATED_ONE.to_owned(),
                Some(days) => LOOT_UPDATED.replace("{days}", &days.to_string()),
            };
            section_with(ui, SECTION_LOOT, None, &updated);
            let sub = if report.loot.new_messages > 0 {
                LOOT_MESSAGES.replace("{n}", &report.loot.new_messages.to_string())
            } else {
                LOOT_USED.to_owned()
            };
            Row {
                title: LOOT_ROW,
                sub: Some(&sub),
                selected: false,
            }
            .show(ui, |ui| match loot {
                Pace::Running(f) => {
                    job_bar_cell(ui, "loot", f);
                }
                Pace::Idle => {
                    if !idle {
                        ui.disable();
                    }
                    update_loot = widgets::small_button_icon(
                        ui,
                        ButtonKind::Ghost,
                        Some(Icon::Refresh),
                        UPDATE_LOOT,
                    )
                    .clicked();
                }
            });
        });
        if toggle_builds {
            self.builds_open = !self.builds_open;
        }
        if let Some(version) = remove_build {
            self.change(Change::RemoveBuild(version));
        }
        if let Some(version) = use_build {
            self.change(Change::UseBuild(version));
        }
        if update_loot {
            self.change(Change::Loot);
        }
    }
}

/// The Toolbox row's trailing content, laid out right to left: the chevron, the version, the way back, then the
/// update. Returns whether the way back and the update were pressed.
fn toolbox_trailing(
    ui: &mut egui::Ui,
    t: &Tokens,
    open: bool,
    version: Option<&String>,
    newer: Option<&String>,
    previous: Option<&String>,
    busy: bool,
) -> (bool, bool) {
    let (mut back, mut update) = (false, false);
    // Right to left: the chevron, the version, the way back, then the update.
    let chev = if open { Icon::Chevd } else { Icon::Chev };
    icons::show(ui, chev, 16.0, t.muted.color());
    match (&version, &newer) {
        (Some(v), Some(n)) => {
            let line = format!("{v} → {n}");
            crate::widgets::copyable(ui, RichText::new(line).monospace().color(t.muted.color()));
        }
        (Some(v), None) => {
            crate::widgets::copyable(
                ui,
                RichText::new(v.as_str()).monospace().color(t.muted.color()),
            );
        }
        (None, Some(n)) => {
            crate::widgets::copyable(
                ui,
                RichText::new(n.as_str()).monospace().color(t.muted.color()),
            );
        }
        (None, None) => {}
    }
    if let Some(p) = &previous
        && !busy
    {
        let label = GO_BACK.replace("{version}", p);
        back = widgets::small_button(ui, ButtonKind::Quiet, &label).clicked();
    }
    if let Some(n) = &newer
        && !busy
    {
        let label = UPDATE_TO.replace("{version}", n);
        update =
            widgets::small_button_icon(ui, ButtonKind::Secondary, Some(Icon::Dl), &label).clicked();
    }
    (back, update)
}

/// The part whose list is open after a press on `part`'s row: it opens, or closes when it is open already.
fn toggled(open: Option<Part>, part: Part) -> Option<Part> {
    if open == Some(part) { None } else { Some(part) }
}

/// Content indented under a part's row, by the width of its icon.
fn indented(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.add_space(34.0);
        ui.vertical(|ui| add(ui));
    });
}

/// A fraction as the words show it: "41 %".
fn percent(f: f32) -> String {
    format!("{} %", whole_percent(f))
}

/// A fraction in 0..=1 as a whole percent; anything outside is clamped first.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole_percent(f: f32) -> u32 {
    (f.clamp(0.0, 1.0) * 100.0).round() as u32
}

/// How far a job is, from its done and total counts, clamped to 0..=1.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn fraction_of(done: u64, total: u64) -> f32 {
    (done.min(total) as f64 / total as f64) as f32
}

/// `what · 41 %`.
fn percent_line(what: &str, f: f32) -> String {
    STATE_PERCENT
        .replace("{what}", what)
        .replace("{p}", &whole_percent(f).to_string())
}

/// The stage of a change from its fraction, as the demo's four steps: downloading, checking, installing, restarting.
fn stage_of(fraction: Option<f32>) -> &'static str {
    let step = fraction.map_or(0, |f| match f {
        f if f < 0.25 => 0,
        f if f < 0.5 => 1,
        f if f < 0.75 => 2,
        _ => 3,
    });
    match step {
        0 => STAGE_DOWNLOADING,
        1 => STAGE_CHECKING,
        2 => STAGE_INSTALLING,
        _ => STAGE_RESTARTING,
    }
}

/// How long ago the check was, in the words of the header.
fn checked_words(since: Duration) -> String {
    let minutes = since.as_secs() / 60;
    match minutes {
        0 => CHECKED_NOW.to_owned(),
        1..=59 => CHECKED_MINUTES.replace("{n}", &minutes.to_string()),
        _ => CHECKED_HOURS.replace("{n}", &(minutes / 60).to_string()),
    }
}

/// Muted words at the right end of the section header `header` titled `title`, before its fold button when it has
/// one (`fold`). They are laid out in the room the title and the button leave, and cut short in it rather than drawn
/// over either. A label, not paint, so they are read out like any other words.
fn section_words(
    ui: &mut egui::Ui,
    header: egui::Rect,
    title: &str,
    fold: bool,
    words: &str,
    font: egui::FontId,
) {
    use crate::widgets::sizes;
    let title_font = egui::FontId::new(
        sizes::SECTION_TITLE_SIZE,
        egui::FontFamily::Name(crate::theme::SEMIBOLD.into()),
    );
    let title_width = ui
        .painter()
        .layout_no_wrap(title.to_uppercase(), title_font, egui::Color32::PLACEHOLDER)
        .size()
        .x;
    let left = header.left()
        + sizes::SECTION_PADDING_LEFT
        + sizes::SECTION_BAR_WIDTH
        + sizes::SECTION_BAR_GAP
        + title_width
        + sizes::SECTION_BAR_GAP;
    let end = if fold {
        sizes::SECTION_PADDING + sizes::FOLD_SIZE + 12.0
    } else {
        2.0 * sizes::SECTION_PADDING
    };
    let room = egui::Rect::from_min_max(
        egui::pos2(left, header.top()),
        egui::pos2((header.right() - end).max(left), header.bottom()),
    );
    let color = crate::theme::display(ui.ctx()).tokens().muted.color();
    // A child that takes no room of its own: the header has allocated it already.
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    )
    .add(
        egui::Label::new(RichText::new(words).font(font).color(color))
            .truncate()
            .selectable(false),
    );
}

/// A section header with words at its right end, before its fold button when it has one.
fn section_with(
    ui: &mut egui::Ui,
    title: &str,
    open: Option<bool>,
    trailing: &str,
) -> egui::Response {
    let response = widgets::section_header_open(ui, title, open);
    let font = egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE);
    section_words(ui, response.rect, title, open.is_some(), trailing, font);
    response
}

/// A part's header: its icon, title and role at the left, and what the part says at the right end, laid out right
/// to left so the first thing added sits at the far right.
fn part_header(
    ui: &mut egui::Ui,
    t: &Tokens,
    icon: Icon,
    title: &str,
    role: &str,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    icons::show(ui, icon, 20.0, t.muted.color());
    ui.add_space(14.0);
    ui.label(RichText::new(title).color(t.text.color()));
    ui.label(RichText::new(role).color(t.muted.color()));
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
}

/// The engine row: its version and the update out for it, with the press that installs it, which waits unless the
/// parts are `idle`. Returns the press and whether the row was clicked (its list opens).
fn engine_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    e: &EngineLine,
    busy: bool,
    idle: bool,
    open: bool,
) -> (Option<String>, bool) {
    let mut engine_update = None;
    let clicked = widgets::fold_row(
        ui,
        ENGINE_LABEL,
        open && !e.unavailable,
        |ui| {
            part_header(ui, t, Icon::Bolt, ENGINE_LABEL, ROLE_ENGINE, |ui| {
                let chev = if open { Icon::Chevd } else { Icon::Chev };
                icons::show(ui, chev, 16.0, t.muted.color());
                if e.unavailable {
                    ui.label(RichText::new(ENGINE_UNAVAILABLE).color(t.muted.color()));
                    return;
                }
                let up = e.update_to.clone().unwrap_or_default();
                let line = if up.is_empty() {
                    engine_shown(&e.version, e.built_from_source)
                } else {
                    format!("{} → {up}", e.version)
                };
                crate::widgets::copyable(
                    ui,
                    RichText::new(line).monospace().color(t.muted.color()),
                );
                if !busy && !up.is_empty() {
                    let label = UPDATE_TO.replace("{version}", &up);
                    let pressed = ui
                        .add_enabled_ui(idle, |ui| {
                            widgets::small_button_icon(
                                ui,
                                ButtonKind::Secondary,
                                Some(Icon::Dl),
                                &label,
                            )
                        })
                        .inner
                        .clicked();
                    if pressed {
                        engine_update = Some(up.clone());
                    }
                }
                if e.dev_build {
                    widgets::tag(ui, Tone::Warn, DEV_BUILD);
                }
            });
        },
        |ui| {
            indented(ui, |ui| {
                if let Some(up) = &e.update_to {
                    ui.horizontal(|ui| {
                        crate::widgets::copyable(
                            ui,
                            RichText::new(up).monospace().strong().color(t.text.color()),
                        );
                        widgets::tag(ui, Tone::Info, IN_ENGINE_UPDATE);
                    });
                }
                note_lines(ui, t, &e.notes);
            });
        },
    )
    .clicked();
    (engine_update, clicked && !e.unavailable)
}

/// How the engine's version shows: "0.24.0 (built from source)" in a development build, the version otherwise
/// (ADR-0026, decision 6).
fn engine_shown(version: &str, built_from_source: bool) -> String {
    raul_core::build_info::engine_label_for(version, built_from_source)
}

/// How the Toolbox's own version shows: a development build says so, with its commit, instead of a bare `0.0.0`.
fn toolbox_shown(version: &str) -> String {
    raul_core::build_info::label_for(version, is_development(), raul_core::build_info::commit())
}

/// Whether this program is a development build. The tests of this page stand for a release build unless one says
/// otherwise, because the test program itself is built from the source tree.
#[cfg(not(test))]
fn is_development() -> bool {
    raul_core::build_info::development()
}

#[cfg(test)]
thread_local! {
    static DEVELOPMENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn is_development() -> bool {
    DEVELOPMENT.with(std::cell::Cell::get)
}

/// The engine row's data.
struct EngineLine {
    version: String,
    update_to: Option<String>,
    dev_build: bool,
    /// The engine that runs is the one built from source with a development build.
    built_from_source: bool,
    unavailable: bool,
    notes: Vec<raul_ui_service::parts::NoteLine>,
}

/// The Toolbox's change list: each release with its version, date and chip, then its lines as features and fixes.
fn whats_new(ui: &mut egui::Ui, t: &Tokens, notes: &[raul_ui_service::parts::ReleaseNote]) {
    ui.add_space(4.0);
    ui.label(RichText::new(WHATS_NEW).color(t.muted.color()));
    for n in notes {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&n.version)
                    .monospace()
                    .strong()
                    .color(t.text.color()),
            );
            ui.label(RichText::new(&n.date).color(t.muted.color()));
            if n.with_update {
                widgets::tag(ui, Tone::Info, WITH_UPDATE);
            } else if n.installed {
                widgets::tag(ui, Tone::Ok, INSTALLED_TAG);
            }
        });
        note_lines(ui, t, &n.lines);
    }
}

/// The lines of a change list, each with its tag: a feature in accent, a fix in neutral.
fn note_lines(ui: &mut egui::Ui, t: &Tokens, lines: &[raul_ui_service::parts::NoteLine]) {
    for line in lines {
        ui.horizontal(|ui| {
            if line.feature {
                widgets::tag(ui, Tone::Accent, TAG_FEATURE);
            } else {
                widgets::tag(ui, Tone::Neutral, TAG_FIX);
            }
            ui.add(egui::Label::new(RichText::new(&line.text).color(t.text.color())).wrap());
        });
    }
}

/// A status card (`.banner`): a round mark, a semibold title with a muted line under it, an optional progress bar
/// and content at the right end. `progress` is None for no bar, `Some(None)` for a bar that moves, and a fraction
/// for a bar that shows how far it has come. The words keep the left of the banner, up to what `trailing` took at
/// the right end, so nothing is drawn over them.
#[allow(clippy::option_option)]
fn banner(
    ui: &mut egui::Ui,
    t: &Tokens,
    mark: Mark,
    title: &str,
    sub: Option<&str>,
    progress: Option<Option<f32>>,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    /// The gap between the parts of a banner.
    const GAP: f32 = 14.0;
    widgets::card(ui, |ui| {
        let mut full = ui.available_rect_before_wrap();
        full.max.y = full.min.y + 40.0;
        // The right end is drawn first, so its width is known when the words are laid out. It is a child of its own
        // that takes no room: a centred layout inside the row would make the banner far taller than its words and
        // push the cards under it out of the window.
        let mut right = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(full)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        trailing(&mut right);
        let taken = match right.min_rect().width() {
            w if w > 0.0 => w + GAP,
            _ => 0.0,
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            crate::blocks::tile(ui, t, mark);
            ui.vertical(|ui| {
                let width = (ui.available_width() - taken).max(0.0);
                ui.set_max_width(width);
                if progress.is_some() {
                    ui.set_width(width);
                }
                ui.add(
                    egui::Label::new(RichText::new(title).strong().color(t.text.color())).wrap(),
                );
                if let Some(sub) = sub {
                    note(ui, t, sub);
                }
                if let Some(fraction) = progress {
                    ui.add_space(6.0);
                    widgets::job_progress_timed(ui, title, fraction, "", None);
                }
            });
        });
    });
}

/// The install's own path to start again, taken from the install layout the first time it is asked, which is when the page
/// is made, before any swap: after one, `current_exe` can name the previous version (it follows the renamed file on Linux).
fn install_program() -> Option<std::path::PathBuf> {
    static PROGRAM: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    PROGRAM
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
            Some(raul_core::selfupdate::layout::restart_program(
                &exe,
                appimage.as_deref(),
                raul_core::selfupdate::layout::Os::current(),
            ))
        })
        .clone()
}

/// Start raul again and close this window: the new version runs in a fresh process (on a Mac, the app bundle is opened
/// again as a new instance, ADR-0031). When it cannot be started the window stays, so nothing is lost; answers whether
/// this window was closed with it.
fn restart(repaint: Option<&egui::Context>) -> Result<bool, String> {
    restart_with(
        repaint,
        Box::new(|program, args, env, cwd| {
            raul_runner::start_program(program, args, env, cwd, false, None).map(drop)
        }),
    )
}

/// What starts a program: its path, its arguments, its environment and the folder it runs in.
type Starter<'a> = dyn FnOnce(
        &str,
        &[String],
        &std::collections::BTreeMap<String, String>,
        &std::path::Path,
    ) -> Result<(), String>
    + 'a;

/// [`restart`] with `start` in place of the runner, so a test can see what would be started and start nothing.
fn restart_with(repaint: Option<&egui::Context>, start: Box<Starter<'_>>) -> Result<bool, String> {
    use raul_core::selfupdate::layout::{Os, relaunch};
    let program = install_program().ok_or_else(|| RESTART_UNKNOWN.to_owned())?;
    let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
    let again = relaunch(&program, appimage.as_deref(), Os::current());
    let cwd = std::env::current_dir().map_err(|_| RESTART_UNKNOWN.to_owned())?;
    let env: std::collections::BTreeMap<String, String> = std::env::vars().collect();
    start(&again.program.to_string_lossy(), &again.args, &env, &cwd)?;
    Ok(match repaint {
        Some(ctx) => {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            true
        }
        None => false,
    })
}

/// A line of secondary text that wraps inside the page instead of reaching past its right edge (UI-RULES A5, A6).
fn note(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(t.muted.color())).wrap());
}

/// [`note`] as plain body text of a card, inset like the card's rows.
fn card_note(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    widgets::card_text(ui, RichText::new(text).color(t.muted.color()));
}

/// What a finished `raul update check` answered, or why there is none: the command failed, or its answer is not the
/// document. The release list is the network's, so its answer may be anything.
fn update_answer(out: &Output) -> Result<(Shipped, Option<Release>), String> {
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse_update(&out.stdout).map_err(|_| UPDATE_FAILED.detail.to_owned())
}

/// The states the tests run.
pub fn fixtures() -> Vec<Fixture> {
    let shipped = Shipped {
        raul: "0.5.0".into(),
    };
    let newer = Release {
        version: "0.6.0".into(),
        url: "https://example.invalid/rauls-trusty-toolbox/releases/tag/v0.6.0".into(),
    };
    let demo: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::demo());
    let checked = |newer: Option<Release>| {
        Versions::with(State {
            shipped: Fetch::Ready(shipped.clone()),
            update: Update::Checked {
                raul: "0.5.0".into(),
                newer,
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: true,
                ..UpdateStatus::default()
            }),
            ..State::default()
        })
        .with_parts(demo.clone())
    };
    let mut vec = vec![
        Fixture::new(
            "checking",
            Versions::with(State {
                shipped: Fetch::Loading,
                ..State::default()
            }),
        ),
        Fixture::new(
            "active",
            Versions::with(State {
                shipped: Fetch::Ready(shipped.clone()),
                ..State::default()
            }),
        ),
        Fixture::new(
            "waiting",
            Versions::with(State {
                shipped: Fetch::Failed(WAITING.what.to_owned()),
                ..State::default()
            }),
        ),
        Fixture::new(
            "error",
            Versions::with(State {
                shipped: Fetch::Failed("raul version: the version could not be read".into()),
                ..State::default()
            }),
        ),
        Fixture::new("update-checking", {
            let mut page = checked(None);
            page.state.update = Update::Checking;
            page
        }),
        Fixture::new("update-available", checked(Some(newer.clone()))),
        Fixture::new("up-to-date", {
            // Nothing is out: the engine is current and no change list is waiting, so no update is announced.
            let current: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::new(Ok(PartsReport {
                engine: EnginePart {
                    update_to: None,
                    ..demo_report().engine
                },
                notes: Vec::new(),
                ..demo_report()
            })));
            checked(None).with_parts(current)
        }),
        Fixture::new(
            "update-failed",
            Versions::with(State {
                shipped: Fetch::Ready(shipped.clone()),
                update: Update::Failed(
                    "raul update check: the release list could not be read".into(),
                ),
                ..State::default()
            }),
        ),
        Fixture::new("update-changes", {
            let mut page = checked(Some(newer.clone()));
            page.open = Some(Part::Toolbox);
            page.checked_at = Some(Instant::now());
            page
        }),
        Fixture::new("update-engine-builds", {
            let mut page = checked(Some(newer.clone()));
            page.builds_open = true;
            page.open = Some(Part::Engine);
            page.checked_at = Some(Instant::now());
            page
        }),
    ];
    vec.extend(step_fixtures(&shipped, &newer, &demo));
    vec
}

/// The states of the update steps the tests run and the pictures show.
fn step_fixtures(
    shipped: &Shipped,
    newer: &Release,
    demo: &Arc<dyn Parts + Send + Sync>,
) -> Vec<Fixture> {
    let steps = |apply: Apply, previous: Option<&str>| {
        Versions::with(State {
            shipped: Fetch::Ready(shipped.clone()),
            update: Update::Checked {
                raul: "0.5.0".into(),
                newer: Some(newer.clone()),
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: true,
                reason: None,
                staged: None,
                previous: previous.map(str::to_owned),
            }),
            apply,
        })
        .with_parts(demo.clone())
    };
    let open_toolbox = |mut page: Versions| {
        page.open = Some(Part::Toolbox);
        page.checked_at = Some(Instant::now());
        page
    };
    vec![
        Fixture::new(
            "update-downloaded",
            steps(Apply::Ready("0.6.0".into()), None),
        ),
        Fixture::new("update-installing", steps(Apply::Installing, None)),
        Fixture::new(
            "update-downloading",
            open_toolbox({
                let mut page = steps(Apply::Downloading, None);
                page.toolbox = Pace::Running(Some(0.41));
                page
            }),
        ),
        Fixture::new(
            "update-installed",
            open_toolbox(steps(Apply::Installed("0.6.0".into()), Some("0.5.0"))),
        ),
        Fixture::new(
            "update-apply-failed",
            steps(Apply::Failed("The new version did not start.".into()), None),
        ),
        Fixture::new("update-previous-kept", {
            let mut page = steps(Apply::Idle, Some("0.4.0"));
            page.state.update = Update::Checked {
                raul: "0.5.0".into(),
                newer: None,
            };
            page
        }),
        Fixture::new("engine-updating", {
            let mut page = steps(Apply::Idle, None);
            page.under.engine = Pace::Running(Some(0.43));
            page.checked_at = Some(Instant::now());
            page
        }),
        Fixture::new("engine-dev-build", {
            let mut page = steps(Apply::Idle, None);
            page.checked_at = Some(Instant::now());
            page.builds_open = true;
            page.under.loot = Pace::Running(Some(0.14));
            page.with_parts(Arc::new(FakeParts::new(Ok(dev_report()))))
        }),
        Fixture::new("update-all-chained", {
            let mut page = steps(Apply::Installed("0.6.0".into()), Some("0.5.0"));
            page.checked_at = Some(Instant::now());
            page.builds_open = true;
            page.under.loot = Pace::Running(Some(0.14));
            page
        }),
        Fixture::new(
            "update-not-here",
            Versions::with(State {
                shipped: Fetch::Ready(shipped.clone()),
                update: Update::Checked {
                    raul: "0.5.0".into(),
                    newer: Some(newer.clone()),
                },
                status: Fetch::Ready(UpdateStatus {
                    updatable: false,
                    reason: Some("This copy was installed with Nix, so Nix updates it.".into()),
                    ..UpdateStatus::default()
                }),
                ..State::default()
            }),
        ),
    ]
}

/// The demo's report with a dev build offered for the engine (Rolling channel).
fn dev_report() -> PartsReport {
    let mut report = raul_ui_service::parts::demo_report();
    report.engine.update_to = Some("0.26.0-dev".into());
    report.engine.dev_build = true;
    report.channel = raul_ui_service::parts::Channel::Rolling;
    report
}

/// The shared job bar in a cell of a row: a fixed width, so the row's buttons keep their place.
fn job_bar_cell(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    fraction: Option<f32>,
) {
    ui.allocate_ui(egui::vec2(280.0, 0.0), |ui| {
        ui.set_width(280.0);
        widgets::job_progress_timed(ui, key, fraction, "", None);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_testkit::{covers, ids};
    use raul_ui_service::Exec;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Recording {
        calls: Mutex<Vec<Vec<String>>>,
        /// `update check` fails as it does on a machine without the network.
        fail_update: bool,
    }

    impl Recording {
        /// A recorder whose `update check` fails.
        fn failing() -> Recording {
            Recording {
                fail_update: true,
                ..Recording::default()
            }
        }

        /// How many times `command` ran.
        fn count(&self, command: &str) -> usize {
            self.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.join(" ").starts_with(command))
                .count()
        }
    }

    impl Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if self.fail_update && args.get(..2) == Some(&["update".to_owned(), "check".to_owned()])
            {
                return Ok(Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "raul update check: the release list could not be read".to_owned(),
                });
            }
            let stdout = match args.first().map(String::as_str) {
                Some("version") => r#"{"raul":"0.5.0"}"#.to_owned(),
                Some("update") if args.get(1).map(String::as_str) == Some("status") => {
                    r#"{"current":"0.5.0","status":{"updatable":true,"reason":null,"staged":null,"previous":null}}"#
                        .to_owned()
                }
                Some("update") if args.get(1).map(String::as_str) == Some("download") => {
                    r#"{"ok":true,"staged":{"from":"0.5.0","to":"0.6.0","files":["raul"]}}"#.to_owned()
                }
                Some("update") if args.get(1).map(String::as_str) == Some("install") => {
                    r#"{"ok":true,"installed":{"from":"0.5.0","to":"0.6.0","files":["raul"]}}"#.to_owned()
                }
                Some("update") if args.get(1).map(String::as_str) == Some("rollback") => {
                    r#"{"ok":true,"back_to":"0.5.0"}"#.to_owned()
                }
                Some("update") => {
                    r#"{"current":"0.5.0","newer":{"version":"0.6.0","url":"https://example.invalid/r"}}"#
                        .to_owned()
                }
                _ => String::new(),
            };
            Ok(Output {
                code: Some(0),
                stdout,
                stderr: String::new(),
            })
        }
    }

    /// The page in fixture `name`, with every command answered and recorded.
    fn harness(name: &str, exec: Arc<Recording>) -> Harness<'static, App> {
        let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(exec).scripted(&[
                "update-check",
                "update-status",
                "update-download",
                "update-install",
                "update-rollback",
            ]),
        );
        Harness::builder()
            .with_size([1280.0, 1100.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    /// Runs frames until `command` was started, and answers with what it was started with. The last call of it
    /// counts, since a fixture may already have run it.
    fn wait_for_call(
        h: &mut Harness<'static, App>,
        exec: &Recording,
        command: &str,
    ) -> Vec<String> {
        for _ in 0..200 {
            h.run_steps(2);
            let found = exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .rfind(|c| c.join(" ").starts_with(command))
                .cloned();
            if let Some(call) = found {
                return call;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("`raul {command}` never ran");
    }

    #[test]
    fn the_toolbox_row_pairs_the_newer_and_the_installed_version() {
        let mut h = harness("update-available", Arc::new(Recording::default()));
        h.run_steps(3);
        assert!(h.query_by_label("0.5.0 → 0.6.0").is_some());
    }

    #[test]
    fn the_update_button_sits_beside_the_version_and_checks_for_updates() {
        covers(&[ids::gui::pages::UPDATE_BUTTON]);
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run();
        h.run_steps(2);
        assert_eq!(
            exec.count("update check"),
            0,
            "nothing checks before a click"
        );
        assert!(
            h.query_all_by_label(super::TOOLBOX_LABEL).next().is_some(),
            "the version is plain text beside its label"
        );
        assert!(
            h.query_by_label("0.5.0").is_some(),
            "the Toolbox's own version is shown"
        );
        let button = h.get_by_label(CHECK_AGAIN);
        assert_eq!(
            button.accesskit_node().role(),
            eframe::egui::accesskit::Role::Button,
            "the check is a real button in the footer"
        );
        button.click();
        let call = wait_for_call(&mut h, &exec, "update check");
        assert_eq!(call, ["update", "check", "--json"], "the button checks");
        wait_for_label(&mut h, UPDATE_ALL);
        assert!(
            h.query_by_label(UPDATE_ALL).is_some(),
            "a newer release turns the primary action into Update all"
        );
        assert!(
            h.query_all_by_label_contains("0.6.0").next().is_some(),
            "the release that is out is named"
        );
    }

    #[test]
    fn update_all_downloads_installs_and_then_asks_for_a_restart_on_one_press() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-available", exec.clone());
        h.run_steps(4);
        wait_for_label(&mut h, UPDATE_ALL);
        assert_eq!(
            exec.count("update download"),
            0,
            "nothing downloads before a press"
        );
        h.get_by_label(UPDATE_ALL).click();
        let call = wait_for_call(&mut h, &exec, "update download");
        assert_eq!(call, ["update", "download", "--tag", "v0.6.0", "--json"]);
        wait_for_call(&mut h, &exec, "update install");
        // The install runs in its job after it starts: the page says it is updated only once that job has answered.
        wait_for_label(&mut h, "Updated to 0.6.0");
        assert!(
            h.query_by_label(UPDATE_ALL).is_some(),
            "the engine update is still out, so the primary action is still Update all"
        );
        assert!(
            h.query_by_label_contains("Updated to 0.6.0").is_some(),
            "the page says what happened"
        );
    }

    #[test]
    fn going_back_is_offered_while_a_previous_version_is_kept_and_runs_on_a_press() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-previous-kept", exec.clone());
        h.run_steps(4);
        let label = GO_BACK.replace("{version}", "0.4.0");
        assert!(h.query_by_label(&label).is_some(), "the way back is named");
        assert_eq!(exec.count("update rollback"), 0);
        h.get_by_label(&label).click();
        let call = wait_for_call(&mut h, &exec, "update rollback");
        assert_eq!(call, ["update", "rollback", "--json"]);
        wait_for_label(&mut h, TITLE_WENT_BACK);
    }

    #[test]
    fn an_install_that_cannot_update_itself_says_why_and_offers_no_download() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-not-here", exec.clone());
        h.run_steps(4);
        assert!(h.query_by_label_contains("Nix updates it").is_some());
        for label in [UPDATE_ALL, INSTALL, RESTART] {
            assert!(h.query_by_label(label).is_none(), "{label}");
        }
        assert_eq!(exec.count("update download"), 0);
    }

    #[test]
    fn no_component_version_is_shown_on_the_page() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-available", exec);
        h.run_steps(4);
        // The parts ship inside the Toolbox and update with it: none is listed.
        for tool in ["nvmod-rs", "lodwright-rs", "ttwright-rs", "loot-rs 0"] {
            assert!(
                h.query_by_label_contains(tool).is_none(),
                "{tool} is a Component version and is not shown"
            );
        }
        assert!(
            h.query_by_label_contains(&["known", "-good"].concat())
                .is_none(),
            "the release check's set is a build-time idea"
        );
    }

    /// Runs frames until a label holding `label` is on screen: a command's answer lands some frames after it was started.
    fn wait_for_label(h: &mut Harness<'static, App>, label: &str) {
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label_contains(label).is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    /// Runs frames until the calls `calls` reports hold `call`: a change to a part runs on a thread of its own.
    fn wait_for_part_call(
        h: &mut Harness<'static, App>,
        calls: impl Fn() -> Vec<String>,
        call: &str,
    ) {
        for _ in 0..200 {
            h.run_steps(2);
            if calls().iter().any(|c| c == call) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the source was never asked `{call}`: {:?}", calls());
    }

    /// Runs frames with a little time between them, so a read on a thread of its own lands.
    fn settle(h: &mut Harness<'static, App>) {
        for _ in 0..20 {
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    #[test]
    fn a_check_that_answers_says_nothing_went_wrong() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run_steps(4);
        h.get_by_label(CHECK_AGAIN).click();
        let _ = wait_for_call(&mut h, &exec, "update check");
        wait_for_label(&mut h, UPDATE_ALL);
        assert!(
            h.query_by_label(UPDATE_FAILED.what).is_none(),
            "the check answered, so there is no failure to show"
        );
        assert!(
            h.query_by_label(UPDATE_ALL).is_some(),
            "the primary action becomes Update all once the release is known"
        );
    }

    #[test]
    fn a_failed_check_is_shown_where_it_happened() {
        let failing = Arc::new(Recording::failing());
        let mut h = harness("update-failed", failing.clone());
        h.run_steps(4);
        assert_eq!(
            failing.count("update check"),
            0,
            "nothing checks before a click"
        );
        assert!(
            h.query_by_label(UPDATE_FAILED.what).is_some(),
            "a failed check is shown where it happened"
        );
    }

    #[test]
    fn the_button_offers_the_check_again_after_a_failed_one() {
        let failing = Arc::new(Recording::failing());
        let mut h = harness("active", failing.clone());
        h.run_steps(4);
        h.get_by_label(CHECK_AGAIN).click();
        let _ = wait_for_call(&mut h, &failing, "update");
        wait_for_label(&mut h, UPDATE_FAILED.what);
        assert!(
            h.query_by_label(UPDATE_FAILED.what).is_some(),
            "the check failed where it was clicked"
        );
        assert!(
            h.query_by_label(CHECK_AGAIN).is_some(),
            "the button offers the check again"
        );
    }

    #[test]
    fn the_update_action_is_a_real_button_that_starts_the_check() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run_steps(4);
        assert_eq!(
            exec.count("update check"),
            0,
            "nothing checks before a click"
        );
        let button = h.get_by_label(CHECK_AGAIN);
        assert_eq!(
            button.accesskit_node().role(),
            eframe::egui::accesskit::Role::Button,
            "the check is a real button in the footer"
        );
        button.click();
        let call = wait_for_call(&mut h, &exec, "update check");
        assert_eq!(call, ["update", "check", "--json"], "the button checks");
    }

    #[test]
    fn nothing_on_the_page_installs_or_changes_a_component() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run_steps(4);
        h.get_by_label(CHECK_AGAIN).click();
        wait_for_label(&mut h, UPDATE_ALL);
        // Press every action the page offers, then see what ran.
        h.get_by_label(UPDATE_ALL).click();
        h.run_steps(8);
        let calls = exec.calls.lock().unwrap();
        assert!(
            calls.iter().all(|c| c[0] == "version" || c[0] == "update"),
            "the page runs only the version read and the update steps, not {calls:?}"
        );
    }

    #[test]
    fn there_is_no_details_block_and_one_update_button() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec);
        h.run_steps(4);
        assert!(h.query_by_label(COPY_DETAILS).is_none());
        assert!(h.query_by_label_contains("Toolbox version:").is_none());
        h.get_by_label(CHECK_AGAIN).click();
        wait_for_label(&mut h, UPDATE_ALL);
        assert_eq!(h.query_all_by_label(UPDATE_ALL).count(), 1);
    }

    #[test]
    fn once_the_update_is_installed_it_is_no_longer_out() {
        let mut page = Versions::with(State {
            update: Update::Checked {
                raul: "0.5.0".into(),
                newer: Some(Release {
                    version: "0.6.0".into(),
                    url: "u".into(),
                }),
            },
            ..State::default()
        });
        assert_eq!(page.header_words()[0].0, STATE_NEWER);
        assert!(page.nav_facts().update_available);
        page.state.apply = Apply::Installed("0.6.0".into());
        assert_eq!(page.header_words()[0].0, STATE_NEWEST);
        assert!(!page.nav_facts().update_available);
    }

    /// The page alone in a window, with `page` as its only view.
    /// Presses a part's row: the last button named by the part (the top bar has one too), since its title is a label.
    fn press_row(h: &mut Harness<'static, App>, name: &str) {
        h.get_all_by_label(name)
            .rfind(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
            .expect("the part's row")
            .click();
    }

    fn page_harness(page: Versions) -> Harness<'static, App> {
        let app = App::fixture(
            Fixture::new("parts", page),
            Jobs::new(Arc::new(Recording::default())).scripted(&["update-status"]),
        );
        Harness::builder()
            .with_size([1280.0, 1100.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    /// The page after a check found 0.3.0, with `parts` as its source.
    fn checked_page(parts: Arc<dyn Parts + Send + Sync>) -> Versions {
        Versions::with(State {
            shipped: Fetch::Ready(Shipped {
                raul: "0.5.0".into(),
            }),
            update: Update::Checked {
                raul: "0.5.0".into(),
                newer: Some(Release {
                    version: "0.6.0".into(),
                    url: "u".into(),
                }),
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: true,
                ..UpdateStatus::default()
            }),
            ..State::default()
        })
        .with_parts(parts)
    }

    #[test]
    fn a_development_build_names_itself_and_its_engine_and_offers_no_update() {
        DEVELOPMENT.with(|d| d.set(true));
        let dev: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::new(Ok(PartsReport {
            engine: EnginePart {
                update_to: None,
                built_from_source: true,
                ..demo_report().engine
            },
            notes: Vec::new(),
            ..demo_report()
        })));
        let page = Versions::with(State {
            shipped: Fetch::Ready(Shipped {
                raul: "0.0.0".into(),
            }),
            update: Update::Checked {
                raul: "0.0.0".into(),
                newer: None,
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: false,
                reason: Some(raul_core::build_info::NO_UPDATES.into()),
                ..UpdateStatus::default()
            }),
            ..State::default()
        })
        .with_parts(dev);
        let mut h = page_harness(page);
        h.run_steps(4);
        let commit = raul_core::build_info::commit();
        assert!(
            h.query_by_label(&format!("0.0.0 (local development build, commit {commit})"))
                .is_some()
                || commit == "unknown",
            "the Toolbox row says what it is, with the commit"
        );
        assert!(
            h.query_by_label("0.24.0 (built from source)").is_some(),
            "the engine row says it is built from source"
        );
        assert!(
            h.query_by_label_contains("Update to ").is_none(),
            "no update is offered"
        );
        assert!(
            h.query_by_label_contains("is not updated").is_some(),
            "the page says why"
        );
        DEVELOPMENT.with(|d| d.set(false));
    }

    #[test]
    fn the_engine_and_toolbox_show_as_themselves_in_a_release_build() {
        assert_eq!(engine_shown("0.24.0", false), "0.24.0");
        assert_eq!(engine_shown("0.24.0", true), "0.24.0 (built from source)");
    }

    #[test]
    fn the_engine_update_goes_to_the_source_when_pressed() {
        let fake = Arc::new(FakeParts::demo());
        let mut h = page_harness(checked_page(fake.clone()));
        h.run_steps(4);
        assert!(
            h.query_by_label("0.24.0 → 0.25.0").is_some(),
            "the engine's update is named"
        );
        h.get_by_label("Update to 0.25.0").click();
        wait_for_part_call(&mut h, || fake.calls(), "update-engine 0.25.0");
        assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
    }

    /// A source whose change takes a moment, so a test sees the page while it runs.
    struct Slow {
        wait: Duration,
        calls: Mutex<Vec<String>>,
    }

    impl Slow {
        /// A source whose changes take `wait`.
        fn new(wait: Duration) -> Slow {
            Slow {
                wait,
                calls: Mutex::new(Vec::new()),
            }
        }

        /// The calls made so far.
        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }

        /// Notes the call and takes the time a real `raul` run would.
        fn record(&self, call: String) {
            self.calls.lock().unwrap().push(call);
            std::thread::sleep(self.wait);
        }
    }

    impl Parts for Slow {
        fn read(&self) -> Result<PartsReport, String> {
            Ok(demo_report())
        }

        fn update_engine(&self, to: &str) -> Result<(), String> {
            self.record(format!("update-engine {to}"));
            Ok(())
        }

        fn use_build(&self, version: &str) -> Result<(), String> {
            self.record(format!("use-build {version}"));
            Ok(())
        }

        fn remove_build(&self, version: &str) -> Result<(), String> {
            self.record(format!("remove-build {version}"));
            Ok(())
        }

        fn update_loot(&self) -> Result<(), String> {
            self.record("update-loot".to_owned());
            Ok(())
        }
    }

    /// A source whose first read fails and whose later reads answer the demo's report: a read that can be tried again.
    #[derive(Default)]
    struct OnceBroken {
        reads: Mutex<usize>,
    }

    impl Parts for OnceBroken {
        fn read(&self) -> Result<PartsReport, String> {
            let mut reads = self.reads.lock().unwrap();
            *reads += 1;
            if *reads == 1 {
                Err("The engine could not be read.".to_owned())
            } else {
                Ok(demo_report())
            }
        }

        fn update_engine(&self, _to: &str) -> Result<(), String> {
            Ok(())
        }

        fn use_build(&self, _version: &str) -> Result<(), String> {
            Ok(())
        }

        fn remove_build(&self, _version: &str) -> Result<(), String> {
            Ok(())
        }

        fn update_loot(&self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn a_change_to_a_part_runs_on_its_own_thread_and_the_page_shows_it() {
        let slow = Arc::new(Slow::new(Duration::from_millis(300)));
        let mut h = page_harness(checked_page(slow.clone()));
        h.run_steps(4);
        h.get_by_label(&UPDATE_TO.replace("{version}", "0.25.0"))
            .click();
        // The window answers at once: the change runs beside it, and a banner says what it does.
        h.run_steps(2);
        assert!(
            h.query_by_label_contains(&ENGINE_UPDATING.replace("{version}", "0.25.0"))
                .is_some(),
            "the engine update is under way and the page keeps drawing"
        );
        assert!(
            h.query_by_label_contains(STATE_ENGINE).is_some(),
            "the status bar says the engine updates"
        );
        wait_for_part_call(&mut h, || slow.calls(), "update-engine 0.25.0");
    }

    #[test]
    fn the_loot_rules_show_their_progress_and_the_page_reads_them_again() {
        let slow = Arc::new(Slow::new(Duration::from_millis(300)));
        let mut h = page_harness(checked_page(slow.clone()));
        h.run_steps(4);
        h.get_by_label(UPDATE_LOOT).click();
        h.run_steps(2);
        assert!(
            h.query_by_label(LOOT_UPDATING).is_some(),
            "the rules card says the rules update while they do"
        );
        wait_for_part_call(&mut h, || slow.calls(), "update-loot");
        wait_for_label(&mut h, &LOOT_UPDATED.replace("{days}", "2"));
        assert!(
            h.query_by_label(LOOT_UPDATING).is_none(),
            "the answer landed and the card says how old the rules are"
        );
    }

    #[test]
    fn a_read_that_failed_says_why_and_can_be_tried_again() {
        let broken = Arc::new(OnceBroken::default());
        let mut h = page_harness(checked_page(broken.clone()));
        h.run_steps(4);
        assert!(
            h.query_by_label("The engine could not be read.").is_some(),
            "the row says why the parts are not there"
        );
        assert!(
            h.query_by_label(TRY_AGAIN).is_some(),
            "a read that failed can be tried again, so it is not for good"
        );
        h.get_by_label(TRY_AGAIN).click();
        wait_for_label(&mut h, SECTION_BUILDS);
        assert!(
            h.query_by_label(SECTION_BUILDS).is_some(),
            "the builds are back, and so are the rules: the failed read hid them"
        );
    }

    #[test]
    fn a_page_shown_again_after_a_failed_read_reads_the_parts_again() {
        // A read that failed is not for good: coming back to the page reads the parts again, without a press,
        // but a failure on screen is not read on every frame.
        // The page was drawn on frame 0; frame 1 is the next one, so the page was not away.
        let mut page = Versions {
            parts: Fetch::Failed("The engine could not be read.".to_owned()),
            last_frame: Some(0),
            ..Versions::default()
        };
        page.first_look(1);
        assert!(
            page.reading.is_none(),
            "a failure on screen is not read again on every frame"
        );
        // Frame 5 is at least one frame after frame 3 was the last: the page was away and is shown anew.
        page.last_frame = Some(3);
        page.first_look(5);
        assert!(
            page.reading.is_some(),
            "coming back to the page reads the parts again, without a press"
        );
        assert!(
            !matches!(page.parts, Fetch::Idle),
            "the failed parts stay shown until the new read lands"
        );
    }

    #[test]
    fn a_restart_starts_the_install_again_as_its_layout_says_and_closes_this_window() {
        use raul_core::selfupdate::layout::{Os, relaunch};
        let program = install_program().expect("the test program has a path");
        let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
        let expected = relaunch(&program, appimage.as_deref(), Os::current());
        let started = std::cell::RefCell::new(Vec::new());
        let note = |program: &str,
                    args: &[String],
                    _: &std::collections::BTreeMap<String, String>,
                    cwd: &std::path::Path| {
            started
                .borrow_mut()
                .push((program.to_owned(), args.to_vec(), cwd.to_path_buf()));
            Ok(())
        };
        // With a window: it is closed once the new one has started.
        let ctx = egui::Context::default();
        assert_eq!(restart_with(Some(&ctx), Box::new(note)), Ok(true));
        // Without one (a page outside the shell) this window stays, and the page says so.
        assert_eq!(restart_with(None, Box::new(note)), Ok(false));
        let here = std::env::current_dir().unwrap();
        let wanted = (
            expected.program.to_string_lossy().into_owned(),
            expected.args,
            here,
        );
        assert_eq!(*started.borrow(), [wanted.clone(), wanted]);
    }

    #[test]
    fn a_restart_that_cannot_start_the_program_gives_the_reason_and_keeps_the_window() {
        let ctx = egui::Context::default();
        let refused = restart_with(
            Some(&ctx),
            Box::new(|_, _, _, _| Err("could not start /opt/raul/raul: no such file".to_owned())),
        );
        assert_eq!(
            refused,
            Err("could not start /opt/raul/raul: no such file".to_owned())
        );
    }

    #[test]
    fn a_restart_that_did_not_work_says_so_instead_of_nothing() {
        let mut page = checked_page(Arc::new(Unavailable));
        page.state.apply = Apply::Installed("0.6.0".into());
        page.restart_error = Some("could not start /opt/raul/raul: no such file".to_owned());
        let mut h = page_harness(page);
        h.run_steps(4);
        assert!(
            h.query_by_label(RESTART_FAILED.what).is_some(),
            "a press on Restart that did not work is not silent"
        );
        assert!(
            h.query_by_label_contains("no such file").is_some(),
            "the page says why"
        );
        assert!(
            h.query_by_label(RESTART).is_some(),
            "the press can be taken again"
        );
    }

    #[test]
    fn a_check_that_failed_stamps_no_time_and_says_it_did_not_finish() {
        let mut page = checked_page(Arc::new(FakeParts::demo()));
        page.checked_at = None;
        page.take_update(&Err("the release list could not be read".to_owned()));
        assert_eq!(
            page.checked_at, None,
            "a check that failed found nothing, so nothing is stamped"
        );
        assert_eq!(
            page.header_words(),
            vec![(STATE_FAILED.to_owned(), Some(Tone::Warn))],
            "the header says the check did not finish, and keeps no time"
        );
        // A check that answered stamps the time again.
        page.take_update(&Ok(Output {
            code: Some(0),
            stdout: r#"{"current":"0.5.0","newer":null}"#.to_owned(),
            stderr: String::new(),
        }));
        assert!(page.checked_at.is_some(), "an answer is stamped");
        assert_eq!(page.header_words()[0].0, STATE_NEWEST);
    }

    /// A check that fails after one that answered shows no time: the old check's age is not the failure's.
    #[test]
    fn a_check_that_failed_drops_the_time_of_the_check_before() {
        let mut page = checked_page(Arc::new(FakeParts::demo()));
        page.checked_at = Some(Instant::now());
        let app = App::fixture(
            Fixture::new("parts", page),
            Jobs::new(Arc::new(Recording::failing())).scripted(&["update-check", "update-status"]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 1100.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(
            h.query_all_by_label(CHECKED_NOW).next().is_some(),
            "the header says when the check answered"
        );
        h.get_by_label(CHECK_AGAIN).click();
        wait_for_label(&mut h, UPDATE_FAILED.what);
        h.run_steps(4);
        assert!(h.query_all_by_label(STATE_FAILED).next().is_some());
        assert!(
            h.query_all_by_label(CHECKED_NOW).next().is_none(),
            "no time of an earlier check beside the failure"
        );
    }

    /// A source whose first read never answers in a test's time; the later ones answer the demo's report.
    #[derive(Default)]
    struct HangsOnce {
        reads: Mutex<usize>,
    }

    impl Parts for HangsOnce {
        fn read(&self) -> Result<PartsReport, String> {
            let first = {
                let mut reads = self.reads.lock().unwrap();
                *reads += 1;
                *reads == 1
            };
            if first {
                std::thread::sleep(Duration::from_mins(2));
            }
            Ok(demo_report())
        }

        fn update_engine(&self, _to: &str) -> Result<(), String> {
            Ok(())
        }

        fn use_build(&self, _version: &str) -> Result<(), String> {
            Ok(())
        }

        fn remove_build(&self, _version: &str) -> Result<(), String> {
            Ok(())
        }

        fn update_loot(&self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn a_read_that_hangs_ends_with_a_message_and_can_be_tried_again() {
        let mut page = checked_page(Arc::new(Unavailable));
        page.source = PartsSource::new(Arc::new(HangsOnce::default()));
        page.parts = Fetch::Idle;
        page.limits.read = Duration::from_millis(500);
        let mut h = page_harness(page);
        wait_for_label(&mut h, READ_STOPPED);
        assert!(
            h.query_by_label_contains(READ_STOPPED).is_some(),
            "the page says the read stopped"
        );
        h.get_by_label(TRY_AGAIN).click();
        wait_for_label(&mut h, SECTION_BUILDS);
        assert!(
            h.query_by_label(SECTION_BUILDS).is_some(),
            "the next read answers and the parts show"
        );
    }

    #[test]
    fn a_change_that_hangs_gives_the_buttons_back() {
        let slow = Arc::new(Slow::new(Duration::from_mins(2)));
        let mut page = checked_page(slow.clone());
        page.limits.change = Duration::from_secs(1);
        let mut h = page_harness(page);
        h.run_steps(4);
        h.get_by_label(UPDATE_LOOT).click();
        h.run_steps(2);
        assert!(
            h.get_by_label(UPDATE_ALL).accesskit_node().is_disabled(),
            "the primary action waits while the change runs"
        );
        wait_for_label(&mut h, READ_STOPPED);
        h.run_steps(2);
        assert!(
            h.query_by_label_contains(READ_STOPPED).is_some(),
            "the page says the wait ended"
        );
        assert!(
            h.query_by_label(LOOT_UPDATING).is_none(),
            "nothing is shown as under way"
        );
        assert!(
            !h.get_by_label(UPDATE_ALL).accesskit_node().is_disabled(),
            "the primary action can be pressed again"
        );
        assert!(
            !h.get_by_label(TRY_AGAIN).accesskit_node().is_disabled(),
            "the parts can be read again"
        );
    }

    #[test]
    fn the_primary_action_waits_until_a_press_can_do_something() {
        let found = || State {
            shipped: Fetch::Ready(Shipped {
                raul: "0.5.0".into(),
            }),
            update: Update::Checked {
                raul: "0.5.0".into(),
                newer: Some(Release {
                    version: "0.6.0".into(),
                    url: "u".into(),
                }),
            },
            // The status is not read yet: no step runs, so a press would do nothing for the Toolbox.
            ..State::default()
        };
        let current: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::new(Ok(PartsReport {
            engine: EnginePart {
                update_to: None,
                ..demo_report().engine
            },
            notes: Vec::new(),
            ..demo_report()
        })));
        let unread = Versions::with(found()).with_parts(current);
        assert_eq!(
            unread.primary(),
            None,
            "no button that does nothing until the status is read"
        );
        // The engine update alone is something a press does, so it is still offered.
        let engine = Versions::with(found()).with_parts(Arc::new(FakeParts::demo()));
        assert_eq!(
            engine.primary().map(|(label, _)| label).as_deref(),
            Some(UPDATE_ALL)
        );
    }

    #[test]
    fn an_engine_or_loot_that_cannot_be_read_says_so_in_this_build() {
        let mut h = page_harness(checked_page(Arc::new(Unavailable)));
        h.run_steps(4);
        assert!(
            h.query_by_label(ENGINE_UNAVAILABLE).is_some(),
            "the engine row says it"
        );
        assert!(
            h.query_by_label(SECTION_LOOT).is_some(),
            "the LOOT card is still there"
        );
        assert!(
            h.query_by_label(UPDATE_LOOT).is_none(),
            "nothing is offered"
        );
    }

    #[test]
    fn the_builds_and_the_loot_rules_call_the_source() {
        let fake = Arc::new(FakeParts::demo());
        let mut h = page_harness(checked_page(fake.clone()));
        h.run_steps(4);
        h.get_by_label(SECTION_BUILDS).click();
        h.run_steps(4);
        h.get_by_label(USE_BUILD).click();
        wait_for_part_call(&mut h, || fake.calls(), "use-build 0.23.0");
        // The answer lands, and the page reads the parts again before the next press.
        settle(&mut h);
        h.get_by_label(UPDATE_LOOT).click();
        wait_for_part_call(&mut h, || fake.calls(), "update-loot");
        assert_eq!(fake.calls(), ["use-build 0.23.0", "update-loot"]);
    }

    #[test]
    fn the_change_list_opens_on_a_press_of_the_toolbox_row() {
        let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
        h.run_steps(4);
        assert!(h.query_by_label(WHATS_NEW).is_none(), "closed at first");
        press_row(&mut h, TOOLBOX_LABEL);
        h.run_steps(4);
        assert!(h.query_by_label(WHATS_NEW).is_some(), "the list opens");
        assert!(
            h.query_by_label_contains("Install a mod from an archive")
                .is_some()
        );
    }

    #[test]
    fn the_status_bar_names_what_runs_with_its_percentage() {
        let mut page = Versions::default();
        assert_eq!(page.state_line(), STATE_READY);
        page.toolbox = Pace::Running(Some(0.41));
        assert_eq!(page.state_line(), "Updating · 41 %");
        page.toolbox = Pace::Running(None);
        assert_eq!(page.state_line(), STATE_UPDATING);
        page.toolbox = Pace::Idle;
        page.state.update = Update::Checking;
        assert_eq!(page.state_line(), "Checking for updates");
        page.state.update = Update::Idle;
        page.under.engine = Pace::Running(Some(0.43));
        assert_eq!(page.state_line(), "Updating the engine · 43 %");
        page.under.engine = Pace::Running(None);
        assert_eq!(page.state_line(), STATE_ENGINE);
        page.under.engine = Pace::Idle;
        page.under.loot = Pace::Running(Some(0.14));
        assert_eq!(page.state_line(), "Updating the LOOT rules · 14 %");
        page.under.loot = Pace::Running(None);
        assert_eq!(page.state_line(), STATE_LOOT);
    }

    #[test]
    fn the_header_says_how_long_ago_the_check_was_and_hides_it_while_checking() {
        let mut page = checked_page(Arc::new(FakeParts::demo()));
        page.checked_at = Some(Instant::now());
        assert_eq!(
            page.header_words(),
            vec![
                (STATE_NEWER.to_owned(), Some(Tone::Info)),
                (CHECKED_NOW.to_owned(), None),
            ]
        );
        page.state.update = Update::Checking;
        assert_eq!(
            page.header_words(),
            vec![(STATE_CHECKING.to_owned(), Some(Tone::Accent))]
        );
        page.state.update = Update::Idle;
        page.checked_at = None;
        assert_eq!(page.header_words(), vec![(STATE_IDLE.to_owned(), None)]);
    }

    #[test]
    fn the_words_of_the_check_and_the_stage_follow_the_time_and_the_fraction() {
        assert_eq!(checked_words(Duration::from_secs(30)), CHECKED_NOW);
        assert_eq!(
            checked_words(Duration::from_mins(5)),
            CHECKED_MINUTES.replace("{n}", "5")
        );
        assert_eq!(
            checked_words(Duration::from_hours(3)),
            CHECKED_HOURS.replace("{n}", "3")
        );
        assert_eq!(stage_of(None), STAGE_DOWNLOADING);
        assert_eq!(stage_of(Some(0.41)), STAGE_CHECKING);
        assert_eq!(stage_of(Some(0.6)), STAGE_INSTALLING);
        assert_eq!(stage_of(Some(1.0)), STAGE_RESTARTING);
        assert_eq!(percent(0.41), "41 %");
        assert_eq!(toggled(None, Part::Toolbox), Some(Part::Toolbox));
        assert_eq!(toggled(Some(Part::Toolbox), Part::Toolbox), None);
        assert_eq!(
            toggled(Some(Part::Engine), Part::Toolbox),
            Some(Part::Toolbox)
        );
    }

    #[test]
    fn the_available_line_names_what_is_ready_and_nothing_while_it_runs() {
        let demo: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::demo());
        let mut page = checked_page(demo.clone());
        assert_eq!(
            page.available_line().as_deref(),
            Some("Raul's Toolbox 0.6.0 and engine 0.25.0 are ready")
        );
        page.toolbox = Pace::Running(Some(0.2));
        assert_eq!(
            page.available_line().as_deref(),
            Some("engine 0.25.0 is ready")
        );
        page.toolbox = Pace::Idle;
        page.under.engine = Pace::Running(None);
        assert_eq!(
            page.available_line().as_deref(),
            Some("Raul's Toolbox 0.6.0 is ready")
        );
        page.under.engine = Pace::Idle;
        page.state.update = Update::Checked {
            raul: "0.5.0".into(),
            newer: None,
        };
        assert_eq!(
            page.available_line().as_deref(),
            Some("engine 0.25.0 is ready")
        );
        assert_eq!(
            Versions::default().available_line(),
            None,
            "no parts, nothing is out"
        );
    }

    #[test]
    fn the_primary_action_is_update_all_then_restart_only_when_nothing_else_is_due() {
        let demo: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::demo());
        let mut page = checked_page(demo.clone());
        assert_eq!(
            page.primary().map(|(label, _)| label).as_deref(),
            Some(UPDATE_ALL)
        );
        page.state.apply = Apply::Failed("the download stopped".into());
        assert_eq!(
            page.primary().map(|(label, _)| label).as_deref(),
            Some(TRY_AGAIN)
        );
        page.state.apply = Apply::Ready("0.6.0".into());
        assert_eq!(
            page.primary().map(|(label, _)| label).as_deref(),
            Some(INSTALL)
        );
        page.state.apply = Apply::Installed("0.6.0".into());
        assert_eq!(
            page.primary().map(|(label, _)| label).as_deref(),
            Some(UPDATE_ALL)
        );
        page.under.engine = Pace::Running(None);
        assert_eq!(page.primary(), None, "nothing is due while the engine runs");
        let mut installed = checked_page(Arc::new(Unavailable));
        installed.state.apply = Apply::Installed("0.6.0".into());
        assert_eq!(
            installed.primary().map(|(label, _)| label).as_deref(),
            Some(RESTART)
        );
    }

    #[test]
    fn the_engine_banner_and_the_toolbox_banner_show_their_fraction() {
        let mut h = harness("update-downloading", Arc::new(Recording::default()));
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("Updating to 0.6.0 · 41 %")
                .is_some()
        );
        assert!(h.query_by_label("Checking the download").is_some());
        assert!(
            h.query_by_label(msg::CANCEL).is_some(),
            "a change under way can be cancelled"
        );
        let mut h = harness("engine-updating", Arc::new(Recording::default()));
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("Updating the engine to 0.25.0 · 43 %")
                .is_some()
        );
        assert!(
            h.query_by_label_contains("The game keeps running on 0.24.0")
                .is_some()
        );
    }

    #[test]
    fn the_pictures_of_the_chained_update_show_the_installed_toolbox_and_the_loot_run() {
        let mut h = harness("update-all-chained", Arc::new(Recording::default()));
        h.run_steps(4);
        assert!(h.query_by_label_contains("Updated to 0.6.0").is_some());
        assert!(
            h.query_by_label_contains("engine 0.25.0 is ready")
                .is_some()
        );
        assert!(h.query_by_label(LOOT_UPDATING).is_some());
        assert!(h.query_by_label(IN_USE).is_some());
        let mut h = harness("engine-dev-build", Arc::new(Recording::default()));
        h.run_steps(4);
        assert!(h.query_by_label(DEV_BUILD).is_some());
    }

    #[test]
    fn a_press_on_the_engine_row_installs_the_engine_and_opens_its_list() {
        let fake = Arc::new(FakeParts::demo());
        let mut h = page_harness(checked_page(fake.clone()));
        h.run_steps(4);
        h.get_by_label(&UPDATE_TO.replace("{version}", "0.25.0"))
            .click();
        // The update runs as a job off the window's thread: wait for its call with a deadline, not a count of frames.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while fake.calls().is_empty() && std::time::Instant::now() < deadline {
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
    }

    #[test]
    fn a_press_on_the_toolbox_row_opens_its_changes_and_the_builds_fold_open_and_shut() {
        let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
        h.run_steps(4);
        assert!(
            h.query_by_label(WHATS_NEW).is_none(),
            "the list is folded at first"
        );
        press_row(&mut h, TOOLBOX_LABEL);
        h.run_steps(4);
        assert!(h.query_by_label(WHATS_NEW).is_some());
        h.get_by_label(SECTION_BUILDS).click();
        h.run_steps(4);
        assert!(h.query_by_label(BUILDS_NOTE).is_some());
        h.get_by_label(SECTION_BUILDS).click();
        h.run_steps(4);
        assert!(h.query_by_label(BUILDS_NOTE).is_none());
    }

    #[test]
    fn a_banner_takes_only_the_room_of_its_words() {
        let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
        h.run_steps(4);
        let words = h
            .get_by_label("Raul's Toolbox 0.6.0 and engine 0.25.0 are ready")
            .rect();
        let next = h.get_by_label(SECTION_TOOLBOX).rect();
        assert!(
            next.top() - words.bottom() < 80.0,
            "the Toolbox card follows the banner: {words:?} then {next:?}"
        );
    }

    #[test]
    fn a_banners_words_stop_before_its_trailing_button_in_a_narrow_window() {
        let title = "A synthetic title long enough to reach the right end of a narrow banner";
        let sub = "A synthetic second line that is long enough to reach the right end of it too";
        let mut h = Harness::builder()
            .with_size([420.0, 400.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                let t = crate::theme::DARK;
                banner(ui, &t, Mark::Info, title, Some(sub), None, |ui| {
                    let _ = widgets::small_button(ui, ButtonKind::Secondary, "Open the list");
                });
            });
        h.run();
        let button = h.get_by_label("Open the list").rect();
        for words in [title, sub] {
            let words = h.get_by_label(words).rect();
            assert!(
                words.right() <= button.left(),
                "the words {words:?} run under the button {button:?}"
            );
        }
    }

    #[test]
    fn a_section_count_keeps_clear_of_its_title_and_fold_button_in_a_narrow_card() {
        use crate::widgets::sizes;
        let count = LOOT_UPDATED.replace("{days}", "12");
        let header = Arc::new(Mutex::new(egui::Rect::NOTHING));
        let mut h = {
            let (count, header) = (count.clone(), header.clone());
            Harness::builder()
                .with_size([340.0, 100.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    *header.lock().unwrap() =
                        section_with(ui, SECTION_LOOT, Some(false), &count).rect;
                })
        };
        h.run();
        let header = *header.lock().unwrap();
        let font = egui::FontId::new(
            sizes::SECTION_TITLE_SIZE,
            egui::FontFamily::Name(crate::theme::SEMIBOLD.into()),
        );
        let title = h.ctx.fonts_mut(|f| {
            f.layout_no_wrap(SECTION_LOOT.to_uppercase(), font, egui::Color32::WHITE)
                .size()
                .x
        });
        let title_end = header.left()
            + sizes::SECTION_PADDING_LEFT
            + sizes::SECTION_BAR_WIDTH
            + sizes::SECTION_BAR_GAP
            + title;
        let words = h.get_by_label(&count).rect();
        assert!(
            words.left() >= title_end,
            "the count {words:?} runs into the title, which ends at {title_end}"
        );
        assert!(
            words.right() <= header.right() - sizes::SECTION_PADDING - sizes::FOLD_SIZE,
            "the count {words:?} runs into the fold button of {header:?}"
        );
    }

    #[test]
    fn update_all_with_only_the_engine_out_starts_the_engine_update() {
        let fake = Arc::new(FakeParts::demo());
        let mut page = checked_page(fake.clone());
        page.state.update = Update::Checked {
            raul: "0.5.0".into(),
            newer: None,
        };
        assert_eq!(page.state.next_step(), None, "the Toolbox has no step");
        let mut h = page_harness(page);
        h.run_steps(4);
        h.get_by_label(UPDATE_ALL).click();
        wait_for_part_call(&mut h, || fake.calls(), "update-engine 0.25.0");
        assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
    }

    /// Whether the one button labelled `label` cannot be pressed.
    fn disabled(h: &Harness<'static, App>, label: &str) -> bool {
        h.get_by_label(label).accesskit_node().is_disabled()
    }

    /// Runs frames until no progress bar is left on screen: the change has answered.
    fn wait_for_the_change_to_end(h: &mut Harness<'static, App>) {
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_role(egui::accesskit::Role::ProgressIndicator)
                .is_none()
            {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the change never ended");
    }

    #[test]
    fn a_slow_use_of_a_build_shows_it_runs_and_takes_no_second_press() {
        let slow = Arc::new(Slow::new(Duration::from_millis(500)));
        let mut h = page_harness(checked_page(slow.clone()));
        h.run_steps(4);
        h.get_by_label(SECTION_BUILDS).click();
        h.run_steps(4);
        assert!(!disabled(&h, USE_BUILD));
        h.get_by_label(USE_BUILD).click();
        h.run_steps(2);
        assert!(
            h.query_by_role(egui::accesskit::Role::ProgressIndicator)
                .is_some(),
            "the build's row shows the change runs"
        );
        let engine = UPDATE_TO.replace("{version}", "0.25.0");
        for label in [USE_BUILD, REMOVE_BUILD, UPDATE_LOOT, UPDATE_ALL, &engine] {
            assert!(disabled(&h, label), "{label} waits for the change");
        }
        h.get_by_label(USE_BUILD).click();
        h.get_by_label(REMOVE_BUILD).click();
        h.run_steps(2);
        wait_for_the_change_to_end(&mut h);
        assert_eq!(slow.calls(), ["use-build 0.23.0"], "one press, one call");
        assert!(!disabled(&h, USE_BUILD), "the answer landed");
    }

    #[test]
    fn a_slow_removal_of_a_build_shows_it_runs() {
        let slow = Arc::new(Slow::new(Duration::from_millis(500)));
        let mut h = page_harness(checked_page(slow.clone()));
        h.run_steps(4);
        h.get_by_label(SECTION_BUILDS).click();
        h.run_steps(4);
        h.get_by_label(REMOVE_BUILD).click();
        h.run_steps(2);
        assert!(
            h.query_by_role(egui::accesskit::Role::ProgressIndicator)
                .is_some()
        );
        assert!(disabled(&h, REMOVE_BUILD));
        wait_for_the_change_to_end(&mut h);
        assert_eq!(slow.calls(), ["remove-build 0.23.0"]);
    }

    #[test]
    fn the_engine_change_list_opens_on_a_press_of_the_engine_row() {
        let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
        h.run_steps(4);
        press_row(&mut h, ENGINE_LABEL);
        h.run_steps(4);
        assert!(h.query_by_label(IN_ENGINE_UPDATE).is_some());
        assert!(h.query_all_by_label(ENGINE_LABEL).next().is_some());
    }
}
