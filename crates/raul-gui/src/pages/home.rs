// SPDX-License-Identifier: GPL-3.0-only
//! Home: what is ready, what needs a look, and the launch panel (UI-RULES G2, G3, G5).
//!
//! The readiness rows show the paths of Settings, TTW and the two pages of the Play group,
//! each one click from the page that fixes it. The chips above them list what needs attention. Play runs
//! `raul run nv-rs`; when the setup misses a step, Play says which and its Fix opens the page that sets it up
//! (UI-RULES G3). The panel and the header say "Ready to play" and "All set" only when readiness holds.
//! On a first run, with no New Vegas folder set, Home opens the setup wizard once.
//!
//! The status mark at the end of this file (colour, icon and word, UI-RULES C3) is shared with Settings, Versions
//! and the wizard.

mod page;
mod slots;
mod snapshot;
#[cfg(test)]
mod tests;
mod view;

use super::shared::{
    Pending, UNREADABLE, Visits, failure_of, read_config, settle, share_config, start,
};
use super::{Fixture, Page, PageCx, ShellState, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::Dialog;
use crate::mark::Mark;
use eframe::egui;
use raul_core::checks::{self, CheckId, SetupState};
use raul_core::playtime::{Playtime, duration_text};
use raul_core::stability::{Banner, Setup, Stability, signature};
use raul_ui_model::job::JobState;
use raul_ui_model::pages::home::{
    Block, Launch, Level, Readiness, Row, RowId, State, Step, TTW_MOD, Why, doctor_command,
    load_order_command, parse_order_errors, stop_command,
};
use raul_ui_model::pages::lod::masters_words;
use raul_ui_model::pages::mods::{
    generated_command, list_command, parse_generated, parse_list, stable_revert_command,
};
use raul_ui_model::pages::settings::{Command, Config, Fetch, Key};
use raul_ui_model::pages::{Attention, PageId, View};
use raul_ui_model::profiles::Profiles;
use raul_ui_service::Output;

crate::texts!(TEXTS {
    STATE_CHECKING = "Checking this profile";
    STATE_READY = "Ready to play";
    STATE_WARNINGS = "Ready, with warnings";
    STATE_ATTENTION = "Needs attention";
    STATE_RUNNING = "Playing";
    STATE_STARTING = "Starting the game";
    STATE_STOPPED = "Play stopped";
    STATE_STARTING_HEADER = "Starting";
    PLAY_STARTING = "Starting…";
    STATE_STOPPED_HEADER = "Play stopped by a check";
    LINE_STARTING = "Loading your mods";
    LINE_WARNINGS = "Play shows them before it starts";
    LINE_ATTENTION = "Play checks first and shows the fix";
    LINE_PLAY_WARNED = "You can play, or fix these first";
    LINE_PLAY_STOPPED = "Fix the failed check";
    CHECK_WARNED = "Before you play: {n}";
    CHECK_WARNED_ONE = "1 warning";
    CHECK_WARNED_MANY = "{n} warnings";
    CHECK_STOPPED = "Play stopped: {n}";
    CHECK_STOPPED_ONE = "1 check failed";
    CHECK_STOPPED_MANY = "{n} checks failed";
    CHECK_AGAIN = "Check again";
    PLAY_ANYWAY = "Play anyway";
    CANCEL = "Cancel";
    WHY_UNREADABLE = "Could not be read";
    WHY_NOT_SET = "Not set";
    WHY_INSTANCE = "Not set up";
    WHY_ORDER = "Needs a look";
    ROW_SETTINGS = "Settings";
    ROW_MOD_SETUP = "Mod setup";
    STATE_NOT_READY = "Not ready yet";
    WHY_NO_SETTINGS = "the settings could not be read";
    WHY_NO_INSTANCE = "the Instance folder is not there yet";
    SECTION_SETUP = "Setup";
    ROW_NEW_VEGAS = "Fallout: New Vegas";
    ROW_STORAGE = "Toolbox storage";
    ROW_TTW = "Tale of Two Wastelands";
    MARK_NOT_ADDED = "Not installed";
    ROW_LOAD_ORDER = "Load order";
    ROW_LOD = "LOD";
    DETAIL_GAME_NOT_SET = "Not set. Point the Toolbox at your game.";
    DETAIL_STORAGE_NOT_SET = "Not set. Pick where the Toolbox keeps its files.";
    DETAIL_CHECKING = "Checking";
    DETAIL_TTW_READY = "Sources set. Ready when you are.";
    DETAIL_TTW_NEEDS = "Optional. Needs Fallout 3 and the TTW installer.";
    DETAIL_LOAD_ORDER = "Sorted and reviewed on its own page";
    DETAIL_TTW_INSTALLED = "Installed: the Mod is in your mod list.";
    DETAIL_ORDER_VALID = "The Doctor finds no error in the load order.";
    DETAIL_LOD_GENERATED = "A generated LOD Mod is in your mod list.";
    DETAIL_LOD = "Generated and checked on its own page";
    DETAIL_LOD_STALE = "Mods or the load order changed since the last build. Rebuild it on the LOD page.";
    WORD_LOD_STALE = "Out of date";
    DETAIL_LOD_MASTERS = "{words}. The LOD is built without them. Open the LOD page to see which, and where to fix it.";
    WORD_LOD_MASTERS = "{n} left out";
    MARK_OK = "OK";
    MARK_INSTALLED = "Installed";
    MARK_WARNING = "Warning";
    MARK_PROBLEM = "Problem";
    MARK_NOT_SET = "Not set";
    MARK_NOT_CHECKED = "Not checked";
    MARK_CHECKING = "Checking";
    FIX = "Fix";
    ROW_TOOLBOX = "Raul's Toolbox";
    UPDATE = "Update";
    TOOLBOX_AVAILABLE = "{version} available";
    NEXT_TOOLBOX = "Raul's Toolbox {version}: Update available";
    STOP_ASKED_STATUS = "Asked the game to stop";
    STOP_FAILED_TOAST = "The game could not be asked to stop. Home says why.";
    PLAYED_TOAST = "Played {time}. Added to your playtime";
    STARTED_STATUS = "The game was started.";
    RAUL_READY = "All set. Go on, the Mojave's waiting.";
    RAUL_ENDED_STOPPED = "The game was stopped as asked. Ready when you are.";
    RAUL_ENDED = "The game has ended. Ready when you are.";
    BUILD_LOD = "Build LOD";
    REBUILD_LOD = "Rebuild LOD";
    REVERT_TITLE = "Go back to the last stable setup?";
    REVERT_COST = "Your mods go back to how they were when the last stability test passed. Every change made since then is undone, newest first.";
    REVERT_ACTION = "Go back";
    REVERT_DONE_TOAST = "Back at the last stable setup";
    TAG_STABLE = "Tested stable";
    TAG_UNTESTED = "Not tested yet";
    ROW_MODS = "Mods";
    ROW_ENGINE = "Engine";
    MODS_ON = "{on} of {total} on";
    OUT_OF_ORDER = "{n} out of order";
    JOB_TITLE = "Checking before play";
    CHECK_OF = "Check {n} of {total}";
    CHECKS_TITLE = "Checks";
    LAST_PLAYED_TITLE = "Last played";
    IN_ALL = "{total} in all";
    DAY_TODAY = "Today";
    DAY_YESTERDAY = "Yesterday";
    DAYS_AGO = "{n} days ago";
    REVIEW = "Review";
    ADD = "Add";
    LOD_NOT_BUILT = "Not built yet";
    DETAIL_COPY_ROW = "{name}: {why}";
});

/// The redesign names the profile on Home (F-HOME-03), so this lives outside the catalogue, whose
/// `no_screen_says_profile` check dates from before it.
const DEFAULT_PROFILE: &str = "Default";

crate::errors!(ERRORS {
    PLAY_UNREADABLE = (
        "The settings could not be read",
        "Open Settings to see why, then press Play again."
    );
    PLAY_NO_STORAGE = (
        "No storage folder is set",
        "Set it in Settings; it holds the Instance the game runs from."
    );
    RUN_FAILED = (
        "The game did not start",
        "Nothing else changed. The line below says why."
    );
});

/// The Home page.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Home {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    /// The shell's Play arrived while the reads were still on their way.
    play_waiting: bool,
    /// What the last press on Play found: shown as a card above the status card.
    check: Option<PlayCheck>,
    /// When the game was started from this page, while it is believed to run: Home looks at the Instance lock
    /// from then on to see when it ends.
    watching: Option<Watch>,
    /// The Instance the game was started in: Stop and the look at the lock use it until the game ends, whatever the
    /// settings say by then.
    game_instance: Option<String>,
    /// Stop was asked for the game that runs.
    stop_asked: bool,
    /// A Stop was sent and has not been answered yet, so a second click does not send another.
    stop_sent: bool,
    /// The play session of the game that runs, kept until it ends and is recorded once.
    session: Option<raul_core::playtime::Running>,
    /// The profiles, once known; the active one is named on the status card. Saved in the state file; it names
    /// "Default" while no list exists.
    pub profiles: Option<Profiles>,
    /// Known-stable setups and dismissed banners of the active profile; saved in the state file.
    pub stability: Stability,
    /// Finished play sessions; saved in the state file.
    pub playtime: Playtime,
    /// The Toolbox release the update check found, as the System page last said; `None` while none is known.
    toolbox_update: Option<String>,
    /// The name of the version the active profile is on, once `raul versions list` was read.
    version_name: Option<String>,
    /// The Instance's mods in order with their enabled state, once read.
    mod_list: Option<Vec<(String, bool)>>,
    /// Why the mod list could not be read, once a read was asked for and failed: the Mods row says it instead of
    /// vanishing, and the TTW row stops calling what it has not read "Not installed".
    mods_error: Option<String>,
    /// Why the generated LOD could not be read, once a read was asked for and failed: the LOD row says it instead of
    /// a "Not checked" that a read nobody asked for says too.
    lod_error: Option<String>,
    /// A stability test passed or the settings were read again, so "Revert to last stable" is looked up anew.
    revert_stale: bool,
    /// The shell's Instance and the number of finished writing jobs at the last such look.
    revert_seen: (Option<String>, usize),
    /// The last Profile the shell named: a switch to another one looks the stable point up anew.
    revert_profile: String,
    /// The change events the status rows follow (ADR-0032).
    live: crate::live::Live,
    /// What the page shows this frame, while the slots draw it.
    frame: Option<view::Snapshot>,
}

