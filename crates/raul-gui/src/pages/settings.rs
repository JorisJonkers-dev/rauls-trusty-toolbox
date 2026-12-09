// SPDX-License-Identifier: GPL-3.0-only
//! Settings: the paths the Toolbox uses, and nothing else (UI-RULES P3, P5, T6).
//!
//! Each path saves when its field is left, through `raul config set` (or `unset` when it is emptied). A refused
//! path is not written and says why. The page also reopens the setup wizard and shows the About and notices.
//!
//! The helpers at the end of this file start a [`Command`] through the jobs and read its answer. Home, Versions
//! and the setup wizard use them too, since all four pages read and write the same configuration.

use super::home::Mark;
use super::{Fixture, Page, PageCx};
use crate::catalogue::{self as msg, ErrorText};
use crate::icons::Icon;
use crate::jobs::Jobs;
use crate::picker::{Ask, Reply};
use crate::shell;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::job::{JobError, JobId};
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::mods::{list_command, parse_list};
use raul_ui_model::pages::nexus::{self, KeyStatus, Op, Source};
use raul_ui_model::pages::settings::{Answer, Command, Config, Fetch, Field, Key, Save, State};
use raul_ui_model::pages::setup::{detect_command, parse_detect};
use raul_ui_model::pages::ttw;
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;
use raul_ui_service::parts::{Channel, FakeParts, Parts};
use raul_ui_service::registry;
use std::sync::Arc;

crate::texts!(TEXTS {
    STATE_SAVES = "Changes save as you go";
    STATE_READING = "Reading the settings";
    STATE_UNREADABLE = "The settings could not be read";
    STATE_SAVING = "Saving";
    FIND = "Find";
    BROWSE = "Browse…";
    NO_DIALOG = "No file dialog can open here. Type the path in the field instead.";
    LABEL_TTW_MOD = "Tale of Two Wastelands";
    SHOW_IN_MODS = "Show in Installed";
    INSTALL_TTW = "Install…";
    MARK_INSTALLED = "Installed";
    MARK_NOT_INSTALLED = "Not installed";
    NOT_FOUND = "No {game} folder found.";
    SECTION_GAMES = "Game installations";
    SECTION_STORAGE = "Toolbox storage";
    SECTION_NEXUS = "Nexus Mods";
    SECTION_UPDATES = "Updates";
    SECTION_ADVANCED = "Advanced";
    LABEL_AUTO_CHECK = "Check for updates when System opens";
    HINT_AUTO_CHECK = "At most once every 5 minutes.";
    LABEL_ENGINE_CHANNEL = "Engine channel";
    HINT_CHANNEL_STABLE = "Stable: only engines this Toolbox has tested.";
    HINT_CHANNEL_ROLLING = "Rolling: the newest engine, dev and preview builds included. Not yet tested with this Toolbox.";
    CHANNEL_STABLE = "Stable";
    CHANNEL_ROLLING = "Rolling";
    BUG_REPORT = "Bug report";
    BUG_REPORT_NOTE = "One zip with versions, system and logs. Nothing is sent.";
    BUG_REPORT_BUTTON = "Make a bug report…";
    SECTION_APPEARANCE = "Appearance";
    LABEL_HIGH_CONTRAST = "High contrast";
    HINT_HIGH_CONTRAST = "Black background, outlines on every block.";
    LABEL_LARGER_TEXT = "Larger text";
    LABEL_REDUCE_MOTION = "Reduce motion";
    HINT_REDUCE_MOTION = "Spinners pulse, bars stay still.";
    LABEL_NEW_VEGAS = "Fallout: New Vegas";
    LABEL_FALLOUT3 = "Fallout 3";
    LABEL_TTW_PACKAGE = "TTW installer";
    LABEL_STORAGE = "Storage folder";
    LABEL_DOWNLOAD_CACHE = "Download cache";
    OPEN_FOLDER = "Open folder";
    LABEL_INSTANCE = "Instance";
    HINT_REQUIRED = "Required";
    HINT_FALLOUT3 = "For TTW";
    HINT_TTW_PACKAGE = "The package you downloaded";
    HINT_STORAGE = "Mods, LOD and backups live here";
    HINT_INSTANCE = "Inside the storage folder";
    SAVED_NEW_VEGAS = "New Vegas folder saved.";
    SAVED_FALLOUT3 = "Fallout 3 folder saved.";
    SAVED_TTW_PACKAGE = "TTW installer saved.";
    SAVED_STORAGE = "Storage folder saved.";
    CLEARED_NEW_VEGAS = "New Vegas folder cleared.";
    CLEARED_FALLOUT3 = "Fallout 3 folder cleared.";
    CLEARED_TTW_PACKAGE = "TTW installer cleared.";
    CLEARED_STORAGE = "Storage folder cleared.";
    EXITED_WITH = "raul exited with code {code}";
    STOPPED = "raul was stopped";
    MARK_FOUND = "Found";
    MARK_NOT_SET = "Not set";
    MARK_SAVING = "Saving";
    MARK_NOT_SAVED = "Not saved";
    RUN_SETUP = "Start setup again…";
    RUN_SETUP_NOTE = "Forgets every choice and profile change, then runs setup from the start.";
    RUN_SETUP_TITLE = "Start setup again?";
    RUN_SETUP_BODY = "Raul’s Toolbox forgets every choice, profile change and test result, then runs setup from the start. Your game folder is not touched.";
    RUN_SETUP_ACTION = "Start setup again";
    OPEN_ABOUT = "About and notices";
    ABOUT_NOTE = "What the Toolbox is, and every bundled asset with its licence.";
    RETRY = "Try again";
    LABEL_NEXUS_KEY = "Nexus key";
    HINT_NEXUS_KEY = "Checks your account. Premium downloads automatically. Without it you download manually.";
    NEXUS_KEY_HINT_TEXT = "Paste your key";
    NEXUS_GET_KEY = "Get your key";
    NEXUS_REPLACE = "Replace";
    NEXUS_REMOVE = "Remove…";
    NEXUS_MASK = "••••••••••••••••";
    NEXUS_MASK_NAME = "A key is saved. It is never shown.";
    NEXUS_OUTSIDE = "Set outside the Toolbox";
    NEXUS_SAVING_SHORT = "Saving…";
    NEXUS_CLEARING_SHORT = "Removing…";
    NEXUS_CHECKING_SHORT = "Checking…";
    NEXUS_NOT_CHECKED_SHORT = "Not checked";
    NEXUS_PREMIUM = "Premium";
    NEXUS_FREE = "Free";
    NEXUS_KEY_SAVED = "Key saved";
    NEXUS_BY_HAND = "By hand";
    NEXUS_NOT_KNOWN = "Not known yet";
    NEXUS_ENV_HINT = "Change it where it is set";
    NEXUS_NO_KEYRING_HINT = "This computer has no keyring";
    NEXUS_DOWNLOADS_PREMIUM = "The Toolbox downloads the files of a collection for you.";
    NEXUS_AUTOMATIC = "Automatic";
    NEXUS_DOWNLOADS_HAND = "Free accounts download manually. The Toolbox picks the file up.";
    NEXUS_REMOVE_TITLE = "Remove the Nexus key?";
    NEXUS_REMOVE_BODY = "The Toolbox forgets the key. Files you downloaded stay.";
    NEXUS_REMOVE_ACTION = "Remove key";
    LABEL_NEXUS_ACCOUNT = "Account";
    LABEL_NEXUS_DOWNLOADS = "Downloads";
    CANCEL = "Cancel";
    NEXUS_KEY_SAVED_HINT_TEXT = "A key is saved; paste a new one to replace it";
    NEXUS_SAVE = "Save";
    NEXUS_SAVE_FILE = "Save in a file";
    NEXUS_CLEAR = "Clear";
    NEXUS_CHECK = "Check";
    NEXUS_READING = "Reading the key status";
    NEXUS_SAVING = "Saving the key";
    NEXUS_CLEARING = "Removing the key";
    NEXUS_CHECKING = "Asking Nexus Mods";
    NEXUS_NO_KEY = "No key saved";
    NEXUS_IN_KEYRING = "Your system keyring";
    NEXUS_IN_FILE = "A private file only you can read";
    NEXUS_FROM_ENV = "The NEXUS_API_KEY setting of this computer";
    NEXUS_ENV_FIRST = "NEXUS_API_KEY is set, and it is used instead of a saved key. Unset it where you set it to use the saved key.";
    NEXUS_NO_KEYRING = "No system keyring is available here, so Save keeps the key in a file in the settings folder that only you can read. You can also set the NEXUS_API_KEY environment variable before you start the Toolbox.";
    LABEL_NEXUS_KEPT = "Kept in";
    LABEL_NEXUS_USER = "Account";
    LABEL_NEXUS_PREMIUM = "Premium";
    LABEL_NEXUS_CHECKED = "Last checked";
    HINT_NEXUS_KEPT = "Where it is kept";
    HINT_NEXUS_USER = "The name Nexus Mods gave it";
    HINT_NEXUS_PREMIUM = "Premium accounts can download from here";
    HINT_NEXUS_CHECKED = "Press Check to ask again";
    NEXUS_NOT_CHECKED = "Not checked yet";
    NEXUS_YES = "Yes";
    NEXUS_NO = "No";
    NEXUS_NO_PREMIUM_NOTE = "Without premium, Nexus Mods files are downloaded manually.";
    NEXUS_SAVED = "Nexus Mods API key saved.";
    NEXUS_CLEARED = "Nexus Mods API key removed.";
    NEXUS_CHECKED_FOR = "Nexus Mods API key checked for {name}.";
    NEXUS_UNREADABLE = "Nexus Mods API key: {problem}";
    NEXUS_CHECKED_PREMIUM = "Key checked: Premium account";
    NEXUS_CHECKED_FREE = "Key checked: Free account";
    NEXUS_REFUSED_TOAST = "Nexus refused this key";
    NEXUS_OFFLINE_TOAST = "Could not reach Nexus. The key is kept.";
    NEXUS_REFUSED_ROW = "Nexus refused this key. Replace it, or remove it.";
    NEXUS_OFFLINE_ROW = "No connection to Nexus. The key is kept.";
    MARK_LOOKING = "Looking…";
    MARK_SPACE_READING = "Checking…";
    MARK_SPACE_UNKNOWN = "Free space unknown";
    MARK_TTW_READING = "Reading…";
    MARK_TTW_UNKNOWN = "Unknown";
    TTW_READ_AGAIN = "Read again";
    CHANNEL_READ_ONLY = "The Toolbox cannot change it yet.";
    AUTO_CHECK_NOT_UNDERSTOOD = "The answer about this setting could not be understood.";
});

crate::errors!(ERRORS {
    UNREADABLE = (
        "The settings could not be read",
        "Nothing changed. The line below says why."
    );
    NOT_SAVED = (
        "That path was not saved",
        "Nothing changed. The line below says why."
    );
    WAITING = (
        "This build cannot run that command from the window yet",
        "Nothing changed."
    );
    NEXUS_FAILED = (
        "The key was not changed",
        "Nothing changed. The line below says why."
    );
    NEXUS_UNREAD = (
        "The key status could not be read",
        "Nothing changed. The line below says why."
    );
    AUTO_CHECK_UNREAD = (
        "The update check setting could not be read",
        "Nothing changed. The line below says why."
    );
    AUTO_CHECK_NOT_SAVED = (
        "The update check setting was not saved",
        "Nothing changed. The line below says why."
    );
});

/// The id of the dialog that asks whether to remove the Nexus key.
pub(super) const NEXUS_REMOVE_DIALOG: &str = "settings-nexus-remove";
/// The confirmation of Start setup again (Advanced).
const RUN_SETUP_DIALOG: &str = "settings-run-setup";
/// The page of Nexus Mods where a person makes an API key.
const NEXUS_KEY_PAGE: &str = "https://www.nexusmods.com/users/myaccount?tab=api";

/// The Settings page.
#[derive(Debug, Default)]
pub struct Settings {
    /// Its toolkit-free state.
    pub state: State,
    /// The Nexus API key section: its status, what is typed and what runs.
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
    /// The free bytes where the Toolbox storage is; `None` until read.
    storage_free: Option<u64>,
    /// The storage folder the free space was asked for, so one read runs per folder.
    space_asked: Option<String>,
    /// Whether the update check runs when System opens; `None` until read.
    auto_check: Option<bool>,
    /// Whether the update check was asked for since the configuration was read, so it is asked once.
    auto_check_asked: bool,
    /// The update-check value the write on its way will leave, shown until the answer comes.
    auto_check_pending: Option<bool>,
    /// Why the update-check setting could not be read or written, with the headline for it.
    auto_check_failed: Option<(ErrorText, String)>,
    /// Why the free space of the storage folder could not be read, until it is read again.
    space_failed: Option<String>,
    /// The bug report dialog: its choices and what it is doing.
    bug: super::bug_report::BugReport,
    /// The parts the engine channel is read from; the page reads them when it loads.
    parts: super::versions::PartsSource,
    /// The channel the engine updates follow; `None` when the parts cannot be read.
    channel: Option<Channel>,
    /// The sections a fixture shows open; a person's own folds replace them.
    open_sections: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    List,
    Save(Key),
    Find(Key),
    /// The mod list, to know whether TTW is installed as a Mod.
    Mods,
    /// The free space of the storage folder.
    Space,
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

