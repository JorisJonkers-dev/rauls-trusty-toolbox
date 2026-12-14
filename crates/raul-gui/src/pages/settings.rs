// SPDX-License-Identifier: GPL-3.0-only
//! Settings: where the games and the Toolbox's files are, the Nexus Mods account, and appearance, updates and the
//! advanced rows (`SettingsPage.vue`).
//!
//! General shows the game installations (New Vegas, Fallout 3, Tale of Two Wastelands) and the Toolbox storage and
//! download cache as `UiFolder`s, then the Nexus account. A path saves when its field is left or a folder is picked,
//! through `raul config set` (or `unset` when it is emptied); a refused path is not written and says why. The folders
//! are the System page's Folders too: both pages hold one [`Folders`] (`pages/folders.rs`). More shows appearance,
//! the update check and the engine channel, and the bug report and the setup restart.
//!
//! Where the app differs from the demo: the Nexus key is saved with Enter or Save (the demo saves as the person
//! types), the engine channel is shown but cannot be changed, because no `raul` command sets it (ADR-0003: the
//! window does nothing the command line cannot), and Tale of Two Wastelands shows whether it is a Mod, which the demo
//! has no state for. The demo has no About row: the About dialog is in the command palette.
//!
//! The page is drawn from the `ui` components in the frame's slots: this file holds what the page knows and does,
//! `view.rs` what it shows as plain data, `snapshot.rs` how the state becomes that data and `slots.rs` how the
//! components draw it. The helpers every page uses to start a command are in `shared.rs`.

mod slots;
mod snapshot;
#[cfg(test)]
mod tests;
mod view;