/// What Home's status rows show of the Instance: its Mods (TTW among them), its load order and its generated LOD.
const LIVE: &[raul_ui_service::Topic] = &[
    raul_ui_service::Topic::Mods,
    raul_ui_service::Topic::Plugins,
    raul_ui_service::Topic::Lod,
];

/// The reads of the Instance that the status rows show.
const INSTANCE_READS: [Job; 4] = [Job::LoadOrder, Job::OrderErrors, Job::Mods, Job::Generated];

/// The wait for the end of a game that was started from Home.
#[derive(Debug, Clone, Copy)]
struct Watch {
    started: std::time::Instant,
    last: Option<std::time::Instant>,
}

/// How long after the start Home waits before it believes the lock: the game takes the lock over from `raul run`.
const GRACE: std::time::Duration = std::time::Duration::from_secs(3);

/// How often Home looks at the lock while a game runs.
const WATCH_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// Whether `profile` of the Instance (its default one while the window names none) has a stable point a revert can
/// reach. The revert names the window's Profile, so the look does too.
fn revert_reaches(instance: &str, profile: &str) -> bool {
    let root = std::path::Path::new(instance);
    let named = Some(profile).filter(|p| !p.is_empty());
    raul_core::stable_point::resolve_profile(root, named)
        .is_ok_and(|p| raul_core::stable_point::plan(root, &p).is_ok())
}

