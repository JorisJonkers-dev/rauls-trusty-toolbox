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

use super::mods_test::TESTING_NOW;
use super::settings::{
    Pending, UNREADABLE, Visits, error_block, failure_of, read_config, settle, share_config, start,
};
use super::{Fixture, Page, PageCx, ShellState, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Answer, Dialog};
use crate::icons::{self, Icon};
use crate::layout;
use crate::shell;
use crate::theme::{self, Tokens};
use crate::widgets;
use eframe::egui::{self, RichText};
use raul_core::checks::{self, CheckId, SetupState};
use raul_core::playtime::{Playtime, duration_text, last_played_text};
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
use raul_ui_model::pages::{Attention, PageId, Severity, View};
use raul_ui_model::profiles::Profiles;
use raul_ui_service::Output;

crate::texts!(TEXTS {
    STATE_CHECKING = "Checking";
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
    STATE_NEXT = "Not ready yet: {step}";
    STEP_GAME = "set the game folder";
    STEP_STORAGE = "set the storage folder";
    STEP_INSTANCE = "set up the Instance";
    STEP_LOAD_ORDER = "fix the load order";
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
    STOP_ASKED_STATUS = "Asked the game to stop";
    STOP_FAILED_TOAST = "The game could not be asked to stop. Home says why.";
    PLAYED_TOAST = "Played {time}. Added to your playtime";
    STARTED_STATUS = "The game was started.";
    RAUL_READY = "All set. Go on, the Mojave's waiting.";
    RAUL_ENDED_STOPPED = "The game was stopped as asked. Ready when you are.";
    RAUL_ENDED = "The game has ended. Ready when you are.";
    BANNER_TITLE = "Not tested yet";
    BANNER_SUB = "A 20-minute test checks these mods in this order.";
    BANNER_RUNNING = "Being tested · {p} %";
    SHOW_TEST = "Show test";
    NOT_NOW = "Not now";
    RUN_STABILITY_TEST = "Run stability test";
    BUILD_LOD = "Build LOD";
    REBUILD_LOD = "Rebuild LOD";
    REVERT_STABLE = "Revert to last stable";
    REVERT_TITLE = "Go back to the last stable setup?";
    REVERT_COST = "Your mods go back to how they were when the last stability test passed. Every change made since then is undone, newest first.";
    REVERT_ACTION = "Go back";
    REVERT_DONE_TOAST = "Back at the last stable setup";
    NOT_NOW_TOAST = "Hidden until the mod setup changes";
    FACT_LAST_PLAYED = "Last played";
    FACT_PLAYTIME = "Playtime";
    TAG_STABLE = "Tested stable";
    TAG_UNTESTED = "Not tested yet";
    LAST_NEVER = "Never";
    PLAYTIME_NONE = "0 h";
    ROW_MODS = "Mods";
    ROW_ENGINE = "Engine";
    MODS_ON = "{on} of {total} on";
    OUT_OF_ORDER = "{n} out of order";
});

/// The redesign names the profile on Home (F-HOME-03), so these two live outside the catalogue, whose
/// `no_screen_says_profile` check dates from before it.
const FACT_PROFILE: &str = "Profile";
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

fn step_text(step: Step) -> &'static str {
    match step {
        Step::Game => STEP_GAME,
        Step::Storage => STEP_STORAGE,
        Step::Instance => STEP_INSTANCE,
        Step::LoadOrder => STEP_LOAD_ORDER,
    }
}

impl Page for Home {
    fn background(&mut self, cx: &mut PageCx<'_>) {
        self.take_answers(cx);
        self.follow_changes(cx);
        // The LOD page checks how up to date the LOD is whenever the mods change; the row follows its last answer.
        self.state.lod_freshness = cx.shell.lod_freshness;
        self.state.lod_masters = cx.shell.lod_left_out;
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

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let returned = self.visits.returned(ui.ctx());
        if returned && self.play_waiting {
            // A Play that waited for the reads was left behind when the person opened another page: drop it, so
            // the game never starts later without a click.
            self.play_waiting = false;
            cx.shell.play_requested = false;
        }
        if returned && self.state.launch != Launch::Starting && !self.state.reading() {
            if self.state.launch == Launch::Started && self.watching.is_none() {
                // `raul run` returned once the game started and nothing follows it (an older or unknown run);
                // coming back, Home shows readiness again. A game that is followed stays running until it ends.
                self.state.launch = Launch::Idle;
            }
            self.state.config = Fetch::Idle;
            self.check = None;
        }
        if self.state.config == Fetch::Idle {
            let first = !self.visits.loaded;
            self.visits.loaded = true;
            self.load(cx, first);
        }
        self.take_answers(cx);
        self.share(cx);
        let resume = cx.shell.setup == super::SetupOffer::Resume
            && !self.state.offered_setup
            && self.state.config.ready().is_some();
        if (self.state.wants_setup() && cx.shell.setup == super::SetupOffer::Open) || resume {
            self.state.offered_setup = true;
            cx.shell.go_to = Some(View::Flow(raul_ui_model::pages::Flow::Setup));
        }
        // Confirmed: go back to the last stable setup. Closed does nothing.
        if cx.dialogs.take_answer(REVERT_DIALOG) == Some(Answer::Confirmed) {
            self.revert(cx);
        }
        // The shell's Play: start once the reads are in; a block found by then is explained, not started.
        if cx.shell.play_requested {
            if self.state.reading() {
                self.play_waiting = true;
            } else {
                cx.shell.play_requested = false;
                self.play_waiting = false;
                self.play(cx, false);
            }
        }
        // One column (rule 18): the untested-setup banner when it applies, the status card, then the Setup card.
        self.check_card(ui, cx);
        self.banner_card(ui, cx);
        self.status_card(ui, cx);
        self.setup_card(ui, cx);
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

/// A warned row of the check card: title, tag, the view that fixes it and the label of a build button, if it has one.
type WarnedRow = (&'static str, String, View, Option<&'static str>);

/// What a press on a button of the check card asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CheckAction {
    Cancel,
    Again,
    Fix(View),
    PlayAnyway,
    RunTest,
    Revert,
}

/// The demo's big mark of a check card (24 points), in the mark's colour.
fn big_mark(ui: &mut egui::Ui, t: &Tokens, m: Mark) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::hover());
    let shape = match m {
        Mark::Problem => Icon::Err,
        _ => Icon::Warn,
    };
    icons::paint(ui.painter(), rect, shape, m.colour(t));
}

impl Home {
    /// The tone, mark, headline and muted line of the status card.
    fn headline(&self) -> (widgets::Tone, Mark, &'static str, Option<String>) {
        let warned = self.warnings() > 0;
        match (&self.check, &self.state.launch) {
            (_, Launch::Started) => {
                return (
                    widgets::Tone::Ok,
                    Mark::Ok,
                    STATE_RUNNING,
                    Some(self.playing_line()),
                );
            }
            (_, Launch::Starting) => {
                return (
                    widgets::Tone::Accent,
                    Mark::Working,
                    STATE_STARTING,
                    Some(LINE_STARTING.to_owned()),
                );
            }
            (Some(PlayCheck::Stopped { .. }), _) => {
                return (
                    widgets::Tone::Err,
                    Mark::Problem,
                    STATE_STOPPED,
                    Some(LINE_PLAY_STOPPED.to_owned()),
                );
            }
            (Some(PlayCheck::Warned), _) => {
                return (
                    widgets::Tone::Warn,
                    Mark::Warning,
                    STATE_WARNINGS,
                    Some(LINE_PLAY_WARNED.to_owned()),
                );
            }
            _ => {}
        }
        let ended = match &self.state.launch {
            Launch::Ended { stopped: true } => Some(RAUL_ENDED_STOPPED),
            Launch::Ended { stopped: false } => Some(RAUL_ENDED),
            _ => None,
        };
        if let Some(line) = ended {
            return (
                widgets::Tone::Ok,
                Mark::Ok,
                STATE_READY,
                Some(line.to_owned()),
            );
        }
        if matches!(self.state.launch, Launch::Failed(_)) {
            return (
                widgets::Tone::Err,
                Mark::Problem,
                STATE_STOPPED,
                Some(LINE_PLAY_STOPPED.to_owned()),
            );
        }
        if self.state.block().is_some() {
            return (
                widgets::Tone::Err,
                Mark::Problem,
                STATE_ATTENTION,
                Some(LINE_ATTENTION.to_owned()),
            );
        }
        if self.state.reading() {
            return (widgets::Tone::Accent, Mark::Working, STATE_CHECKING, None);
        }
        match self.state.readiness() {
            Readiness::Next(_) => (widgets::Tone::Warn, Mark::Warning, STATE_NOT_READY, None),
            _ if warned => (
                widgets::Tone::Warn,
                Mark::Warning,
                STATE_WARNINGS,
                Some(LINE_WARNINGS.to_owned()),
            ),
            _ => (
                widgets::Tone::Ok,
                Mark::Ok,
                STATE_READY,
                Some(RAUL_READY.to_owned()),
            ),
        }
    }