    /// Settings in `state` with the Nexus key section in `nexus`, as a fixture shows it.
    pub fn with_nexus(state: State, nexus: nexus::State) -> Settings {
        Settings {
            state,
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

    fn load(&mut self, cx: &mut PageCx<'_>) {
        self.auto_check_asked = false;
        self.channel = self.parts.read().ok().map(|report| report.channel);
        // No settle, as in LOD settings: the first frame shows the waiting card and the read lands a frame later,
        // instead of holding the UI thread for up to 200 ms.
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::List, id);
                self.state.config = Fetch::Loading;
            }
            Err(e) => self.state.config = Fetch::Failed(e.what.to_owned()),
        }
    }

    fn save(&mut self, cx: &mut PageCx<'_>, key: Key) {
        let Some(field) = self.state.field_mut(key) else {
            return;
        };
        match start(cx, &field.command()) {
            Ok(id) => {
                field.save = Save::Saving;
                self.pending.add(Job::Save(key), id);
            }
            Err(e) => field.save = Save::Failed(e.what.to_owned()),
        }
    }

    /// Runs the detection the setup wizard uses and, when it finds the game, fills and saves the field.
    fn find(&mut self, cx: &mut PageCx<'_>, key: Key) {
        match start(cx, &detect_command()) {
            Ok(id) => self.pending.add(Job::Find(key), id),
            Err(e) => {
                if let Some(f) = self.state.field_mut(key) {
                    f.save = Save::Failed(e.what.to_owned());
                }
            }
        }
    }

    /// Hands each finished job's answer to the part of the page that asked for it.
    #[allow(clippy::too_many_lines)]
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        let mut found = Vec::new();
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Find(key) => {
                    let game = if key == Key::Fallout3 {
                        "fallout3"
                    } else {
                        "new-vegas"
                    };
                    let answer = match &result {
                        Ok(out) => parse_detect(&out.stdout, game).map_err(|_| failure_of(out)),
                        Err(why) => Err(why.clone()),
                    };
                    match answer {
                        Ok(Some(path)) => found.push((key, path)),
                        Ok(None) => {
                            cx.shell.status = Some(NOT_FOUND.replace("{game}", label_of(key)));
                        }
                        Err(why) => {
                            if let Some(f) = self.state.field_mut(key) {
                                f.save = Save::Failed(why);
                            }
                        }
                    }
                }
                Job::Space => {
                    match result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|out| ttw::free_bytes_of(&out.stdout))
                    {
                        Ok(bytes) => {
                            self.storage_free = Some(bytes);
                            self.space_failed = None;
                        }
                        Err(why) => {
                            self.storage_free = None;
                            self.space_failed = Some(why);
                        }
                    }
                }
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
                Job::List => {
                    if let Ok(config) = read_config(&result)
                        && let Some(instance) = config.get(Key::Instance)
                        && let Ok(id) = start(cx, &list_command(instance))
                    {
                        self.ttw_installed = None;
                        self.pending.add(Job::Mods, id);
                    }
                    self.state = match read_config(&result) {
                        Ok(config) => State::loaded(config),
                        Err(why) => State {
                            config: Fetch::Failed(why),
                            fields: Vec::new(),
                        },
                    };
                }
                Job::Save(key) => match config_answer(&result) {
                    Ok(answer) => {
                        if key == Key::StorageRoot {
                            self.space_asked = None;
                            self.storage_free = None;
                        }
                        self.state.saved(key, &answer);
                        if let Answer::Entries(c) = &answer {
                            cx.shell.status =
                                Some(saved_text(key, c.get(key).is_some()).to_owned());
                        }
                    }
                    Err(why) => {
                        if let Some(f) = self.state.field_mut(key) {
                            f.save = Save::Failed(why);
                        }
                    }
                },
            }
        }
        for (key, path) in found {
            if let Some(f) = self.state.field_mut(key)
                && f.save != Save::Saving
            {
                f.draft = path;
                if f.changed() {
                    self.save(cx, key);
                }
            }
        }
        self.take_nexus_answers(cx);
        if let Some(config) = self.state.config.ready() {
            share_config(cx, config);
        }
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
                    // A saved key is checked as soon as it is in (the demo does): the account shows without a
                    // second click.
                    // The account row says it is checking, so the status bar goes on saying the key was saved.
                    if op == Op::Saving
                        && set
                        && let Some(id) = self.start_nexus(cx, Op::Checking)
                    {
                        cx.jobs.quieten(id);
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
}

impl Page for Settings {
    fn view(&self) -> View {
        View::Page(PageId::Settings)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_SETTINGS
    }

    fn state_line(&self) -> String {
        match &self.state.config {
            Fetch::Idle | Fetch::Loading => STATE_READING,
            Fetch::Failed(_) => STATE_UNREADABLE,
            Fetch::Ready(_) if self.state.saving() => STATE_SAVING,
            Fetch::Ready(_) => STATE_SAVES,
        }
        .to_owned()
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.visits.returned(ui.ctx()) && !self.state.saving() && !self.state.config.is_pending()
        {
            self.state.config = Fetch::Idle;
            if !self.nexus.busy() && !self.nexus.status.is_pending() {
                self.nexus.status = Fetch::Idle;
            }
        }
        if self.state.config == Fetch::Idle {
            self.load(cx);
        }
        self.take_answers(cx);
        let t = *cx.tokens;
        // What the footer's status line says is a failure too, and can be copied there.
        if let Fetch::Failed(_) = &self.state.config {
            cx.shell.status_error = Some(UNREADABLE);
        } else {
            cx.shell.status_error = None;
        }
        match &self.state.config {
            Fetch::Idle | Fetch::Loading => {
                waiting(ui, &t, STATE_READING, &Command::config_list());
            }
            Fetch::Failed(why) => {
                error_block(ui, &t, &UNREADABLE, Some(why));
                if crate::widgets::button(ui, crate::widgets::ButtonKind::Ghost, RETRY).clicked() {
                    self.state.config = Fetch::Idle;
                }
            }
            Fetch::Ready(_) => self.form(ui, cx),
        }
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Settings {
    /// Opens the system dialog for the path of `key`: a folder, or the installer file.
    fn browse(&mut self, cx: &mut PageCx<'_>, key: Key) {
        let start = self
            .state
            .field(key)
            .map(|f| f.draft.trim().to_owned())
            .filter(|d| !d.is_empty())
            .map(std::path::PathBuf::from)
            .and_then(|p| {
                if p.is_dir() {
                    Some(p)
                } else {
                    p.parent().map(std::path::Path::to_path_buf)
                }
            });
        let ask = if key == Key::TtwPackage {
            Ask::file(label_of(key), &["7z", "zip", "rar", "mpi", "ttw"], start)
        } else {
            Ask::folder(label_of(key), start)
        };
        cx.shell
            .picker
            .ask(&format!("settings.{}", key.name()), ask, cx.repaint.clone());
    }

    /// Saves the path a dialog gave, as if it had been typed; Cancel changes nothing.
    fn take_picked(&mut self, cx: &mut PageCx<'_>) {
        for key in [
            Key::NewVegas,
            Key::Fallout3,
            Key::TtwPackage,
            Key::StorageRoot,
        ] {
            match cx.shell.picker.take(&format!("settings.{}", key.name())) {
                Some(Reply::Chosen(path)) => {
                    if let Some(f) = self.state.field_mut(key) {
                        f.draft = path.to_string_lossy().into_owned();
                        f.save = Save::Idle;
                        self.save(cx, key);
                    }
                }
                // The path fields stay on the page: say so, and the field is where to type.
                Some(Reply::Unavailable) => cx.shell.status = Some(NO_DIALOG.to_owned()),
                Some(Reply::Cancelled) | None => {}
            }
        }
    }

    /// What a refused or failed save says, in a block under the card of its row (a row's card holds rows only).
    fn path_errors(&mut self, ui: &mut egui::Ui, keys: &[Key]) {
        let t = theme::display(ui.ctx()).tokens();
        for key in keys {
            if let Some(f) = self.state.field_mut(*key)
                && let Save::Refused(why) | Save::Failed(why) = &f.save
            {
                error_block(ui, &t, &NOT_SAVED, Some(why));
            }
        }
    }

    /// The demo's Tale of Two Wastelands row in Game installations: TTW is a Mod (a link to it), it is not
    /// installed (the Install button starts the TTW flow), or the mod list could not be read (unknown, read again).
    fn ttw_row(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let reading = self.pending.has(Job::Mods);
        match self.ttw_installed {
            Some(true) => ttw_mod_row(ui, cx),
            // Not installed, or not read yet: both offer the install, as before.
            Some(false) | None if !self.ttw_failed && !reading => {
                let mut install = false;
                Row {
                    title: LABEL_TTW_MOD,
                    sub: None,
                    selected: false,
                }
                .show(ui, |ui| {
                    let t = theme::display(ui.ctx()).tokens();
                    status_cell(ui, &t, Mark::Unset, MARK_NOT_INSTALLED);
                    install = widgets::small_button(ui, ButtonKind::Ghost, INSTALL_TTW).clicked();
                });
                if install {
                    cx.shell.go_to = Some(View::Flow(Flow::Ttw));
                }
            }
            Some(false) | None => {
                let mut again = false;
                Row {
                    title: LABEL_TTW_MOD,
                    sub: None,
                    selected: false,
                }
                .show(ui, |ui| {
                    let t = theme::display(ui.ctx()).tokens();
                    if reading {
                        status_cell(ui, &t, Mark::Working, MARK_TTW_READING);
                    } else {
                        status_cell(ui, &t, Mark::Warning, MARK_TTW_UNKNOWN);
                        again =
                            widgets::small_button(ui, ButtonKind::Ghost, TTW_READ_AGAIN).clicked();
                    }
                });
                if again {
                    self.read_ttw(cx);
                }
            }
        }
    }

    /// Reads the mod list of the Instance again, to learn whether TTW is installed as a Mod.
    fn read_ttw(&mut self, cx: &mut PageCx<'_>) {
        // The Instance is derived from the storage folder, so it is no editable field: the configuration holds it.
        let Some(instance) = self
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

    #[allow(clippy::too_many_lines)]
    fn form(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let mut leave = None;
        let mut find = None;
        let mut browse = None;
        let mut retry_space = false;
        let mut no_dialog = false;
        let dialog = cx.shell.picker.available();
        self.take_picked(cx);
        seed_folds(ui.ctx(), self.open_sections);
        self.read_space(cx);
        if !self.auto_check_asked {
            self.read_auto_check(cx);
        }
        section(ui, "games", SECTION_GAMES, |ui| {
            for key in [Key::NewVegas, Key::Fallout3] {
                if let Some(f) = self.state.field_mut(key) {
                    let act = path_row(
                        ui,
                        f,
                        &PathRow {
                            label: label_of(key),
                            hint: hint_of(key),
                            required: required(key),
                            find: if self.pending.has(Job::Find(key)) {
                                Finding::Running
                            } else {
                                Finding::Can
                            },
                            free: Free::Idle,
                            retry: false,
                        },
                        dialog,
                    );
                    if act.leave {
                        leave = Some(key);
                    }
                    if act.find {
                        find = Some(key);
                    }
                    if act.browse == Browse::Open {
                        browse = Some(key);
                    }
                    if act.retry {
                        retry_space = true;
                    }
                    if act.browse == Browse::NoDialog {
                        no_dialog = true;
                    }
                }
            }
            self.ttw_row(ui, cx);
        });
        self.path_errors(ui, &[Key::NewVegas, Key::Fallout3]);
        let free = self.free_state();
        let cache = self
            .state
            .config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(download_cache);
        section(ui, "storage", SECTION_STORAGE, |ui| {
            if let Some(f) = self.state.field_mut(Key::StorageRoot) {
                let act = path_row(
                    ui,
                    f,
                    &PathRow {
                        label: LABEL_STORAGE,
                        hint: HINT_STORAGE,
                        required: true,
                        find: Finding::No,
                        free,
                        retry: true,
                    },
                    dialog,
                );
                if act.leave {
                    leave = Some(Key::StorageRoot);
                }
                if act.browse == Browse::Open {
                    browse = Some(Key::StorageRoot);
                }
                if act.retry {
                    retry_space = true;
                }
                if act.browse == Browse::NoDialog {
                    no_dialog = true;
                }
            }
            download_cache_row(ui, cache.as_deref());
        });
        self.path_errors(ui, &[Key::StorageRoot]);
        if let Some(key) = browse {
            self.browse(cx, key);
        }
        if let Some(key) = leave {
            self.save(cx, key);
        }
        if let Some(key) = find {
            self.find(cx, key);
        }
        if retry_space {
            self.space_asked = None;
            self.read_space(cx);
        }
        if no_dialog {
            cx.shell.status = Some(NO_DIALOG.to_owned());
        }
        self.nexus_section(ui, cx);
        section(ui, "appearance", SECTION_APPEARANCE, |ui| {
            let before = theme::display(ui.ctx());
            let mut now = before;
            switch_row(
                ui,
                LABEL_REDUCE_MOTION,
                HINT_REDUCE_MOTION,
                &mut now.reduce_motion,
            );
            switch_row(
                ui,
                LABEL_HIGH_CONTRAST,
                HINT_HIGH_CONTRAST,
                &mut now.high_contrast,
            );
            switch_row(ui, LABEL_LARGER_TEXT, "", &mut now.larger_text);
            // The shell saves the display in the state file after the frame.
            if now != before {
                theme::apply(ui.ctx(), now);
            }
        });
        self.updates_section(ui, cx);
        section(ui, "advanced", SECTION_ADVANCED, |ui| {
            let mut report = false;
            Row {
                title: BUG_REPORT,
                sub: Some(BUG_REPORT_NOTE),
                selected: false,
            }
            .show_named_sub(ui, |ui| {
                report = widgets::small_button_icon(
                    ui,
                    ButtonKind::Ghost,
                    Some(Icon::Archive),
                    BUG_REPORT_BUTTON,
                )
                .clicked();
            });
            if report {
                self.bug.open();
            }
            // The confirmation of Start setup again: setup starts over only when it is confirmed.
            if cx.dialogs.take_answer(RUN_SETUP_DIALOG) == Some(crate::dialog::Answer::Confirmed) {
                cx.shell.restart_setup = true;
                cx.shell.go_to = Some(View::Flow(Flow::Setup));
            }
            let mut go = false;
            Row {
                title: RUN_SETUP,
                sub: Some(RUN_SETUP_NOTE),
                selected: false,
            }
            .show_named_sub(ui, |ui| {
                go = widgets::small_button_icon(
                    ui,
                    ButtonKind::GhostDanger,
                    Some(Icon::Refresh),
                    RUN_SETUP,
                )
                .clicked();
            });
            if go {
                cx.dialogs.open(crate::dialog::Dialog {
                    danger: true,
                    ..crate::dialog::Dialog::confirm(
                        RUN_SETUP_DIALOG,
                        RUN_SETUP_TITLE,
                        RUN_SETUP_BODY,
                        RUN_SETUP_ACTION,
                    )
                });
            }
            let mut open = false;
            Row {
                title: OPEN_ABOUT,
                sub: Some(ABOUT_NOTE),
                selected: false,
            }
            .show_named_sub(ui, |ui| {
                open =
                    widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Info), OPEN_ABOUT)
                        .clicked();
            });
            if open {
                cx.dialogs.open(shell::about());
            }
        });
        self.bug.show(ui.ctx(), cx);
    }

    /// The Updates card: whether the check runs when System opens, and the channel the engine updates follow.
    fn updates_section(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        section(ui, "updates", SECTION_UPDATES, |ui| {
            let t = theme::display(ui.ctx()).tokens();
            // The value the write on its way will leave is shown until the answer comes (B35: the switch does not
            // flip back silently).
            let shown = self.auto_check_pending.or(self.auto_check);
            let mut on = shown.unwrap_or(false);
            Row {
                title: LABEL_AUTO_CHECK,
                sub: Some(HINT_AUTO_CHECK),
                selected: false,
            }
            .show_named_sub(ui, |ui| {
                ui.add_enabled_ui(shown.is_some(), |ui| {
                    widgets::switch(ui, &mut on, LABEL_AUTO_CHECK);
                });
            });
            if shown.is_some() && on != shown.unwrap_or(false) {
                self.set_auto_check(cx, on);
            }
            // The channel comes from the engine's parts; no command sets it (ADR-0003: the window does nothing the
            // command line cannot), so the control is shown disabled with the reason.
            let hint = channel_hint(self.channel);
            let sub = if self.channel.is_some() {
                format!("{hint} {CHANNEL_READ_ONLY}")
            } else {
                hint.to_owned()
            };
            Row {
                title: LABEL_ENGINE_CHANNEL,
                sub: Some(sub.as_str()),
                selected: false,
            }
            .show_named_sub(ui, |ui| {
                ui.add_enabled_ui(false, |ui| {
                    let labels = [CHANNEL_STABLE.to_owned(), CHANNEL_ROLLING.to_owned()];
                    let selected = usize::from(self.channel == Some(Channel::Rolling));
                    widgets::segmented(ui, &labels, selected);
                });
            });
            // Under both rows, so the rows of the card stay together.
            if let Some((headline, why)) = &self.auto_check_failed
                && !self.pending.has(Job::AutoCheck)
                && !self.pending.has(Job::SetAutoCheck)
            {
                error_block(ui, &t, headline, Some(why));
                if widgets::small_button(ui, ButtonKind::Ghost, RETRY).clicked() {
                    self.auto_check_failed = None;
                    self.read_auto_check(cx);
                }
            }
        });
    }

    /// Starts reading the free space where the Toolbox storage is, once the storage folder is known.
    fn read_space(&mut self, cx: &mut PageCx<'_>) {
        let Some(folder) = self
            .state
            .field(Key::StorageRoot)
            .and_then(|f| f.saved.clone())
        else {
            return;
        };
        if self.space_asked.as_ref() == Some(&folder) {
            return;
        }
        if let Ok(id) = start(cx, &ttw::space_command(&folder)) {
            self.pending.add(Job::Space, id);
            self.space_asked = Some(folder);
        }
    }

    /// What the storage row shows about the free space: the read on its way, what it found, or that it failed.
    fn free_state(&self) -> Free {
        if self.pending.has(Job::Space) {
            Free::Reading
        } else if self.space_failed.is_some() {
            Free::Failed
        } else {
            self.storage_free.map_or(Free::Idle, Free::Read)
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
            self.pending.add(Job::SetAutoCheck, id);
        }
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

/// The folds a section starts with: the game installations card is open, the others start folded (the demo), and
/// `open` names the ones a fixture shows open.
fn seed_folds(ctx: &egui::Context, open: &[&str]) {
    let mut all = folds(ctx);
    let mut changed = false;
    for id in ["storage", "nexus", "appearance", "updates", "advanced"] {
        if !all.contains_key(id) {
            all.insert(id.to_owned(), open.contains(&id));
            changed = true;
        }
    }
    if changed {
        set_folds(ctx, all);
    }
}

/// Which Settings sections are folded, by section id (`false` is folded; a section not named is open).
type Folds = std::collections::BTreeMap<String, bool>;

fn folds_id() -> egui::Id {
    egui::Id::unique("settings-folds")
}

/// The Settings section folds in `ctx`, for the state file.
pub fn folds(ctx: &egui::Context) -> Folds {
    ctx.data(|d| d.get_temp::<Folds>(folds_id()).unwrap_or_default())
}

/// Puts the folds read from the state file into `ctx`.
pub fn set_folds(ctx: &egui::Context, folds: Folds) {
    ctx.data_mut(|d| d.insert_temp(folds_id(), folds));
}

/// The key of a group's fold: a group is kept per page and profile (and list), named by `scope`.
fn scoped_key(scope: &str, group: &str) -> String {
    format!("{scope}\u{1f}{group}")
}

/// Whether the group `group` of `scope` was left open (`Some(true)`) or folded (`Some(false)`); `None` when the person
/// has not touched it, so the page's own start applies.
pub(crate) fn group_fold(ctx: &egui::Context, scope: &str, group: &str) -> Option<bool> {
    folds(ctx).get(&scoped_key(scope, group)).copied()
}

/// Every group fold kept for `scope`, by group name.
pub(crate) fn group_folds(ctx: &egui::Context, scope: &str) -> Folds {
    let prefix = scoped_key(scope, "");
    folds(ctx)
        .into_iter()
        .filter_map(|(k, v)| k.strip_prefix(&prefix).map(|g| (g.to_owned(), v)))
        .collect()
}

/// Remembers that the group `group` of `scope` is `open`, in the window and in the state file.
pub(crate) fn set_group_fold(ctx: &egui::Context, scope: &str, group: &str, open: bool) {
    let mut all = folds(ctx);
    all.insert(scoped_key(scope, group), open);
    set_folds(ctx, all);
}

/// A foldable section card (`.sec`): its header folds it on a click, and it starts open. The folds are kept in
/// the window and saved in the state file.
pub(crate) fn section(ui: &mut egui::Ui, id: &str, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    section_counted(ui, id, title, None, body);
}

/// A foldable section card with a tag at the right end of its header, left of the chevron (the demo's `sech` extra).
pub(crate) fn section_tagged(
    ui: &mut egui::Ui,
    id: &str,
    title: &str,
    tag: Option<(Tone, Option<Icon>, &str)>,
    body: impl FnOnce(&mut egui::Ui),
) {
    let mut open = folds(ui.ctx()).get(id).copied().unwrap_or(true);
    widgets::card(ui, |ui| {
        let header = widgets::section_header_open(ui, title, Some(open));
        if header.clicked() {
            open = !open;
        }
        if let Some((tone, icon, text)) = tag {
            let area = egui::Rect::from_min_max(
                header.rect.left_top(),
                egui::pos2(header.rect.right() - 44.0 - 8.0, header.rect.bottom()),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            widgets::tag_icon(&mut child, tone, icon, text);
        }
        if open {
            body(ui);
        }
    });
    let mut all = folds(ui.ctx());
    if all.get(id).copied().unwrap_or(true) != open {
        all.insert(id.to_owned(), open);
        set_folds(ui.ctx(), all);
    }
}

/// A foldable section card that also shows how many rows it holds, left of the chevron (the demo's `sech` count).
pub(crate) fn section_counted(
    ui: &mut egui::Ui,
    id: &str,
    title: &str,
    count: Option<usize>,
    body: impl FnOnce(&mut egui::Ui),
) {
    let mut open = folds(ui.ctx()).get(id).copied().unwrap_or(true);
    widgets::card(ui, |ui| {
        let header = widgets::section_header_open(ui, title, Some(open));
        if header.clicked() {
            open = !open;
        }
        let t = theme::display(ui.ctx()).tokens();
        if let Some(n) = count {
            widgets::header_count(ui, &header.rect, n, &t);
        }
        if open {
            body(ui);
        }
    });
    let mut all = folds(ui.ctx());
    if all.get(id).copied().unwrap_or(true) != open {
        all.insert(id.to_owned(), open);
        set_folds(ui.ctx(), all);
    }
}

/// The demo's field (`.inp`) is a dark inset without an outline; high contrast keeps the outline.
fn quiet_edit(ui: &mut egui::Ui) {
    if !theme::display(ui.ctx()).high_contrast {
        ui.visuals_mut().widgets.inactive.bg_stroke = egui::Stroke::NONE;
    }
}

/// A row with a switch at its end.
pub(super) fn switch_row(ui: &mut egui::Ui, title: &str, sub: &str, on: &mut bool) {
    Row {
        title,
        sub: (!sub.is_empty()).then_some(sub),
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        widgets::switch(ui, on, title);
    });
}

/// Whether a row offers Find, and whether that Find runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Finding {
    /// The row does not offer Find.
    No,
    /// Find is offered and can be pressed.
    Can,
    /// Find is offered and runs; the row says so and the button waits.
    Running,
}

/// What a path row shows: its label and hint, whether it is required, whether it offers Find (and whether that
/// Find runs), what it knows about the free space of its folder, and whether it offers a retry of that read.
struct PathRow<'a> {
    label: &'a str,
    hint: &'a str,
    required: bool,
    find: Finding,
    free: Free,
    retry: bool,
}

/// What a row knows about the free space of its folder (the storage row only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Free {
    /// Nothing was asked for.
    Idle,
    /// The read runs.
    Reading,
    /// The bytes that are free.
    Read(u64),
    /// The read failed; the row says so and offers a retry.
    Failed,
}