/// Whether a game started by `raul run` still runs in the Instance: the Instance lock names a live process whose
/// command is a run. A lock of another command (a stage, an install) is not a game.
fn game_runs(instance: &str) -> bool {
    nvmod_run::InstanceLock::read(std::path::Path::new(instance))
        .is_some_and(|h| h.command.starts_with("run") && nvmod_run::pid_alive(h.pid))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Config,
    LoadOrder,
    OrderErrors,
    Mods,
    Generated,
    Version,
    Run,
    Stop,
    Revert,
}

const REVERT_DIALOG: &str = "home-revert-stable";

impl Home {
    /// Home in `state`, as a fixture shows it.
    pub fn with(state: State) -> Home {
        Home {
            state,
            ..Home::default()
        }
    }

    fn load(&mut self, cx: &mut PageCx<'_>, first: bool) {
        self.state.instance_exists = None;
        self.state.load_order = Fetch::Idle;
        self.state.order_errors = Fetch::Idle;
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::Config, id);
                self.state.config = Fetch::Loading;
                if first {
                    settle(cx.jobs);
                }
            }
            Err(e) => {
                // Without the settings there are no paths, so no other read could even be asked for. Home settles
                // on this answer instead of waiting for reads that were never started.
                self.state.config = Fetch::Failed(e.what.to_owned());
                self.settle_without_paths(WHY_NO_SETTINGS.to_owned());
            }
        }
    }

    /// Settles the reads that run against the settings' paths, with the reason they were not asked for.
    fn settle_without_paths(&mut self, why: String) {
        self.state.instance_exists = Some(false);
        self.state.load_order = Fetch::Failed(why.clone());
        self.state.order_errors = Fetch::Failed(why);
    }

    /// Settles the reads that run against the Instance folder: an Instance that is not there has no load order to
    /// read.
    fn settle_without_instance(&mut self) {
        self.state.instance_exists = Some(false);
        self.state.load_order = Fetch::Failed(WHY_NO_INSTANCE.to_owned());
        self.state.order_errors = Fetch::Failed(WHY_NO_INSTANCE.to_owned());
    }

    /// Reads the load order once the Instance is known: an Instance that does not exist yet has none.
    fn load_instance(&mut self, cx: &mut PageCx<'_>, config: &Config) {
        self.revert_stale = true;
        let Some(instance) = config.get(Key::Instance) else {
            self.settle_without_instance();
            return;
        };
        if !std::path::Path::new(instance).exists() {
            self.settle_without_instance();
            return;
        }
        self.state.instance_exists = Some(true);
        self.live.catch_up(cx.jobs.bus());
        match start(cx, &load_order_command(instance)) {
            Ok(id) => {
                self.pending.add(Job::LoadOrder, id);
                self.state.load_order = Fetch::Loading;
            }
            Err(e) => self.state.load_order = Fetch::Failed(e.what.to_owned()),
        }
        match start(cx, &doctor_command(instance)) {
            Ok(id) => {
                self.pending.add(Job::OrderErrors, id);
                self.state.order_errors = Fetch::Loading;
            }
            Err(e) => self.state.order_errors = Fetch::Failed(e.what.to_owned()),
        }
        // Whether TTW and a generated LOD Mod are in the Instance comes from its mod list, not from this session.
        self.state.ttw_installed = None;
        self.state.lod_generated = None;
        self.mod_list = None;
        self.mods_error = None;
        self.lod_error = None;
        match start(cx, &list_command(instance)) {
            Ok(id) => self.pending.add(Job::Mods, id),
            // A read that could not even be asked for is a read that failed, and the Mods row says so.
            Err(e) => self.mods_error = Some(e.what.to_owned()),
        }
        // The version's name is only a word on the hero line: its read is not one the checks wait for, and a failed
        // read leaves the line as it was.
        if let Ok(id) = start(
            cx,
            &raul_ui_model::pages::profile_versions::list_command(instance),
        ) {
            self.pending.add(Job::Version, id);
        }
        match start(cx, &generated_command(instance)) {
            Ok(id) => self.pending.add(Job::Generated, id),
            // As with the mod list: the LOD row says the read failed rather than leaving "Not checked" to mean both.
            Err(e) => self.lod_error = Some(e.what.to_owned()),
        }
    }

    /// Reads the Instance's rows again when another page, a job or a change outside the app changed them (ADR-0032).
    /// Each row keeps what it showed until its new answer is in: nothing goes back to "Checking".
    fn follow_changes(&mut self, cx: &mut PageCx<'_>) {
        let ready = !self.state.reading() && INSTANCE_READS.iter().all(|j| !self.pending.has(*j));
        if self.live.poll(cx, LIVE, ready).is_none() || self.state.instance_exists != Some(true) {
            return;
        }
        let Some(instance) = self
            .state
            .config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(str::to_owned)
        else {
            return;
        };
        let commands = [
            load_order_command(&instance),
            doctor_command(&instance),
            list_command(&instance),
            generated_command(&instance),
        ];
        for (job, command) in INSTANCE_READS.into_iter().zip(commands) {
            if let Ok(id) = start(cx, &command) {
                self.pending.add(job, id);
            }
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Config => match read_config(&result) {
                    Ok(config) => {
                        self.load_instance(cx, &config);
                        self.state.config = Fetch::Ready(config);
                    }
                    Err(why) => {
                        // The answer said no: the paths are not known, so nothing else was read.
                        self.state.config = Fetch::Failed(why);
                        self.settle_without_paths(WHY_NO_SETTINGS.to_owned());
                    }
                },
                Job::LoadOrder => {
                    self.state.load_order = match &result {
                        Ok(out) if out.code == Some(0) => Fetch::Ready(()),
                        Ok(out) => Fetch::Failed(failure_of(out)),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                }
                Job::OrderErrors => {
                    self.state.order_errors = match &result {
                        Ok(out) => parse_order_errors(&out.stdout)
                            .map_or_else(|_| Fetch::Failed(failure_of(out)), Fetch::Ready),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                }
                Job::Mods => self.take_mods(&result),
                Job::Generated => self.take_generated(&result),
                Job::Version => {
                    self.version_name = result
                        .ok()
                        .filter(|out| out.code == Some(0))
                        .and_then(|out| {
                            raul_ui_model::pages::profile_versions::parse_list(&out.stdout).ok()
                        })
                        .and_then(|listed| listed.current.map(|v| v.name));
                }
                Job::Revert => self.reverted(cx, &result),
                Job::Stop => {
                    self.stop_sent = false;
                    // The game ends between two frames; Home reads its state again.
                    if let Err(why) = &result {
                        self.state.launch = Launch::Failed(why.clone());
                        cx.shell.toast(STOP_FAILED_TOAST);
                    } else if let Ok(out) = &result
                        && out.code != Some(0)
                    {
                        self.state.launch = Launch::Failed(failure_of(out));
                        cx.shell.toast(STOP_FAILED_TOAST);
                    } else {
                        cx.shell.status = Some(STOP_ASKED_STATUS.to_owned());
                        self.stop_asked = true;
                        // A Stop before this one may have failed: what Home says now is that the game runs, until it ends.
                        if self.watching.is_some() {
                            self.state.launch = Launch::Started;
                        }
                    }
                }
                Job::Run => {
                    self.state.launch = match &result {
                        Ok(out) if out.code == Some(0) => {
                            cx.shell.status = Some(STARTED_STATUS.to_owned());
                            self.stop_asked = false;
                            self.watching = Some(Watch {
                                started: std::time::Instant::now(),
                                last: None,
                            });
                            self.session =
                                Some(self.playtime.start(self.profile_name(), now_secs()));
                            Launch::Started
                        }
                        Ok(out) => Launch::Failed(failure_of(out)),
                        Err(why) => Launch::Failed(why.clone()),
                    };
                }
            }
        }
    }

    /// The Instance's mod list arrived. An answer that said no is a failed read, not a mod list of nothing: the
    /// Mods row says so.
    fn take_mods(&mut self, result: &Result<Output, String>) {
        let read = match result {
            Ok(out) if out.code == Some(0) => parse_list(&out.stdout).map_err(|_| failure_of(out)),
            Ok(out) => Err(failure_of(out)),
            Err(why) => Err(why.clone()),
        };
        match read {
            Ok((_, mods)) => {
                self.state.ttw_installed = Some(mods.iter().any(|m| m.name == TTW_MOD));
                self.mod_list = Some(
                    mods.iter()
                        .filter(|m| !m.separator && !m.foreign)
                        .map(|m| (m.name.clone(), m.enabled))
                        .collect(),
                );
                self.mods_error = None;
            }
            Err(why) => self.mods_error = Some(why),
        }
    }

    /// The generated LOD arrived. An answer that said no is a failed read, not an empty LOD: the LOD row says so.
    fn take_generated(&mut self, result: &Result<Output, String>) {
        let read = match result {
            Ok(out) if out.code == Some(0) => {
                parse_generated(&out.stdout).map_err(|_| failure_of(out))
            }
            Ok(out) => Err(failure_of(out)),
            Err(why) => Err(why.clone()),
        };
        match read {
            Ok(g) => {
                self.state.lod_generated = Some(!g.mods.is_empty());
                self.lod_error = None;
            }
            Err(why) => self.lod_error = Some(why),
        }
    }

    /// Keeps [`ShellState::can_revert_stable`] true to the Instance. Home is its one owner and looks from
    /// `background`, so every page's banner agrees whether Home was ever drawn: when the Instance or the Profile
    /// changes, a writing job ends, a stability test passes or the settings are read again.
    fn look_for_stable_point(&mut self, cx: &mut PageCx<'_>) {
        let writes = cx
            .jobs
            .table()
            .jobs()
            .iter()
            .filter(|j| j.writes && matches!(j.state, JobState::Finished(_)))
            .count();
        let seen = (cx.shell.instance.clone(), writes);
        // The shell names no Profile before it draws its first page: naming one then is no switch.
        let profile = &cx.shell.active_profile;
        let switched = !self.revert_profile.is_empty() && *profile != self.revert_profile;
        if !profile.is_empty() {
            self.revert_profile.clone_from(profile);
        }
        if !std::mem::take(&mut self.revert_stale) && !switched && seen == self.revert_seen {
            return;
        }
        self.revert_seen = seen;
        cx.shell.can_revert_stable = self
            .revert_instance(cx)
            .is_some_and(|i| revert_reaches(&i, &cx.shell.active_profile));
    }

    /// The Instance a revert is about: the shell's, else the one in the settings this page read.
    fn revert_instance(&self, cx: &PageCx<'_>) -> Option<String> {
        cx.shell.instance.clone().or_else(|| self.instance_folder())
    }

    /// Follows a game started from here: once the Instance lock no longer names it, Home leaves the running state
    /// and says how it ended.
    fn follow_game(&mut self, cx: &mut PageCx<'_>) {
        let ctx = cx.repaint.clone().unwrap_or_default();
        // A refused Stop leaves the failure on Home, but the game still runs: keep following it.
        let following = self.state.launch == Launch::Started
            || (matches!(self.state.launch, Launch::Failed(_)) && self.watching.is_some());
        if !following {
            self.watching = None;
            return;
        }
        let Some(watch) = self.watching else {
            return;
        };
        let now = std::time::Instant::now();
        let due = now.duration_since(watch.started) >= GRACE
            && watch
                .last
                .is_none_or(|l| now.duration_since(l) >= WATCH_EVERY);
        if !due {
            ctx.request_repaint_after(WATCH_EVERY);
            return;
        }
        let gone = self.running_instance().is_some_and(|i| !game_runs(&i));
        if gone {
            self.watching = None;
            self.game_instance = None;
            self.state.launch = Launch::Ended {
                stopped: self.stop_asked,
            };
            // The session is recorded once, whichever page is open when the game ends.
            if let Some(run) = self.session.take() {
                let secs = self.playtime.stop(run, now_secs()).seconds();
                cx.shell
                    .toast(PLAYED_TOAST.replace("{time}", &duration_text(secs)));
            }
        } else {
            self.watching = Some(Watch {
                last: Some(now),
                ..watch
            });
            ctx.request_repaint_after(WATCH_EVERY);
        }
    }

    /// Tells the shell what the top bar shows and whether its Play is blocked.
    fn share(&self, cx: &mut PageCx<'_>) {
        if let Some(config) = self.state.config.ready() {
            share_config(cx, config);
        }
    }

    /// The Instance of the game that runs: the one it was started in, else the one in the settings.
    fn running_instance(&self) -> Option<String> {
        self.game_instance
            .clone()
            .or_else(|| self.instance_folder())
    }

    /// The Instance folder, once the settings are read.
    fn instance_folder(&self) -> Option<String> {
        self.state
            .config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(str::to_owned)
    }

    /// "Revert to last stable": asks first, because the changes since the stable setup are undone.
    fn ask_revert(&mut self, cx: &mut PageCx<'_>) -> bool {
        let Some(instance) = self.revert_instance(cx) else {
            return false;
        };
        if !revert_offered(cx.shell.can_revert_stable, self.pending_revert()) {
            return false;
        }
        cx.dialogs.open(
            Dialog::confirm(REVERT_DIALOG, REVERT_TITLE, REVERT_COST, REVERT_ACTION)
                .with_command(stable_revert_command(&instance).shown()),
        );
        true
    }

    /// Whether a revert is on its way.
    fn pending_revert(&self) -> bool {
        self.pending.has(Job::Revert)
    }

    /// The person confirmed: take the setup back.
    fn revert(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.revert_instance(cx) else {
            return;
        };
        match start(cx, &stable_revert_command(&instance)) {
            Ok(id) => self.pending.add(Job::Revert, id),
            Err(e) => cx.shell.toast(e.what),
        }
    }

    /// The revert ended: the toast says how, and Home reads the setup again.
    fn reverted(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        match result {
            Ok(out) if out.code == Some(0) => cx.shell.toast(REVERT_DONE_TOAST),
            Ok(out) => cx.shell.toast(revert_failure(out)),
            Err(why) => cx.shell.toast(why.clone()),
        }
        self.state.config = Fetch::Idle;
    }

    /// Pressing Play: start the game, or show on the page what stands in the way: a failed check with its fix, or
    /// the warnings to read before `anyway` starts it. A press is never a silent no-op (UI-RULES G3), and a setup
    /// that misses a step never starts a game.
    fn play(&mut self, cx: &mut PageCx<'_>, anyway: bool) {
        if matches!(self.state.launch, Launch::Starting | Launch::Started)
            || self.watching.is_some()
        {
            return; // A launch is on its way, or its game runs: one game at a time.
        }
        if self.state.reading() {
            // A Play from the top bar that arrived while the reads run starts as soon as they settle.
            self.play_waiting = true;
            return;
        }
        let failed = self.failed_checks();
        if !failed.is_empty() {
            self.check = Some(PlayCheck::Stopped { rows: failed });
            return;
        }
        if !self.state.can_play() {
            return; // Readiness has the last word on starting; `failed_check` has already explained the rest.
        }
        if !anyway && self.warnings() > 0 {
            self.check = Some(PlayCheck::Warned);
            return;
        }
        self.check = None;
        let Some(command) = self.state.run_command() else {
            return;
        };
        let instance = self.instance_folder();
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(Job::Run, id);
                self.game_instance = instance;
                self.state.launch = Launch::Starting;
            }
            Err(e) => self.state.launch = Launch::Failed(e.what.to_owned()),
        }
    }

    /// Stop: asks the running game to end between two frames, so its save flush and shader cache are kept.
    fn stop_game(&mut self, cx: &mut PageCx<'_>) {
        if self.stop_sent {
            return; // The Stop before this one has not been answered yet.
        }
        let Some(instance) = self.running_instance() else {
            cx.shell.toast(STOP_FAILED_TOAST);
            return;
        };
        match start(cx, &stop_command(&instance)) {
            Ok(id) => {
                self.pending.add(Job::Stop, id);
                self.stop_sent = true;
            }
            Err(e) => {
                self.state.launch = Launch::Failed(e.what.to_owned());
                cx.shell.toast(STOP_FAILED_TOAST);
            }
        }
    }

    /// What stands between this press and a game that starts: every check that failed, each as the row it names, what
    /// is wrong with it and the view whose control fixes it. The demo lists them all, so the card's count is the number
    /// of rows under it; the first one is the step readiness names first.
    fn failed_checks(&self) -> Vec<(&'static str, &'static str, View)> {
        if let Some(block) = self.state.block() {
            let (name, why) = match block {
                Block::Unreadable => (ROW_SETTINGS, WHY_UNREADABLE),
                Block::NoGame => (ROW_NEW_VEGAS, WHY_NOT_SET),
                Block::NoStorage => (ROW_STORAGE, WHY_NOT_SET),
            };
            // Nothing else can be read or fixed before this one, so there is nothing else to list.
            return vec![(name, why, block.fix())];
        }
        let mut rows: Vec<(&'static str, &'static str, View)> = Vec::new();
        match self.state.readiness() {
            // Checking is not reached: a press during the reads waits in `play` instead.
            Readiness::Ready | Readiness::Checking => {}
            Readiness::Next(step) => {
                let (name, why) = match step {
                    Step::Game => (ROW_NEW_VEGAS, WHY_NOT_SET),
                    Step::Storage => (ROW_STORAGE, WHY_NOT_SET),
                    Step::Instance => (ROW_STORAGE, WHY_INSTANCE),
                    Step::LoadOrder => (ROW_LOAD_ORDER, WHY_ORDER),
                };
                rows.push((name, why, step.fix()));
            }
        }
        for row in self.state.attention() {
            rows.push((row_title(row.id), mark_word(&row), row.id.home()));
        }
        // One row per check: the step readiness names and the row that marks it are the same check.
        let mut seen: Vec<&'static str> = Vec::new();
        rows.retain(|(name, _, _)| {
            let first = !seen.contains(name);
            if first {
                seen.push(name);
            }
            first
        });
        rows
    }
}