    /// The header's one status phrase: the card's headline, worded for the header.
    fn headline_for_header(&self) -> &'static str {
        match self.headline().2 {
            STATE_STOPPED => STATE_STOPPED_HEADER,
            STATE_STARTING => STATE_STARTING_HEADER,
            phrase => phrase,
        }
    }

    /// The line under "Playing": the profile and how long the game has run.
    fn playing_line(&self) -> String {
        let secs = self.watching.map_or(0, |w| w.started.elapsed().as_secs());
        format!("{} · {}", self.profile_name(), duration_text(secs))
    }

    /// The status card: the headline with its muted line on the left, the facts on the right (F-HOME-03). Play and
    /// Stop are the top bar's.
    fn status_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let (tone, mark, phrase, line) = self.headline();
        let tone_colour = match tone {
            widgets::Tone::Ok => t.ok.color(),
            widgets::Tone::Warn => t.warn.color(),
            widgets::Tone::Err => t.err.color(),
            _ => t.text.color(),
        };
        let profile = self.profile_name().to_owned();
        let untested = self.stable_tag();
        let testing = cx.shell.stability_running.is_some();
        let last_played = self.last_played_line(now_secs());
        let playtime = self.playtime_line();
        widgets::card(ui, |ui| {
            let facts = |ui: &mut egui::Ui| {
                egui::Grid::new("home-facts")
                    .num_columns(2)
                    .spacing([16.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(FACT_PROFILE).color(t.muted.color()));
                        ui.horizontal(|ui| {
                            widgets::tag_icon(
                                ui,
                                widgets::Tone::Neutral,
                                Some(Icon::User),
                                &profile,
                            );
                            match (untested, testing) {
                                (Some(true), _) => widgets::tag_icon(
                                    ui,
                                    widgets::Tone::Ok,
                                    Some(Icon::Shield),
                                    TAG_STABLE,
                                ),
                                // A test runs: the card says so even while the mod list is read again, so no page
                                // says the setup is untested under a run.
                                (_, true) => widgets::tag_icon(
                                    ui,
                                    widgets::Tone::Warn,
                                    Some(Icon::Warn),
                                    TESTING_NOW,
                                ),
                                (Some(false), false) => widgets::tag_icon(
                                    ui,
                                    widgets::Tone::Warn,
                                    Some(Icon::Warn),
                                    TAG_UNTESTED,
                                ),
                                (None, false) => ui.label(""),
                            };
                        });
                        ui.end_row();
                        ui.label(RichText::new(FACT_LAST_PLAYED).color(t.muted.color()));
                        crate::widgets::copyable(ui, &last_played);
                        ui.end_row();
                        ui.label(RichText::new(FACT_PLAYTIME).color(t.muted.color()));
                        crate::widgets::copyable(ui, &playtime);
                        ui.end_row();
                    });
            };
            let headline = |ui: &mut egui::Ui, home: &mut Home, cx: &mut PageCx<'_>| {
                home.headline_block(ui, cx, (mark, tone_colour, phrase), line.as_deref());
            };
            if ui.available_width() >= 640.0 {
                let facts_width = (ui.available_width() * 0.4).clamp(200.0, 360.0);
                let left = ui.available_width() - facts_width - 16.0;
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(left, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(left);
                            headline(ui, self, cx);
                        },
                    );
                    ui.allocate_ui_with_layout(
                        egui::vec2(facts_width, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(facts_width);
                            facts(ui);
                        },
                    );
                });
            } else {
                headline(ui, self, cx);
                ui.add_space(8.0);
                facts(ui);
            }
        });
    }

    /// The left half of the status card: the headline, its muted line, the step that no row marks and a refused
    /// launch.
    fn headline_block(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        (mark, tone_colour, phrase): (Mark, egui::Color32, &str),
        line: Option<&str>,
    ) {
        let t = *cx.tokens;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if self.state.launch == Launch::Starting && !self.pending.has(Job::Run) {
                // No run is on its way (the state was given, not reached by a press), so there is no work for the
                // arrows to turn for: they stand still and the frame settles.
                still_working_icon(ui, &t);
            } else {
                icon(ui, &t, mark);
            }
            ui.label(
                RichText::new(phrase)
                    .size(19.5)
                    .family(egui::FontFamily::Name(theme::SEMIBOLD.into()))
                    .color(tone_colour),
            );
        });
        if let Some(line) = line {
            ui.label(RichText::new(line).color(t.muted.color()));
        }
        // The step that no row marks, said once with the page that sets it up (UI-RULES G2, G3). A step that is
        // known to be missing is named even while other reads run, so the header's "Not ready yet" always has its
        // reason on the page.
        if let Readiness::Next(step) = self.state.readiness()
            && self.state.block().is_none()
            && self.warnings() == 0
        {
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                icon(ui, &t, Mark::Warning);
                ui.label(
                    RichText::new(STATE_NEXT.replace("{step}", step_text(step)))
                        .color(t.muted.color()),
                );
                if widgets::small_button(ui, widgets::ButtonKind::Ghost, FIX).clicked() {
                    cx.shell.go_to = Some(step.fix());
                }
            });
        }
        if let Launch::Failed(why) = &self.state.launch {
            ui.add_space(6.0);
            error_block(ui, &t, &RUN_FAILED, Some(why));
        }
    }

    /// The card Play opens when a check failed or a warning stands: its rows, then Cancel (or Check again) and the
    /// way on, all in the card itself.
    #[allow(clippy::too_many_lines)]
    fn check_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(check) = self.check.clone() else {
            return;
        };
        let t = *cx.tokens;
        let revert = revert_offered(cx.shell.can_revert_stable, self.pending_revert());
        // Each warned row: its title, its tag, the view that fixes it and, for LOD, the label of its button.
        let warned_rows: Vec<WarnedRow> = match &check {
            PlayCheck::Warned => {
                let mut rows: Vec<WarnedRow> = self
                    .state
                    .attention()
                    .iter()
                    .map(|r| {
                        let build = (r.id == RowId::Lod).then(|| {
                            if r.why == Why::LodStale {
                                REBUILD_LOD
                            } else {
                                BUILD_LOD
                            }
                        });
                        (row_title(r.id), mark_word(r).to_owned(), r.id.home(), build)
                    })
                    .collect();
                if self.stable_tag() == Some(false) {
                    let tag = if cx.shell.stability_running.is_some() {
                        TESTING_NOW
                    } else {
                        TAG_UNTESTED
                    };
                    rows.push((
                        ROW_MOD_SETUP,
                        tag.to_owned(),
                        View::Page(PageId::Stability),
                        None,
                    ));
                }
                rows
            }
            PlayCheck::Stopped { .. } => Vec::new(),
        };
        let (mark, title) = match &check {
            PlayCheck::Stopped { rows } => {
                let n = rows.len();
                let count = if n == 1 {
                    CHECK_STOPPED_ONE.to_owned()
                } else {
                    CHECK_STOPPED_MANY.replace("{n}", &n.to_string())
                };
                (Mark::Problem, CHECK_STOPPED.replace("{n}", &count))
            }
            PlayCheck::Warned => {
                let n = warned_rows.len();
                let count = if n == 1 {
                    CHECK_WARNED_ONE.to_owned()
                } else {
                    CHECK_WARNED_MANY.replace("{n}", &n.to_string())
                };
                (Mark::Warning, CHECK_WARNED.replace("{n}", &count))
            }
        };
        let mut action = None;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                big_mark(ui, &t, mark);
                ui.label(
                    RichText::new(&title)
                        .size(18.0)
                        .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                );
            });
            ui.add_space(layout::SECTION_HEADER_GAP);
            match &check {
                PlayCheck::Stopped { rows } => {
                    for (name, why, fix) in rows {
                        let row = widgets::Row {
                            title: name,
                            sub: None,
                            selected: false,
                        }
                        .show(ui, |ui| {
                            if widgets::small_button(ui, widgets::ButtonKind::Ghost, FIX).clicked()
                            {
                                action = Some(CheckAction::Fix(*fix));
                            }
                            widgets::tag_icon(ui, widgets::Tone::Err, Some(Icon::Err), why);
                        });
                        if row.clicked() && action.is_none() {
                            action = Some(CheckAction::Fix(*fix));
                        }
                        ui.add_space(layout::ROWS_GAP);
                    }
                }
                PlayCheck::Warned => {
                    for (name, why, fix, build) in &warned_rows {
                        let row = widgets::Row {
                            title: name,
                            sub: None,
                            selected: false,
                        }
                        .show(ui, |ui| {
                            if let Some(label) = build
                                && widgets::small_button(ui, widgets::ButtonKind::Ghost, label)
                                    .clicked()
                            {
                                action = Some(CheckAction::Fix(*fix));
                            }
                            if *name == ROW_MOD_SETUP {
                                if widgets::small_button(
                                    ui,
                                    widgets::ButtonKind::Ghost,
                                    RUN_STABILITY_TEST,
                                )
                                .clicked()
                                {
                                    action = Some(CheckAction::RunTest);
                                }
                                if revert
                                    && widgets::small_button_icon(
                                        ui,
                                        widgets::ButtonKind::Ghost,
                                        Some(Icon::Undo),
                                        REVERT_STABLE,
                                    )
                                    .clicked()
                                {
                                    action = Some(CheckAction::Revert);
                                }
                            }
                            widgets::tag_icon(ui, widgets::Tone::Warn, Some(Icon::Warn), why);
                        });
                        // The whole row goes to its page; a button inside it keeps its own action.
                        if row.clicked() && action.is_none() {
                            action = Some(CheckAction::Fix(*fix));
                        }
                        ui.add_space(layout::ROWS_GAP);
                    }
                }
            }
            ui.add_space(layout::SECTION_HEADER_GAP);
            // A layout of its own height: `with_layout` alone takes all the room left in the window.
            let bar = egui::vec2(ui.available_width(), widgets::sizes::BUTTON_HEIGHT);
            ui.allocate_ui_with_layout(
                bar,
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = layout::ABAR_GAP;
                    match &check {
                        PlayCheck::Stopped { rows } => {
                            let first = rows.first().map(|(_, _, fix)| *fix);
                            if widgets::button(ui, widgets::ButtonKind::Primary, FIX).clicked()
                                && let Some(fix) = first
                            {
                                action = Some(CheckAction::Fix(fix));
                            }
                            if widgets::button_icon(
                                ui,
                                widgets::ButtonKind::Ghost,
                                Some(Icon::Refresh),
                                CHECK_AGAIN,
                            )
                            .clicked()
                            {
                                action = Some(CheckAction::Again);
                            }
                        }
                        PlayCheck::Warned => {
                            if widgets::button_icon(
                                ui,
                                widgets::ButtonKind::Primary,
                                Some(Icon::Play),
                                PLAY_ANYWAY,
                            )
                            .clicked()
                            {
                                action = Some(CheckAction::PlayAnyway);
                            }
                            if widgets::button(ui, widgets::ButtonKind::Ghost, CANCEL).clicked() {
                                action = Some(CheckAction::Cancel);
                            }
                        }
                    }
                },
            );
        });
        match action {
            Some(CheckAction::Cancel) => self.check = None,
            Some(CheckAction::Again) => {
                // Read everything again and press Play for the person once the reads are in.
                self.check = None;
                self.state.config = Fetch::Idle;
                cx.shell.play_requested = true;
            }
            Some(CheckAction::Fix(view)) => {
                self.check = None;
                cx.shell.go_to = Some(view);
            }
            Some(CheckAction::PlayAnyway) => self.play(cx, true),
            Some(CheckAction::RunTest) => {
                self.check = None;
                run_stability_test(cx);
            }
            Some(CheckAction::Revert) => {
                self.ask_revert(cx);
            }
            None => {}
        }
    }

    /// The Setup card: one row per readiness row, each a click target for the page that owns it (rule 9).
    fn setup_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        // Toolbox storage and the Engine show only when they need a look, as in the demo.
        let rows: Vec<Row> = self
            .state
            .rows()
            .into_iter()
            .filter(|r| r.id != RowId::Storage || r.level != Level::Ok)
            .collect();
        let engine = cx.shell.engine_version.clone();
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_SETUP);
            for (index, row) in rows.iter().enumerate() {
                // The Engine row is a row of the card in its own right, second, where the demo puts it: it used to
                // hang off the Tale of Two Wastelands row, so its place depended on that row being drawn.
                if index == 1 && engine.is_none() {
                    // The engine is linked into raul; its version is the top bar's. Without one it could not be
                    // read, and the row says so (its hover names the version when there is one).
                    let m = Mark::Unset;
                    let clicked = widgets::Row {
                        title: ROW_ENGINE,
                        sub: None,
                        selected: false,
                    }
                    .show(ui, |ui| {
                        chevron(ui, &t);
                        ui.label(
                            RichText::new(MARK_NOT_CHECKED)
                                .color(m.colour(&t))
                                .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                        );
                        icon(ui, &t, m);
                    })
                    .on_hover_text(ROW_ENGINE)
                    .clicked();
                    if clicked {
                        cx.shell.go_to = Some(View::Page(PageId::Versions));
                    }
                }
                // A read that failed says so on its own row, instead of the mark of a read nobody asked for.
                let (m, detail, word) = self.row_view(row);
                let clicked = widgets::Row {
                    title: row_title(row.id),
                    sub: None,
                    selected: false,
                }
                .show(ui, |ui| {
                    chevron(ui, &t);
                    ui.label(
                        RichText::new(word.as_str())
                            .color(m.colour(&t))
                            .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                    );
                    icon(ui, &t, m);
                })
                .on_hover_text(detail.as_str())
                .clicked();
                if clicked {
                    cx.shell.go_to = Some(row.id.home());
                }
                if row.id == RowId::Ttw
                    && let Some((sub, m, word)) = self.mods_row()
                {
                    let clicked = widgets::Row {
                        title: ROW_MODS,
                        sub: None,
                        selected: false,
                    }
                    .show(ui, |ui| {
                        chevron(ui, &t);
                        ui.label(
                            RichText::new(word.as_str())
                                .color(m.colour(&t))
                                .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                        );
                        icon(ui, &t, m);
                    })
                    .on_hover_text(sub.as_str())
                    .clicked();
                    if clicked {
                        cx.shell.go_to = Some(View::Page(PageId::Mods));
                    }
                }
            }
        });
    }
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

    /// The Last played fact: how long ago, or "Never".
    fn last_played_line(&self, now: u64) -> String {
        self.playtime
            .last_played(self.profile_name())
            .map_or_else(|| LAST_NEVER.to_owned(), |t| last_played_text(t, now))
    }

    /// The Playtime fact: the profile's total, or "0 h".
    fn playtime_line(&self) -> String {
        match self.playtime.total(self.profile_name()) {
            0 => PLAYTIME_NONE.to_owned(),
            secs => duration_text(secs),
        }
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

    /// The untested-setup banner (F-HOME-02): shown while the exact mod set and order has no test. "Not now" hides
    /// it until the setup changes; "Run stability test" opens the Stability tests page and starts the run. While a
    /// test runs, it says so even while Home's own reads (the mod list among them) are still on their way: the page
    /// has not read its setup yet, and the running banner must not blink off under the run (as on the other pages,
    /// which draw it from the shell's state alone).
    fn banner_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if !self.banner_shows() && cx.shell.stability_running.is_none() {
            return;
        }
        match untested_banner(
            ui,
            cx.tokens,
            revert_offered(cx.shell.can_revert_stable, self.pending_revert()),
            cx.shell.stability_running,
        ) {
            Some(BannerAction::Run) => run_stability_test(cx),
            Some(BannerAction::Revert) => {
                self.ask_revert(cx);
            }
            Some(BannerAction::NotNow) => {
                if let Some(setup) = self.setup() {
                    self.stability.dismiss(signature(&setup));
                    cx.shell.toast(NOT_NOW_TOAST);
                }
            }
            Some(BannerAction::Show) => cx.shell.go_to = Some(View::Page(PageId::Stability)),
            None => {}
        }
    }
}

