// SPDX-License-Identifier: GPL-3.0-only
//! System (the Versions page): raul's own version, the update check, the engine and the load order rules, and where
//! the game and the storage are (`SystemPage.vue`).
//!
//! Updates shows the notices and job cards of a check or an update, then the load order rules, the Toolbox and the
//! engine as rows that open their release notes; Folders shows the game and the storage folders. It runs
//! `raul update check`, which reads the release list and downloads nothing. Every packaged Component comes with raul
//! and changes only when raul does, so no Component version and no per-Component action is shown. Nothing reaches
//! the network before that click.
//!
//! Where the app differs from the demo: the bar keeps the one main action (Update all, Install, Restart or Try again;
//! the check when nothing is due) and puts Check again in the ⋮ menu beside it, and has no Technical info (the app
//! has no such block); Cancel is in the job card; the rules row always offers its update, because the Toolbox cannot
//! tell that the masterlist moved on; the engine builds, which the demo lacks, are a folded group under the rows; the
//! Update buttons carry the version in their words, since a screen reader reads a button without its row.
//!
//! The page is drawn from the `ui` components in the frame's slots: this file holds what the page knows and does,
//! `view.rs` what it shows as plain data, `snapshot.rs` how the state becomes that data, `slots.rs` how the
//! components draw it and `folders.rs` the Folders tab.

mod folders;
mod slots;
mod snapshot;
#[cfg(test)]
mod tests;
mod view;