impl Page for Home {
    fn background(&mut self, cx: &mut PageCx<'_>) {
        self.take_answers(cx);
        self.follow_changes(cx);
        // The LOD page checks how up to date the LOD is whenever the mods change; the row follows its last answer.
        self.state.lod_freshness = cx.shell.lod_freshness;
        self.state.lod_masters = cx.shell.lod_left_out;
        self.toolbox_update.clone_from(&cx.shell.toolbox_update);
        self.look_for_stable_point(cx);
        self.follow_game(cx);
        cx.shell.playing_since = self.watching.map(|w| w.started);
        // The top bar's Play has nothing to start while `raul run` is on its way: it shows a busy Starting… then.
        cx.shell.starting_game = self.state.launch == Launch::Starting;
        // The top bar's Stop is sent from here, so it works from every page and is answered once.
        // A Stop that failed leaves the game running, so the next click sends another.
        if std::mem::take(&mut cx.shell.stop_requested)
            && (self.watching.is_some() || self.state.launch == Launch::Started)
        {
            self.stop_game(cx);
        }
    }

    fn restore(&mut self, state: &crate::store::AppState) {
        self.profiles.clone_from(&state.shared.profiles);
        self.playtime.clone_from(&state.shared.playtime);
        self.stability = state.stability();
    }