use super::folders::Folders;
use super::parts::nexus_row;
use super::shared::{Pending, Visits, failure_of, group_fold, set_group_fold, start};
use super::{Fixture, Page, PageCx, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::theme;
use eframe::egui;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::mods::{list_command, parse_list};
use raul_ui_model::pages::nexus::{self, KeyStatus, Op, Source};
use raul_ui_model::pages::settings::{Command, Config, Fetch, Field, Key, Save, State};
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;
use raul_ui_service::parts::{Channel, FakeParts, Parts};
use std::sync::Arc;
use view::{Act, Group, Snapshot, Tab, Toggle};

crate::texts!(TEXTS {
    STATE_SAVES = "Changes save as you go";
    STATE_READING = "Reading the settings";
    STATE_UNREADABLE = "The settings could not be read";
    STATE_SAVING = "Saving";
    TAB_GENERAL = "General";
    TAB_MORE = "More";
    SECTION_GAMES = "Game installations";
    SECTION_STORAGE = "Toolbox storage";
    SECTION_NEXUS = "Nexus Mods";
    SECTION_APPEARANCE = "Appearance";
    SECTION_UPDATES = "Updates";
    SECTION_ADVANCED = "Advanced";
    NOTE_REQUIRED = "Required";
    NOTE_FALLOUT3 = "For TTW";
    NOTE_STORAGE = "Mods, LOD and backups live here";
    LABEL_TTW_MOD = "Tale of Two Wastelands";
    LABEL_STORAGE = "Storage folder";
    LABEL_DOWNLOAD_CACHE = "Download cache";
    NOTE_DOWNLOAD_CACHE = "Downloaded archives wait here";
    CACHE_SET = "Set";
    CACHE_NONE = "Set once the storage folder is set";
    SHOW_IN_MODS = "Show in Installed";
    INSTALL_TTW = "Install…";
    TTW_INSTALLED = "Installed";
    TTW_NOT_INSTALLED = "Not installed";
    TTW_READING = "Reading…";
    TTW_UNKNOWN = "Unknown";
    TTW_READ_AGAIN = "Read again";
    LABEL_AUTO_CHECK = "Check for updates when System opens";
    LABEL_AUTO_CHECK_SWITCH = "Check for updates automatically";
    HINT_AUTO_CHECK = "At most once every 5 minutes.";
    LABEL_ENGINE_CHANNEL = "Engine channel";
    HINT_CHANNEL_STABLE = "Stable: only engines this Toolbox has tested.";
    HINT_CHANNEL_ROLLING = "Rolling: the newest engine, dev and preview builds included. Not yet tested with this Toolbox.";
    CHANNEL_STABLE = "Stable";
    CHANNEL_ROLLING = "Rolling";
    CHANNEL_READ_ONLY = "The Toolbox cannot change it yet.";
    AUTO_CHECK_NOT_UNDERSTOOD = "The answer about this setting could not be understood.";
    BUG_REPORT = "Bug report";
    BUG_REPORT_NOTE = "One zip with versions, system and logs. Nothing is sent.";
    BUG_REPORT_BUTTON = "Make a bug report…";
    LABEL_HIGH_CONTRAST = "High contrast";
    HINT_HIGH_CONTRAST = "Black background, outlines on every block.";
    LABEL_LARGER_TEXT = "Larger text";
    LABEL_REDUCE_MOTION = "Reduce motion";
    HINT_REDUCE_MOTION = "Spinners pulse, bars stay still.";
    RUN_SETUP = "Start setup again…";
    RUN_SETUP_NOTE = "Forgets every choice and profile change, then runs setup from the start.";
    RUN_SETUP_TITLE = "Start setup again?";
    RUN_SETUP_BODY = "Raul’s Toolbox forgets every choice, profile change and test result, then runs setup from the start. Your game folder is not touched.";
    RUN_SETUP_ACTION = "Start setup again";
    RETRY = "Try again";
    NEXUS_REMOVE_TITLE = "Remove the Nexus key?";
    NEXUS_REMOVE_BODY = "The Toolbox forgets the key. Files you downloaded stay.";
    NEXUS_REMOVE_ACTION = "Remove key";
    NEXUS_SAVED = "Nexus Mods API key saved.";
    NEXUS_CLEARED = "Nexus Mods API key removed.";
    NEXUS_CHECKED_FOR = "Nexus Mods API key checked for {name}.";
    NEXUS_CHECKED_PREMIUM = "Key checked: Premium account";
    NEXUS_CHECKED_FREE = "Key checked: Free account";
    NEXUS_REFUSED_TOAST = "Nexus refused this key";
    NEXUS_OFFLINE_TOAST = "Could not reach Nexus. The key is kept.";
});

crate::errors!(ERRORS {
    AUTO_CHECK_UNREAD = (
        "The update check setting could not be read",
        "Nothing changed. The line below says why."
    );
    AUTO_CHECK_NOT_SAVED = (
        "The update check setting was not saved",
        "Nothing changed. The line below says why."
    );
});

/// The words the dialogs of the folders are asked under.
const FOLDER_TAG: &str = "settings";
/// The page of Nexus Mods where a person makes an API key.
const NEXUS_KEY_PAGE: &str = "https://www.nexusmods.com/users/myaccount?tab=api";

/// What a dialog over the page asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// Whether to remove the Nexus key.
    RemoveKey,
    /// Whether to start setup again.
    StartAgain,
}

/// The Settings page.
#[derive(Debug, Default)]
pub struct Settings {
    /// The game and storage folders: the configuration and what runs for it.
    folders: Folders,
    /// The Nexus API key: its status, what is typed and what runs.
    pub nexus: nexus::State,
    /// Whether the saved key is being replaced: the field shows again.
    nexus_replacing: bool,
    /// Whether TTW is installed as a Mod; `None` until the mod list was read.
    ttw_installed: Option<bool>,
    /// Whether the mod list was asked for and could not be read: the row then shows an unknown state, not
    /// "Not installed".
    ttw_failed: bool,
    pending: Pending<Job>,
    nexus_pending: Pending<Op>,
    visits: Visits,
    /// Whether the update check runs when System opens; `None` until read.
    auto_check: Option<bool>,
    /// Whether the update check was asked for since the configuration was read, so it is asked once.
    auto_check_asked: bool,
    /// The update-check value the write on its way will leave, shown until the answer comes.
    auto_check_pending: Option<bool>,
    /// Why the update-check setting could not be read or written, with the headline for it.
    auto_check_failed: Option<(ErrorText, String)>,
    /// The bug report dialog: its choices and what it is doing.
    bug: super::bug_report::BugReport,
    /// The parts the engine channel is read from; the page reads them when it loads.
    parts: super::versions::PartsSource,
    /// The channel the engine updates follow; `None` when the parts cannot be read.
    channel: Option<Channel>,
    /// The tab that shows.
    tab: Tab,
    /// The question over the page, when one is asked.
    ask: Option<Ask>,
    /// What this frame draws, built once a frame.
    frame: Option<Snapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    /// The mod list, to know whether TTW is installed as a Mod.
    Mods,
    /// The update check setting, read.
    AutoCheck,
    /// The update check setting, written.
    SetAutoCheck,
}