/// Free space under this many GB is low (the same line the setup wizard draws).
const LOW_SPACE_GB: u64 = 20;

/// The room the row's label and hint keep on the left of a path row; the path field fills the rest, so its left edge
/// and its right edge are the same in every row.
const PATH_LABEL_ROOM: f32 = 200.0;

/// The id of a path row's field, so a test can find where it was drawn.
fn path_field_id(label: &str) -> egui::Id {
    egui::Id::NULL.with("settings-path-field").with(label)
}

/// One path row, the shared location row ([`crate::location`]): the label and hint with the path under it as plain
/// text, its state in the status track, and Find, Browse (and Retry) as icon buttons. Where no folder dialog can open,
/// Browse turns the path into a field under the label; leaving the field with a change saves it, as before.
fn path_row(ui: &mut egui::Ui, f: &mut Field, row: &PathRow<'_>, dialog: bool) -> PathAction {
    let mut act = PathAction::default();
    let mut browse = false;
    let editing_id = path_field_id(row.label).with("editing");
    let editing = ui.ctx().data(|d| d.get_temp::<bool>(editing_id)).unwrap_or(false);
    let t = theme::display(ui.ctx()).tokens();
    let (mark, word) = if row.find == Finding::Running {
        (Mark::Working, MARK_LOOKING.to_owned())
    } else {
        match &f.save {
            Save::Saving => (Mark::Working, MARK_SAVING.to_owned()),
            Save::Refused(_) | Save::Failed(_) => (Mark::Problem, MARK_NOT_SAVED.to_owned()),
            Save::Idle if f.saved.is_some() => match row.free {
                Free::Read(bytes) => free_mark(bytes),
                Free::Reading => (Mark::Working, MARK_SPACE_READING.to_owned()),
                Free::Failed => (Mark::Warning, MARK_SPACE_UNKNOWN.to_owned()),
                Free::Idle => (Mark::Ok, MARK_FOUND.to_owned()),
            },
            Save::Idle if row.required => (Mark::Warning, MARK_NOT_SET.to_owned()),
            Save::Idle => (Mark::Unset, MARK_NOT_SET.to_owned()),
        }
    };
    let saving = f.save == Save::Saving;
    let path = f.draft.clone();
    let mut field = None;
    crate::location::row(
        ui,
        &crate::location::Location {
            label: row.label,
            help: row.hint,
            path: (!path.is_empty()).then_some(path.as_str()),
            none: MARK_NOT_SET,
            editing,
        },
        |ui, cell| match cell {
            crate::location::Cell::Field => {
                quiet_edit(ui);
                field = Some(
                    crate::widgets::TextField::new(&mut f.draft, MARK_NOT_SET)
                        .path()
                        .id(path_field_id(row.label))
                        .enabled(!saving)
                        .show(ui)
                        .accessible_name(row.label),
                );
            }
            crate::location::Cell::Status => {
                super::home::mark(ui, &t, mark, &word);
            }
            crate::location::Cell::Actions => {
                if row.retry && row.free == Free::Failed {
                    act.retry = crate::location::action(ui, Icon::Refresh, RETRY).clicked();
                }
                if row.find != Finding::No {
                    let can = available(&detect_command()) && row.find == Finding::Can;
                    act.find = ui
                        .add_enabled_ui(can, |ui| crate::location::action(ui, Icon::Search, FIND))
                        .inner
                        .clicked();
                }
                browse = crate::location::action(ui, Icon::Folder, BROWSE).clicked();
            }
        },
    );
    if let Some(response) = &field {
        // Enter also leaves a single-line field, so both save.
        if response.lost_focus() {
            if f.changed() && !saving {
                act.leave = true;
            }
            ui.ctx().data_mut(|d| d.remove::<bool>(editing_id));
        }
    }
    if browse && !saving {
        if dialog {
            act.browse = Browse::Open;
        } else {
            // No dialog can open here, so Browse is typed-path editing, as on the TTW page: the path becomes a field
            // with the cursor in it, and the row says so.
            ui.ctx().data_mut(|d| d.insert_temp(editing_id, true));
            ui.ctx().memory_mut(|m| m.request_focus(path_field_id(row.label)));
            act.browse = Browse::NoDialog;
        }
    }
    act
}

/// The status mark in a column of a least width at the row's right end (the demo's `min-width:110px` status): the
/// buttons beside it do not move between short words, and a longer word widens the column instead of reaching past
/// the row.
fn status_cell(ui: &mut egui::Ui, t: &Tokens, mark: Mark, word: &str) {
    let font = egui::FontId::new(
        theme::base(ui.ctx()),
        egui::FontFamily::Name(theme::SEMIBOLD.into()),
    );
    let text = ui
        .painter()
        .layout_no_wrap(word.to_owned(), font, mark.colour(t));
    // The mark's icon and its gap come before the word.
    let width = (16.0 + 6.0 + text.size().x).max(110.0);
    let (cell, _) = ui.allocate_exact_size(egui::vec2(width, 24.0), egui::Sense::hover());
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(cell)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    super::home::mark(&mut inner, t, mark, word);
}

/// The free space of the storage folder as its tag: "N GB free", and "low on space" under [`LOW_SPACE_GB`].
fn free_mark(bytes: u64) -> (Mark, String) {
    let gb = bytes / 1_000_000_000;
    if gb < LOW_SPACE_GB {
        (Mark::Warning, format!("{gb} GB free, low on space"))
    } else {
        (Mark::Ok, format!("{gb} GB free"))
    }
}

/// The demo's Tale of Two Wastelands row: TTW is a Mod, with a link to it in the mod list.
fn ttw_mod_row(ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
    let mut show = false;
    Row {
        title: LABEL_TTW_MOD,
        sub: None,
        selected: false,
    }
    .show(ui, |ui| {
        let t = theme::display(ui.ctx()).tokens();
        status_cell(ui, &t, Mark::Ok, MARK_INSTALLED);
        show = widgets::small_button(ui, ButtonKind::Ghost, SHOW_IN_MODS).clicked();
    });
    if show {
        // The Mods page opens with the Tale of Two Wastelands row selected.
        cx.shell.task = Some(super::Task::OpenMod(TTW_MOD.to_owned()));
        cx.shell.go_to = Some(View::Page(PageId::Mods));
    }
}

/// What Browse was pressed for this frame: the page asks the shell's picker, or the field takes the typed path
/// when no dialog can open (B45).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Browse {
    /// Browse was not pressed.
    #[default]
    Nothing,
    /// Browse was pressed and a dialog can open: the page asks the shell's picker.
    Open,
    /// Browse was pressed and no dialog can open: the page says so.
    NoDialog,
}

/// What a path row asks for this frame.
#[derive(Debug, Default, Clone, Copy)]
struct PathAction {
    /// The field was left with a change to save.
    leave: bool,
    /// Find was pressed.
    find: bool,
    /// What Browse was pressed for: nothing yet, a dialog, or a row without one.
    browse: Browse,
    /// The retry of the free-space read was pressed.
    retry: bool,
}