    fn stability(&self) -> Option<&Stability> {
        Some(&self.stability)
    }

    fn untested_setup(&self) -> bool {
        self.banner_shows()
    }

    fn dismiss_untested(&mut self) {
        if let Some(setup) = self.setup() {
            self.stability.dismiss(signature(&setup));
        }
    }

    fn record_passes(&mut self, passes: &[super::StabilityPass]) {
        self.revert_stale |= !passes.is_empty();
        for p in passes {
            self.stability
                .record_pass(p.signature.clone(), p.label.clone(), p.at_secs);
        }
    }

    fn forget_passes(&mut self, signatures: &[String]) {
        for sig in signatures {
            self.stability.forget(sig);
        }
    }

    fn capture(&self, state: &mut crate::store::AppState) {
        state.shared.playtime.clone_from(&self.playtime);
        state.set_stability(self.stability.clone());
    }

    fn view(&self) -> View {
        View::Page(PageId::Home)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_HOME
    }

    fn state_line(&self) -> String {
        self.headline_for_header().to_owned()
    }

    fn attention(&self) -> Option<Attention> {
        self.state
            .chip()
            .map(|(severity, count)| Attention { severity, count })
    }

    fn nav_facts(&self) -> super::NavFacts {
        super::NavFacts {
            order_errors: self.state.order_errors.ready().copied(),
            // The same fact the Mod setup row of the check reads, so the Stability tests badge never disagrees.
            enabled_mods: self.stable_tag().map(|_| 1),
            known_stable: self.stable_tag(),
            ..super::NavFacts::default()
        }
    }

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.draw(ui, shell, cx)
    }

    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        *task == Task::RevertToStable && self.ask_revert(cx)
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// What a press on Play found that the person should see first, shown as a card above the status card.
#[derive(Debug, Clone, PartialEq, Eq)]
enum PlayCheck {
    /// Checks failed: the game does not start. Every failed check, each with the row it names, what is wrong with it
    /// and the view that fixes it.
    Stopped {
        rows: Vec<(&'static str, &'static str, View)>,
    },
    /// The game can start, but something is worth a look first.
    Warned,
}