impl Settings {
    /// Settings in `state`, as a fixture shows it.
    pub fn with(state: State) -> Settings {
        Settings::with_nexus(state, nexus::State::loaded(fixture_status()))
    }

    /// Settings in `state` with the Nexus key in `nexus`, as a fixture shows it.
    pub fn with_nexus(state: State, nexus: nexus::State) -> Settings {
        Settings {
            folders: Folders::shown(state, None),
            nexus,
            ..Settings::default()
        }
    }

    /// The page with `source` for its parts, read now: a fixture shows the same picture every time.
    #[must_use]
    pub fn with_parts(mut self, source: Arc<dyn Parts + Send + Sync>) -> Settings {
        self.parts = super::versions::PartsSource::new(source);
        self.channel = self.parts.read().ok().map(|report| report.channel);
        self
    }

    /// The page showing `tab`, as a fixture shows it.
    #[must_use]
    fn on(mut self, tab: Tab) -> Settings {
        self.tab = tab;
        self
    }

    fn load(&mut self, cx: &mut PageCx<'_>) {
        self.auto_check_asked = false;
        self.channel = self.parts.read().ok().map(|report| report.channel);
        // No settle, as in LOD settings: the first frame shows the waiting notice and the read lands a frame later,
        // instead of holding the UI thread for up to 200 ms.
        self.folders.read(cx);
    }

    /// Reads the mod list of the Instance, to learn whether TTW is installed as a Mod.
    fn read_ttw(&mut self, cx: &mut PageCx<'_>) {
        // The Instance is derived from the storage folder, so it is no editable field: the configuration holds it.
        let Some(instance) = self
            .folders
            .state
            .config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(str::to_owned)
        else {
            return;
        };
        if let Ok(id) = start(cx, &list_command(&instance)) {
            self.ttw_installed = None;
            self.pending.add(Job::Mods, id);
        }
    }