impl Settings {
    /// The Nexus Mods API key: a field that never shows what is stored, Save, Clear and Check, and what is known
    /// about the key and its account (docs/adr/0024).
    #[allow(clippy::too_many_lines)]
    fn nexus_section(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if self.nexus.status == Fetch::Idle {
            self.start_nexus(cx, Op::Idle);
        }
        // The confirmation of Remove: the key is forgotten only when it is confirmed.
        if cx.dialogs.take_answer(NEXUS_REMOVE_DIALOG) == Some(crate::dialog::Answer::Confirmed) {
            self.start_nexus(cx, Op::Clearing);
        }
        let mut ask = None;
        let mut remove = false;
        let tag = match &self.nexus.status {
            Fetch::Ready(status) => Some(nexus_badge(status, self.nexus.failed.is_some())),
            _ => None,
        };
        section_tagged(ui, "nexus", SECTION_NEXUS, tag, |ui| {
            let status = match &self.nexus.status {
                Fetch::Idle | Fetch::Loading => {
                    waiting(ui, &t, NEXUS_READING, &Command::config_list());
                    return;
                }
                Fetch::Failed(why) => {
                    error_block(ui, &t, &NEXUS_UNREAD, Some(why));
                    if widgets::small_button(ui, ButtonKind::Ghost, RETRY).clicked() {
                        self.nexus.status = Fetch::Idle;
                    }
                    return;
                }
                Fetch::Ready(status) => status.clone(),
            };
            let busy = self.nexus.busy();
            let typed = !self.nexus.draft.is_empty();
            let field = !status.key_set() || self.nexus_replacing;
            let mut enter = false;
            let mut replace = None;
            Row {
                title: LABEL_NEXUS_KEY,
                sub: Some(HINT_NEXUS_KEY),
                selected: false,
            }
            .show_named_sub(ui, |ui| match (self.nexus.op, field) {
                (Op::Saving, _) => super::home::mark_truncated(
                    ui,
                    &t,
                    super::home::Mark::Working,
                    NEXUS_SAVING_SHORT,
                ),
                (Op::Clearing, _) => super::home::mark_truncated(
                    ui,
                    &t,
                    super::home::Mark::Working,
                    NEXUS_CLEARING_SHORT,
                ),
                (_, true) => {
                    // Right to left: Save first, then the way to the key, then the field takes what is left.
                    let save = if status.saves_to_file() {
                        NEXUS_SAVE_FILE
                    } else {
                        NEXUS_SAVE
                    };
                    ui.add_enabled_ui(typed && !busy, |ui| {
                        if widgets::small_button(ui, ButtonKind::Primary, save).clicked() {
                            ask = Some(Op::Saving);
                        }
                    });
                    if self.nexus_replacing
                        && widgets::small_button(ui, ButtonKind::Ghost, CANCEL).clicked()
                    {
                        replace = Some(false);
                    }
                    if widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Ext), NEXUS_GET_KEY)
                        .clicked()
                    {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(NEXUS_KEY_PAGE));
                    }
                    let hint = if status.key_set() {
                        NEXUS_KEY_SAVED_HINT_TEXT
                    } else {
                        NEXUS_KEY_HINT_TEXT
                    };
                    // The key is typed into a masked field and never drawn back: what is stored is not read into
                    // the window.
                    quiet_edit(ui);
                    let response = crate::widgets::TextField::new(&mut self.nexus.draft.0, hint)
                        .password()
                        .width((ui.available_width() - 200.0).clamp(80.0, 250.0))
                        .enabled(!busy)
                        .show(ui)
                        .accessible_name(LABEL_NEXUS_KEY);
                    enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                }
                (_, false) => {
                    let outside = status.source == Some(Source::Env);
                    let (replacing, removing) = saved_key(ui, &t, outside, busy);
                    replace = replacing.then_some(true);
                    remove = removing;
                }
            });
            if let Some(on) = replace {
                self.nexus_replacing = on;
                self.nexus.draft.0.clear();
            }
            if remove {
                open_remove(cx);
            }
            if enter && typed && !busy {
                ask = Some(Op::Saving);
            }
            if let Some(why) = &self.nexus.failed
                && self.nexus.op == Op::Idle
                && !status.key_set()
            {
                error_block(ui, &t, &NEXUS_FAILED, Some(why));
            }
            if status.key_set() && !field {
                nexus_account_rows(
                    ui,
                    &t,
                    &status,
                    busy,
                    self.nexus.op == Op::Checking,
                    self.nexus.failed.as_deref(),
                    &mut ask,
                );
            }
            if let Some(problem) = &status.problem {
                error_block(ui, &t, &NEXUS_UNREAD, Some(problem));
            }
        });
        if let Some(ask) = ask {
            self.start_nexus(cx, ask);
        }
    }
}

/// The rows under the key once there is one: the account and its Check, where the key is kept and what the downloads
/// are. The Settings page and the setup wizard's Mods step draw them alike.
pub(super) fn nexus_account_rows(
    ui: &mut egui::Ui,
    t: &Tokens,
    status: &KeyStatus,
    busy: bool,
    checking: bool,
    failed: Option<&str>,
    ask: &mut Option<Op>,
) {
    let premium = status.is_premium;
    let user = status.user_name.as_deref();
    // The row says why the account is not known: a failed check, a key Nexus refused, or no connection.
    let sub = failed.or(match status.check.as_deref() {
        Some("refused") => Some(NEXUS_REFUSED_ROW),
        Some("offline") => Some(NEXUS_OFFLINE_ROW),
        _ => None,
    });
    let unchecked =
        failed.is_some() || matches!(status.check.as_deref(), Some("refused" | "offline"));
    Row {
        title: LABEL_NEXUS_ACCOUNT,
        sub,
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        ui.add_enabled_ui(!busy, |ui| {
            if widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Refresh), NEXUS_CHECK)
                .clicked()
            {
                *ask = Some(Op::Checking);
            }
        });
        if checking {
            super::home::mark(ui, t, super::home::Mark::Working, NEXUS_CHECKING_SHORT);
        } else if unchecked {
            super::home::mark(ui, t, super::home::Mark::Warning, NEXUS_NOT_CHECKED_SHORT);
        } else if let Some(p) = premium {
            if let Some(name) = user {
                ui.label(RichText::new(name).strong());
            }
            if p {
                widgets::tag_icon(ui, Tone::Ok, Some(Icon::Star), NEXUS_PREMIUM);
            } else {
                widgets::tag(ui, Tone::Info, NEXUS_FREE);
            }
        } else {
            super::home::mark(ui, t, super::home::Mark::Unset, NEXUS_NOT_CHECKED);
        }
    });
    let (kept, kept_icon, hint) = match status.source {
        Some(Source::Env) => (NEXUS_FROM_ENV, Icon::Lock, NEXUS_ENV_HINT),
        Some(Source::File) => (
            NEXUS_IN_FILE,
            Icon::Key,
            if status.keyring_available {
                ""
            } else {
                NEXUS_NO_KEYRING_HINT
            },
        ),
        _ => (NEXUS_IN_KEYRING, Icon::Key, ""),
    };
    Row {
        title: LABEL_NEXUS_KEPT,
        sub: (!hint.is_empty()).then_some(hint),
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        widgets::tag_icon(ui, Tone::Neutral, Some(kept_icon), kept);
    });
    let (sub, tag_text, tone, icon) = match premium {
        Some(true) => (
            NEXUS_DOWNLOADS_PREMIUM,
            NEXUS_AUTOMATIC,
            Tone::Ok,
            Some(Icon::Bolt),
        ),
        Some(false) => (NEXUS_DOWNLOADS_HAND, NEXUS_BY_HAND, Tone::Info, None),
        None => ("", NEXUS_NOT_KNOWN, Tone::Neutral, None),
    };
    Row {
        title: LABEL_NEXUS_DOWNLOADS,
        sub: (!sub.is_empty()).then_some(sub),
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        widgets::tag_icon(ui, tone, icon, tag_text);
    });
}

/// The saved key in the place of the field, with Replace and Remove…: the mask first, then the two buttons at the
/// end of the row, which is drawn right to left. Returns whether Replace was pressed and whether Remove… was.
pub(super) fn saved_key(ui: &mut egui::Ui, t: &Tokens, outside: bool, busy: bool) -> (bool, bool) {
    let (mut replace, mut remove) = (false, false);
    ui.add_enabled_ui(!outside && !busy, |ui| {
        if widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Trash), NEXUS_REMOVE)
            .clicked()
        {
            remove = true;
        }
        if widgets::small_button(ui, ButtonKind::Ghost, NEXUS_REPLACE).clicked() {
            replace = true;
        }
    });
    // What is stored is never read, so the field shows a mask and nothing of the key.
    let text = if outside { NEXUS_OUTSIDE } else { NEXUS_MASK };
    nexus_mask(ui, t, text);
    (replace, remove)
}

/// Asks, in a dialog, whether the saved key is to be removed; the answer comes back under [`NEXUS_REMOVE_DIALOG`].
pub(super) fn open_remove(cx: &mut PageCx<'_>) {
    cx.dialogs.open(crate::dialog::Dialog {
        danger: true,
        ..crate::dialog::Dialog::confirm(
            NEXUS_REMOVE_DIALOG,
            NEXUS_REMOVE_TITLE,
            NEXUS_REMOVE_BODY,
            NEXUS_REMOVE_ACTION,
        )
    });
}

/// The mask in the place of a saved key: a dark inset like the field, with nothing of the key.
pub(super) fn nexus_mask(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    let width = 250.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 40.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 12.0, t.sunk.color());
    ui.painter().text(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::monospace(theme::base(ui.ctx())),
        t.text.color(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, NEXUS_MASK_NAME));
}

/// The tag at the right end of the Nexus section's header: where the key stands. A check Nexus refused, or one
/// that could not reach it, counts as not checked (the demo's warn tag).
fn nexus_badge(status: &KeyStatus, failed: bool) -> (Tone, Option<Icon>, &'static str) {
    if !status.key_set() {
        return (Tone::Neutral, None, NEXUS_NO_KEY);
    }
    if failed || matches!(status.check.as_deref(), Some("refused" | "offline")) {
        return (Tone::Warn, None, NEXUS_NOT_CHECKED_SHORT);
    }
    match status.is_premium {
        Some(true) => (Tone::Ok, Some(Icon::Star), NEXUS_PREMIUM),
        Some(false) => (Tone::Info, None, NEXUS_FREE),
        None => (Tone::Neutral, None, NEXUS_KEY_SAVED),
    }
}

/// The footer line after a Save, Clear or Check, or after the status was read. A check that Nexus refused, or one
/// that could not reach it, is not a success: it says so in the words of the demo (B24).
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

fn label_of(key: Key) -> &'static str {
    match key {
        Key::NewVegas => LABEL_NEW_VEGAS,
        Key::Fallout3 => LABEL_FALLOUT3,
        Key::TtwPackage => LABEL_TTW_PACKAGE,
        Key::StorageRoot => LABEL_STORAGE,
        Key::Instance => LABEL_INSTANCE,
    }
}

fn hint_of(key: Key) -> &'static str {
    match key {
        Key::NewVegas => HINT_REQUIRED,
        Key::Fallout3 => HINT_FALLOUT3,
        Key::TtwPackage => HINT_TTW_PACKAGE,
        Key::StorageRoot => HINT_STORAGE,
        Key::Instance => HINT_INSTANCE,
    }
}

fn required(key: Key) -> bool {
    matches!(key, Key::NewVegas | Key::StorageRoot)
}

/// The footer line of a save (UI-RULES T6): saved, or cleared when the path was emptied.
fn saved_text(key: Key, set: bool) -> &'static str {
    match (key, set) {
        (Key::NewVegas, true) => SAVED_NEW_VEGAS,
        (Key::NewVegas, false) => CLEARED_NEW_VEGAS,
        (Key::Fallout3, true) => SAVED_FALLOUT3,
        (Key::Fallout3, false) => CLEARED_FALLOUT3,
        (Key::TtwPackage, true) => SAVED_TTW_PACKAGE,
        (Key::TtwPackage, false) => CLEARED_TTW_PACKAGE,
        (Key::StorageRoot | Key::Instance, true) => SAVED_STORAGE,
        (Key::StorageRoot | Key::Instance, false) => CLEARED_STORAGE,
    }
}

/// The width of the label column of a form.
pub(crate) const LABEL_WIDTH: f32 = 190.0;

/// The label column of a form in the space `ui` has: [`LABEL_WIDTH`], narrower when the page is (UI-RULES A6).
pub(crate) fn label_width(ui: &egui::Ui) -> f32 {
    let room = ui.available_width();
    if room < 520.0 {
        (room * 0.3).clamp(84.0, LABEL_WIDTH)
    } else {
        LABEL_WIDTH
    }
}

/// One path field (UI-RULES T6): label and hint, the path in monospace, and its mark.
/// Returns true when the field was left with a change to save.
pub(crate) fn path_field(
    ui: &mut egui::Ui,
    t: &Tokens,
    f: &mut Field,
    label: &str,
    hint: &str,
    required: bool,
) -> bool {
    let mut leave = false;
    let label_width = label_width(ui);
    ui.horizontal(|ui| {
        let label_id = ui
            .vertical(|ui| {
                ui.set_width(label_width);
                let id = ui.label(label).id;
                ui.label(
                    RichText::new(hint)
                        .text_style(theme::secondary_style())
                        .color(t.muted.color()),
                );
                id
            })
            .inner;
        let saving = f.save == Save::Saving;
        let response = crate::widgets::TextField::new(&mut f.draft, MARK_NOT_SET)
            .path()
            .width((ui.available_width() - 130.0).max(80.0))
            .enabled(!saving)
            .show(ui)
            .labelled_by(label_id);
        if !f.draft.is_empty() {
            response.clone().on_hover_text(f.draft.clone());
        }
        // Enter also leaves a single-line field, so both save.
        if response.lost_focus() && f.changed() && !saving {
            leave = true;
        }
        match &f.save {
            Save::Saving => super::home::mark(ui, t, super::home::Mark::Working, MARK_SAVING),
            Save::Refused(_) | Save::Failed(_) => {
                super::home::mark(ui, t, super::home::Mark::Problem, MARK_NOT_SAVED);
            }
            Save::Idle if f.saved.is_some() => {
                super::home::mark(ui, t, super::home::Mark::Ok, MARK_FOUND);
            }
            Save::Idle if required => {
                super::home::mark(ui, t, super::home::Mark::Warning, MARK_NOT_SET);
            }
            Save::Idle => super::home::mark(ui, t, super::home::Mark::Unset, MARK_NOT_SET),
        }
    });
    ui.horizontal(|ui| {
        ui.add_space(label_width + ui.spacing().item_spacing.x);
        ui.vertical(|ui| {
            if let Save::Refused(why) | Save::Failed(why) = &f.save {
                error_block(ui, t, &NOT_SAVED, Some(why));
            }
        });
    });
    ui.add_space(6.0);
    leave
}

/// Tells the shell the New Vegas folder the top bar shows, and lifts a Play block a new path may have fixed; Home
/// checks again when Play is pressed.
pub(crate) fn share_config(cx: &mut PageCx<'_>, config: &Config) {
    cx.shell.new_vegas = config.get(Key::NewVegas).map(str::to_owned);
    if config.get(Key::NewVegas).is_some() && config.get(Key::Instance).is_some() {
        let lifted = [
            msg::PLAY_NO_GAME.id,
            super::home::PLAY_NO_STORAGE.id,
            super::home::PLAY_UNREADABLE.id,
        ];
        if cx
            .shell
            .play_blocked
            .is_some_and(|b| lifted.contains(&b.id))
        {
            cx.shell.play_blocked = None;
        }
    }
}

// ---- Shared by the setup path pages: starting a command and reading its answer. ----

/// Starts `command` through the jobs, by its entry in the command registry (UI-RULES G6: the same `raul` command
/// the page shows).
///
/// # Errors
/// [`WAITING`] when the registry has no entry for it yet or marks it as waiting for its pull request,
/// [`msg::JOB_BUSY`] while another writing command runs, and [`msg::JOB_NOT_STARTED`] otherwise.
pub(crate) fn start(cx: &mut PageCx<'_>, command: &Command) -> Result<JobId, ErrorText> {
    start_then(cx, command, None)
}