/// What a press on the untested-setup banner asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BannerAction {
    /// "Run stability test".
    Run,
    /// "Revert to last stable".
    Revert,
    /// "Not now".
    NotNow,
    /// "Show test": the run that goes on is shown on its page.
    Show,
}

/// Whether the banner offers "Revert to last stable": a stable point the journal can reach exists, and no revert is
/// already on its way. The demo hides the button otherwise.
pub(super) fn revert_offered(has_stable_point: bool, reverting: bool) -> bool {
    has_stable_point && !reverting
}

/// Asks the shell to open Home and ask whether to go back to the last stable setup.
pub(super) fn revert_to_stable(cx: &mut PageCx<'_>) {
    cx.shell.go_to = Some(View::Page(PageId::Home));
    cx.shell.task = Some(Task::RevertToStable);
}

/// What a refused or failed revert says: the command's own summary, else the last line it printed.
fn revert_failure(out: &Output) -> String {
    serde_json::from_str::<serde_json::Value>(out.stdout.trim())
        .ok()
        .and_then(|doc| doc["summary"].as_str().map(str::to_owned))
        .unwrap_or_else(|| failure_of(out))
}

/// Asks the shell to open the Stability tests page and start the run.
pub(super) fn run_stability_test(cx: &mut PageCx<'_>) {
    cx.shell.go_to = Some(View::Page(PageId::Stability));
    cx.shell.task = Some(Task::RunStabilityTest);
}

/// The toast after "Not now".
pub(super) const BANNER_HIDDEN_TOAST: &str = NOT_NOW_TOAST;

/// The width of the snackbar: the toast's.
const SNACKBAR_WIDTH: f32 = 440.0;
/// The distance from the window's bottom edge to the snackbar: the status bar and the toasts' gap.
const SNACKBAR_BOTTOM: f32 = 40.0;
/// The narrowest snackbar that keeps its icon, title, buttons and close on one row.
const SNACKBAR_ONE_ROW: f32 = 420.0;
/// Where the shell leaves the width of the toast stack, so the untested snackbar lines up with it.
pub(crate) fn toast_width_id() -> egui::Id {
    egui::Id::NULL.with("toast-stack-width")
}
/// Where the shell leaves the height of the toast stack for the snackbar to sit above it.
pub(crate) fn toast_stack_id() -> egui::Id {
    egui::Id::NULL.with("toast-stack-height")
}

/// Draws the untested-setup notice as a snackbar (the demo's `recSnack`): fixed at the bottom centre over the page,
/// in the toast's width and look with a close X at the right, so it stays in view while the page scrolls and takes
/// no room in it. The same on every page that shows it; the answer is the button pressed (the X is "Not now"). While
/// a stability test runs (`running`, its fraction), it says so and offers "Show test" instead of the buttons.
#[allow(clippy::too_many_lines)]
pub(super) fn untested_banner(
    ui: &mut egui::Ui,
    t: &Tokens,
    can_revert: bool,
    running: Option<f32>,
) -> Option<BannerAction> {
    // A running test is one snackbar, the job's own: the shell draws it on every page but the test's.
    if running.is_some() {
        return None;
    }
    let ctx = ui.ctx().clone();
    let stack_width = ctx
        .data(|d| d.get_temp::<f32>(toast_width_id()))
        .unwrap_or(0.0);
    let width = SNACKBAR_WIDTH
        .max(stack_width)
        .min(ctx.content_rect().width() - 32.0);
    let lift = ctx
        .data(|d| d.get_temp::<f32>(toast_stack_id()))
        .filter(|h| *h > 0.0)
        .map_or(0.0, |h| h + 8.0);
    let mut action = None;
    egui::Area::new(egui::Id::unique("untested-snackbar"))
        .order(egui::Order::Foreground)
        .anchor(
            egui::Align2::CENTER_BOTTOM,
            egui::vec2(0.0, -(SNACKBAR_BOTTOM + lift)),
        )
        .show(&ctx, |ui| {
            ui.set_width(width);
            crate::shell::toast_frame(t).show(ui, |ui| {
                ui.set_width(width - 20.0);
                // One row: icon, title, actions at the right, close. A narrow window, or the extra revert
                // button, puts the actions on a second row under the title.
                let stacked = width < SNACKBAR_ONE_ROW || (can_revert && running.is_none());
                let title = running.map_or_else(
                    || BANNER_TITLE.to_owned(),
                    |p| BANNER_RUNNING.replace("{p}", &format!("{:.0}", p * 100.0)),
                );
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
                if stacked {
                    ui.horizontal(|ui| {
                        snack_head(ui, t, &title);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            snack_close(ui, running.is_none(), &mut action);
                        });
                    });
                    // A row of its own height: a centred layout in an area would take the window's.
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), 32.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            snack_actions(ui, can_revert, running.is_some(), &mut action);
                        },
                    );
                } else {
                    ui.horizontal(|ui| {
                        snack_head(ui, t, &title);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            snack_close(ui, running.is_none(), &mut action);
                            snack_actions(ui, can_revert, running.is_some(), &mut action);
                        });
                    });
                }
            });
        });
    action
}

/// The snackbar's icon tile and title.
fn snack_head(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    crate::shell::snack_indicator(ui, t, Icon::Flask, t.warn.color());
    ui.label(RichText::new(text).family(egui::FontFamily::Name(theme::SEMIBOLD.into())));
}

/// The snackbar's close X (not while a test runs); it answers "Not now". Added first in a right-to-left layout.
fn snack_close(ui: &mut egui::Ui, shown: bool, action: &mut Option<BannerAction>) {
    if shown && widgets::snack_close_button(ui).clicked() {
        *action = Some(BannerAction::NotNow);
    }
}

/// The snackbar's buttons, laid out right to left: Run (or Show test) at the far right, the revert before it, Not now
/// first. The Run button's hover text keeps the 20-minute fact the subtitle used to say.
fn snack_actions(
    ui: &mut egui::Ui,
    can_revert: bool,
    running: bool,
    action: &mut Option<BannerAction>,
) {
    if running {
        if widgets::small_button(ui, widgets::ButtonKind::Ghost, SHOW_TEST).clicked() {
            *action = Some(BannerAction::Show);
        }
        return;
    }
    if widgets::small_button_icon(
        ui,
        widgets::ButtonKind::Primary,
        Some(Icon::Play),
        RUN_STABILITY_TEST,
    )
    .on_hover_text(BANNER_SUB)
    .clicked()
    {
        *action = Some(BannerAction::Run);
    }
    if can_revert
        && widgets::small_button_icon(
            ui,
            widgets::ButtonKind::Ghost,
            Some(Icon::Undo),
            REVERT_STABLE,
        )
        .clicked()
    {
        *action = Some(BannerAction::Revert);
    }
    if widgets::small_button(ui, widgets::ButtonKind::Quiet, NOT_NOW).clicked() {
        *action = Some(BannerAction::NotNow);
    }
}

/// The chevron at the right end of a row: the demo's `chev` at 16, in `muted`.
fn chevron(ui: &mut egui::Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    icons::paint(ui.painter(), rect, Icon::Chev, t.muted.color());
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

// ---- The status mark, shared by the setup path pages (UI-RULES C3: colour, icon and word). ----

/// The kind of a status mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// OK, found, active.
    Ok,
    /// Worth a look.
    Warning,
    /// Blocks, or failed.
    Problem,
    /// An update, or a note.
    Info,
    /// Work in progress or a read on its way: the turning arc in the accent colour.
    Working,
    /// Not set, and that is allowed.
    Unset,
}

impl Mark {
    /// Its colour.
    pub fn colour(self, t: &Tokens) -> egui::Color32 {
        match self {
            Mark::Ok => t.ok.color(),
            Mark::Warning => shell::severity_colour(t, Severity::Warning),
            Mark::Problem => shell::severity_colour(t, Severity::Problem),
            Mark::Info => shell::severity_colour(t, Severity::Info),
            Mark::Working => t.accent.color(),
            Mark::Unset => t.muted.color(),
        }
    }
}