    /// Hands each finished job's answer to the part of the page that asked for it.
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::AutoCheck => {
                    match result.as_ref().map_err(Clone::clone).and_then(|out| {
                        parse_auto_check(&out.stdout).ok_or_else(|| auto_check_failure(out))
                    }) {
                        Ok(on) => {
                            self.auto_check = Some(on);
                            self.auto_check_failed = None;
                        }
                        Err(why) => self.auto_check_failed = Some((AUTO_CHECK_UNREAD, why)),
                    }
                }
                Job::SetAutoCheck => {
                    match result.as_ref().map_err(Clone::clone).and_then(|out| {
                        parse_auto_check(&out.stdout).ok_or_else(|| auto_check_failure(out))
                    }) {
                        Ok(on) => {
                            self.auto_check = Some(on);
                            self.auto_check_pending = None;
                            self.auto_check_failed = None;
                        }
                        Err(why) => {
                            self.auto_check_pending = None;
                            self.auto_check_failed = Some((AUTO_CHECK_NOT_SAVED, why));
                        }
                    }
                }
                Job::Mods => {
                    match result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|out| parse_list(&out.stdout).map_err(|_| failure_of(out)))
                    {
                        Ok((_, mods)) => {
                            self.ttw_installed = Some(mods.iter().any(|m| m.name == TTW_MOD));
                            self.ttw_failed = false;
                        }
                        Err(_) => self.ttw_failed = true,
                    }
                }
            }
        }
        if self.folders.step(cx, FOLDER_TAG, true).config_read {
            self.read_ttw(cx);
        }
        self.take_nexus_answers(cx);
    }

    /// Starts reading the key status, or the Save, Clear or Check that was asked for. The key of a save leaves the
    /// field here and lives only in the job. Answers with the job's id, when it started.
    fn start_nexus(&mut self, cx: &mut PageCx<'_>, op: Op) -> Option<JobId> {
        use raul_ui_service::nexus::NexusOp;
        let job = match op {
            Op::Idle => NexusOp::Status,
            Op::Clearing => NexusOp::Clear,
            Op::Checking => NexusOp::Check,
            Op::Saving => {
                let to_file = self
                    .nexus
                    .status
                    .ready()
                    .is_some_and(KeyStatus::saves_to_file);
                match raul_core::nexus::Secret::new(&self.nexus.draft.0) {
                    Ok(secret) => {
                        self.nexus.draft.take();
                        NexusOp::Save { secret, to_file }
                    }
                    Err(why) => {
                        self.nexus.failed = Some(why.to_string());
                        return None;
                    }
                }
            }
        };
        if let Ok(id) = cx.jobs.start_nexus(job) {
            self.nexus_pending.add(op, id);
            self.nexus.failed = None;
            if op == Op::Idle {
                self.nexus.status = Fetch::Loading;
            } else {
                self.nexus.op = op;
            }
            Some(id)
        } else {
            let why = msg::JOB_NOT_STARTED.what.to_owned();
            if op == Op::Idle {
                self.nexus.status = Fetch::Failed(why);
            } else {
                self.nexus.failed = Some(why);
            }
            None
        }
    }

    fn take_nexus_answers(&mut self, cx: &mut PageCx<'_>) {
        for (op, result) in self.nexus_pending.finished(cx.jobs) {
            let answer = result.and_then(|out| {
                if out.code == Some(0) {
                    nexus::parse(&out.stdout)
                } else {
                    Err(failure_of(&out))
                }
            });
            match answer {
                Ok(status) => {
                    if op != Op::Idle {
                        cx.shell.status = Some(nexus_text(op, &status));
                    }
                    cx.shell.nexus_key = Some(status.clone());
                    self.nexus.failed = None;
                    let set = status.key_set();
                    self.nexus.status = Fetch::Ready(status);
                    if op == Op::Clearing || !set {
                        self.nexus_replacing = false;
                    }
                    // A saved key is checked as soon as it is in (the demo does): the account shows without a
                    // second click.
                    // The account row says it is checking, so the status bar goes on saying the key was saved.
                    if op == Op::Saving {
                        self.nexus_replacing = false;
                        if set && let Some(id) = self.start_nexus(cx, Op::Checking) {
                            cx.jobs.quieten(id);
                        }
                    }
                }
                Err(why) if op == Op::Idle => self.nexus.status = Fetch::Failed(why),
                Err(why) => self.nexus.failed = Some(why),
            }
            if op != Op::Idle {
                self.nexus.op = Op::Idle;
            }
        }
    }

    /// Starts reading the update-check setting that `raul update auto` keeps.
    fn read_auto_check(&mut self, cx: &mut PageCx<'_>) {
        self.auto_check_asked = true;
        if let Ok(id) = start(cx, &update_auto_command(None)) {
            self.pending.add(Job::AutoCheck, id);
        }
    }

    /// Saves the update-check setting as the switch was set; the switch waits for the answer.
    fn set_auto_check(&mut self, cx: &mut PageCx<'_>, on: bool) {
        if self.pending.has(Job::SetAutoCheck) {
            return;
        }
        if let Ok(id) = start(cx, &update_auto_command(Some(on))) {
            self.auto_check_pending = Some(on);
            self.pending.add(Job::SetAutoCheck, id);
        }
    }

    /// What the page does before it draws: reads what is not read, takes in the answers that landed and builds the
    /// frame's snapshot.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        if self.visits.returned(ctx) && !self.folders.busy() {
            self.folders.forget();
            if !self.nexus.busy() && !self.nexus.status.is_pending() {
                self.nexus.status = Fetch::Idle;
            }
        }
        if self.folders.state.config == Fetch::Idle {
            self.load(cx);
        }
        self.take_answers(cx);
        // What the footer's status line says is a failure too, and can be copied there.
        cx.shell.status_error = matches!(self.folders.state.config, Fetch::Failed(_))
            .then_some(super::shared::UNREADABLE);
        if self.folders.state.config.ready().is_some() && !self.auto_check_asked {
            self.read_auto_check(cx);
        }
        if self.tab == Tab::General && self.nexus.status == Fetch::Idle {
            self.start_nexus(cx, Op::Idle);
        }
        self.frame = Some(self.snapshot(ctx));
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
    fn apply(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Tab(tab) => self.tab = tab,
                Act::Fold(group, open) => set_group_fold(ctx, FOLD_SCOPE, group.key(), open),
                Act::Folder(act) => self.folders.apply(cx, FOLDER_TAG, act),
                Act::OpenCache => {
                    if let Some(folder) = self.cache_folder() {
                        super::bug_report::open_folder(ctx, &folder);
                    }
                }
                Act::ShowTtw => {
                    // The Mods page opens with the Tale of Two Wastelands row selected.
                    cx.shell.task = Some(Task::OpenMod(TTW_MOD.to_owned()));
                    cx.shell.go_to = Some(View::Page(PageId::Mods));
                }
                Act::InstallTtw => cx.shell.go_to = Some(View::Flow(Flow::Ttw)),
                Act::ReadTtw => self.read_ttw(cx),
                Act::Nexus(act) => self.apply_nexus(ctx, cx, act),
                Act::Switch(toggle, on) => self.switch(ctx, cx, toggle, on),
                Act::RetryAutoCheck => {
                    self.auto_check_failed = None;
                    self.read_auto_check(cx);
                }
                Act::BugReport => self.bug.open(),
                Act::StartAgain => self.ask = Some(Ask::StartAgain),
                Act::Answer(answer) => {
                    let ask = self.ask.take();
                    if answer == super::parts::confirm::Answer::Ok {
                        match ask {
                            Some(Ask::RemoveKey) => {
                                self.start_nexus(cx, Op::Clearing);
                            }
                            Some(Ask::StartAgain) => {
                                cx.shell.restart_setup = true;
                                cx.shell.go_to = Some(View::Flow(Flow::Setup));
                            }
                            None => {}
                        }
                    }
                }
            }
        }
    }

    /// What was done in the Nexus row.
    fn apply_nexus(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, act: nexus_row::Act) {
        use nexus_row::Act as N;
        match act {
            N::Save => {
                if !self.nexus.draft.is_empty() && !self.nexus.busy() {
                    self.start_nexus(cx, Op::Saving);
                }
            }
            N::Replace(on) => {
                self.nexus_replacing = on;
                self.nexus.draft.0.clear();
            }
            N::Check => {
                self.start_nexus(cx, Op::Checking);
            }
            N::Remove => self.ask = Some(Ask::RemoveKey),
            N::GetKey => ctx.open_url(egui::OpenUrl::new_tab(NEXUS_KEY_PAGE)),
            N::Retry => self.nexus.status = Fetch::Idle,
        }
    }

    /// A switch was set.
    fn switch(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, toggle: Toggle, on: bool) {
        let mut display = theme::display(ctx);
        match toggle {
            Toggle::Motion => display.reduce_motion = on,
            Toggle::Contrast => display.high_contrast = on,
            Toggle::Larger => display.larger_text = on,
            Toggle::AutoCheck => return self.set_auto_check(cx, on),
        }
        // The shell saves the display in the state file after the frame.
        theme::apply(ctx, display);
    }

    /// The folder that keeps the archives the Toolbox downloaded, once the Instance is known.
    fn cache_folder(&self) -> Option<std::path::PathBuf> {
        self.folders
            .state
            .config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(super::shared::download_cache)
    }
}