/// Seconds since the Unix epoch, as the playtime and stability models take time.
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Home {
    /// The profile Home names: the active one, "Default" while no list was handed over.
    fn profile_name(&self) -> &str {
        self.profiles
            .as_ref()
            .map_or(DEFAULT_PROFILE, |p| p.active().name.as_str())
    }

    /// Hands Home the profiles; the active one shows on the status card.
    #[must_use]
    pub fn with_profiles(mut self, profiles: Profiles) -> Home {
        self.profiles = Some(profiles);
        self
    }

    /// The mod setup as the stability model sees it: the mods read from the Instance, in order, and whether TTW is
    /// in. `None` until the mod list was read. The plugin list is not read by this page, so it stays empty.
    fn setup(&self) -> Option<Setup> {
        Some(Setup {
            mods: self.mod_list.clone()?,
            plugins: Vec::new(),
            ttw: self.state.ttw_installed == Some(true),
        })
    }

    /// Whether the untested-setup banner shows (F-HOME-02).
    fn banner_shows(&self) -> bool {
        self.setup()
            .is_some_and(|s| self.stability.banner_for(&s) == Banner::RecommendTest)
    }

    /// How many things the page asks a look at: the rows that need attention, and the setup when it has mods on
    /// and has not passed a stability test (the demo counts that as a warning).
    fn warnings(&self) -> usize {
        self.state.attention().len() + usize::from(self.stable_tag() == Some(false))
    }

    /// The "Tested stable" / "Not tested yet" tag: `None` when no mod is on, so there is nothing to test.
    fn stable_tag(&self) -> Option<bool> {
        let setup = self.setup()?;
        if setup.mods.iter().all(|(_, on)| !on) {
            return None;
        }
        Some(self.stability.is_known_stable(&signature(&setup)))
    }

    /// The facts the shared checks need that this page knows.
    fn setup_state(&self) -> SetupState {
        let mods = self.mod_list.as_deref().unwrap_or(&[]);
        SetupState {
            mods_total: mods.len(),
            mods_on: mods.iter().filter(|(_, on)| *on).count(),
            out_of_order: self.out_of_order(),
            ..SetupState::default()
        }
    }

    /// How many plugins the Doctor finds out of order; 0 while unknown.
    fn out_of_order(&self) -> usize {
        self.state.order_errors.ready().copied().unwrap_or(0)
    }

    /// The Mods row of the Setup card: its detail, mark and status word, built from the checks. `None` until the
    /// mod list was read; a read that failed says so, so the row does not simply go away.
    fn mods_row(&self) -> Option<(String, Mark, String)> {
        if let Some(why) = &self.mods_error {
            return Some((why.clone(), Mark::Warning, WHY_UNREADABLE.to_owned()));
        }
        self.mod_list.as_ref()?;
        let state = self.setup_state();
        let check = checks::checks(&state)
            .into_iter()
            .find(|c| c.id == CheckId::Mods)?;
        let sub = MODS_ON
            .replace("{on}", &state.mods_on.to_string())
            .replace("{total}", &state.mods_total.to_string());
        let (m, word) = match check.level {
            checks::Level::Ok => (Mark::Ok, MARK_OK.to_owned()),
            checks::Level::Warn => (Mark::Warning, check.reason),
            checks::Level::Fail => (Mark::Problem, check.reason),
        };
        Some((sub, m, word))
    }

    /// A readiness row's mark, hover detail and status word, as the Setup card draws them. A read that failed says so
    /// on its own row: the LOD row would otherwise say "Not checked", which is what a read nobody asked for says too.
    fn row_view(&self, row: &Row) -> (Mark, String, String) {
        let failed = if row.id == RowId::Lod {
            self.lod_error.as_deref()
        } else {
            None
        };
        if let Some(why) = failed {
            return (Mark::Warning, why.to_owned(), WHY_UNREADABLE.to_owned());
        }
        // A mod list that could not be read says nothing about TTW: the row says it was not read, instead of claiming
        // the Mod is not installed.
        if row.id == RowId::Ttw && self.mods_error.is_some() {
            let detail = self.mods_error.clone().unwrap_or_default();
            return (Mark::Unset, detail, MARK_NOT_CHECKED.to_owned());
        }
        if row.why == Why::LodMasters {
            let n = self.state.lod_masters;
            return (
                Mark::Warning,
                DETAIL_LOD_MASTERS.replace("{words}", &masters_words(n)),
                WORD_LOD_MASTERS.replace("{n}", &n.to_string()),
            );
        }
        let word = self
            .out_of_order_word(row)
            .unwrap_or_else(|| mark_word(row).to_owned());
        (mark_of(row.level), row_detail(row), word)
    }

    /// "N out of order" for the Load order row when the checks say so.
    fn out_of_order_word(&self, row: &Row) -> Option<String> {
        if row.id != RowId::LoadOrder {
            return None;
        }
        let check = checks::checks(&self.setup_state())
            .into_iter()
            .find(|c| c.id == CheckId::LoadOrder)?;
        (check.level != checks::Level::Ok)
            .then(|| OUT_OF_ORDER.replace("{n}", &check.count.to_string()))
    }
}