/// [`start`] with a second command that runs as part of the same job once the first one went through.
pub(crate) fn start_then(
    cx: &mut PageCx<'_>,
    command: &Command,
    then: Option<&Command>,
) -> Result<JobId, ErrorText> {
    start_job(cx.jobs, &cx.shell.active_profile, command, then)
}

/// [`start_then`] without a page: the jobs and the active Profile are what a command needs, so the shell can start
/// the commands a changes dialog asks for.
pub(crate) fn start_job(
    jobs: &mut Jobs,
    active_profile: &str,
    command: &Command,
    then: Option<&Command>,
) -> Result<JobId, ErrorText> {
    let Some(entry) = registry::command(command.id).filter(|c| c.awaits.is_none()) else {
        return Err(WAITING);
    };
    let rest = registry::with_active_profile(entry, command.rest(), active_profile);
    let then = then.map(|c| {
        registry::command(c.id).map_or_else(Vec::new, |e| {
            let mut args = vec![e.action.command().to_owned()];
            args.extend(e.args(c.rest()));
            if e.action.takes_json() {
                args.push("--json".to_owned());
            }
            args
        })
    });
    // An action that is converted runs as a typed job in process (`raul_ui_service::direct`); the page reads its
    // answer the same way, so nothing above this call knows the difference.
    let started = match jobs.direct_job(command.id, &rest) {
        Some(job) if then.is_none() => {
            jobs.start_direct_as(entry.action, job, entry.writes, entry.args(rest))
        }
        _ => jobs.start_then(entry.action, entry.args(rest), then, entry.writes),
    };
    started.map_err(|e| match e {
        JobError::Busy(_) => msg::JOB_BUSY,
        JobError::Unknown(_) | JobError::NotCancellable(_) => msg::JOB_NOT_STARTED,
    })
}

/// Whether this build can start `command` from the window.
pub(crate) fn available(command: &Command) -> bool {
    registry::command(command.id).is_some_and(|c| c.awaits.is_none())
}

/// The folder of `instance` that keeps the archives the Toolbox downloaded.
pub(super) fn download_cache(instance: &str) -> std::path::PathBuf {
    std::path::Path::new(instance).join("downloads")
}

/// The demo's "Download cache" row: where the archives are, and the way into that folder. No `raul` command cleans
/// the cache (ADR-0003: the window does nothing the command line cannot), so the row offers no clean-up.
fn download_cache_row(ui: &mut egui::Ui, folder: Option<&std::path::Path>) {
    let shown = folder.map(|f| f.display().to_string());
    let mut open = false;
    let row = Row {
        title: LABEL_DOWNLOAD_CACHE,
        sub: Some(shown.as_deref().unwrap_or(MARK_NOT_SET)),
        selected: false,
    };
    let button = |ui: &mut egui::Ui| {
        ui.add_enabled_ui(folder.is_some(), |ui| {
            open =
                widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Folder), OPEN_FOLDER)
                    .clicked();
        });
    };
    // The path is named for assistive technology; "Not set" is already said by the storage row.
    if folder.is_some() {
        row.show_named_sub(ui, button);
    } else {
        row.show(ui, button);
    }
    if open && let Some(folder) = folder {
        super::bug_report::open_folder(ui.ctx(), folder);
    }
}

/// Waits a moment for the reads a page just started, so its first frame shows what they found rather than a
/// flash of "Checking". Only a page's first read waits; a slow read just keeps loading.
pub(crate) fn settle(jobs: &mut Jobs) {
    jobs.wait_all(std::time::Duration::from_millis(200));
}

/// The jobs a page waits for, each with what it was for.
#[derive(Debug)]
pub(crate) struct Pending<P> {
    jobs: Vec<(P, JobId)>,
}

impl<P> Default for Pending<P> {
    fn default() -> Self {
        Pending { jobs: Vec::new() }
    }
}

impl<P: Copy + PartialEq> Pending<P> {
    /// Whether no job is awaited.
    pub(crate) fn is_empty(&self) -> bool {
        self.jobs.is_empty()
    }

    /// Whether a job started for `purpose` is awaited.
    pub(crate) fn has(&self, purpose: P) -> bool {
        self.jobs.iter().any(|(p, _)| *p == purpose)
    }

    /// Waits for job `id`, started for `purpose`.
    pub(crate) fn add(&mut self, purpose: P, id: JobId) {
        self.jobs.push((purpose, id));
    }

    /// The jobs that ended since the last call: what each printed, or why it could not be started.
    pub(crate) fn finished(&mut self, jobs: &Jobs) -> Vec<(P, Result<Output, String>)> {
        let mut done = Vec::new();
        self.jobs.retain(|(purpose, id)| {
            if let Some(out) = jobs.output(*id) {
                done.push((*purpose, Ok(out.clone())));
                false
            } else if let Some(why) = jobs.failure(*id) {
                done.push((*purpose, Err(why.what.clone())));
                false
            } else {
                true
            }
        });
        done
    }
}

/// How many of the last lines of standard error a failure shows.
const STDERR_LINES: usize = 20;

/// Why a command that ran did not succeed: the last lines it wrote to standard error (at most 20, each trimmed,
/// blank ones left out), or its exit code when it wrote none.
pub(crate) fn failure_of(out: &Output) -> String {
    let mut lines: Vec<&str> = out
        .stderr
        .lines()
        .rev()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(STDERR_LINES)
        .collect();
    lines.reverse();
    if lines.is_empty() {
        return match out.code {
            Some(code) => EXITED_WITH.replace("{code}", &code.to_string()),
            None => STOPPED.to_owned(),
        };
    }
    lines.join("\n")
}

/// What a finished `raul config` command answered.
pub(crate) fn config_answer(result: &Result<Output, String>) -> Result<Answer, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    raul_ui_model::pages::settings::parse(&out.stdout).map_err(|_| failure_of(out))
}

/// The configuration a finished `raul config list` printed.
pub(crate) fn read_config(result: &Result<Output, String>) -> Result<Config, String> {
    match config_answer(result)? {
        Answer::Entries(c) => Ok(c),
        Answer::Refused(r) => Err(r.message),
    }
}

/// Notices when a page is shown again after another one was, so it can read its data again.
#[derive(Debug, Default)]
pub(crate) struct Visits {
    last: Option<u64>,
    /// Whether the page has started its first read.
    pub(crate) loaded: bool,
}

impl Visits {
    /// Whether the page was away for at least one frame before this one.
    pub(crate) fn returned(&mut self, ctx: &egui::Context) -> bool {
        let now = ctx.cumulative_frame_nr();
        let back = self.last.is_some_and(|last| now > last + 1);
        self.last = Some(now);
        back
    }
}

/// A read on its way: a spinner and what is read. The command that reads it is kept as a parameter so callers
/// still compile, but is no longer drawn on screen.
pub(crate) fn waiting(ui: &mut egui::Ui, t: &Tokens, what: &str, _command: &Command) {
    crate::blocks::working_card(ui, t, what, None);
}

/// How long a read may run before a page gives up on it: only a process that hangs outlives this, so the page
/// shows the error state with a Try again, and a late answer still lands and mends the page.
pub(crate) const READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

/// What a page says when a read outlives [`READ_TIMEOUT`].
pub(crate) const NO_ANSWER: &str = "The command did not answer within 30 seconds.";

/// Whether a read that started at `started` has outlived [`READ_TIMEOUT`], judged against `now`.
pub(crate) fn read_timed_out(started: std::time::Instant, now: std::time::Instant) -> bool {
    now.duration_since(started) >= READ_TIMEOUT
}

/// An error where it occurred (UI-RULES W3, G4): what went wrong, the plain detail, and what the command said.
/// The shared error widget draws it, so its text is selectable and it has a "Copy details" button.
pub(crate) fn error_block(ui: &mut egui::Ui, t: &Tokens, e: &ErrorText, said: Option<&str>) {
    // `e.detail` is drawn once, above the headline; the lines below it are only what the command said, without the
    // hints it gives for a command line.
    let said = without_command_hints(said.unwrap_or_default());
    shell::error_widget(ui, t, e.detail, e.what, &said);
}

/// The hints that end a refusal for the command line, and what a person does in the window instead.
const COMMAND_HINTS: &[(&str, &str)] = &[
    (
        "; pass --force to remove it anyway",
        ". Turn those Mods off or remove them first.",
    ),
    (
        "; enable them first or pass --with-masters",
        ". Turn those plugins on first.",
    ),
    (
        "; run `nvmod rollback`",
        ". Check the Instance with the Doctor on the Home page.",
    ),
    ("; run `raul sort`", ". Sort the Load order on its page."),
    ("; `raul ttw --resume` continues", ". Resume continues it."),
    (
        "; remove it with `raul mods remove`",
        ". Remove it on the Mods page.",
    ),
    (
        "; disable or remove it with `raul mods`",
        ". Turn it off or remove it on the Mods page.",
    ),
];

/// What a command said, with the hints for a command line rewritten into what to do in the window (a window text
/// names no flag and no command).
pub(crate) fn without_command_hints(said: &str) -> String {
    COMMAND_HINTS
        .iter()
        .fold(said.to_owned(), |text, (hint, instead)| {
            text.replace(hint, instead)
        })
}

/// The states the tests run.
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