/// A mark's icon, 16 px, drawn in its colour; hidden from screen readers since the word follows it. The shapes are
/// the demo's: a ticked circle, a triangle, a circled cross, a circled "i", a dashed circle, and the turning refresh arrows.
pub fn icon(ui: &mut egui::Ui, t: &Tokens, m: Mark) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    let (shape, angle) = match m {
        Mark::Ok => (Icon::Ok, 0.0),
        Mark::Warning => (Icon::Warn, 0.0),
        Mark::Problem => (Icon::Err, 0.0),
        Mark::Info => (Icon::Info, 0.0),
        Mark::Working => (Icon::Refresh, widgets::spin_angle(ui)),
        Mark::Unset => (Icon::Off, 0.0),
    };
    icons::paint_turned(ui.painter(), rect, shape, m.colour(t), angle);
}

/// The working mark's arrows without their turn.
fn still_working_icon(ui: &mut egui::Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    icons::paint(ui.painter(), rect, Icon::Refresh, Mark::Working.colour(t));
}

/// A status mark: icon and word in the mark's colour.
pub(crate) fn mark_truncated(ui: &mut egui::Ui, t: &Tokens, m: Mark, word: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        icon(ui, t, m);
        ui.add(egui::Label::new(RichText::new(word).color(m.colour(t))).truncate())
            .on_hover_text(word);
    });
}