/// Whether the banner offers "Revert to last stable": a stable point the journal can reach exists, and no revert is
/// already on its way. The demo hides the button otherwise.
pub(super) fn revert_offered(has_stable_point: bool, reverting: bool) -> bool {
    has_stable_point && !reverting
}

/// What a refused or failed revert says: the command's own summary, else the last line it printed.
fn revert_failure(out: &Output) -> String {
    serde_json::from_str::<serde_json::Value>(out.stdout.trim())
        .ok()
        .and_then(|doc| doc["summary"].as_str().map(str::to_owned))
        .unwrap_or_else(|| failure_of(out))
}

fn row_title(id: RowId) -> &'static str {
    match id {
        RowId::NewVegas => ROW_NEW_VEGAS,
        RowId::Storage => ROW_STORAGE,
        RowId::Ttw => ROW_TTW,
        RowId::LoadOrder => ROW_LOAD_ORDER,
        RowId::Lod => ROW_LOD,
    }
}

fn row_detail(row: &Row) -> String {
    match &row.why {
        Why::Path(p) => p.clone(),
        Why::Unreadable(m) => m.clone(),
        Why::NotSet if row.id == RowId::Storage => DETAIL_STORAGE_NOT_SET.to_owned(),
        Why::NotSet => DETAIL_GAME_NOT_SET.to_owned(),
        Why::Checking => DETAIL_CHECKING.to_owned(),
        Why::TtwReady => DETAIL_TTW_READY.to_owned(),
        Why::TtwNeedsSources => DETAIL_TTW_NEEDS.to_owned(),
        Why::TtwInstalled => DETAIL_TTW_INSTALLED.to_owned(),
        Why::OrderValid => DETAIL_ORDER_VALID.to_owned(),
        Why::LodGenerated => DETAIL_LOD_GENERATED.to_owned(),
        Why::LodStale => DETAIL_LOD_STALE.to_owned(),
        Why::LodMasters => String::new(),
        Why::OnItsPage if row.id == RowId::Lod => DETAIL_LOD.to_owned(),
        Why::OnItsPage => DETAIL_LOAD_ORDER.to_owned(),
    }
}

fn mark_of(level: Level) -> Mark {
    match level {
        Level::Ok => Mark::Ok,
        Level::Warning => Mark::Warning,
        Level::Problem => Mark::Problem,
        Level::NotSet | Level::Elsewhere => Mark::Unset,
        Level::Checking => Mark::Working,
    }
}