/// The Settings fixtures: the states the demo's pictures show, with the Nexus cards of each configuration.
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
    let partial = Config::with(
        "/users/player/.config/raul/config.toml",
        &[
            (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    );
    let mut refused = State::loaded(partial.clone());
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
    let mut saving = State::loaded(partial.clone());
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
        Fixture::new("partial", Settings::with(State::loaded(partial))),
        Fixture::new("full", Settings::with(State::loaded(full.clone()))),
        Fixture::new("ttw-added", {
            let mut page = Settings::with(State::loaded(full.clone()));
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
        Fixture::new("default", {
            let mut page = Settings::with(State::loaded(demo_config()));
            page.ttw_installed = Some(true);
            page.storage_free = Some(142_000_000_000);
            page.auto_check = Some(true);
            page
        }),
        Fixture::new("storage-nexus", {
            let mut page = Settings::with(State::loaded(demo_config()));
            page.ttw_installed = Some(true);
            page.storage_free = Some(11_000_000_000);
            page.open_sections = &["storage", "nexus"];
            page
        }),
        Fixture::new("high-contrast", {
            let mut page = Settings::with(State::loaded(demo_config()));
            page.ttw_installed = Some(true);
            page.storage_free = Some(11_000_000_000);
            page.open_sections = &["appearance"];
            page
        }),
        Fixture::new("engine-channel", {
            let mut page = Settings::with(State::loaded(demo_config()));
            page.ttw_installed = Some(true);
            page.open_sections = &["updates", "advanced"];
            page.with_parts(Arc::new(FakeParts::demo()))
        }),
        Fixture::new("bug-report", {
            let mut page = Settings::with(State::loaded(demo_config()));
            page.ttw_installed = Some(true);
            page.bug.open();
            page
        }),
    ]
    .into_iter()
    .chain(nexus_fixtures(&partial_config()))
    .collect()
}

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

/// The states of the Nexus key section: unchecked, checked (premium and free), from the environment, no keyring, a
/// refused key and a check that runs. None shows a key.
fn nexus_fixtures(config: &Config) -> Vec<Fixture> {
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
            Settings::with_nexus(State::loaded(config.clone()), nexus),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_shows_the_last_twenty_lines_of_standard_error_trimmed() {
        let stderr: String = (1..=30).fold(String::new(), |mut all, n| {
            use std::fmt::Write as _;
            let _ = write!(all, "  line {n}  \n\n");
            all
        });
        let why = failure_of(&Output {
            code: Some(1),
            stdout: String::new(),
            stderr,
        });
        let lines: Vec<&str> = why.lines().collect();
        assert_eq!(lines.len(), 20, "{why}");
        assert_eq!(lines[0], "line 11");
        assert_eq!(lines[19], "line 30");
    }

    #[test]
    fn a_failure_without_standard_error_names_the_exit_code_or_the_stop() {
        let out = |code| Output {
            code,
            stdout: String::new(),
            stderr: " \n".into(),
        };
        assert_eq!(failure_of(&out(Some(1))), "raul exited with code 1");
        assert_eq!(failure_of(&out(None)), STOPPED);
    }

    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_testkit::{covers, ids};
    use raul_ui_service::Exec;
    use std::sync::{Arc, Mutex};

    #[test]
    fn every_shared_group_block_folds_on_a_header_click_and_keeps_a_gap_under_its_header() {
        let mut h = Harness::builder()
            .with_size([600.0, 600.0])
            .with_context_setup(crate::set_up)
            .build_ui(|ui| {
                section(ui, "t\u{1f}plain", "Plain", |ui| {
                    ui.label("plain body");
                });
                section_counted(ui, "t\u{1f}counted", "Counted", Some(2), |ui| {
                    ui.label("counted body");
                });
                section_tagged(
                    ui,
                    "t\u{1f}tagged",
                    "Tagged",
                    Some((Tone::Ok, None, "ok")),
                    |ui| {
                        ui.label("tagged body");
                    },
                );
            });
        h.run();
        for (title, body) in [
            ("Plain", "plain body"),
            ("Counted", "counted body"),
            ("Tagged", "tagged body"),
        ] {
            let head = h.get_by_label(title).rect();
            let first = h.get_by_label(body).rect();
            assert!(
                first.top() - head.bottom() >= widgets::sizes::ROWS_GAP - 0.5,
                "{title}: {head:?} {first:?}"
            );
            h.get_by_label(title).click();
            h.run_steps(2);
            assert!(h.query_by_label(body).is_none(), "{title} did not fold");
            h.get_by_label(title).click();
            h.run_steps(2);
            assert!(h.query_by_label(body).is_some(), "{title} did not unfold");
        }
    }

    /// Answers `raul config set` as the contract does and records every command. The free space and the mod list
    /// are answered too: the page surfaces a failed read of either (B30, B40), so the old silent failures would
    /// change what its windows show.
    #[derive(Default)]
    struct Recording {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            match args.first().map(String::as_str) {
                Some("space") => Ok(Output {
                    code: Some(0),
                    stdout: r#"{"free_bytes":142000000000}"#.to_owned(),
                    stderr: String::new(),
                }),
                Some("mods") => Ok(Output {
                    code: Some(0),
                    stdout: r#"{"profile":"Default","mods":[]}"#.to_owned(),
                    stderr: String::new(),
                }),
                _ => {
                    let value = args.get(3).cloned().unwrap_or_default();
                    Ok(Output {
                        code: Some(0),
                        stdout: format!(
                            r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"game.fallout3","value":"{value}","read_only":false}}],"error":null}}"#
                        ),
                        stderr: String::new(),
                    })
                }
            }
        }
    }

    fn window(name: &str) -> Harness<'static, App> {
        let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
        let app = App::fixture(fixture, Jobs::new(Arc::new(Recording::default())));
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        h
    }

    /// Opens a folded section by its header, as a person does.
    fn expand(h: &mut Harness<'static, App>, title: &str) {
        h.get_all_by_label(title).next().unwrap().click();
        h.run_steps(8);
    }

    /// The calls that change something: the reads of free space and the update check are left out.
    fn writes(exec: &Recording) -> Vec<Vec<String>> {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| !matches!(c.first().map(String::as_str), Some("space" | "update")))
            .cloned()
            .collect()
    }

    #[test]
    fn a_path_row_has_browse_and_find_and_a_found_mark() {
        let mut h = window("full");
        expand(&mut h, SECTION_STORAGE);
        assert!(h.query_all_by_label(BROWSE).count() >= 3);
        assert_eq!(h.query_all_by_label(FIND).count(), 2);
        // The two game rows are found; the storage row says its free space now that the read succeeds.
        assert!(h.query_all_by_label(MARK_FOUND).count() >= 2);
        assert!(h.query_by_label_contains("142 GB free").is_some());
        assert!(h.query_by_label(INSTALL_TTW).is_some());
    }

    #[test]
    fn browse_opens_the_dialog_and_saves_the_folder_it_gives_and_cancel_changes_nothing() {
        use crate::picker::{Picker, Reply, fake::Answers};
        for (reply, saved) in [
            (Reply::Chosen("/picked/new-vegas".into()), true),
            (Reply::Cancelled, false),
        ] {
            let exec = Arc::new(Recording::default());
            let mut fixture = fixtures().into_iter().find(|f| f.name == "full").unwrap();
            fixture.shell.picker = Picker::with(Arc::new(Answers::new(reply)));
            let app = App::fixture(fixture, Jobs::new(exec.clone()).scripted(&["config-set"]));
            let mut h = Harness::builder()
                .with_size([1280.0, 1800.0])
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    app
                });
            h.run_steps(8);
            h.get_all_by_label(BROWSE).next().unwrap().click();
            let set_now = || {
                exec.calls.lock().unwrap().iter().any(|c| {
                    c.starts_with(&["config".to_owned(), "set".into(), "game.newvegas".into()])
                        && c[3] == "/picked/new-vegas"
                })
            };
            // A save is waited for (up to ten seconds on a slow runner); a cancel gets the same frames to show
            // that nothing is saved.
            let start = std::time::Instant::now();
            for i in 0.. {
                h.run_steps(2);
                std::thread::sleep(std::time::Duration::from_millis(10));
                if (saved && set_now()) || (!saved && i >= 50) || start.elapsed().as_secs() >= 10 {
                    break;
                }
            }
            let calls = exec.calls.lock().unwrap().clone();
            assert_eq!(set_now(), saved, "{calls:?}");
        }
    }

    #[test]
    fn once_ttw_is_a_mod_the_games_list_shows_it_installed_and_links_to_the_mod_list() {
        let h = window("ttw-added");
        assert!(h.query_by_label(LABEL_TTW_MOD).is_some());
        assert!(h.query_all_by_label(MARK_INSTALLED).count() > 0);
        assert!(h.query_by_label(SHOW_IN_MODS).is_some());
        assert!(h.query_by_label(INSTALL_TTW).is_none());
    }

    #[test]
    fn the_appearance_switches_change_the_display_live() {
        let fixture = fixtures().into_iter().find(|f| f.name == "full").unwrap();
        let app = App::fixture(fixture, Jobs::new(Arc::new(Recording::default())));
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        expand(&mut h, SECTION_APPEARANCE);
        assert_eq!(theme::display(&h.ctx), theme::Display::default());
        h.get_by_role_and_label(egui::Role::Switch, LABEL_HIGH_CONTRAST)
            .click();
        h.run_steps(4);
        h.get_by_role_and_label(egui::Role::Switch, LABEL_LARGER_TEXT)
            .click();
        h.run_steps(4);
        let now = theme::display(&h.ctx);
        assert!(now.high_contrast && now.larger_text && !now.reduce_motion);
    }

    #[test]
    fn leaving_a_changed_field_saves_it_through_raul_config_set() {
        covers(&[ids::gui::pages::SETTINGS_SAVE]);
        let exec = Arc::new(Recording::default());
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "partial")
            .unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(exec.clone()).scripted(&[
                "config-list",
                "config-get",
                "config-set",
                "config-unset",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        h.get_by_role_and_label(egui::Role::TextInput, LABEL_FALLOUT3)
            .click();
        h.run_steps(8);
        h.get_by_role_and_label(egui::Role::TextInput, LABEL_FALLOUT3)
            .type_text("/g/fo3");
        h.run_steps(8);
        h.key_press(egui::Key::Enter);
        h.run_steps(8);
        for _ in 0..50 {
            if !exec.calls.lock().unwrap().is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        // The result arrives from a thread, so the frames that follow depend on timing: step a fixed number of frames
        // instead of until the window settles within the default four.
        h.run_steps(10);
        assert_eq!(
            writes(&exec).first().cloned(),
            Some(
                ["config", "set", "game.fallout3", "/g/fo3", "--json"]
                    .map(String::from)
                    .to_vec()
            )
        );
        assert!(
            h.query_by_label(SAVED_FALLOUT3).is_some(),
            "the footer says it was saved"
        );
    }

    /// A keyring in memory; `broken` is a machine with no Secret Service.
    #[derive(Default)]
    struct Memory {
        value: Mutex<Option<String>>,
        broken: bool,
    }

    impl raul_core::nexus::KeyStore for Memory {
        fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
            if self.broken {
                return Err(raul_core::nexus::KeyError::Unavailable("no keyring".into()));
            }
            let value = self.value.lock().unwrap().clone();
            value.map(|t| raul_core::nexus::Secret::new(&t)).transpose()
        }
        fn set(&self, secret: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
            if self.broken {
                return Err(raul_core::nexus::KeyError::Unavailable("no keyring".into()));
            }
            *self.value.lock().unwrap() = Some(secret.expose().to_owned());
            Ok(())
        }
        fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
            *self.value.lock().unwrap() = None;
            Ok(())
        }
    }

    /// Nexus answering `validate` for a premium account.
    struct Premium;

    impl raul_core::nexus::Transport for Premium {
        fn send(
            &self,
            _: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            Ok(raul_core::nexus::Response {
                status: 200,
                headers: Vec::new(),
                body: r#"{"user_id":7,"name":"Courier6","is_premium":true}"#.into(),
            })
        }
    }

    /// [`Premium`] that answers only once the test opens the gate, or after ten seconds.
    struct Held(Arc<std::sync::atomic::AtomicBool>);

    impl raul_core::nexus::Transport for Held {
        fn send(
            &self,
            request: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            for _ in 0..2000 {
                if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Premium.send(request)
        }
    }

    /// Nexus answering `validate` with a refusal (B24: the key does not work).
    struct Refused;

    impl raul_core::nexus::Transport for Refused {
        fn send(
            &self,
            _: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            Ok(raul_core::nexus::Response {
                status: 401,
                headers: Vec::new(),
                body: r#"{"message":"Invalid"}"#.into(),
            })
        }
    }

    /// Nexus that cannot be reached (B24: the check is not a success).
    struct Down;

    impl raul_core::nexus::Transport for Down {
        fn send(
            &self,
            _: &raul_core::nexus::Request,
        ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
            Err(raul_core::nexus::TransportError("no route to host".into()))
        }
    }

    const TYPED: &str = "typedKeyThatMustNeverShow42";

    /// The window on Settings with a keyring of its own, a configuration folder of its own and a fake Nexus.
    fn nexus_window(
        keyring: Arc<Memory>,
        name: &str,
    ) -> (egui_kittest::Harness<'static, App>, std::path::PathBuf) {
        check_window(keyring, name, Arc::new(Premium))
    }

    /// [`nexus_window`] with the Nexus transport of the test's choosing, so a refused key and a dead connection
    /// can be checked too (B24).
    fn check_window(
        keyring: Arc<Memory>,
        name: &str,
        transport: Arc<dyn raul_core::nexus::Transport + Send + Sync>,
    ) -> (egui_kittest::Harness<'static, App>, std::path::PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("raul-gui-nexus-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let deps = raul_ui_service::nexus::NexusDeps {
            keyring,
            transport,
            env: None,
        };
        let jobs = Jobs::new(Arc::new(Recording::default()))
            .scripted(&["config-list", "config-get", "config-set", "config-unset"])
            .with_context(raul_core::context::Context::new().with_config_folder(&dir))
            .with_nexus(deps);
        // The key status is not given: the page reads it as it does on its first visit.
        let fixture = Fixture::new(
            "nexus-live",
            Settings::with_nexus(State::loaded(partial_config()), nexus::State::default()),
        );
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        expand(&mut h, SECTION_NEXUS);
        (h, dir)
    }

    /// Steps the window until `done` holds (a job answers from a thread of its own), for up to about ten seconds,
    /// since a slow CI runner can take a few seconds to answer.
    fn until(
        h: &mut egui_kittest::Harness<'static, App>,
        done: impl Fn(&egui_kittest::Harness<'static, App>) -> bool,
    ) {
        for _ in 0..1000 {
            h.run_steps(2);
            if done(h) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let labels: Vec<String> = h
            .root()
            .query_all(egui_kittest::kittest::By::new())
            .filter_map(|n| {
                use egui_kittest::kittest::NodeT;
                n.accesskit_node()
                    .label()
                    .or_else(|| n.accesskit_node().value())
            })
            .collect();
        panic!("the window never showed the answer; it shows {labels:?}");
    }

    #[test]
    fn the_key_is_saved_checked_and_cleared_without_ever_being_shown() {
        let keyring = Arc::new(Memory::default());
        let gate = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (mut h, dir) = check_window(keyring.clone(), "flow", Arc::new(Held(gate.clone())));
        // The status is read when the section first shows: no key, so Clear and Check wait.
        until(&mut h, |h| h.query_by_label(NEXUS_NO_KEY).is_some());
        h.get_by_role_and_label(egui::Role::PasswordInput, LABEL_NEXUS_KEY)
            .click();
        h.run_steps(4);
        h.get_by_role_and_label(egui::Role::PasswordInput, LABEL_NEXUS_KEY)
            .type_text(TYPED);
        h.run_steps(4);
        // Nothing the window exposes holds the typed key, not even the field.
        let leaks = |h: &egui_kittest::Harness<'static, App>| {
            h.root()
                .query_all(egui_kittest::kittest::By::new())
                .any(|n| {
                    use egui_kittest::kittest::NodeT;
                    let a = n.accesskit_node();
                    [a.label(), a.value()]
                        .into_iter()
                        .flatten()
                        .any(|t| t.contains(TYPED))
                })
        };
        assert!(!leaks(&h), "the typed key is on screen");
        h.get_by_label(NEXUS_SAVE).click();
        // The check that follows the save is held at Nexus, so the footer still says the key was saved.
        until(&mut h, |h| h.query_by_label(NEXUS_SAVED).is_some());
        until(&mut h, |h| h.query_by_label(NEXUS_IN_KEYRING).is_some());
        assert_eq!(keyring.value.lock().unwrap().as_deref(), Some(TYPED));
        // The save checks the key by itself now (the demo does, B43): the account shows without a second click.
        gate.store(true, std::sync::atomic::Ordering::SeqCst);
        until(&mut h, |h| h.query_by_label("Courier6").is_some());
        assert!(h.query_all_by_label(NEXUS_PREMIUM).count() > 0, "premium");
        let settings = std::fs::read_to_string(dir.join("settings.toml")).unwrap();
        assert!(settings.contains("Courier6") && !settings.contains(TYPED));
        assert!(!leaks(&h));

        h.get_by_label(NEXUS_CHECK).click();
        until(&mut h, |h| {
            h.query_by_label(NEXUS_CHECKED_PREMIUM).is_some()
        });
        let settings = std::fs::read_to_string(dir.join("settings.toml")).unwrap();
        assert!(settings.contains("Courier6") && !settings.contains(TYPED));
        assert!(!leaks(&h));

        h.get_by_label(NEXUS_REMOVE).click();
        until(&mut h, |h| h.state().dialogs().is_open());
        h.get_by_label(NEXUS_REMOVE_ACTION).click();
        until(&mut h, |h| h.query_by_label(NEXUS_NO_KEY).is_some());
        assert_eq!(*keyring.value.lock().unwrap(), None);
        assert!(
            h.query_by_label("Courier6").is_none(),
            "the account is forgotten with the key"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn without_a_keyring_save_keeps_the_key_in_a_file_and_the_page_says_so() {
        let keyring = Arc::new(Memory {
            broken: true,
            ..Memory::default()
        });
        let (mut h, dir) = nexus_window(keyring, "file");
        until(&mut h, |h| h.query_by_label(NEXUS_NO_KEY).is_some());
        h.get_by_role_and_label(egui::Role::PasswordInput, LABEL_NEXUS_KEY)
            .click();
        h.run_steps(4);
        h.get_by_role_and_label(egui::Role::PasswordInput, LABEL_NEXUS_KEY)
            .type_text(TYPED);
        h.run_steps(4);
        h.get_by_label(NEXUS_SAVE_FILE).click();
        until(&mut h, |h| h.query_by_label(NEXUS_IN_FILE).is_some());
        let file = dir.join("nexus-api-key");
        assert_eq!(std::fs::read_to_string(file).unwrap().trim(), TYPED);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_hints_for_a_command_line_become_what_to_do_in_the_window() {
        for (said, shown) in [
            (
                "`Patch.esp` needs master(s) that are not active: Base.esp; enable them first or pass --with-masters",
                "`Patch.esp` needs master(s) that are not active: Base.esp. Turn those plugins on first.",
            ),
            (
                "active plugin(s) of other Mods need a plugin of `X`: A.esp; pass --force to remove it anyway",
                "active plugin(s) of other Mods need a plugin of `X`: A.esp. Turn those Mods off or remove them first.",
            ),
            (
                "cancelled; `raul ttw --resume` continues",
                "cancelled. Resume continues it.",
            ),
            ("nothing to hint", "nothing to hint"),
        ] {
            let got = without_command_hints(said);
            assert_eq!(got, shown);
            assert!(!got.contains("--") && !got.contains("`raul") && !got.contains("`nvmod"));
        }
    }

    fn settings_window(
        picker: crate::picker::Picker,
        exec: &Arc<Recording>,
    ) -> Harness<'static, App> {
        let mut fixture = fixtures().into_iter().find(|f| f.name == "full").unwrap();
        fixture.shell.picker = picker;
        let app = App::fixture(fixture, Jobs::new(exec.clone()).scripted(&["config-set"]));
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        h
    }

    #[test]
    fn a_dialog_answered_after_the_page_was_left_neither_blocks_other_pages_nor_applies_later() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Recording::default());
        let backend = Arc::new(Answers::held(Reply::Chosen("/late/folder".into())));
        let mut h = settings_window(Picker::with(backend.clone()), &exec);
        h.get_all_by_label(BROWSE).next().unwrap().click();
        h.run_steps(4);
        h.state_mut().open(View::Page(PageId::Versions));
        h.run_steps(4);
        assert!(
            h.state_mut().shell_mut().picker.is_open(),
            "a dialog that is really open still blocks a second one"
        );
        backend.release();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        h.run_steps(4);
        assert!(
            !h.state_mut().shell_mut().picker.is_open(),
            "the answer nobody collected does not block the other pages"
        );
        h.state_mut().open(View::Page(PageId::Settings));
        h.run_steps(8);
        assert!(
            writes(&exec).is_empty(),
            "the old answer is not applied when the page comes back"
        );
    }

    #[test]
    fn a_dialog_that_cannot_open_says_so_in_settings() {
        use crate::picker::{Picker, fake::Answers};
        let exec = Arc::new(Recording::default());
        let mut h = settings_window(
            Picker::with(Arc::new(Answers::failing_at_the_click())),
            &exec,
        );
        h.get_all_by_label(BROWSE).next().unwrap().click();
        // The answer comes from a thread of its own and is taken on a later frame: wait for what it says on screen.
        until(&mut h, |h| h.query_by_label_contains(NO_DIALOG).is_some());
        assert!(h.query_by_label_contains(NO_DIALOG).is_some());
        assert_eq!(writes(&exec), Vec::<Vec<String>>::new());
    }

    /// Answers `raul space`, `raul update auto` and `raul report bug` as the bug report and the free space need,
    /// the mod list as an empty list, and any other command with the configuration document. `fail_space` makes the
    /// free-space read fail (B30) and `mods_ok: false` makes the mod list unreadable (B40).
    #[derive(Default)]
    struct Reads {
        calls: Mutex<Vec<Vec<String>>>,
        fail_report: bool,
        fail_space: bool,
        mods_ok: bool,
    }

    impl Exec for Reads {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            let first = args.first().map(String::as_str);
            let (code, stdout, stderr) = match first {
                Some("space") if self.fail_space => {
                    (1, String::new(), "the folder could not be read".to_owned())
                }
                Some("space") => (0, r#"{"free_bytes":11000000000}"#.to_owned(), String::new()),
                Some("mods") if !self.mods_ok => (
                    0,
                    r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[],"error":null}"#
                        .to_owned(),
                    String::new(),
                ),
                Some("mods") => (0, r#"{"profile":"Default","mods":[]}"#.to_owned(), String::new()),
                Some("update") => (0, "update check at start: on\n".to_owned(), String::new()),
                Some("report") if self.fail_report => (1, String::new(), "the folder is read only".to_owned()),
                Some("report") => (0, String::new(), String::new()),
                _ => (
                    0,
                    r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[],"error":null}"#
                        .to_owned(),
                    String::new(),
                ),
            };
            Ok(Output {
                code: Some(code),
                stdout,
                stderr,
            })
        }
    }

    /// The `full` fixture on a window of its own, reading through `exec` and answering the picker with `picker`.
    fn reads_window<E: Exec + 'static + Send + Sync>(
        exec: &Arc<E>,
        picker: crate::picker::Picker,
    ) -> Harness<'static, App> {
        let mut fixture = fixtures().into_iter().find(|f| f.name == "full").unwrap();
        fixture.shell.picker = picker;
        let app = App::fixture(fixture, Jobs::new(exec.clone()));
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        h
    }

    fn called(exec: &Reads, words: &[&str]) -> bool {
        exec.calls.lock().unwrap().iter().any(|c| {
            c.iter()
                .map(String::as_str)
                .take(words.len())
                .eq(words.iter().copied())
        })
    }

    #[test]
    fn the_free_space_says_how_much_there_is_and_low_under_twenty_gigabytes() {
        assert_eq!(
            free_mark(142_000_000_000),
            (Mark::Ok, "142 GB free".to_owned())
        );
        assert_eq!(
            free_mark(11_000_000_000),
            (Mark::Warning, "11 GB free, low on space".to_owned())
        );
    }

    #[test]
    fn the_update_check_answer_is_on_or_off_and_nothing_else() {
        assert_eq!(parse_auto_check("update check at start: on\n"), Some(true));
        assert_eq!(parse_auto_check("update check at start: off"), Some(false));
        assert_eq!(parse_auto_check("something else"), None);
    }

    #[test]
    fn the_update_check_is_read_as_auto_and_written_as_auto_on_or_off() {
        assert_eq!(update_auto_command(None).words, ["update", "auto"]);
        assert_eq!(
            update_auto_command(Some(false)).words,
            ["update", "auto", "off"]
        );
        assert_eq!(
            update_auto_command(Some(true)).words,
            ["update", "auto", "on"]
        );
    }

    #[test]
    fn the_engine_channel_hint_follows_the_channel_the_source_reports() {
        assert_eq!(channel_hint(None), HINT_CHANNEL_STABLE);
        assert_eq!(channel_hint(Some(Channel::Stable)), HINT_CHANNEL_STABLE);
        assert_eq!(channel_hint(Some(Channel::Rolling)), HINT_CHANNEL_ROLLING);
    }

    #[test]
    fn the_sections_a_fixture_names_start_open_and_the_others_start_folded() {
        let ctx = egui::Context::default();
        seed_folds(&ctx, &["nexus"]);
        let all = folds(&ctx);
        assert_eq!(all.get("nexus"), Some(&true));
        assert_eq!(all.get("storage"), Some(&false));
        assert_eq!(all.get("advanced"), Some(&false));
        assert!(
            !all.contains_key("games"),
            "the game installations card starts open"
        );
    }

    #[test]
    fn the_storage_row_shows_the_free_space_raul_space_reads() {
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_STORAGE);
        until(&mut h, |h| {
            h.query_by_label_contains("11 GB free, low on space")
                .is_some()
        });
        assert!(called(
            &exec,
            &["space", "--folder", "/users/player/raul-storage"]
        ));
    }

    #[test]
    fn the_update_check_switch_reads_raul_update_auto_and_writes_the_change() {
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_UPDATES);
        until(&mut h, |_| called(&exec, &["update", "auto"]));
        h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK)
            .click();
        until(&mut h, |_| called(&exec, &["update", "auto", "off"]));
        assert!(called(&exec, &["update", "auto", "off"]));
    }

    #[test]
    fn the_engine_channel_row_shows_its_control_off_until_a_source_reads_it() {
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_UPDATES);
        assert!(h.query_by_label(LABEL_ENGINE_CHANNEL).is_some());
        assert!(h.query_by_label(CHANNEL_ROLLING).is_some());
    }

    #[test]
    fn the_start_again_row_asks_first_and_leads_to_the_setup_flow() {
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_ADVANCED);
        h.get_all_by_role_and_label(egui::accesskit::Role::Button, RUN_SETUP)
            .last()
            .unwrap()
            .click();
        h.run_steps(4);
        assert!(
            h.state().dialogs().is_open(),
            "the confirmation opens first"
        );
        assert_ne!(h.state_mut().view(), View::Flow(Flow::Setup));
        h.get_by_label(RUN_SETUP_ACTION).click();
        h.run_steps(4);
        assert_eq!(h.state_mut().view(), View::Flow(Flow::Setup));
    }

    #[test]
    fn the_about_row_opens_the_about_dialog() {
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_ADVANCED);
        h.get_all_by_role_and_label(egui::accesskit::Role::Button, OPEN_ABOUT)
            .last()
            .unwrap()
            .click();
        until(&mut h, |h| {
            h.query_by_label(crate::catalogue::ABOUT_TITLE).is_some()
        });
        assert!(h.query_by_label(crate::catalogue::ABOUT_TITLE).is_some());
    }

    #[test]
    fn the_install_row_starts_the_tale_of_two_wastelands_flow_when_it_is_not_installed() {
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        h.get_all_by_label(INSTALL_TTW).next().unwrap().click();
        h.run_steps(4);
        assert_eq!(h.state_mut().view(), View::Flow(Flow::Ttw));
    }

    /// Opens the bug report from the Advanced card.
    fn open_bug_report(h: &mut Harness<'static, App>) {
        expand(h, SECTION_ADVANCED);
        h.get_all_by_label(BUG_REPORT_BUTTON)
            .next()
            .unwrap()
            .click();
        h.run_steps(8);
    }

    #[test]
    fn the_bug_report_saves_the_zip_the_person_picks_through_raul_report_bug() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Reads::default());
        let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen(
            "/out/raul-bug-report.zip".into(),
        ))));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        assert!(h.query_by_label(crate::pages::bug_report::TITLE).is_some());
        h.get_by_label(crate::pages::bug_report::SAVE_ZIP).click();
        until(&mut h, |h| {
            h.query_by_label(crate::pages::bug_report::SAVED_TITLE)
                .is_some()
        });
        assert!(called(
            &exec,
            &["report", "bug", "-o", "/out/raul-bug-report.zip"]
        ));
        assert!(!called(
            &exec,
            &[
                "report",
                "bug",
                "-o",
                "/out/raul-bug-report.zip",
                "--hide-names"
            ]
        ));
    }

    #[test]
    fn the_bug_report_hides_mod_and_plugin_names_when_the_switch_is_on() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Reads::default());
        let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/out/r.zip".into()))));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        h.get_by_role_and_label(egui::Role::Switch, crate::pages::bug_report::HIDE)
            .click();
        h.run_steps(4);
        h.get_by_label(crate::pages::bug_report::SAVE_ZIP).click();
        until(&mut h, |_| {
            called(
                &exec,
                &["report", "bug", "-o", "/out/r.zip", "--hide-names"],
            )
        });
        assert!(called(
            &exec,
            &["report", "bug", "-o", "/out/r.zip", "--hide-names"]
        ));
    }

    #[test]
    fn cancelling_the_save_dialog_keeps_the_bug_report_choices() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Reads::default());
        let picker = Picker::with(Arc::new(Answers::new(Reply::Cancelled)));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        h.get_by_label(crate::pages::bug_report::SAVE_ZIP).click();
        h.run_steps(8);
        assert!(h.query_by_label(crate::pages::bug_report::TITLE).is_some());
        assert!(!called(&exec, &["report"]));
    }

    #[test]
    fn a_bug_report_that_cannot_be_written_says_why() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Reads {
            fail_report: true,
            ..Reads::default()
        });
        let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/out/r.zip".into()))));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        h.get_by_label(crate::pages::bug_report::SAVE_ZIP).click();
        until(&mut h, |h| {
            h.query_by_label_contains("the folder is read only")
                .is_some()
        });
        assert!(
            h.query_by_label_contains("the folder is read only")
                .is_some()
        );
    }

    #[test]
    fn a_save_dialog_that_cannot_open_says_so_in_the_bug_report() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Reads::default());
        let picker = Picker::with(Arc::new(Answers::new(Reply::Unavailable)));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        h.get_by_label(crate::pages::bug_report::SAVE_ZIP).click();
        // The dialog has its own words now (B32): it names no field, because the failed view has none.
        until(&mut h, |h| {
            h.query_by_label_contains(crate::pages::bug_report::NO_DIALOG_HERE)
                .is_some()
        });
        assert!(
            h.query_by_label_contains(crate::pages::bug_report::NO_DIALOG_HERE)
                .is_some()
        );
    }

    /// While the save dialog is open the form takes nothing, so no second dialog is asked for (B49).
    #[test]
    fn the_bug_report_form_is_read_only_while_the_save_dialog_is_open() {
        use crate::pages::bug_report::{CANCEL, HIDE, SAVE_ZIP, SAVED_TITLE};
        use crate::picker::{Picker, Reply, fake::Answers};
        use egui_kittest::kittest::NodeT;
        let exec = Arc::new(Reads::default());
        let backend = Arc::new(Answers::held(Reply::Chosen("/out/r.zip".into())));
        let mut h = reads_window(&exec, Picker::with(backend.clone()));
        open_bug_report(&mut h);
        h.get_by_label(SAVE_ZIP).click();
        until(&mut h, |h| {
            h.get_by_label(SAVE_ZIP).accesskit_node().is_disabled()
        });
        assert!(h.get_by_label(CANCEL).accesskit_node().is_disabled());
        assert!(
            h.get_by_role_and_label(egui::accesskit::Role::Switch, HIDE)
                .accesskit_node()
                .is_disabled(),
            "the choices cannot change under the answer"
        );
        h.get_by_label(SAVE_ZIP).click();
        h.run_steps(4);
        backend.release();
        until(&mut h, |h| h.query_by_label(SAVED_TITLE).is_some());
        assert_eq!(backend.asked.lock().unwrap().len(), 1, "asked once");
    }

    /// "Show in folder" hands the system the folder of the zip, its spaces encoded (B44).
    #[test]
    fn show_in_folder_opens_the_folder_of_the_zip() {
        use crate::pages::bug_report::{SAVE_ZIP, SAVED_TITLE, SHOW_FOLDER};
        use crate::picker::{Picker, Reply, fake::Answers};
        let exec = Arc::new(Reads::default());
        let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen(
            "/out/my reports/r.zip".into(),
        ))));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        h.get_by_label(SAVE_ZIP).click();
        until(&mut h, |h| h.query_by_label(SAVED_TITLE).is_some());
        h.run_steps(4);
        h.get_by_label(SHOW_FOLDER).click();
        assert_eq!(opened(&mut h), Some("file:///out/my%20reports".to_owned()));
    }

    /// The address the next frame asks the system to open.
    fn opened(h: &mut Harness<'static, App>) -> Option<String> {
        h.step();
        h.output()
            .platform_output
            .commands
            .iter()
            .find_map(|c| match c {
                egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
                _ => None,
            })
    }

    /// The demo's Download cache row names the Instance's downloads folder and opens it. There is no clean-up: no
    /// command does one.
    #[test]
    fn the_download_cache_row_names_the_folder_and_opens_it() {
        let mut h = window("full");
        expand(&mut h, SECTION_STORAGE);
        assert!(h.query_by_label(LABEL_DOWNLOAD_CACHE).is_some());
        let folder = download_cache("/users/player/raul-storage/instance");
        assert!(
            h.query_by_label(&folder.display().to_string()).is_some(),
            "the row says where the archives are"
        );
        assert!(h.query_by_label_contains("Clean up").is_none());
        h.get_by_label(OPEN_FOLDER).click();
        assert_eq!(
            opened(&mut h),
            Some("file:///users/player/raul-storage/instance/downloads".to_owned())
        );
    }

    /// The first read of the settings does not hold the window: the load returns while the read is still on its way,
    /// and the page shows that it is reading (A40, as LOD settings do).
    #[test]
    fn the_first_read_of_the_settings_does_not_hold_the_window() {
        struct Slow;
        impl Exec for Slow {
            fn run(&self, _: &[String]) -> Result<Output, String> {
                std::thread::sleep(std::time::Duration::from_millis(100));
                Err("late".to_owned())
            }
        }
        let mut jobs = Jobs::new(Arc::new(Slow)).scripted(&["config-list"]);
        let mut page = Settings::default();
        let mut shell = crate::pages::ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        page.load(&mut PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        });
        assert!(
            !jobs.wait_all(std::time::Duration::ZERO),
            "the load returned before the read ended"
        );
        assert_eq!(page.state_line(), STATE_READING);
        assert!(jobs.wait_all(std::time::Duration::from_secs(10)));
    }

    /// The waiting card of the first read has its spinner from the start: it asks for the next frame at once.
    #[test]
    fn the_waiting_card_of_the_first_read_spins_at_once() {
        /// Answers only once the test releases it, or after ten seconds.
        struct Unanswered(Arc<std::sync::atomic::AtomicBool>);
        impl Exec for Unanswered {
            fn run(&self, _: &[String]) -> Result<Output, String> {
                for _ in 0..2000 {
                    if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err("late".to_owned())
            }
        }
        let release = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let jobs = Jobs::new(Arc::new(Unanswered(Arc::clone(&release)))).scripted(&["config-list"]);
        let mut app = App::new(jobs);
        app.open(View::Page(PageId::Settings));
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(h.query_all_by_label(STATE_READING).count() > 0);
        assert_eq!(
            h.output().viewport_output[&egui::ViewportId::ROOT].repaint_delay,
            std::time::Duration::ZERO,
            "the spinner turns"
        );
        release.store(true, std::sync::atomic::Ordering::SeqCst);
        assert!(
            h.state_mut()
                .wait_for_jobs(std::time::Duration::from_secs(10))
        );
    }

    #[test]
    fn closing_the_bug_report_hides_it_without_saving() {
        use crate::picker::Picker;
        let exec = Arc::new(Reads::default());
        let mut h = reads_window(&exec, Picker::default());
        open_bug_report(&mut h);
        h.get_by_label(crate::pages::bug_report::CANCEL).click();
        h.run_steps(8);
        assert!(h.query_by_label(crate::pages::bug_report::TITLE).is_none());
        assert!(!called(&exec, &["report"]));
    }

    /// Answers `raul report bug` slowly, so the Making state of the dialog can be seen and left.
    struct SlowReport(Arc<Reads>);

    impl Exec for SlowReport {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args.first().map(String::as_str) == Some("report") {
                std::thread::sleep(std::time::Duration::from_millis(400));
            }
            self.0.run(args)
        }
    }

    /// The Making dialog shows that it works and can be left: Cancel closes it while the report runs (B31).
    #[test]
    fn the_making_bug_report_says_it_works_and_can_be_left() {
        use crate::picker::{Picker, Reply, fake::Answers};
        let reads = Arc::new(Reads::default());
        let exec = Arc::new(SlowReport(reads.clone()));
        let picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/out/r.zip".into()))));
        let mut h = reads_window(&exec, picker);
        open_bug_report(&mut h);
        h.get_by_label(crate::pages::bug_report::SAVE_ZIP).click();
        until(&mut h, |h| {
            h.query_by_label(crate::pages::bug_report::BUSY_TITLE)
                .is_some()
        });
        h.get_by_label(crate::pages::bug_report::CANCEL).click();
        // The report goes on for its 400 ms; while it does, the dialog stays closed and the Saved view,
        // which the job's answer would bring, is never shown.
        let mut seen = Vec::new();
        for _ in 0..100 {
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(10));
            if h.query_by_label(crate::pages::bug_report::TITLE).is_some()
                || h.query_by_label(crate::pages::bug_report::SAVED_TITLE)
                    .is_some()
            {
                seen.push(true);
            }
        }
        assert!(
            seen.is_empty(),
            "the closed dialog came back while the report ran"
        );
        assert!(called(&reads, &["report"]), "the report itself went on");
    }

    /// A Nexus whose key is refused, or that cannot be reached, is not a success: the footer and the account row
    /// say so (B24).
    #[test]
    fn a_refused_or_unreachable_check_is_not_a_success() {
        for (transport, toast, why) in [
            (
                Arc::new(Refused) as Arc<dyn raul_core::nexus::Transport + Send + Sync>,
                NEXUS_REFUSED_TOAST,
                NEXUS_REFUSED_ROW,
            ),
            (
                Arc::new(Down) as Arc<dyn raul_core::nexus::Transport + Send + Sync>,
                NEXUS_OFFLINE_TOAST,
                NEXUS_OFFLINE_ROW,
            ),
        ] {
            let keyring = Arc::new(Memory::default());
            let (mut h, dir) = check_window(keyring, "check-fails", transport);
            until(&mut h, |h| h.query_by_label(NEXUS_NO_KEY).is_some());
            h.get_by_role_and_label(egui::Role::PasswordInput, LABEL_NEXUS_KEY)
                .click();
            h.run_steps(4);
            h.get_by_role_and_label(egui::Role::PasswordInput, LABEL_NEXUS_KEY)
                .type_text(TYPED);
            h.run_steps(4);
            // The save checks the key by itself (B43); this check does not succeed.
            h.get_by_label(NEXUS_SAVE).click();
            until(&mut h, |h| h.query_by_label(toast).is_some());
            assert!(
                h.query_by_label_contains(why).is_some(),
                "the account row says why the account is not known"
            );
            assert!(
                h.query_all_by_label(NEXUS_NOT_CHECKED_SHORT).count() > 0,
                "the account is not checked"
            );
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn the_engine_channel_cannot_be_clicked_until_the_toolbox_can_set_it() {
        use egui_kittest::kittest::NodeT;
        let mut page = Settings::with(State::loaded(demo_config()));
        page.ttw_installed = Some(true);
        let page = page.with_parts(Arc::new(FakeParts::demo()));
        let app = App::fixture(
            Fixture::new("channel-reason", page),
            Jobs::new(Arc::new(Reads::default())),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        expand(&mut h, SECTION_UPDATES);
        assert!(h.query_by_label(LABEL_ENGINE_CHANNEL).is_some());
        assert!(
            h.get_by_label(CHANNEL_ROLLING)
                .accesskit_node()
                .is_disabled(),
            "the channel control is disabled"
        );
        assert!(
            h.query_by_label_contains(CHANNEL_READ_ONLY).is_some(),
            "the row says why"
        );
    }

    /// Answers `raul detect` slowly and everything else as [`Reads`] does.
    struct SlowFind(Arc<Reads>);

    impl Exec for SlowFind {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args.first().map(String::as_str) == Some("detect") {
                std::thread::sleep(std::time::Duration::from_millis(400));
                return Ok(Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "no game found".to_owned(),
                });
            }
            self.0.run(args)
        }
    }

    #[test]
    fn find_shows_that_it_is_looking_and_cannot_be_pressed_while_it_runs() {
        use egui_kittest::kittest::NodeT;
        let reads = Arc::new(Reads::default());
        let exec = Arc::new(SlowFind(reads));
        let fixture = fixtures().into_iter().find(|f| f.name == "full").unwrap();
        let app = App::fixture(fixture, Jobs::new(exec).scripted(&["detect"]));
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        h.get_all_by_label(FIND).next().unwrap().click();
        h.run_steps(2);
        assert!(
            h.query_by_label(MARK_LOOKING).is_some(),
            "the row says it is looking"
        );
        assert!(
            h.get_all_by_label(FIND)
                .next()
                .unwrap()
                .accesskit_node()
                .is_disabled(),
            "Find waits for the answer"
        );
        until(&mut h, |h| h.query_by_label(MARK_NOT_SAVED).is_some());
    }

    #[test]
    fn a_failed_free_space_read_is_not_a_found_mark_and_can_be_asked_again() {
        let exec = Arc::new(Reads {
            fail_space: true,
            ..Reads::default()
        });
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_STORAGE);
        until(&mut h, |h| h.query_by_label(MARK_SPACE_UNKNOWN).is_some());
        assert!(
            h.query_by_label_contains("GB free").is_none(),
            "a failed read is not a green Found"
        );
        let spaces = |exec: &Arc<Reads>| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.first().map(String::as_str) == Some("space"))
                .count()
        };
        let before = spaces(&exec);
        h.get_by_label(RETRY).click();
        until(&mut h, |_| spaces(&exec) > before);
    }

    /// Where a game row's path field was drawn, as its box and its text.
    fn path_field(h: &Harness<'static, App>, label: &str) -> crate::widgets::FieldGeometry {
        h.ctx
            .data(|d| d.get_temp(path_field_id(label)))
            .expect("the path field was drawn")
    }

    #[test]
    fn the_game_rows_line_up_on_the_right_and_the_path_field_fills_the_row() {
        use egui_kittest::kittest::NodeT;
        let h = window("partial");
        let fnv = path_field(&h, LABEL_NEW_VEGAS);
        let fo3 = path_field(&h, LABEL_FALLOUT3);
        // The fields share both edges, and fill the row up to the label (not a fixed 340 wide).
        assert!((fnv.field.min.x - fo3.field.min.x).abs() < 0.5);
        assert!((fnv.field.max.x - fo3.field.max.x).abs() < 0.5);
        assert!(fnv.field.width() > 400.0, "width {}", fnv.field.width());
        // The row's controls end at the same x in every row: Browse, and the status column of the TTW row too.
        let bounds = |label: &str| {
            h.get_all_by_label(label)
                .find_map(|n| n.accesskit_node().raw_bounds())
                .unwrap_or_else(|| panic!("{label} is drawn"))
        };
        let right = |label: &str| bounds(label).x1;
        // The status words start where their column starts, which is the same x when the columns end together.
        let found = bounds(MARK_FOUND).x0;
        let ttw = bounds(MARK_NOT_INSTALLED).x0;
        assert!(
            (found - ttw).abs() < 1.0,
            "status columns: {found} and {ttw}"
        );
        // The buttons before the status line up with the Find button of the rows above.
        let find = right(FIND);
        let install = right(INSTALL_TTW);
        assert!(
            (find - install).abs() < 1.0,
            "Find ends at {find}, Install at {install}"
        );
        // The text keeps its padding from the field's edges.
        assert!(fnv.text.min.x >= fnv.field.min.x + 8.0, "{fnv:?}");
        assert!(fnv.text.max.x <= fnv.field.max.x - 8.0 + 0.5, "{fnv:?}");
    }

    #[test]
    fn the_status_column_is_fixed_so_the_buttons_do_not_move_between_rows() {
        use egui_kittest::kittest::NodeT;
        let h = window("partial");
        let x1s: Vec<f64> = h
            .query_all_by_label(BROWSE)
            .filter_map(|b| b.accesskit_node().raw_bounds().map(|r| r.x1))
            .collect();
        assert!(x1s.len() >= 2, "the game rows and the storage row");
        // "Found" and "Not set" have different widths; the Browse buttons do not move (the demo's fixed column).
        assert!(
            (x1s[0] - x1s[1]).abs() < 0.5,
            "Browse moved between rows: {x1s:?}"
        );
    }

    #[test]
    fn a_failed_update_check_setting_is_said_and_can_be_read_again() {
        use egui_kittest::kittest::NodeT;
        /// Records every call, so the retry can be counted (B35: the setting can be read again).
        struct Broken {
            calls: Mutex<Vec<Vec<String>>>,
        }
        impl Exec for Broken {
            fn run(&self, args: &[String]) -> Result<Output, String> {
                self.calls.lock().unwrap().push(args.to_vec());
                if args.first().map(String::as_str) == Some("update") {
                    return Ok(Output {
                        code: Some(1),
                        stdout: String::new(),
                        stderr: "the setting file is read only".to_owned(),
                    });
                }
                Reads::default().run(args)
            }
        }
        let exec = Arc::new(Broken {
            calls: Mutex::new(Vec::new()),
        });
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_UPDATES);
        until(&mut h, |h| {
            h.query_by_label(AUTO_CHECK_UNREAD.what).is_some()
        });
        assert!(
            h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK)
                .accesskit_node()
                .is_disabled(),
            "the switch is off with the reason shown"
        );
        let reads = |exec: &Arc<Broken>| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.first().map(String::as_str) == Some("update"))
                .count()
        };
        let before = reads(&exec);
        h.get_by_label(RETRY).click();
        until(&mut h, |_| reads(&exec) > before);
    }

    #[test]
    fn an_update_check_answer_nobody_understands_is_said_in_words_under_both_rows() {
        use egui_kittest::kittest::NodeT;
        /// The update command goes through but answers something else than the setting.
        struct Odd;
        impl Exec for Odd {
            fn run(&self, args: &[String]) -> Result<Output, String> {
                if args.first().map(String::as_str) == Some("update") {
                    return Ok(Output {
                        code: Some(0),
                        stdout: "{}".to_owned(),
                        stderr: String::new(),
                    });
                }
                Reads::default().run(args)
            }
        }
        let mut h = reads_window(&Arc::new(Odd), crate::picker::Picker::default());
        expand(&mut h, SECTION_UPDATES);
        until(&mut h, |h| {
            h.query_by_label(AUTO_CHECK_UNREAD.what).is_some()
        });
        assert!(
            h.query_by_label_contains(AUTO_CHECK_NOT_UNDERSTOOD)
                .is_some()
        );
        assert!(h.query_by_label_contains("exited with code").is_none());
        let top = |label: &str| {
            h.get_by_label(label)
                .accesskit_node()
                .raw_bounds()
                .expect("the label has bounds")
                .y0
        };
        assert!(
            top(AUTO_CHECK_UNREAD.what) > top(LABEL_ENGINE_CHANNEL),
            "the error does not part the rows of the card"
        );
    }

    #[test]
    fn a_failed_write_of_the_update_check_says_so_instead_of_flipping_back_silently() {
        /// Records every call (B35). The read of the setting goes through; only the write is refused.
        struct BrokenWrite {
            calls: Mutex<Vec<Vec<String>>>,
        }
        impl Exec for BrokenWrite {
            fn run(&self, args: &[String]) -> Result<Output, String> {
                self.calls.lock().unwrap().push(args.to_vec());
                if args.first().map(String::as_str) == Some("update") {
                    if args.len() > 2 {
                        return Ok(Output {
                            code: Some(1),
                            stdout: String::new(),
                            stderr: "the setting file is read only".to_owned(),
                        });
                    }
                    return Ok(Output {
                        code: Some(0),
                        stdout: "update check at start: on\n".to_owned(),
                        stderr: String::new(),
                    });
                }
                Reads::default().run(args)
            }
        }
        let exec = Arc::new(BrokenWrite {
            calls: Mutex::new(Vec::new()),
        });
        let mut h = reads_window(&exec, crate::picker::Picker::default());
        expand(&mut h, SECTION_UPDATES);
        until(&mut h, |_| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.first().map(String::as_str) == Some("update"))
        });
        h.get_by_role_and_label(egui::Role::Switch, LABEL_AUTO_CHECK)
            .click();
        until(&mut h, |h| {
            h.query_by_label(AUTO_CHECK_NOT_SAVED.what).is_some()
        });
    }

    #[test]
    fn a_mod_list_that_cannot_be_read_is_not_a_not_installed_row() {
        // The mod list read runs through the command line, so the test scripts it and answers it with a document
        // that is not a mod list.
        let exec = Arc::new(Reads {
            mods_ok: false,
            ..Reads::default()
        });
        let mut jobs = Jobs::new(exec).scripted(&["mods-list"]);
        let mut page = Settings::with(State::loaded(partial_config()));
        let mut shell = crate::pages::ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            page.read_ttw(&mut cx);
        }
        jobs.wait_all(std::time::Duration::from_millis(500));
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            page.take_answers(&mut cx);
        }
        assert!(page.ttw_installed.is_none(), "the list was not read");
        let app = App::fixture(Fixture::new("ttw-unknown", page), jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        assert!(h.query_by_label(MARK_TTW_UNKNOWN).is_some());
        assert!(h.query_by_label(TTW_READ_AGAIN).is_some());
        assert!(
            h.query_by_label(INSTALL_TTW).is_none(),
            "no install is offered for an unknown state"
        );
    }

    #[test]
    fn a_browse_without_a_dialog_says_so_too() {
        use crate::picker::Picker;
        let exec = Arc::new(Recording::default());
        let mut h = settings_window(Picker::default(), &exec);
        h.get_all_by_label(BROWSE).next().unwrap().click();
        h.run_steps(8);
        assert!(
            h.query_by_label_contains(NO_DIALOG).is_some(),
            "the row says that no dialog can open"
        );
        assert_eq!(writes(&exec), Vec::<Vec<String>>::new());
    }
}