/// The scope the groups of the page keep their folds under.
const FOLD_SCOPE: &str = "settings";

impl Page for Settings {
    fn view(&self) -> View {
        View::Page(PageId::Settings)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_SETTINGS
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

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Settings,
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
        self.page.apply(&ui.ctx().clone(), self.cx, acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::body(ui, &snap, &mut self.page.nexus.draft.0, &acts);
        self.page.frame = Some(snap);
        self.page.apply(&ui.ctx().clone(), self.cx, acts.take());
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::over(ui, &snap, &acts);
        self.page.frame = Some(snap);
        self.page.apply(&ui.ctx().clone(), self.cx, acts.take());
        self.page.bug.show(&ui.ctx().clone(), self.cx);
    }
}

/// `raul update auto` (read) or `raul update auto on|off` (write).
fn update_auto_command(value: Option<bool>) -> Command {
    match value {
        None => Command::read("update-auto", 2, &["update", "auto"]),
        Some(on) => Command::write(
            "update-auto",
            2,
            &["update", "auto", if on { "on" } else { "off" }],
        ),
    }
}

/// Why the update-check setting was not read or saved: what the command complained about, or, when it said
/// nothing, that its answer was not understood (never its exit code).
fn auto_check_failure(out: &Output) -> String {
    if out.stderr.trim().is_empty() {
        AUTO_CHECK_NOT_UNDERSTOOD.to_owned()
    } else {
        failure_of(out)
    }
}

/// The answer of `raul update auto`: `update check at start: on` or `off`.
fn parse_auto_check(stdout: &str) -> Option<bool> {
    match stdout.trim().rsplit_once(':').map(|(_, v)| v.trim()) {
        Some("on") => Some(true),
        Some("off") => Some(false),
        _ => None,
    }
}

/// What the engine channel row says under its title, for the channel the source reports.
fn channel_hint(channel: Option<Channel>) -> &'static str {
    match channel {
        Some(Channel::Rolling) => HINT_CHANNEL_ROLLING,
        Some(Channel::Stable) | None => HINT_CHANNEL_STABLE,
    }
}