fn mark_word(row: &Row) -> &'static str {
    match (row.level, &row.why) {
        (Level::Warning, Why::LodStale) => WORD_LOD_STALE,
        (Level::Ok, Why::TtwInstalled) => MARK_INSTALLED,
        (Level::Ok, _) => MARK_OK,
        (Level::Warning, _) => MARK_WARNING,
        (Level::Problem, _) => MARK_PROBLEM,
        (Level::NotSet, Why::TtwReady | Why::TtwNeedsSources) => MARK_NOT_ADDED,
        (Level::NotSet, _) => MARK_NOT_SET,
        (Level::Elsewhere, _) => MARK_NOT_CHECKED,
        (Level::Checking, _) => MARK_CHECKING,
    }
}

/// The states the tests run.
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<Fixture> {
    let file = "/users/player/.config/raul/config.toml";
    let all = Config::with(
        file,
        &[
            (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    );
    let mut ttw = all.clone();
    ttw.put(
        Key::Fallout3,
        Some("/games/steamapps/common/Fallout 3 goty".into()),
    );
    ttw.put(
        Key::TtwPackage,
        Some("/users/player/Downloads/ttw-installer.mpi".into()),
    );
    let seen = |s: State| {
        Home::with(State {
            offered_setup: true,
            ..s
        })
    };
    let deep = "/mnt/second-drive/a/very/deeply/nested/library/folder/that/keeps/going/and/going/steamapps/common/Fallout New Vegas";
    let long = Config::with(
        file,
        &[
            (Key::NewVegas, deep),
            (Key::StorageRoot, deep),
            (Key::Instance, deep),
        ],
    );
    // A Play that waits for the reads: the checks before play with their way out.
    let mut waiting = seen(State {
        config: Fetch::Loading,
        ..State::default()
    });
    waiting.play_waiting = true;
    // Play stopped by two checks, and Play with a warning to read first.
    let mut stopped = seen(State::ready(all.clone()));
    stopped.check = Some(PlayCheck::Stopped {
        rows: vec![
            (ROW_STORAGE, WHY_NOT_SET, View::Page(PageId::Settings)),
            (ROW_LOAD_ORDER, WHY_ORDER, View::Page(PageId::LoadOrder)),
        ],
    });
    let mut warned = untested_home(&all);
    warned.check = Some(PlayCheck::Warned);
    vec![
        Fixture::new("play-checking", waiting),
        Fixture::new("play-stopped", stopped),
        Fixture::new("play-warned", warned),
        Fixture::new(
            "checking",
            seen(State {
                config: Fetch::Loading,
                ..State::default()
            }),
        ),
        Fixture::new("first-run", seen(State::ready(Config::with(file, &[])))),
        Fixture::new("ready", seen(State::ready(all.clone()))),
        Fixture {
            name: "no-storage",
            page: Box::new(seen(State::ready(Config::with(
                file,
                &[(Key::NewVegas, "/games/steamapps/common/Fallout New Vegas")],
            )))),
            shell: ShellState {
                new_vegas: Some("/games/steamapps/common/Fallout New Vegas".to_owned()),
                ..ShellState::default()
            },
        },
        untested_fixture(&all),
        Fixture::new(
            "no-instance",
            seen(State {
                instance_exists: Some(false),
                ..State::ready(all.clone())
            }),
        ),
        Fixture::new(
            "bad-load-order",
            seen(State {
                load_order: Fetch::Failed(
                    "the load order could not be read: there is no mod list yet".into(),
                ),
                ..State::ready(all.clone())
            }),
        ),
        Fixture::new("ttw-ready", seen(State::ready(ttw.clone()))),
        Fixture::new(
            "ttw-installed",
            seen(State {
                ttw_installed: Some(true),
                lod_generated: Some(true),
                ..State::ready(ttw)
            }),
        ),
        Fixture {
            name: "error",
            page: Box::new(seen(State {
                config: Fetch::Failed(
                    "the configuration file has schema_version 2; this raul reads 1".into(),
                ),
                ..State::default()
            })),
            shell: ShellState {
                status: Some(UNREADABLE.detail.to_owned()),
                status_error: Some(UNREADABLE),
                ..ShellState::default()
            },
        },
        Fixture::new(
            "starting",
            seen(State {
                launch: Launch::Starting,
                ..State::ready(all.clone())
            }),
        ),
        Fixture::new(
            "started",
            seen(State {
                launch: Launch::Started,
                ..State::ready(all.clone())
            }),
        ),
        Fixture::new(
            "run-failed",
            seen(State {
                launch: Launch::Failed("nvmod run: refused: the game is already running".into()),
                ..State::ready(all)
            }),
        ),
        Fixture::new("long-text", seen(State::ready(long))),
    ]
}

/// Setup done and mods enabled but never tested: the warning status card, the Profile and Not tested yet tags and
/// the untested-setup banner, as in the design demo.
fn untested_fixture(config: &Config) -> Fixture {
    let home = untested_home(config);
    Fixture {
        name: "untested",
        page: Box::new(home),
        shell: ShellState {
            new_vegas: config.get(Key::NewVegas).map(str::to_owned),
            active_profile: "Hardcore".to_owned(),
            ..ShellState::default()
        },
    }
}

/// The Home of [`untested_fixture`].
fn untested_home(config: &Config) -> Home {
    let mut home = Home::with(State {
        offered_setup: true,
        ..State::ready(config.clone())
    })
    .with_profiles(Profiles::new(
        vec![raul_ui_model::profiles::Profile {
            id: "hardcore".into(),
            name: "Hardcore".into(),
            copied_from: None,
        }],
        "hardcore".into(),
    ));
    home.mod_list = Some(
        [
            ("Sample Bug Fixes", true),
            ("Sample Texture Pack", true),
            ("Sample Weapons", true),
            ("Sample Interface", true),
            ("Sample Lighting", false),
            ("Sample Radio", false),
        ]
        .iter()
        .map(|(n, on)| ((*n).to_owned(), *on))
        .collect(),
    );
    home
}