use super::settings::{Pending, WAITING, failure_of, start, without_command_hints};
use super::{Fixture, Page, PageCx, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::widgets::Tone;
use eframe::egui::{self, RichText};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::settings::{Config, Fetch, Key, Save};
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
use view::{Act, Snapshot, Tab};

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
    TAB_UPDATES = "Updates";
    TAB_FOLDERS = "Folders";
    ROLE_ENGINE = "Runs the game";
    ENGINE_LABEL = "Engine";
    ENGINE_UNAVAILABLE = "Not available in this build";
    DEV_BUILD = "Dev build";
    WHATS_NEW = "What's new";
    WITH_UPDATE = "With the update";
    IN_ENGINE_UPDATE = "In the engine update";
    INSTALLED_TAG = "Installed";
    SECTION_BUILDS = "Engine builds";
    IN_USE = "In use";
    USE_BUILD = "Use this build…";
    REMOVE_BUILD = "Remove…";
    BUILDS_NOTE = "Older builds stay so you can go back if a new one misbehaves.";
    RULES_ROW = "Load order rules";
    RULES_SUB = "Keeps mods in the right order";
    RULES_DETAIL = "What's new";
    RULES_UPDATED_ONE = "updated 1 day ago";
    RULES_UPDATED = "updated {days} days ago";
    RULES_NEVER = "never updated";
    RULES_UPDATING = "Updating…";
    RULES_UP_TO_DATE = "Up to date · {updated}";
    RULES_NEW = "Update available · {n} new messages";
    RULES_MESSAGES = "Messages";
    RULES_NO_MESSAGES = "None are new";
    RULES_MESSAGES_COUNT = "{n} new messages";
    RULES_USED_KEY = "Used by";
    RULES_USED = "Sort on Load order";
    UPDATE_RULES = "Update rules";
    ROLE_TOOLBOX = "This app";
    UPDATE_TO = "Update to {version}";
    UPDATE_ALL = "Update all";
    TRY_AGAIN = "Try again";
    CHECK_AGAIN = "Check again";
    INSTALL = "Install update";
    RESTART = "Restart";
    TOOLBOX_LABEL = "Raul's Toolbox";
    TOOLBOX_CURRENT = "Up to date · {version}";
    TOOLBOX_UPDATE = "Update available · {from} → {to}";
    VERSION_UNKNOWN = "Version unknown";
    TITLE_READY = "Ready to install";
    TITLE_UPDATED = "Updated to {version}";
    TITLE_WENT_BACK = "Went back";
    TITLE_NOT_HERE = "Updates come from elsewhere";
    TITLE_CHECKING = "Checking for updates…";
    AVAILABLE_TOOLBOX = "Raul's Toolbox {version}";
    AVAILABLE_ENGINE = "engine {version}";
    AVAILABLE_AND = "{first} and {second}";
    AVAILABLE_ONE = "{what} is ready";
    AVAILABLE_MANY = "{what} are ready";
    GO_BACK = "Go back to {version}…";
    UPDATING_TO = "Updating to {version}";
    STEP_OF = "Step {n} of 4 · {stage}";
    ENGINE_UPDATING = "Updating the engine to {version}";
    ENGINE_KEEPS = "The game keeps running on {current} until the next start.";
    ENGINE_STAGE_INSTALLING = "Installing next to {current}";
    ENGINE_STAGE_STARTS = "Checking that it starts";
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
    PARTS_UNREAD = "The engine and the rules could not be read";
    FOLDER_FNV = "Fallout: New Vegas";
    FOLDER_FO3 = "Fallout 3";
    FOLDER_STORE = "Toolbox storage";
    FOLDER_NONE = "Not set";
    FOLDER_FOUND = "Found";
    FOLDER_NOT_FOUND = "Not found";
    FOLDER_OPTIONAL = "Optional";
    FOLDER_SAVING = "Saving";
    FOLDERS_READING = "Reading the folders";
    NO_DIALOG = "No file dialog can open here. Type the path in the field instead.";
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
    FOLDERS_UNREAD = (
        "The folders could not be read",
        "Nothing changed. The line below says why."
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
    /// The tab that shows.
    tab: Tab,
    /// The Folders tab: the configuration it reads and the room on the storage's drive.
    folders: folders::Folders,
    /// What this frame draws, built once a frame.
    frame: Option<Snapshot>,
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
    /// The load order rules.
    Rules,
    /// The Toolbox itself.
    Toolbox,
    /// The engine.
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
    /// The configuration the Folders tab shows.
    Config,
    /// A folder's save.
    Save(raul_ui_model::pages::settings::Key),
    /// The free room where the storage is.
    Space,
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
                Job::Config | Job::Save(_) | Job::Space => {
                    self.take_folder_answer(cx, job, &result);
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

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        Some(self.draw(ui, shell, cx))
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Versions {
    /// What the page does before it draws: the first reads, the answers that landed and the jobs' progress. Then the
    /// frame's snapshot is built from the result.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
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
        self.first_look(ctx.cumulative_frame_nr());
        self.take_read();
        if self.reading.is_some() {
            // A read that lands has to be seen: nothing else asks for the frame.
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        if self.state.update == Update::Failed(WAITING.what.to_owned()) {
            // The check cannot run from this window yet; it is not tried again on every frame.
            self.state.update = Update::Idle;
        }
        self.folders_step(cx);
        self.frame = Some(self.snapshot());
    }

    /// Draws the page in the frame's slots: what happened since the last frame is taken in, the snapshot is built
    /// once, and the slots draw it and act on what the person pressed.
    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(&ui.ctx().clone(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }

    /// Does what the person did.
    fn apply(&mut self, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Tab(tab) => {
                    self.tab = tab;
                    if tab == Tab::Folders {
                        self.read_folders(cx);
                    }
                }
                Act::Check => self.check_updates(cx),
                Act::Primary => self.do_primary(cx),
                Act::Cancel => {
                    if let Some(id) = self.running {
                        let _ = cx.jobs.cancel(id);
                    }
                }
                Act::Open(part) => self.open = toggled(self.open, part),
                Act::UpdateToolbox => self.run_toolbox(cx),
                Act::GoBack => self.go_back(cx),
                Act::UpdateEngine => self.update_engine_now(),
                Act::UpdateRules => self.change(Change::Loot),
                Act::ToggleBuilds => self.builds_open = !self.builds_open,
                Act::UseBuild(version) => self.change(Change::UseBuild(version)),
                Act::RemoveBuild(version) => self.change(Change::RemoveBuild(version)),
                Act::RetryParts => self.reread(),
                Act::Commit(key, path) => self.commit_folder(cx, key, path),
                Act::Browse(key) => self.browse_folder(cx, key),
                Act::OpenFolder(key) => self.open_folder(cx, key),
                Act::RetryFolders => self.read_folders(cx),
            }
        }
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Versions,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::bar(ui, &snap.bar, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::body(ui, &snap, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }

    fn over(&mut self, _ui: &mut egui::Ui) {}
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

    /// The engine's version and the update out for it, once the parts are read.
    fn engine_line(&self) -> Option<EngineLine> {
        match &self.parts {
            Fetch::Ready(r) => Some(EngineLine {
                version: r.engine.version.clone(),
                update_to: r.engine.update_to.clone(),
            }),
            _ => None,
        }
    }
}

/// The part whose list is open after a press on `part`'s row: it opens, or closes when it is open already.
fn toggled(open: Option<Part>, part: Part) -> Option<Part> {
    if open == Some(part) { None } else { Some(part) }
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
pub fn section_words(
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

/// The engine's version and the update out for it.
struct EngineLine {
    version: String,
    update_to: Option<String>,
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

/// What a finished `raul update check` answered, or why there is none: the command failed, or its answer is not the
/// document. The release list is the network's, so its answer may be anything.
fn update_answer(out: &Output) -> Result<(Shipped, Option<Release>), String> {
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse_update(&out.stdout).map_err(|_| UPDATE_FAILED.detail.to_owned())
}

/// The states the tests run.
#[allow(clippy::too_many_lines)]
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
        Fixture::new("update-rules-open", {
            let mut page = checked(Some(newer.clone()));
            page.open = Some(Part::Rules);
            page.checked_at = Some(Instant::now());
            page
        }),
        Fixture::new("parts-unread", {
            let mut page = checked(Some(newer.clone()));
            page.parts = Fetch::Failed("The engine could not be read.".to_owned());
            page
        }),
    ];
    vec.extend(step_fixtures(&shipped, &newer, &demo));
    vec.extend(folder_fixtures(&shipped));
    vec
}

/// The Folders tab in its states: the folders found, a path the configuration refused, the read on its way and
/// the read that failed.
fn folder_fixtures(shipped: &Shipped) -> Vec<Fixture> {
    let page = |folders: folders::Folders| {
        let mut page = Versions::with(State {
            shipped: Fetch::Ready(shipped.clone()),
            ..State::default()
        });
        page.tab = Tab::Folders;
        page.folders = folders;
        page
    };
    let config = Config::with(
        "/users/player/.config/raul/config.toml",
        &[
            (Key::NewVegas, "/games/Fallout New Vegas"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    );
    let mut refused = folders::Folders::with(config.clone(), Some(142_000_000_000));
    if let Some(field) = refused.state.field_mut(Key::Fallout3) {
        "/games/not-a-game".clone_into(&mut field.draft);
        field.save = Save::Refused("That folder holds no Fallout 3.".to_owned());
    }
    vec![
        Fixture::new(
            "folders",
            page(folders::Folders::with(config, Some(142_000_000_000))),
        ),
        Fixture::new("folders-refused", page(refused)),
        Fixture::new("folders-reading", page(folders::Folders::reading())),
        Fixture::new(
            "folders-failed",
            page(folders::Folders::failed(
                "raul config list: the configuration file cannot be read.",
            )),
        ),
    ]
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