/// Whether the group `group` is open: all are until folded.
fn is_open(ctx: &egui::Context, group: Group) -> bool {
    group_fold(ctx, FOLD_SCOPE, group.key()).unwrap_or(true)
}

/// The footer line after a Save, Clear or Check, or after the status was read. A check that Nexus refused, or one
/// that could not reach it, is not a success: it says so in the words of the demo.
fn nexus_text(op: Op, status: &KeyStatus) -> String {
    match op {
        Op::Saving => NEXUS_SAVED.to_owned(),
        Op::Clearing => NEXUS_CLEARED.to_owned(),
        Op::Checking => match (status.check.as_deref(), status.is_premium) {
            (Some("refused"), _) => NEXUS_REFUSED_TOAST.to_owned(),
            (Some("offline"), _) => NEXUS_OFFLINE_TOAST.to_owned(),
            (_, Some(true)) => NEXUS_CHECKED_PREMIUM.to_owned(),
            (_, Some(false)) => NEXUS_CHECKED_FREE.to_owned(),
            _ => NEXUS_CHECKED_FOR
                .replace("{name}", status.user_name.as_deref().unwrap_or("this key")),
        },
        Op::Idle => String::new(),
    }
}

/// The key section of the fixtures: a keyring, and no key yet.
fn fixture_status() -> KeyStatus {
    KeyStatus {
        source: None,
        keyring_available: true,
        env_set: false,
        problem: None,
        user_name: None,
        is_premium: None,
        checked_at: None,
        check: None,
    }
}

/// The configuration the demo shows in Settings: its own Windows paths and storage folder.
fn demo_config() -> Config {
    Config::with(
        "C:\\Users\\Player\\AppData\\Roaming\\raul\\config.toml",
        &[
            (
                Key::NewVegas,
                "D:\\SteamLibrary\\steamapps\\common\\Fallout New Vegas",
            ),
            (Key::Fallout3, "C:\\GOG Games\\Fallout 3 GOTY"),
            (Key::StorageRoot, "E:\\RaulsToolbox"),
            (Key::Instance, "E:\\RaulsToolbox\\instance"),
        ],
    )
}