pub(crate) fn mark(ui: &mut egui::Ui, t: &Tokens, m: Mark, word: &str) {
    // Drawn by hand, so the icon stays at the left of its word whatever way the row lays out (egui's
    // `horizontal` follows a right-to-left parent).
    let galley = ui.painter().layout_no_wrap(
        word.to_owned(),
        // `.stt`: semibold.
        egui::FontId::new(
            theme::base(ui.ctx()),
            egui::FontFamily::Name(theme::SEMIBOLD.into()),
        ),
        m.colour(t),
    );
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(16.0 + 6.0 + galley.size().x, galley.size().y.max(16.0)),
        egui::Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, word));
    let (shape, angle) = match m {
        Mark::Ok => (Icon::Ok, 0.0),
        Mark::Warning => (Icon::Warn, 0.0),
        Mark::Problem => (Icon::Err, 0.0),
        Mark::Info => (Icon::Info, 0.0),
        Mark::Working => (Icon::Refresh, widgets::spin_angle(ui)),
        Mark::Unset => (Icon::Off, 0.0),
    };
    icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        shape,
        m.colour(t),
        angle,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 22.0, rect.center().y - galley.size().y / 2.0),
        galley,
        m.colour(t),
    );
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
    vec![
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_testkit::{covers, ids};
    use raul_ui_service::{Exec, Output, registry};
    use std::sync::{Arc, Mutex};

    const RUN_FAILED_PROBE: &str = "the game is not running";

    #[derive(Default)]
    struct Recording {
        calls: Mutex<Vec<Vec<String>>>,
        /// What every call answers; `None` is a success.
        answer: Mutex<Option<Result<Output, String>>>,
    }

    impl Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if let Some(answer) = self.answer.lock().unwrap().clone() {
                return answer;
            }
            Ok(Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })
        }
    }

    fn harness(name: &str, exec: Arc<Recording>) -> Harness<'static, App> {
        let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
        let app = App::fixture(fixture, Jobs::new(exec));
        Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    #[test]
    fn play_runs_the_game_through_raul_run_or_says_it_cannot_yet() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("ready", exec.clone());
        h.run();
        h.get_by_label(msg::PLAY).click();
        for _ in 0..100 {
            h.run_steps(2);
            if !exec.calls.lock().unwrap().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let waiting = registry::command("run").is_some_and(|c| c.awaits.is_some());
        let calls = exec.calls.lock().unwrap().clone();
        if waiting {
            assert!(calls.is_empty(), "a waiting command is never started");
            assert!(
                h.query_by_label(super::super::settings::WAITING.what)
                    .is_some()
            );
        } else {
            assert_eq!(
                calls[0],
                [
                    "run",
                    "nv-rs",
                    "--instance",
                    "/users/player/raul-storage/instance",
                    "--json"
                ]
            );
        }
    }

    #[test]
    fn the_top_bar_says_starting_and_offers_no_play_while_raul_run_is_on_its_way() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("starting", exec.clone());
        // The busy Play turns while the run is on its way, so the window does not settle.
        h.run_steps(6);
        // A busy button's dots stand for the ellipsis, so its name is the word alone.
        assert!(
            h.query_all_by_label(PLAY_STARTING.trim_end_matches('\u{2026}'))
                .any(|n| n.rect().bottom() <= crate::ui::top_bar::ROW_H),
            "the top bar says the game is starting"
        );
        assert!(
            h.query_by_label("Play").is_none(),
            "Play would start nothing while the run is on its way, so it is not offered"
        );
        assert_eq!(runs(&exec), 0, "no game was started by looking at it");
    }

    fn click_stop(name_answer: Option<Result<Output, String>>) -> (Vec<Vec<String>>, bool, bool) {
        let exec = Arc::new(Recording::default());
        *exec.answer.lock().unwrap() = name_answer;
        let mut h = harness("started", exec.clone());
        h.run();
        h.state_mut().shell_mut().stop_requested = true;
        for _ in 0..100 {
            h.run_steps(2);
            if !exec.calls.lock().unwrap().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        // The answer arrives on a worker thread: wait for the page to show it rather than
        // assuming a fixed number of frames is enough on a slow machine.
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label(STOP_ASKED_STATUS).is_some()
                || h.query_by_label(RUN_FAILED_PROBE).is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let calls = exec.calls.lock().unwrap().clone();
        let asked = h.query_by_label(STOP_ASKED_STATUS).is_some();
        let failed = h.query_by_label(RUN_FAILED_PROBE).is_some();
        (calls, asked, failed)
    }

    #[test]
    fn stop_asks_the_running_game_to_stop_through_raul_run_stop() {
        let (calls, asked, _) = click_stop(None);
        let waiting = registry::command("run-stop").is_some_and(|c| c.awaits.is_some());
        if !waiting {
            assert_eq!(
                calls[0],
                [
                    "run",
                    "--stop",
                    "--instance",
                    "/users/player/raul-storage/instance",
                    "--profile",
                    "Default",
                    "--json"
                ]
            );
            assert!(asked, "the status says the game was asked to stop");
        }
    }

    #[test]
    fn a_refused_or_failed_stop_is_shown_as_a_failed_launch() {
        let refused = Output {
            code: Some(1),
            stdout: String::new(),
            stderr: RUN_FAILED_PROBE.to_owned(),
        };
        let (_, asked, _) = click_stop(Some(Ok(refused)));
        assert!(!asked);
        let (_, asked, _) = click_stop(Some(Err(RUN_FAILED_PROBE.to_owned())));
        assert!(!asked);
    }

    #[test]
    fn a_blocked_play_explains_on_the_page_and_its_fix_opens_the_owning_page() {
        covers(&[ids::gui::pages::PLAY_BLOCKED]);
        let exec = Arc::new(Recording::default());
        let mut h = harness("no-storage", exec.clone());
        h.run();
        h.get_by_label(msg::PLAY).click();
        h.run();
        assert!(h.state().dialogs().current().is_none(), "no dialog opens");
        assert!(h.query_by_label("Play stopped: 1 check failed").is_some());
        assert!(h.query_by_label(CHECK_AGAIN).is_some());
        assert!(h.query_by_label(STATE_STOPPED).is_some());
        h.get_all_by_label(FIX).last().unwrap().click();
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Settings));
        assert!(
            exec.calls.lock().unwrap().iter().all(|c| c[0] != "run"),
            "the game was not started"
        );
    }

    #[test]
    fn a_play_stopped_by_two_checks_lists_both_and_counts_them() {
        covers(&[ids::gui::pages::PLAY_BLOCKED]);
        // No storage folder is set although an Instance is named, and the load order does not read: two checks.
        let config = Config::with(
            "/c.toml",
            &[(Key::NewVegas, "/g"), (Key::Instance, "/s/instance")],
        );
        let mut home = Home::with(State {
            offered_setup: true,
            load_order: Fetch::Failed("no list".to_owned()),
            ..State::ready(config)
        });
        home.visits.loaded = true;
        let exec = Arc::new(Recording::default());
        let mut h = app_in(home, exec.clone(), [1280.0, 800.0]);
        h.run();
        h.get_by_label(msg::PLAY).click();
        h.run_steps(4);
        assert!(h.query_by_label("Play stopped: 2 checks failed").is_some());
        assert_eq!(
            h.query_all_by_label(FIX).count(),
            3,
            "one Fix on each of the two rows, and the card's own"
        );
        assert!(h.query_by_label(WHY_ORDER).is_some(), "the load order row");
        assert!(
            h.query_all_by_label(ROW_STORAGE).count() >= 2,
            "the storage row, on the check card and on the Setup card"
        );
        assert_eq!(runs(&exec), 0, "the game was not started");
    }

    /// A Home with a stale LOD and an untested setup, ready for the warned check card.
    fn stale_lod_home() -> Home {
        let config = Config::with(
            "/c.toml",
            &[
                (Key::NewVegas, "/g"),
                (Key::StorageRoot, "/s"),
                (Key::Instance, "/s/instance"),
            ],
        );
        let mut home = untested_home(&config);
        home.state.lod_generated = Some(true);
        home.visits.loaded = true;
        home.check = Some(PlayCheck::Warned);
        home
    }

    fn warned_card(exec: &Arc<Recording>) -> Harness<'static, App> {
        // The LOD page keeps the shared freshness while it has no plan, so the Stale answer stays.
        let fixture = Fixture {
            name: "stale-lod",
            page: Box::new(stale_lod_home()),
            shell: ShellState {
                instance: Some("/s/instance".to_owned()),
                lod_freshness: Some(raul_ui_model::pages::lod::Freshness::Stale),
                ..ShellState::default()
            },
        };
        let app = App::fixture(fixture, Jobs::new(exec.clone()));
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(h.query_by_label("Before you play: 2 warnings").is_some());
        h
    }

    #[test]
    fn clicking_the_lod_row_of_the_warned_card_opens_the_lod_page() {
        let exec = Arc::new(Recording::default());
        let mut h = warned_card(&exec);
        h.get_all_by_label(ROW_LOD).next().unwrap().click();
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Lod));
    }

    #[test]
    fn rebuild_lod_on_the_warned_card_opens_the_lod_page() {
        let exec = Arc::new(Recording::default());
        let mut h = warned_card(&exec);
        h.get_by_label(REBUILD_LOD).click();
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Lod));
    }

    #[test]
    fn clicking_the_mod_setup_row_of_the_warned_card_opens_the_stability_tests() {
        let exec = Arc::new(Recording::default());
        let mut h = warned_card(&exec);
        h.get_all_by_label(ROW_MOD_SETUP).next().unwrap().click();
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Stability));
    }

    #[test]
    fn warned_rows_are_click_targets_that_take_a_pointing_hand_on_hover() {
        // `Row` answers a hover with the pointing hand (tested in the widgets); here each warned row is that row.
        let exec = Arc::new(Recording::default());
        let h = warned_card(&exec);
        for name in [ROW_LOD, ROW_MOD_SETUP] {
            let node = h.get_all_by_label(name).next().unwrap();
            assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::Button);
        }
    }

    #[test]
    fn the_stability_nav_dot_follows_the_same_fact_as_the_mod_setup_row() {
        use crate::pages::Page;
        use crate::shell::nav::nav_dot;
        use crate::ui::types::Sev;
        let mut home = stale_lod_home();
        let facts = home.nav_facts();
        assert_eq!(
            nav_dot(PageId::Stability, None, &facts).map(|d| d.sev),
            Some(Sev::Warn),
            "an untested setup"
        );
        let setup = home.setup().unwrap();
        home.stability
            .record_pass(signature(&setup), "run".into(), 1);
        assert_eq!(nav_dot(PageId::Stability, None, &home.nav_facts()), None);
    }

    #[test]
    fn check_again_clears_the_card_and_presses_play_again() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("no-instance", exec);
        h.run();
        h.get_by_label(msg::PLAY).click();
        h.run();
        h.get_by_label(CHECK_AGAIN).click();
        h.run_steps(6);
        assert!(h.query_by_label(CHECK_AGAIN).is_some(), "stopped again");
    }

    #[test]
    fn warnings_show_on_the_page_before_the_game_starts() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("untested", exec.clone());
        h.run();
        assert!(h.query_all_by_label(STATE_WARNINGS).count() > 0);
        h.get_by_label(msg::PLAY).click();
        h.run_steps(4);
        assert!(h.query_by_label("Before you play: 1 warning").is_some());
        assert!(h.query_by_label(PLAY_ANYWAY).is_some());
        assert!(exec.calls.lock().unwrap().iter().all(|c| c[0] != "run"));
        h.get_by_label(CANCEL).click();
        h.run_steps(4);
        assert!(h.query_by_label(PLAY_ANYWAY).is_none());
        h.get_by_label(msg::PLAY).click();
        h.run_steps(4);
        h.get_by_label(PLAY_ANYWAY).click();
        for _ in 0..100 {
            h.run_steps(2);
            if exec.calls.lock().unwrap().iter().any(|c| c[0] == "run") {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let waiting = registry::command("run").is_some_and(|c| c.awaits.is_some());
        assert!(waiting, "Play anyway starts the game");
    }

    #[test]
    fn storage_and_the_engine_show_only_when_they_need_a_look() {
        // Everything fine: neither row.
        let mut h = harness("ready", Arc::new(Recording::default()));
        h.state_mut().shell_mut().engine_version = Some("0.24.0".to_owned());
        h.run_steps(4);
        assert!(h.query_by_label(ROW_STORAGE).is_none());
        // Only the LOD row is "Not checked".
        assert_eq!(h.query_all_by_label(MARK_NOT_CHECKED).count(), 1);
        // No engine version: the Engine row shows, not checked, beside the LOD row.
        let mut h = harness("ready", Arc::new(Recording::default()));
        h.state_mut().shell_mut().engine_version = None;
        h.run_steps(4);
        assert_eq!(h.query_all_by_label(MARK_NOT_CHECKED).count(), 2);
        // No storage folder: the Toolbox storage row shows.
        let mut h = harness("no-storage", Arc::new(Recording::default()));
        h.run_steps(4);
        assert!(h.query_all_by_label(ROW_STORAGE).count() >= 1);
    }

    #[test]
    fn the_engine_row_sits_second_in_the_setup_card() {
        // No engine version: the row shows second, as the demo orders the checks (A72).
        let mut h = harness("no-storage", Arc::new(Recording::default()));
        h.state_mut().shell_mut().engine_version = None;
        h.run_steps(4);
        let engine = h.get_all_by_label(ROW_ENGINE).last().unwrap().rect().top();
        let storage = h.get_by_label(ROW_STORAGE).rect().top();
        assert!(
            engine < storage,
            "the Engine row comes after the game folder and before Toolbox storage"
        );
    }

    #[test]
    fn a_failed_launch_never_says_ready() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("run-failed", exec);
        h.run();
        assert!(h.query_all_by_label(STATE_STOPPED).count() > 0);
        assert!(h.query_by_label(LINE_PLAY_STOPPED).is_some());
        assert!(h.query_by_label(STATE_READY).is_none());
        assert!(h.query_by_label(RAUL_READY).is_none());
        let home = Home::with(State {
            launch: Launch::Failed("no".into()),
            ..State::default()
        });
        assert_eq!(home.state_line(), STATE_STOPPED_HEADER);
    }

    /// Home as it is a few seconds after a game was started from it in `instance`.
    fn running_home(instance: &std::path::Path, stop_asked: bool) -> Home {
        let config = Config::with(
            "/users/player/.config/raul/config.toml",
            &[
                (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
                (Key::StorageRoot, "/users/player/raul-storage"),
                (Key::Instance, instance.to_str().unwrap()),
            ],
        );
        let mut home = Home::with(State {
            offered_setup: true,
            launch: Launch::Started,
            ..State::ready(config)
        });
        home.visits.loaded = true;
        home.stop_asked = stop_asked;
        let ago = std::time::Instant::now()
            .checked_sub(GRACE + std::time::Duration::from_secs(1))
            .unwrap();
        home.watching = Some(Watch {
            started: ago,
            last: None,
        });
        home
    }

    fn running_in(instance: &std::path::Path, stop_asked: bool) -> Fixture {
        Fixture::new("running", running_home(instance, stop_asked))
    }

    fn lock(instance: &std::path::Path, pid: u32, command: &str) {
        std::fs::create_dir_all(instance.join(".nvmod")).unwrap();
        std::fs::write(
            instance.join(nvmod_run::LOCK_FILE),
            format!(r#"{{"pid":{pid},"started":0,"command":"{command}"}}"#),
        )
        .unwrap();
    }

    fn scratch(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("raul-home-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn show(fixture: Fixture) -> Harness<'static, App> {
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Recording::default())).scripted(&[
                "config-list",
                "config-get",
                "config-set",
                "config-unset",
            ]),
        );
        Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    /// A Home that is ready to play from `instance`, as the reads leave it.
    fn playable_home(instance: &std::path::Path) -> Home {
        let config = Config::with(
            "/users/player/.config/raul/config.toml",
            &[
                (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
                (Key::StorageRoot, "/users/player/raul-storage"),
                (Key::Instance, instance.to_str().unwrap()),
            ],
        );
        let mut home = Home::with(State {
            offered_setup: true,
            ..State::ready(config)
        });
        home.visits.loaded = true;
        home
    }

    /// The app with `home` as its Home page in a window of `size`, its jobs recorded in `exec`.
    fn app_in(home: Home, exec: Arc<Recording>, size: [f32; 2]) -> Harness<'static, App> {
        let app = App::fixture(Fixture::new("ready", home), Jobs::new(exec));
        Harness::builder().with_size(size).build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
    }

    fn runs(exec: &Recording) -> usize {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c[0] == "run" && !c.iter().any(|a| a == "--stop"))
            .count()
    }

    fn stops(exec: &Recording) -> usize {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.iter().any(|a| a == "--stop"))
            .count()
    }

    /// Waits, running frames, until `done` holds or ten seconds have passed.
    fn until(
        h: &mut Harness<'static, App>,
        what: &str,
        done: impl Fn(&Harness<'static, App>) -> bool,
    ) {
        for _ in 0..1000 {
            h.run_steps(2);
            if done(h) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("never happened: {what}");
    }

    /// Presses the top bar's Play in the real shell, with the game's lock held by this process (the game took the
    /// lock over from `raul run`), and waits until the top bar offers Stop.
    fn start_game(
        instance: &std::path::Path,
        exec: &Arc<Recording>,
        size: [f32; 2],
    ) -> Harness<'static, App> {
        assert!(
            registry::command("run").is_some_and(|c| c.awaits.is_none()),
            "the run command must be startable for the game journeys"
        );
        lock(instance, std::process::id(), "run nv-rs");
        let mut h = app_in(playable_home(instance), exec.clone(), size);
        h.run();
        h.get_by_label("Play").click();
        until(&mut h, "the top bar offers Stop", |h| {
            h.query_by_label_contains("Stop ·").is_some()
        });
        assert_eq!(runs(exec), 1, "the game was started once, with raul run");
        h
    }

    #[test]
    fn play_in_the_top_bar_starts_one_game_and_turns_into_stop_with_the_status_bar_saying_what_plays()
     {
        let dir = scratch("play-journey");
        let exec = Arc::new(Recording::default());
        let h = start_game(&dir, &exec, [1280.0, 800.0]);
        assert!(h.query_by_label_contains("Playing ·").is_some());
        assert!(
            h.query_by_label("Play").is_none(),
            "Play is gone while it plays"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// #950: the game is a real process that `raul run` started in this process and let go of (as the Play button
    /// does); when it ends, Home is ready again, whatever page is open.
    #[cfg(unix)]
    #[test]
    fn when_the_game_process_ends_the_app_notices_and_home_is_ready_again() {
        use nvmod_run::{LaunchSpec, Launcher};
        let dir = scratch("game-exits");
        let exec = Arc::new(Recording::default());
        assert!(registry::command("run").is_some_and(|c| c.awaits.is_none()));
        let spec = LaunchSpec {
            program: "sleep".to_owned(),
            args: vec!["3".to_owned()],
            env: std::collections::BTreeMap::new(),
            working_dir: dir.clone(),
            log: None,
        };
        let running = raul_cli::play::RaulLauncher.start(&spec, false).unwrap();
        let pid = running.pid();
        lock(&dir, pid, "run nv-rs (program)");
        drop(running);
        let mut h = app_in(playable_home(&dir), exec.clone(), [1280.0, 800.0]);
        h.run();
        h.get_by_label("Play").click();
        until(&mut h, "the top bar offers Stop", |h| {
            h.query_by_label_contains("Stop ·").is_some()
        });
        assert!(h.query_by_label("Play").is_none());
        // The game ends by itself: the watcher looks every two seconds after a three-second grace.
        let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while h.query_by_label("Play").is_none() {
            assert!(
                std::time::Instant::now() < end,
                "Home never noticed that the game ended"
            );
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(h.query_by_label_contains("Stop ·").is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stop_in_the_top_bar_sends_one_stop_from_another_page() {
        let dir = scratch("stop-elsewhere");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(3);
        h.get_by_label_contains("Stop ·").click();
        until(&mut h, "the stop was sent", |_| stops(&exec) > 0);
        h.run_steps(10);
        assert_eq!(stops(&exec), 1, "the stop was sent once, from Settings");
        let stop = exec
            .calls
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.iter().any(|a| a == "--stop"))
            .cloned()
            .unwrap();
        assert_eq!(stop[..2], ["run", "--stop"]);
        assert_eq!(h.state().view(), View::Page(PageId::Settings));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stop_works_from_the_keyboard_on_another_page() {
        let dir = scratch("stop-keys");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(3);
        h.get_by_label_contains("Stop ·").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        until(&mut h, "the stop was sent", |_| stops(&exec) > 0);
        h.run_steps(6);
        assert_eq!(stops(&exec), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stop_that_fails_is_told_on_the_page_that_is_open_and_the_game_still_shows_as_running() {
        let dir = scratch("stop-fails");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        *exec.answer.lock().unwrap() = Some(Err(RUN_FAILED_PROBE.to_owned()));
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(3);
        h.get_by_label_contains("Stop ·").click();
        until(&mut h, "the failure shows", |h| {
            h.query_by_label(STOP_FAILED_TOAST).is_some()
        });
        assert!(
            h.query_by_label_contains("Stop ·").is_some(),
            "the game still runs, so the top bar still offers Stop"
        );
        assert_eq!(runs(&exec), 1, "no second game was started");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_untested_notice_is_a_snackbar_fixed_at_the_bottom_that_takes_no_room_in_the_page() {
        let t = crate::theme::Display::default().tokens();
        let mut h = Harness::builder()
            .with_size([900.0, 400.0])
            .build_ui(move |ui| {
                crate::set_up(ui.ctx());
                ui.label("page content");
                let before = ui.cursor().top();
                let answer = untested_banner(ui, &t, true, None);
                assert!(answer.is_none());
                assert!(
                    (ui.cursor().top() - before).abs() < 0.5,
                    "the snackbar takes no room in the page"
                );
            });
        h.run_steps(4);
        let title = h.get_by_label(BANNER_TITLE).rect();
        let run = h.get_by_label(RUN_STABILITY_TEST).rect();
        let not_now = h.get_by_label(NOT_NOW).rect();
        let close = h.get_by_label("×").rect();
        assert!(h.query_by_label(REVERT_STABLE).is_some());
        // At the bottom centre, 440 wide at most, the close X at its right, the buttons under the title (with revert).
        assert!(title.top() > 200.0, "near the bottom: {title:?}");
        assert!(close.right() - title.left() <= SNACKBAR_WIDTH + 1.0);
        assert!(close.left() > run.left(), "X at the right");
        assert!(not_now.top() >= title.bottom() - 1.0);
        assert!(run.top() >= title.bottom() - 1.0);
    }

    /// The snackbar at the default width: its tallest and lowest widget bound its height.
    fn snack_height(can_revert: bool, running: Option<f32>, window: f32) -> (f32, bool) {
        let t = crate::theme::Display::default().tokens();
        let mut h = Harness::builder()
            .with_size([window, 400.0])
            .build_ui(move |ui| {
                crate::set_up(ui.ctx());
                let _ = untested_banner(ui, &t, can_revert, running);
            });
        h.run_steps(4);
        let title = h.get_by_label(BANNER_TITLE).rect();
        let last = h.get_by_label(RUN_STABILITY_TEST).rect();
        let close = h.query_by_label("×").map(|n| n.rect());
        let top = title.top().min(last.top());
        let mut bottom = title.bottom().max(last.bottom());
        if let Some(c) = close {
            bottom = bottom.max(c.bottom());
        }
        let one_row = (title.center().y - last.center().y).abs() < 4.0;
        (bottom - top, one_row)
    }

    #[test]
    fn the_snackbar_is_one_toast_high_at_the_default_width() {
        // 36 px row plus the frame's padding (8 + 8) is 52; allow a little for the frame's rounding.
        let (height, one_row) = snack_height(false, None, 900.0);
        assert!(one_row, "title and buttons share a row");
        assert!(height <= 60.0, "the snackbar is {height} px high");
        // The revert button takes a second row, but stays compact.
        let (height, one_row) = snack_height(true, None, 900.0);
        assert!(!one_row);
        assert!(height <= 100.0, "with revert: {height} px");
        // A narrow window wraps the actions under the title.
        let (_, one_row) = snack_height(false, None, 380.0);
        assert!(!one_row, "narrow: the actions wrap");
    }

    #[test]
    fn the_snackbar_close_is_not_now_and_running_offers_show_test() {
        let t = crate::theme::Display::default().tokens();
        let answer = std::rc::Rc::new(std::cell::Cell::new(None));
        let seen = answer.clone();
        let mut h = Harness::builder()
            .with_size([900.0, 400.0])
            .build_ui(move |ui| {
                crate::set_up(ui.ctx());
                if let Some(a) = untested_banner(ui, &t, false, None) {
                    seen.set(Some(a));
                }
            });
        h.run_steps(4);
        h.get_by_label("×").click();
        h.run_steps(3);
        assert_eq!(answer.get(), Some(BannerAction::NotNow));
        let seen = answer.clone();
        answer.set(None);
        let mut h = Harness::builder()
            .with_size([900.0, 400.0])
            .build_ui(move |ui| {
                crate::set_up(ui.ctx());
                if let Some(a) = untested_banner(ui, &t, true, Some(0.4)) {
                    seen.set(Some(a));
                }
            });
        h.run_steps(4);
        // A running test is the job's own snackbar, drawn by the shell: the notice draws nothing.
        assert!(h.query_by_label(RUN_STABILITY_TEST).is_none());
        assert!(h.query_by_label(SHOW_TEST).is_none());
        assert!(h.query_by_label("×").is_none());
    }

    #[test]
    fn stop_can_be_pressed_again_after_it_failed_and_the_page_says_the_game_runs() {
        let dir = scratch("stop-retry");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        *exec.answer.lock().unwrap() = Some(Err(RUN_FAILED_PROBE.to_owned()));
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(3);
        h.get_by_label_contains("Stop ·").click();
        until(&mut h, "the failure shows", |h| {
            h.query_by_label(STOP_FAILED_TOAST).is_some()
        });
        assert_eq!(stops(&exec), 1);
        *exec.answer.lock().unwrap() = None;
        h.get_by_label_contains("Stop ·").click();
        until(&mut h, "the second Stop is sent", |_| stops(&exec) == 2);
        h.state_mut().open(View::Page(PageId::Home));
        until(&mut h, "Home says the game runs", |h| {
            h.query_all_by_label(STATE_RUNNING).count() > 0
        });
        assert_eq!(runs(&exec), 1, "no second game was started");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Runs the shell's background frames for `home` until `done` holds or ten seconds have passed.
    fn background_until(
        home: &mut Home,
        shell: &mut super::super::ShellState,
        jobs: &mut Jobs,
        what: &str,
        done: impl Fn(&Home) -> bool,
    ) {
        let tokens = crate::theme::Display::default().tokens();
        for _ in 0..1000 {
            jobs.poll();
            home.background(&mut PageCx {
                tokens: &tokens,
                shell: &mut *shell,
                dialogs: &mut crate::dialog::Dialogs::default(),
                jobs: &mut *jobs,
                repaint: None,
            });
            if done(home) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("never happened: {what}");
    }

    #[test]
    fn stop_and_the_end_of_the_game_use_the_instance_it_started_in_whatever_the_settings_say_now() {
        for readable in [false, true] {
            let dir = scratch("stop-instance");
            let other = scratch("stop-other-instance");
            lock(&dir, std::process::id(), "run nv-rs");
            // The other Instance is busy too: it must neither be stopped nor keep this game's session open.
            lock(&other, std::process::id(), "run nv-rs");
            let exec = Arc::new(Recording::default());
            let mut jobs = Jobs::new(exec.clone());
            let mut shell = super::super::ShellState::default();
            let mut home = playable_home(&dir);
            let tokens = crate::theme::Display::default().tokens();
            home.play(
                &mut PageCx {
                    tokens: &tokens,
                    shell: &mut shell,
                    dialogs: &mut crate::dialog::Dialogs::default(),
                    jobs: &mut jobs,
                    repaint: None,
                },
                false,
            );
            background_until(&mut home, &mut shell, &mut jobs, "the game starts", |h| {
                h.state.launch == Launch::Started
            });
            // What a reload of the settings leaves: nothing yet, or another Instance.
            home.state.config = if readable {
                playable_home(&other).state.config
            } else {
                Fetch::Loading
            };
            shell.stop_requested = true;
            background_until(&mut home, &mut shell, &mut jobs, "Stop is answered", |h| {
                h.stop_asked
            });
            let calls = exec.calls.lock().unwrap().clone();
            assert_eq!(stops(&exec), 1);
            assert!(
                calls
                    .iter()
                    .filter(|c| c.iter().any(|a| a == "--stop"))
                    .all(|c| c.iter().any(|a| a == dir.to_str().unwrap())),
                "{calls:?}"
            );
            lock(&dir, i32::MAX as u32, "run nv-rs");
            background_until(&mut home, &mut shell, &mut jobs, "the game ends", |h| {
                h.state.launch == Launch::Ended { stopped: true }
            });
            let _ = std::fs::remove_dir_all(&dir);
            let _ = std::fs::remove_dir_all(&other);
        }
    }

    #[test]
    fn leaving_and_returning_to_home_keeps_the_game_running_and_play_off() {
        let dir = scratch("return");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(4);
        h.state_mut().open(View::Page(PageId::Home));
        h.run_steps(6);
        assert!(
            h.query_all_by_label(STATE_RUNNING).count() > 0,
            "still playing"
        );
        assert!(h.query_by_label_contains("Stop ·").is_some());
        assert!(h.query_by_label_contains("Playing ·").is_some());
        assert!(
            h.query_by_label(msg::PLAY).is_none(),
            "Play gives way to Stop"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn play_from_the_palette_does_not_start_a_second_game_while_one_runs() {
        let dir = scratch("second");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(3);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
        h.run_steps(3);
        h.event(egui::Event::Text("Play".to_owned()));
        h.run_steps(3);
        h.key_press(egui::Key::Enter);
        h.run_steps(12);
        assert_eq!(runs(&exec), 1, "the palette started no second game");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_game_that_ends_while_another_page_is_open_is_recorded_once_and_the_top_bar_offers_play() {
        let dir = scratch("ends-elsewhere");
        let exec = Arc::new(Recording::default());
        let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(3);
        // The game exits: its lock names a process that is gone.
        lock(&dir, i32::MAX as u32, "run nv-rs");
        until(&mut h, "the top bar goes back to Play", |h| {
            h.query_by_label_contains("Stop ·").is_none()
        });
        assert!(
            h.query_by_label("Play").is_some(),
            "the top bar offers Play"
        );
        h.run_steps(10);
        assert_eq!(
            h.query_all_by_label_contains("Added to your playtime")
                .count(),
            1,
            "the session was recorded once"
        );
        h.state_mut().open(View::Page(PageId::Home));
        h.run_steps(6);
        assert!(
            h.query_by_label("0 h").is_none(),
            "Home's playtime fact counts the session"
        );
        assert!(
            h.query_all_by_label(RAUL_ENDED).count() > 0,
            "Home says it ended"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn at_the_smallest_window_the_stop_button_still_fits() {
        let dir = scratch("small-stop");
        let exec = Arc::new(Recording::default());
        let h = start_game(&dir, &exec, [402.0, 480.0]);
        let stop = h.get_by_label_contains("Stop ·");
        let bounds = stop.accesskit_node().raw_bounds().unwrap();
        assert!(
            bounds.x1 <= 402.0,
            "Stop reaches past the window: {bounds:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_status_bar_says_working_while_a_job_runs_and_ready_after() {
        struct Slow;
        impl Exec for Slow {
            fn run(&self, _args: &[String]) -> Result<Output, String> {
                std::thread::sleep(std::time::Duration::from_millis(900));
                Ok(Output {
                    code: Some(0),
                    stdout: String::new(),
                    stderr: String::new(),
                })
            }
        }
        let dir = scratch("working");
        lock(&dir, std::process::id(), "run nv-rs");
        let app = App::fixture(
            Fixture::new("ready", playable_home(&dir)),
            Jobs::new(Arc::new(Slow)),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run();
        assert!(h.query_by_label(msg::READY).is_some(), "idle says Ready");
        h.get_by_label("Play").click();
        until(&mut h, "Working shows", |h| {
            h.query_by_label(msg::WORKING).is_some()
        });
        until(&mut h, "the game is up", |h| {
            h.query_by_label_contains("Playing ·").is_some()
        });
        assert!(h.query_by_label(msg::WORKING).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    // Windows cannot tell a gone process from a live one here (the lock is never taken over), so only Unix ends.
    #[cfg(unix)]
    #[test]
    fn home_leaves_the_running_state_when_the_game_has_ended() {
        let dir = scratch("ended");
        // A process id above any the system hands out is never a running process.
        let gone = i32::MAX as u32;
        lock(&dir, gone, "run nv-rs");
        let mut h = show(running_in(&dir, false));
        h.run();
        assert!(h.query_by_label(RAUL_ENDED).is_some(), "says it ended");
        assert!(
            h.query_by_label_contains("Stop ·").is_none(),
            "no Stop for a game that is gone"
        );
        assert!(h.query_by_label(STATE_RUNNING).is_none());
    }

    // The title line and the panel say the same once the game is gone (#459). The shell asks for one more frame when
    // the page changes the line while it draws; the test harness runs extra passes by itself, so this checks the
    // outcome, not the request.
    #[cfg(unix)]
    #[test]
    fn the_title_line_follows_the_panel_in_the_frame_that_sees_the_game_gone() {
        let dir = scratch("ended-line");
        lock(&dir, i32::MAX as u32, "run nv-rs");
        let mut h = show(running_in(&dir, false));
        h.step();
        assert!(
            h.query_by_label(RAUL_ENDED).is_some(),
            "the panel says it ended"
        );
        assert!(
            h.query_by_label(STATE_RUNNING).is_none(),
            "the title line no longer says running"
        );
        std::fs::remove_dir_all(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_game_that_was_stopped_as_asked_says_so() {
        let dir = scratch("stopped");
        let mut h = show(running_in(&dir, true));
        h.run();
        assert!(h.query_by_label(RAUL_ENDED_STOPPED).is_some());
        assert!(h.query_by_label(msg::PLAY).is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_game_that_still_runs_keeps_home_running_and_play_off() {
        let dir = scratch("runs");
        lock(&dir, std::process::id(), "run nv-rs");
        let mut h = show(running_in(&dir, false));
        h.run();
        assert!(h.query_all_by_label(STATE_RUNNING).count() > 0);
        assert!(h.query_by_label_contains("Stop ·").is_some());
        assert!(
            h.query_by_label(msg::PLAY).is_none(),
            "Play is not offered while a game of this Instance runs"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_lock_of_another_command_is_not_a_game() {
        let dir = scratch("stage");
        lock(&dir, std::process::id(), "stage");
        assert!(!game_runs(dir.to_str().unwrap()));
        lock(&dir, std::process::id(), "run nv-rs");
        assert!(game_runs(dir.to_str().unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn ready_home(mods: &[(&str, bool)]) -> Home {
        let state = State::ready(Config::with(
            "/c.toml",
            &[
                (Key::NewVegas, "/g"),
                (Key::StorageRoot, "/s"),
                (Key::Instance, "/s/instance"),
            ],
        ));
        let mut home = Home::with(State {
            offered_setup: true,
            ..state
        });
        home.mod_list = Some(mods.iter().map(|(n, on)| ((*n).to_owned(), *on)).collect());
        home
    }

    fn profiles(name: &str) -> Profiles {
        Profiles::new(
            vec![raul_ui_model::profiles::Profile {
                id: "p".into(),
                name: name.into(),
                copied_from: None,
            }],
            "p".into(),
        )
    }

    fn show_home(home: Home) -> Harness<'static, App> {
        let app = App::fixture(
            Fixture::new("wire", home),
            Jobs::new(Arc::new(Recording::default())),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run();
        h
    }

    #[test]
    fn the_status_facts_say_never_and_zero_before_a_first_game() {
        let home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
        assert_eq!(home.profile_name(), "Hardcore");
        assert_eq!(home.last_played_line(1_000), "Never");
        assert_eq!(home.playtime_line(), "0 h");
        assert_eq!(Home::default().profile_name(), "Default");
    }

    #[test]
    fn the_status_facts_follow_the_recorded_sessions_of_the_active_profile() {
        let mut home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
        let run = home.playtime.start("Hardcore", 1_000);
        home.playtime.stop(run, 1_000 + 95 * 60);
        let other = home.playtime.start("Other", 0);
        home.playtime.stop(other, 9_999);
        assert_eq!(home.playtime_line(), "1 h 35 min");
        assert_eq!(home.last_played_line(1_000 + 95 * 60 + 300), "5 min ago");
    }

    #[test]
    fn an_untested_setup_is_a_warning_on_the_status_card_until_it_passes() {
        let mut home = ready_home(&[("A", true)]);
        let before = home.warnings();
        assert!(before >= 1, "an untested setup counts as a warning");
        assert_ne!(home.state_line(), STATE_READY);
        let sig = signature(&home.setup().unwrap());
        home.stability.record_pass(sig, "ok".into(), 1);
        assert_eq!(home.warnings(), before - 1);
        assert_eq!(ready_home(&[("A", false)]).warnings(), 0);
    }

    #[test]
    fn the_banner_shows_for_an_untested_setup_and_not_for_a_tested_or_empty_one() {
        let mut home = ready_home(&[("A", true), ("B", false)]);
        assert!(home.banner_shows());
        assert_eq!(home.stable_tag(), Some(false));
        let sig = signature(&home.setup().unwrap());
        home.stability.record_pass(sig, "ok".into(), 1);
        assert!(!home.banner_shows());
        assert_eq!(home.stable_tag(), Some(true));
        let none = ready_home(&[("A", false)]);
        assert!(!none.banner_shows());
        assert_eq!(none.stable_tag(), None);
        assert!(!Home::default().banner_shows(), "nothing is read yet");
    }

    #[test]
    fn the_mods_row_counts_the_mods_that_are_on() {
        let home = ready_home(&[("A", true), ("B", false), ("C", true)]);
        let (sub, m, word) = home.mods_row().unwrap();
        assert_eq!(sub, "2 of 3 on");
        assert_eq!(m, Mark::Ok);
        assert_eq!(word, MARK_OK);
        assert!(Home::default().mods_row().is_none());
    }

    #[test]
    fn a_mod_list_that_could_not_be_read_says_so_instead_of_a_list_of_nothing() {
        // The read failed: the Mods row stays and says it was not read, instead of vanishing (A53).
        let mut home = ready_home(&[("A", true)]);
        home.mods_error = Some("the mod list could not be read".to_owned());
        let (sub, m, word) = home.mods_row().unwrap();
        assert_eq!(sub, "the mod list could not be read");
        assert_eq!(m, Mark::Warning);
        assert_eq!(word, WHY_UNREADABLE);
        // A page that never had a list draws the row too.
        let mut none = Home::with(State::default());
        assert!(none.mods_row().is_none());
        none.mods_error = Some("no answer".to_owned());
        assert!(none.mods_row().is_some());
        // On the card the Mods row is drawn, and the TTW fact the same read would have answered is not claimed
        // either way: the row says "Not checked", never "Not installed".
        let h = show_home(home);
        assert_eq!(h.query_all_by_label(ROW_MODS).count(), 1, "the Mods row");
        assert!(
            h.query_all_by_label(WHY_UNREADABLE).count() >= 1,
            "the Mods row says the list was not read"
        );
        assert!(
            h.query_all_by_label(MARK_NOT_CHECKED).count() >= 1,
            "the TTW row does not call what it has not read Not installed"
        );
    }

    #[test]
    fn a_generated_lod_read_that_failed_says_so_on_its_row() {
        // The generated LOD could not be read: the LOD row says that, instead of a "Not checked" that a read nobody
        // asked for says as well (A53).
        let mut home = ready_home(&[("A", true)]);
        home.lod_error = Some("the generated LOD could not be read".to_owned());
        let lod = |home: &Home| {
            home.state
                .rows()
                .into_iter()
                .find(|r| r.id == RowId::Lod)
                .unwrap()
        };
        let (m, detail, word) = home.row_view(&lod(&home));
        assert_eq!(m, Mark::Warning);
        assert_eq!(detail, "the generated LOD could not be read");
        assert_eq!(word, WHY_UNREADABLE);
        let h = show_home(home);
        let said = h.query_all_by_label(WHY_UNREADABLE).count();
        assert_eq!(said, 1, "the LOD row says the read failed");
        // With nothing wrong, the row stays the one its own page answers for.
        let plain = ready_home(&[("A", true)]);
        let (m, detail, word) = plain.row_view(&lod(&plain));
        assert_eq!(m, Mark::Unset);
        assert_eq!(detail, DETAIL_LOD);
        assert_eq!(word, MARK_NOT_CHECKED);
    }

    #[test]
    fn the_load_order_row_says_how_many_are_out_of_order() {
        let mut home = ready_home(&[("A", true)]);
        let row = Row {
            id: RowId::LoadOrder,
            level: Level::Warning,
            why: Why::OnItsPage,
        };
        assert_eq!(home.out_of_order_word(&row), None);
        home.state.order_errors = Fetch::Ready(4);
        assert_eq!(
            home.out_of_order_word(&row).as_deref(),
            Some("4 out of order")
        );
    }

    #[test]
    fn not_now_hides_the_banner_for_that_setup() {
        let mut h = show_home(ready_home(&[("A", true)]));
        assert!(h.query_by_label(NOT_NOW).is_some());
        assert!(h.query_by_label(RUN_STABILITY_TEST).is_some());
        assert!(
            !h.get_by_label(RUN_STABILITY_TEST)
                .accesskit_node()
                .is_disabled()
        );
        assert_eq!(h.query_all_by_label(ROW_MODS).count(), 1, "the row");
        assert_eq!(
            h.query_all_by_label(msg::PAGE_MODS).count(),
            1,
            "the sidebar entry for the Mods page"
        );
        h.get_by_label(NOT_NOW).click();
        h.run_steps(3);
        assert!(h.query_by_label(NOT_NOW).is_none());
        assert!(h.query_by_label(NOT_NOW_TOAST).is_some());
    }

    #[test]
    fn run_stability_test_opens_the_test_tab_and_asks_for_the_run() {
        let mut h = show_home(ready_home(&[("A", true)]));
        h.get_by_label(RUN_STABILITY_TEST).click();
        h.run_steps(3);
        assert_eq!(h.state().view(), View::Page(PageId::Stability));
    }

    #[test]
    fn revert_is_offered_only_with_a_stable_point_and_no_revert_running() {
        assert!(revert_offered(true, false));
        assert!(!revert_offered(false, false), "no stable point");
        assert!(!revert_offered(true, true), "a revert is already running");
        assert!(!revert_offered(false, true));
    }

    #[test]
    fn a_failed_revert_says_what_the_command_said() {
        let doc = Output {
            code: Some(2),
            stdout: r#"{"ok":false,"summary":"Profile Default has no stable point yet."}"#.into(),
            stderr: "raul: other".into(),
        };
        assert_eq!(
            revert_failure(&doc),
            "Profile Default has no stable point yet."
        );
        let text = Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul: it broke\n".into(),
        };
        assert_eq!(revert_failure(&text), "raul: it broke");
    }

    #[test]
    fn the_banner_hides_revert_without_a_stable_point() {
        let h = show_home(ready_home(&[("A", true)]));
        assert!(h.query_by_label(RUN_STABILITY_TEST).is_some());
        assert!(h.query_by_label(REVERT_STABLE).is_none());
    }

    #[test]
    fn revert_asks_first_then_runs_raul_stable_revert_and_toasts() {
        let exec = Arc::new(Recording::default());
        let home = ready_home(&[("A", true)]);
        let mut fixture = Fixture::new("wire", home);
        // The shell owns whether a stable point exists; Home reads it.
        fixture.shell.can_revert_stable = true;
        let app = App::fixture(
            fixture,
            Jobs::new(exec.clone()).scripted(&["stable-revert"]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run();
        h.get_by_label(REVERT_STABLE).click();
        h.run_steps(3);
        assert_eq!(h.state().dialogs().current().unwrap().title, REVERT_TITLE);
        assert!(
            exec.calls.lock().unwrap().is_empty(),
            "nothing runs before the answer"
        );
        h.get_by_label(REVERT_ACTION).click();
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label(REVERT_DONE_TOAST).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let calls = exec.calls.lock().unwrap().clone();
        assert_eq!(
            calls[0],
            [
                "stable",
                "revert",
                "--instance",
                "/s/instance",
                "--profile",
                "Default",
                "--json"
            ]
        );
        assert!(h.query_by_label(REVERT_DONE_TOAST).is_some());
    }

    #[test]
    fn cancelling_the_revert_dialog_runs_nothing() {
        let exec = Arc::new(Recording::default());
        let home = ready_home(&[("A", true)]);
        let mut fixture = Fixture::new("wire", home);
        fixture.shell.can_revert_stable = true;
        let app = App::fixture(fixture, Jobs::new(exec.clone()));
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run();
        h.get_by_label(REVERT_STABLE).click();
        h.run_steps(3);
        h.get_by_label("Cancel").click();
        h.run_steps(5);
        assert!(exec.calls.lock().unwrap().is_empty());
    }

    /// A sweep that passes every place of its list, once `go` says so.
    #[cfg(unix)]
    struct HeldSweep(Arc<std::sync::atomic::AtomicBool>);

    #[cfg(unix)]
    impl raul_ui_service::stability::SweepRunner for HeldSweep {
        fn sweep(
            &self,
            list: raul_cli::scene::SweepList,
            stop: &(dyn Fn() -> bool + Sync),
            on_place: &mut dyn FnMut(&raul_cli::scene::SweepWhere),
            _on_line: &mut dyn FnMut(&raul_cli::scene::StreamLine),
        ) -> Result<raul_cli::scene::SweepEnd, String> {
            let names = list.places();
            on_place(&raul_cli::scene::SweepWhere {
                place: 1,
                of: names.len(),
                name: names.first().cloned().unwrap_or_default(),
            });
            while !self.0.load(std::sync::atomic::Ordering::SeqCst) && !stop() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Ok(raul_cli::scene::SweepEnd {
                places: names.len(),
                passed: names.len(),
                ..raul_cli::scene::SweepEnd::default()
            })
        }
    }

    /// A synthetic Instance made by `raul init`, with a configuration of its own.
    #[cfg(unix)]
    fn real_instance() -> (
        nvmod_testkit::TempDir,
        raul_core::context::Context,
        std::path::PathBuf,
    ) {
        use nvmod_testkit::{BaseBuilder, PluginBuilder, TempDir, write_file};
        const HEADER: &str = "# This file was automatically generated by Mod Organizer.\r\n";
        let root = TempDir::new("gui-home-revert");
        let context = raul_core::context::Context::new()
            .with_config_folder(root.path().join("config"))
            .without_run_log();
        let base = root.path().join("base");
        BaseBuilder::steam().write(&base);
        write_file(
            &base,
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let storage = root.path().join("storage");
        let instance = storage.join("instance");
        let text = |p: &std::path::Path| p.to_string_lossy().into_owned();
        let (from, root_of, at) = (text(&base), text(&storage), text(&instance));
        for args in [
            vec!["config", "set", "storage.root", &root_of],
            vec!["init", "--base", &from, "--instance", &at],
        ] {
            let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
            let out = raul_ui_service::InProcessExec::with_context(context.clone())
                .run(&args)
                .unwrap();
            assert_eq!(out.code, Some(0), "{args:?}: {}", out.stderr);
        }
        // A mod is on, so the Stability tests page has a setup to test, as the Mods page shares it.
        write_file(&instance, "mods/Sample/readme.txt", b"sample");
        // `raul init` makes the skeleton only: a Profile, which a stable point belongs to, is its lists. The window of
        // these tests shows "Hardcore", beside the Instance's "Default".
        for profile in ["Default", "Hardcore"] {
            for (name, line) in [
                ("modlist.txt", "+Sample\r\n"),
                ("plugins.txt", "FalloutNV.esm\r\n"),
                ("loadorder.txt", "FalloutNV.esm\r\n"),
            ] {
                let list = format!("{HEADER}{line}");
                write_file(
                    &instance,
                    &format!("profiles/{profile}/{name}"),
                    list.as_bytes(),
                );
            }
        }
        (root, context, instance)
    }

    /// The window on the Stability tests page around the untested Home, which is never drawn, with the reads the
    /// other pages start for `instance` done.
    #[cfg(unix)]
    fn on_stability_with_home_undrawn(
        jobs: Jobs,
        instance: &std::path::Path,
    ) -> Harness<'static, App> {
        let mut fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "untested")
            .unwrap();
        fixture.shell.instance = Some(instance.to_string_lossy().into_owned());
        let mut app = App::fixture(fixture, jobs);
        app.open(View::Page(PageId::Stability));
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        for _ in 0..4 {
            h.run_steps(4);
            assert!(
                h.state_mut()
                    .wait_for_jobs(std::time::Duration::from_secs(60))
            );
        }
        h.run_steps(4);
        h
    }

    #[cfg(unix)]
    #[test]
    fn home_says_how_far_a_running_test_is_and_show_test_opens_it() {
        let (_root, context, instance) = real_instance();
        let go = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let jobs = Jobs::in_context(context).with_sweep(Arc::new(HeldSweep(go.clone())));
        let mut h = on_stability_with_home_undrawn(jobs, &instance);
        h.state_mut().shell_mut().task = Some(Task::RunStabilityTest);
        // The Stability page offers Cancel in its bar while its test runs.
        until(&mut h, "the test runs", |h| {
            h.query_by_label(crate::pages::mods_test::CANCEL_RUN)
                .is_some()
        });
        h.state_mut().open(View::Page(PageId::Home));
        until(&mut h, "Home says how far the test is", |h| {
            h.query_by_label_contains("Stability test · ").is_some()
        });
        assert!(
            h.query_by_label_contains("Being tested · ").is_none(),
            "one snackbar, the job's"
        );
        assert!(
            h.query_by_label(RUN_STABILITY_TEST).is_none(),
            "no second test is offered"
        );
        h.get_by_label(SHOW_TEST).click();
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Stability));
        go.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    #[cfg(unix)]
    #[test]
    fn revert_appears_after_a_pass_without_visiting_home() {
        let (_root, context, instance) = real_instance();
        let go = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let jobs = Jobs::in_context(context).with_sweep(Arc::new(HeldSweep(go.clone())));
        let mut h = on_stability_with_home_undrawn(jobs, &instance);
        h.state_mut().shell_mut().task = Some(Task::RunStabilityTest);
        // The Stability page offers Cancel in its bar while its test runs.
        until(&mut h, "the test runs", |h| {
            h.query_by_label(crate::pages::mods_test::CANCEL_RUN)
                .is_some()
        });
        h.state_mut().open(View::Page(PageId::Mods));
        h.run_steps(8);
        assert!(
            h.query_by_label(crate::pages::parts::rec_snack::REVERT)
                .is_none()
        );
        go.store(true, std::sync::atomic::Ordering::SeqCst);
        until(&mut h, "Revert is offered", |h| {
            h.query_by_label(crate::pages::parts::rec_snack::REVERT)
                .is_some()
        });
    }

    #[cfg(unix)]
    #[test]
    fn revert_follows_the_stable_point_on_another_page_as_it_comes_and_goes() {
        let (root, context, instance) = real_instance();
        raul_core::stable_point::record(&instance, "Hardcore", 1).unwrap();
        let mut h = on_stability_with_home_undrawn(Jobs::in_context(context), &instance);
        h.state_mut().open(View::Page(PageId::Mods));
        h.run_steps(8);
        until(&mut h, "Revert is offered with Home never drawn", |h| {
            h.query_by_label(crate::pages::parts::rec_snack::REVERT)
                .is_some()
        });
        // The point goes, and a job that writes ends: Revert goes with it.
        std::fs::remove_file(
            instance
                .join(".raul")
                .join(raul_core::stable_point::FILE_NAME),
        )
        .unwrap();
        let set = registry::command("config-set").unwrap();
        let storage = root.path().join("storage").to_string_lossy().into_owned();
        h.state_mut()
            .start_job(set, vec!["storage.root".to_owned(), storage])
            .unwrap();
        until(&mut h, "Revert is gone", |h| {
            h.query_by_label(crate::pages::parts::rec_snack::REVERT)
                .is_none()
        });
    }

    #[cfg(unix)]
    #[test]
    fn revert_is_offered_for_the_stable_point_of_the_profile_the_window_shows() {
        let (_root, context, instance) = real_instance();
        raul_core::stable_point::record(&instance, "Default", 1).unwrap();
        let mut h = on_stability_with_home_undrawn(Jobs::in_context(context), &instance);
        h.state_mut().open(View::Page(PageId::Mods));
        h.run_steps(8);
        assert!(h.query_by_label(NOT_NOW).is_some(), "the banner shows");
        assert!(
            h.query_by_label(crate::pages::parts::rec_snack::REVERT)
                .is_none(),
            "Hardcore has no stable point: the one of Default is not its own"
        );
        h.state_mut()
            .profiles_mut()
            .create("Default", "default".to_owned())
            .unwrap();
        until(&mut h, "Revert is offered on Default", |h| {
            h.query_by_label(crate::pages::parts::rec_snack::REVERT)
                .is_some()
        });
    }
}