/// The configuration of a player who set the game and the storage, and no Fallout 3.
fn partial_config() -> Config {
    Config::with(
        "/users/player/.config/raul/config.toml",
        &[
            (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    )
}

/// A page showing `config` with Tale of Two Wastelands installed and `free` bytes where the storage is.
fn shown(config: Config, free: Option<u64>) -> Settings {
    Settings {
        folders: Folders::with(config, free),
        nexus: nexus::State::loaded(fixture_status()),
        ttw_installed: Some(true),
        ..Settings::default()
    }
}

/// The Settings fixtures: the states the demo's pictures show, with the Nexus rows of each configuration.
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<Fixture> {
    let full = Config::with(
        "/users/player/.config/raul/config.toml",
        &[
            (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
            (Key::Fallout3, "/games/steamapps/common/Fallout 3 goty"),
            (Key::TtwPackage, "/users/player/Downloads/ttw-installer.mpi"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    );
    let mut refused = State::loaded(partial_config());
    if let Some(f) = refused.field_mut(Key::NewVegas) {
        *f = Field::typed(
            Key::NewVegas,
            Some("/games/steamapps/common/Fallout New Vegas"),
            "/users/player/Downloads",
            Save::Refused(
                "/users/player/Downloads is not a Fallout: New Vegas folder: no FalloutNV.exe in it".into(),
            ),
        );
    }
    let mut saving = State::loaded(partial_config());
    if let Some(f) = saving.field_mut(Key::Fallout3) {
        *f = Field::typed(
            Key::Fallout3,
            None,
            "/games/steamapps/common/Fallout 3 goty",
            Save::Saving,
        );
    }
    let deep = "/mnt/second-drive/a/very/deeply/nested/library/folder/that/keeps/going/and/going/steamapps/common/Fallout New Vegas";
    let long = Config::with(
        "/users/player-with-a-long-name/.config/raul/config.toml",
        &[
            (Key::NewVegas, deep),
            (Key::Fallout3, deep),
            (Key::TtwPackage, deep),
            (Key::StorageRoot, deep),
            (Key::Instance, deep),
        ],
    );
    let more = || shown(demo_config(), Some(142_000_000_000)).on(Tab::More);
    vec![
        Fixture::new(
            "loading",
            Settings::with(State {
                config: Fetch::Loading,
                fields: Vec::new(),
            }),
        ),
        Fixture::new(
            "empty",
            Settings::with(State::loaded(Config::with(
                "/users/player/.config/raul/config.toml",
                &[],
            ))),
        ),
        Fixture::new("partial", Settings::with(State::loaded(partial_config()))),
        Fixture::new("full", Settings::with(State::loaded(full.clone()))),
        Fixture::new("ttw-added", {
            let mut page = Settings::with(State::loaded(full));
            page.ttw_installed = Some(true);
            page
        }),
        Fixture::new("saving", Settings::with(saving)),
        Fixture::new("refused", Settings::with(refused)),
        Fixture::new(
            "error",
            Settings::with(State {
                config: Fetch::Failed(
                    "the configuration file has schema_version 2; this raul reads 1".into(),
                ),
                fields: Vec::new(),
            }),
        ),
        Fixture::new("long-text", Settings::with(State::loaded(long))),
        Fixture::new("default", shown(demo_config(), Some(142_000_000_000))),
        Fixture::new("storage-low", shown(demo_config(), Some(11_000_000_000))),
        Fixture::new("high-contrast", {
            let mut page = more();
            page.auto_check = Some(true);
            page
        }),
        Fixture::new("engine-channel", {
            let mut page = more();
            page.auto_check = Some(true);
            page.with_parts(Arc::new(FakeParts::demo()))
        }),
        Fixture::new("bug-report", {
            let mut page = more();
            page.bug.open();
            page
        }),
    ]
    .into_iter()
    .chain(nexus_fixtures())
    .collect()
}

/// The states of the Nexus row: unchecked, checked (premium and free), from the environment, no keyring, a
/// refused key and a check that runs. None shows a key.
fn nexus_fixtures() -> Vec<Fixture> {
    let kept = |source, user: Option<&str>, premium| KeyStatus {
        source: Some(source),
        user_name: user.map(str::to_owned),
        is_premium: premium,
        checked_at: user.map(|_| 1_795_788_180),
        ..fixture_status()
    };
    let page = |name, nexus: nexus::State| {
        Fixture::new(
            name,
            Settings::with_nexus(State::loaded(partial_config()), nexus),
        )
    };
    let with = |status: KeyStatus| nexus::State::loaded(status);
    vec![
        page("nexus-unchecked", with(kept(Source::Keyring, None, None))),
        page(
            "nexus-premium",
            with(kept(Source::Keyring, Some("Courier6"), Some(true))),
        ),
        page(
            "nexus-free",
            with(kept(Source::File, Some("Courier6"), Some(false))),
        ),
        page(
            "nexus-environment",
            with(KeyStatus {
                env_set: true,
                ..kept(Source::Env, None, None)
            }),
        ),
        page(
            "nexus-no-keyring",
            with(KeyStatus {
                keyring_available: false,
                ..fixture_status()
            }),
        ),
        page(
            "nexus-refused",
            nexus::State {
                failed: Some("Nexus does not accept this API key".into()),
                ..with(kept(Source::Keyring, Some("Courier6"), Some(true)))
            },
        ),
        page(
            "nexus-checking",
            nexus::State {
                op: Op::Checking,
                ..with(kept(Source::Keyring, None, None))
            },
        ),
        page(
            "nexus-unreadable",
            with(KeyStatus {
                problem: Some(
                    "NEXUS_API_KEY: the key holds a character a Nexus key does not".into(),
                ),
                ..fixture_status()
            }),
        ),
    ]
}
