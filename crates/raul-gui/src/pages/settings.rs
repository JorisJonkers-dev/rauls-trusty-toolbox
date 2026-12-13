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
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;
use raul_ui_service::registry;

crate::texts!(TEXTS {
    STATE_SAVES = "Changes save as you go";
    STATE_READING = "Reading the settings";
    STATE_UNREADABLE = "The settings could not be read";
    STATE_SAVING = "Saving";
    FIND = "Find";
    BROWSE = "Browse…";
    NO_DIALOG = "No file dialog can open here. Type the path in the field instead.";
    LABEL_TTW_MOD = "Tale of Two Wastelands";
    MARK_ADDED = "Added";
    SHOW_IN_MODS = "Show in Mods";
    NOT_FOUND = "No {game} folder found.";
    SECTION_GAMES = "Game installations";
    SECTION_STORAGE = "Toolbox storage";
    SECTION_NEXUS = "Nexus Mods";
    SECTION_SETUP = "Setup";
    SECTION_APPEARANCE = "Appearance";
    LABEL_HIGH_CONTRAST = "High contrast";
    HINT_HIGH_CONTRAST = "Black background, outlines on every block.";
    LABEL_LARGER_TEXT = "Larger text";
    LABEL_REDUCE_MOTION = "Reduce motion";
    HINT_REDUCE_MOTION = "Spinners pulse, bars stay still.";
    SECTION_ABOUT = "About and notices";
    LABEL_NEW_VEGAS = "Fallout: New Vegas";
    LABEL_FALLOUT3 = "Fallout 3";
    LABEL_TTW_PACKAGE = "TTW installer";
    LABEL_STORAGE = "Storage folder";
    LABEL_INSTANCE = "Instance";
    HINT_REQUIRED = "Required";
    HINT_FALLOUT3 = "Only for TTW";
    HINT_TTW_PACKAGE = "The package you downloaded";
    HINT_STORAGE = "Holds everything the Toolbox makes";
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
    RUN_SETUP = "Run setup again";
    RUN_SETUP_NOTE = "Walks through the game folder, TTW, the engine and a quick check. Nothing in your game folder changes.";
    OPEN_ABOUT = "About and notices";
    ABOUT_NOTE = "What the Toolbox is, and every bundled asset with its licence.";
    RETRY = "Try again";
    LABEL_NEXUS_KEY = "Nexus key";
    HINT_NEXUS_KEY = "Checks your account. Automatic downloads with Premium are planned.";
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
    NEXUS_PLANNED = "Planned";
    NEXUS_BY_HAND = "By hand";
    NEXUS_NOT_KNOWN = "Not known yet";
    NEXUS_ENV_HINT = "Change it where it is set";
    NEXUS_NO_KEYRING_HINT = "This computer has no keyring";
    NEXUS_DOWNLOADS_PLANNED = "Planned: the Toolbox will download the files of a Mod list for you. Until then you download by hand.";
    NEXUS_DOWNLOADS_HAND = "Free accounts download by hand. The Toolbox picks the file up.";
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
    NEXUS_NO_KEY = "No key";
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
    NEXUS_NO_PREMIUM_NOTE = "Without premium, Nexus Mods files are downloaded by hand.";
    NEXUS_SAVED = "Nexus Mods API key saved.";
    NEXUS_CLEARED = "Nexus Mods API key removed.";
    NEXUS_CHECKED_FOR = "Nexus Mods API key checked for {name}.";
    NEXUS_UNREADABLE = "Nexus Mods API key: {problem}";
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
});

/// The id of the dialog that asks whether to remove the Nexus key.
const NEXUS_REMOVE_DIALOG: &str = "settings-nexus-remove";
/// The page of Nexus Mods where a person makes an API key.
const NEXUS_KEY_PAGE: &str = "https://www.nexusmods.com/users/myaccount?tab=api";

/// The Settings page.
#[derive(Debug, Default)]
pub struct Settings {
    /// Its toolkit-free state.
    pub state: State,
    /// The Game settings card: the Profile's window size, V-sync and frame rate cap.
    pub display: super::game_display::GameDisplay,
    /// The Nexus API key section: its status, what is typed and what runs.
    pub nexus: nexus::State,
    /// Whether the saved key is being replaced: the field shows again.
    nexus_replacing: bool,
    /// Whether TTW is installed as a Mod; `None` until the mod list was read.
    ttw_installed: Option<bool>,
    pending: Pending<Job>,
    nexus_pending: Pending<Op>,
    visits: Visits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    List,
    Save(Key),
    Find(Key),
    /// The mod list, to know whether TTW is installed as a Mod.
    Mods,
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
            display: super::game_display::GameDisplay::with(fixture_display()),
            ..Settings::default()
        }
    }

    fn load(&mut self, cx: &mut PageCx<'_>, first: bool) {
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::List, id);
                self.state.config = Fetch::Loading;
                if first {
                    settle(cx.jobs);
                }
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
                Job::Mods => {
                    if let Ok(out) = &result
                        && let Ok((_, mods)) = parse_list(&out.stdout)
                    {
                        self.ttw_installed = Some(mods.iter().any(|m| m.name == TTW_MOD));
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
    /// field here and lives only in the job.
    fn start_nexus(&mut self, cx: &mut PageCx<'_>, op: Op) {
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
                        return;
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
        } else {
            let why = msg::JOB_NOT_STARTED.what.to_owned();
            if op == Op::Idle {
                self.nexus.status = Fetch::Failed(why);
            } else {
                self.nexus.failed = Some(why);
            }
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
                    self.nexus.failed = None;
                    self.nexus.status = Fetch::Ready(status);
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
            self.display.refresh();
            if !self.nexus.busy() && !self.nexus.status.is_pending() {
                self.nexus.status = Fetch::Idle;
            }
        }
        if self.state.config == Fetch::Idle {
            let first = !self.visits.loaded;
            self.visits.loaded = true;
            self.load(cx, first);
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
            Fetch::Ready(config) => {
                let instance = config.get(Key::Instance).map(str::to_owned);
                self.form(ui, cx, instance.as_deref());
            }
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

    #[allow(clippy::too_many_lines)]
    fn form(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, instance: Option<&str>) {
        let mut leave = None;
        let mut find = None;
        let mut browse = None;
        let dialog = cx.shell.picker.available();
        self.take_picked(cx);
        let ttw_added = self.ttw_installed == Some(true);
        section(ui, "games", SECTION_GAMES, |ui| {
            for key in [Key::NewVegas, Key::Fallout3] {
                if let Some(f) = self.state.field_mut(key) {
                    let act = path_row(
                        ui,
                        f,
                        label_of(key),
                        hint_of(key),
                        required(key),
                        true,
                        dialog,
                    );
                    if act.leave {
                        leave = Some(key);
                    }
                    if act.find {
                        find = Some(key);
                    }
                    if act.browse {
                        browse = Some(key);
                    }
                }
            }
            if ttw_added {
                ttw_mod_row(ui, cx);
            } else if let Some(f) = self.state.field_mut(Key::TtwPackage) {
                let act = installer_row(ui, f, dialog);
                if act.leave {
                    leave = Some(Key::TtwPackage);
                }
                if act.browse {
                    browse = Some(Key::TtwPackage);
                }
            }
        });
        self.path_errors(ui, &[Key::NewVegas, Key::Fallout3, Key::TtwPackage]);
        section(ui, "storage", SECTION_STORAGE, |ui| {
            if let Some(f) = self.state.field_mut(Key::StorageRoot) {
                let act = path_row(ui, f, LABEL_STORAGE, HINT_STORAGE, true, false, dialog);
                if act.leave {
                    leave = Some(Key::StorageRoot);
                }
                if act.browse {
                    browse = Some(Key::StorageRoot);
                }
            }
            value_row(ui, LABEL_INSTANCE, HINT_INSTANCE, instance, true);
            // The installer path stays reachable once TTW is a Mod: it is only needed to install again.
            if ttw_added && let Some(f) = self.state.field_mut(Key::TtwPackage) {
                let act = installer_row(ui, f, dialog);
                if act.leave {
                    leave = Some(Key::TtwPackage);
                }
                if act.browse {
                    browse = Some(Key::TtwPackage);
                }
            }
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
        self.display.ui(ui, cx, instance);
        self.nexus_section(ui, cx);
        section(ui, "appearance", SECTION_APPEARANCE, |ui| {
            let before = theme::display(ui.ctx());
            let mut now = before;
            switch_row(
                ui,
                LABEL_HIGH_CONTRAST,
                HINT_HIGH_CONTRAST,
                &mut now.high_contrast,
            );
            switch_row(ui, LABEL_LARGER_TEXT, "", &mut now.larger_text);
            switch_row(
                ui,
                LABEL_REDUCE_MOTION,
                HINT_REDUCE_MOTION,
                &mut now.reduce_motion,
            );
            // The shell saves the display in the state file after the frame.
            if now != before {
                theme::apply(ui.ctx(), now);
            }
        });
        section(ui, "setup", SECTION_SETUP, |ui| {
            let mut go = false;
            Row {
                title: RUN_SETUP,
                sub: Some(RUN_SETUP_NOTE),
                selected: false,
            }
            .show(ui, |ui| {
                go = widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Refresh), RUN_SETUP)
                    .clicked();
            });
            if go {
                cx.shell.restart_setup = true;
                cx.shell.go_to = Some(View::Flow(Flow::Setup));
            }
        });
        section(ui, "about", SECTION_ABOUT, |ui| {
            let mut open = false;
            Row {
                title: OPEN_ABOUT,
                sub: Some(ABOUT_NOTE),
                selected: false,
            }
            .show(ui, |ui| {
                open = widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Info), OPEN_ABOUT)
                    .clicked();
            });
            if open {
                cx.dialogs.open(shell::about());
            }
        });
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

/// A row with a muted, truncated value at its end (the instance, the settings file).
fn value_row(ui: &mut egui::Ui, title: &str, sub: &str, value: Option<&str>, mono: bool) {
    let t = theme::display(ui.ctx()).tokens();
    Row {
        title,
        sub: (!sub.is_empty()).then_some(sub),
        selected: false,
    }
    .show(ui, |ui| {
        // The value ends where the title and its hint end, so a long path is elided instead of running over them.
        let base = theme::base(ui.ctx());
        let widest = [title, sub]
            .iter()
            .map(|s| {
                ui.painter()
                    .layout_no_wrap(
                        (*s).to_owned(),
                        egui::FontId::proportional(base),
                        t.text.color(),
                    )
                    .size()
                    .x
            })
            .fold(0.0_f32, f32::max);
        let room = (ui.available_width() - widest - crate::layout::ROW_PARTS_GAP).max(80.0);
        ui.set_max_width(room);
        let text = value.unwrap_or(MARK_NOT_SET);
        let rich = if value.is_some() {
            let r = RichText::new(text).color(t.text.color());
            if mono { r.monospace() } else { r }
        } else {
            RichText::new(text).color(t.muted.color())
        };
        ui.add(egui::Label::new(rich).truncate())
            .on_hover_text(text);
    });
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
    .show(ui, |ui| {
        widgets::switch(ui, on, title);
    });
}

/// One path row: label and hint, the path in a monospace field, and its state as a tag. Saving, the refusal and
/// what leaving the field does are as before. Returns true when the field was left with a change to save.
fn path_row(
    ui: &mut egui::Ui,
    f: &mut Field,
    label: &str,
    hint: &str,
    required: bool,
    find: bool,
    dialog: bool,
) -> PathAction {
    let mut act = PathAction::default();
    let mut browse = false;
    Row {
        title: label,
        sub: Some(hint),
        selected: false,
    }
    .show(ui, |ui| {
        let t = theme::display(ui.ctx()).tokens();
        let (mark, word) = match &f.save {
            Save::Saving => (Mark::Working, MARK_SAVING),
            Save::Refused(_) | Save::Failed(_) => (Mark::Problem, MARK_NOT_SAVED),
            Save::Idle if f.saved.is_some() => (Mark::Ok, MARK_FOUND),
            Save::Idle if required => (Mark::Warning, MARK_NOT_SET),
            Save::Idle => (Mark::Unset, MARK_NOT_SET),
        };
        super::home::mark(ui, &t, mark, word);
        if find {
            let can = available(&detect_command());
            let go = ui.add_enabled_ui(can, |ui| {
                widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Search), FIND)
            });
            act.find = go.inner.clicked();
        }
        browse = widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Folder), BROWSE).clicked();
        quiet_edit(ui);
        let saving = f.save == Save::Saving;
        let edit = egui::TextEdit::singleline(&mut f.draft)
            .font(egui::TextStyle::Monospace)
            .hint_text(MARK_NOT_SET)
            .desired_width((ui.available_width() - 200.0).clamp(80.0, 340.0));
        let response = ui.add_enabled(!saving, edit).accessible_name(label);
        act.browse = browse && dialog && !saving;
        if browse && !dialog && !saving {
            // No dialog can open here, so Browse is typed-path editing, as on the TTW page: it puts the cursor in the
            // field.
            response.request_focus();
        }
        if !f.draft.is_empty() {
            response.clone().on_hover_text(f.draft.clone());
        }
        // Enter also leaves a single-line field, so both save.
        if response.lost_focus() && f.changed() && !saving {
            act.leave = true;
        }
    });
    act
}

/// The TTW installer path row.
fn installer_row(ui: &mut egui::Ui, f: &mut Field, dialog: bool) -> PathAction {
    let key = Key::TtwPackage;
    path_row(ui, f, label_of(key), hint_of(key), false, false, dialog)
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
        show = widgets::small_button(ui, ButtonKind::Ghost, SHOW_IN_MODS).clicked();
        let t = theme::display(ui.ctx()).tokens();
        super::home::mark(ui, &t, Mark::Ok, MARK_ADDED);
    });
    if show {
        // The Mods page opens with the Tale of Two Wastelands row selected.
        cx.shell.task = Some(super::Task::OpenMod(TTW_MOD.to_owned()));
        cx.shell.go_to = Some(View::Page(PageId::Mods));
    }
}

/// What a path row asks for this frame.
#[derive(Debug, Default, Clone, Copy)]
struct PathAction {
    /// The field was left with a change to save.
    leave: bool,
    /// Find was pressed.
    find: bool,
    /// Browse was pressed and a dialog can open: the page asks the shell's picker.
    browse: bool,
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
            .show(ui, |ui| match (self.nexus.op, field) {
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
                    let edit = egui::TextEdit::singleline(&mut self.nexus.draft.0)
                        .password(true)
                        .hint_text(hint)
                        .desired_width((ui.available_width() - 200.0).clamp(80.0, 250.0));
                    let response = ui.add_enabled(!busy, edit).accessible_name(LABEL_NEXUS_KEY);
                    enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                }
                (_, false) => {
                    let outside = status.source == Some(Source::Env);
                    ui.add_enabled_ui(!outside && !busy, |ui| {
                        if widgets::small_button_icon(
                            ui,
                            ButtonKind::Ghost,
                            Some(Icon::Trash),
                            NEXUS_REMOVE,
                        )
                        .clicked()
                        {
                            remove = true;
                        }
                        if widgets::small_button(ui, ButtonKind::Ghost, NEXUS_REPLACE).clicked() {
                            replace = Some(true);
                        }
                    });
                    // What is stored is never read, so the field shows a mask and nothing of the key.
                    let text = if outside { NEXUS_OUTSIDE } else { NEXUS_MASK };
                    nexus_mask(ui, &t, text);
                }
            });
            if let Some(on) = replace {
                self.nexus_replacing = on;
                self.nexus.draft.0.clear();
            }
            if remove {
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
                self.nexus_account(ui, &t, &status, busy, &mut ask);
            }
            if let Some(problem) = &status.problem {
                error_block(ui, &t, &NEXUS_UNREAD, Some(problem));
            }
        });
        if let Some(ask) = ask {
            self.start_nexus(cx, ask);
        }
    }

    /// The rows under the key once there is one: the account and its Check, where the key is kept and what the
    /// downloads are.
    fn nexus_account(
        &self,
        ui: &mut egui::Ui,
        t: &Tokens,
        status: &KeyStatus,
        busy: bool,
        ask: &mut Option<Op>,
    ) {
        let checking = self.nexus.op == Op::Checking;
        let premium = status.is_premium;
        let user = status.user_name.as_deref();
        let failed = self.nexus.failed.as_deref();
        Row {
            title: LABEL_NEXUS_ACCOUNT,
            sub: failed,
            selected: false,
        }
        .show(ui, |ui| {
            ui.add_enabled_ui(!busy, |ui| {
                if widgets::small_button_icon(
                    ui,
                    ButtonKind::Ghost,
                    Some(Icon::Refresh),
                    NEXUS_CHECK,
                )
                .clicked()
                {
                    *ask = Some(Op::Checking);
                }
            });
            if checking {
                super::home::mark(ui, t, super::home::Mark::Working, NEXUS_CHECKING_SHORT);
            } else if failed.is_some() {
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
        .show(ui, |ui| {
            widgets::tag_icon(ui, Tone::Neutral, Some(kept_icon), kept);
        });
        // Automatic downloads are planned (#685): the page says so and nothing here pretends otherwise.
        let (sub, tag_text, tone, icon) = match premium {
            Some(true) => (
                NEXUS_DOWNLOADS_PLANNED,
                NEXUS_PLANNED,
                Tone::Info,
                Some(Icon::Clock),
            ),
            Some(false) => (NEXUS_DOWNLOADS_HAND, NEXUS_BY_HAND, Tone::Info, None),
            None => ("", NEXUS_NOT_KNOWN, Tone::Neutral, None),
        };
        Row {
            title: LABEL_NEXUS_DOWNLOADS,
            sub: (!sub.is_empty()).then_some(sub),
            selected: false,
        }
        .show(ui, |ui| {
            widgets::tag_icon(ui, tone, icon, tag_text);
        });
    }
}

/// The mask in the place of a saved key: a dark inset like the field, with nothing of the key.
fn nexus_mask(ui: &mut egui::Ui, t: &Tokens, text: &str) {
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

/// The tag at the right end of the Nexus section's header: where the key stands.
fn nexus_badge(status: &KeyStatus, failed: bool) -> (Tone, Option<Icon>, &'static str) {
    if !status.key_set() {
        return (Tone::Neutral, None, NEXUS_NO_KEY);
    }
    if failed {
        return (Tone::Warn, None, NEXUS_NOT_CHECKED_SHORT);
    }
    match status.is_premium {
        Some(true) => (Tone::Ok, Some(Icon::Star), NEXUS_PREMIUM),
        Some(false) => (Tone::Info, None, NEXUS_FREE),
        None => (Tone::Neutral, None, NEXUS_KEY_SAVED),
    }
}

/// The footer line after a Save, Clear or Check, or after the status was read.
fn nexus_text(op: Op, status: &KeyStatus) -> String {
    match op {
        Op::Saving => NEXUS_SAVED.to_owned(),
        Op::Clearing => NEXUS_CLEARED.to_owned(),
        Op::Checking => {
            NEXUS_CHECKED_FOR.replace("{name}", status.user_name.as_deref().unwrap_or("this key"))
        }
        Op::Idle => String::new(),
    }
}

/// The key section of the fixtures: a keyring, and no key yet.
/// The Game settings card as a fixture shows it: a Profile at 1920 x 1080 with V-sync on and the frame rate at 60.
fn fixture_display() -> raul_ui_model::pages::display::Doc {
    use raul_ui_model::pages::display::{Doc, Settings};
    Doc {
        profile: Some("Hardcore".to_owned()),
        settings: Some(Settings {
            width: Some(1920),
            height: Some(1080),
            fullscreen: Some(true),
            vsync: Some(true),
            frame_rate_cap: Some(60),
        }),
        changed: false,
        error: None,
    }
}

fn fixture_status() -> KeyStatus {
    KeyStatus {
        source: None,
        keyring_available: true,
        env_set: false,
        problem: None,
        user_name: None,
        is_premium: None,
        checked_at: None,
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
        let edit = egui::TextEdit::singleline(&mut f.draft)
            .font(egui::TextStyle::Monospace)
            .hint_text(MARK_NOT_SET)
            .desired_width((ui.available_width() - 130.0).max(80.0));
        let response = ui.add_enabled(!saving, edit).labelled_by(label_id);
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
    let Some(entry) = registry::command(command.id).filter(|c| c.awaits.is_none()) else {
        return Err(WAITING);
    };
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
    let started = match cx.jobs.direct_job(command.id, &command.rest()) {
        Some(job) if then.is_none() => cx.jobs.start_direct(entry.action, job, entry.writes),
        _ => cx
            .jobs
            .start_then(entry.action, entry.args(command.rest()), then, entry.writes),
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

/// Why a command that ran did not succeed: the last line it wrote to standard error, or its exit code.
pub(crate) fn failure_of(out: &Output) -> String {
    out.stderr
        .lines()
        .rev()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map_or_else(
            || match out.code {
                Some(code) => EXITED_WITH.replace("{code}", &code.to_string()),
                None => STOPPED.to_owned(),
            },
            str::to_owned,
        )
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

/// An error where it occurred (UI-RULES W3, G4): what went wrong, the plain detail, and what the command said.
/// The shared error widget draws it, so its text is selectable and it has a "Copy details" button.
pub(crate) fn error_block(ui: &mut egui::Ui, t: &Tokens, e: &ErrorText, said: Option<&str>) {
    // The demo's error notice: what went wrong, one muted line of why (what the command said, without the hints it
    // gives for a command line; the error's own detail when it said nothing) and Copy details at the end.
    let said = without_command_hints(said.unwrap_or_default());
    let line = if said.trim().is_empty() {
        e.detail.to_owned()
    } else {
        said.lines()
            .map(shell::without_command)
            .collect::<Vec<_>>()
            .join(" ")
    };
    let copied = shell::copy_text(e.detail, e.what, &said);
    let copy = crate::blocks::notice_card(ui, t, Mark::Problem, e.what, &line, |ui| {
        widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Copy), msg::COPY_DETAILS)
            .clicked()
    });
    if copy {
        ui.ctx().copy_text(copied);
    }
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
            "nexus-private-file",
            with(KeyStatus {
                keyring_available: false,
                ..kept(Source::File, Some("Courier6"), Some(true))
            }),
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
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_testkit::{covers, ids};
    use raul_ui_service::Exec;
    use std::sync::{Arc, Mutex};

    /// Answers `raul config set` as the contract does and records every command.
    #[derive(Default)]
    struct Recording {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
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

    #[test]
    fn a_path_row_has_browse_and_find_and_a_found_mark() {
        let h = window("full");
        assert!(h.query_all_by_label(BROWSE).count() >= 3);
        assert_eq!(h.query_all_by_label(FIND).count(), 2);
        assert!(h.query_all_by_label(MARK_FOUND).count() >= 3);
        assert!(h.query_by_label(LABEL_TTW_MOD).is_none());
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
            for _ in 0..50 {
                h.run_steps(2);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            let calls = exec.calls.lock().unwrap().clone();
            let set = calls.iter().any(|c| {
                c.starts_with(&["config".to_owned(), "set".into(), "game.newvegas".into()])
                    && c[3] == "/picked/new-vegas"
            });
            assert_eq!(set, saved, "{calls:?}");
        }
    }

    #[test]
    fn once_ttw_is_a_mod_the_games_list_shows_it_added_and_the_installer_stays_reachable() {
        let h = window("ttw-added");
        assert!(h.query_by_label(LABEL_TTW_MOD).is_some());
        assert!(h.query_by_label(MARK_ADDED).is_some());
        assert!(h.query_by_label(SHOW_IN_MODS).is_some());
        assert!(h.query_all_by_label(LABEL_TTW_PACKAGE).count() > 0);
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
            exec.calls.lock().unwrap().first().cloned(),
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

    /// `raul display set` answering with the settings it was given.
    #[derive(Default)]
    struct Displaying {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl Exec for Displaying {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            Ok(Output {
                code: Some(0),
                stdout: r#"{"contract":"raul-display","profile":"Hardcore","settings":{"width":1920,"height":1080,"fullscreen":true,"vsync":false,"frame_rate_cap":60},"changed":true,"error":null}"#.into(),
                stderr: String::new(),
            })
        }
    }

    #[test]
    fn a_game_setting_saves_when_it_is_changed_through_raul_display_set() {
        let exec = Arc::new(Displaying::default());
        let fixture = fixtures().into_iter().find(|f| f.name == "full").unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(exec.clone()).scripted(&["display-show", "display-set"]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        assert!(h.query_by_label("Game settings for Hardcore").is_some());
        h.get_by_role_and_label(egui::Role::Switch, "V-sync")
            .click();
        until(&mut h, |h| h.query_by_label("V-sync turned off.").is_some());
        let calls = exec.calls.lock().unwrap().clone();
        let set = calls
            .iter()
            .find(|c| c.first().map(String::as_str) == Some("display"))
            .unwrap();
        assert_eq!(&set[..4], ["display", "set", "--vsync", "off"]);
        h.get_by_label("Unlimited").click();
        until(&mut h, |h| {
            h.query_by_label("Frame rate set to Unlimited.").is_some()
        });
        assert!(
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.windows(2).any(|w| w == ["--frame-rate", "unlimited"]))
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

    const TYPED: &str = "typedKeyThatMustNeverShow42";

    /// The window on Settings with a keyring of its own, a configuration folder of its own and a fake Nexus.
    fn nexus_window(
        keyring: Arc<Memory>,
        name: &str,
    ) -> (egui_kittest::Harness<'static, App>, std::path::PathBuf) {
        let dir =
            std::env::temp_dir().join(format!("raul-gui-nexus-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let deps = raul_ui_service::nexus::NexusDeps {
            keyring,
            transport: Arc::new(Premium),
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
        let (mut h, dir) = nexus_window(keyring.clone(), "flow");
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
        until(&mut h, |h| h.query_by_label(NEXUS_IN_KEYRING).is_some());
        assert_eq!(keyring.value.lock().unwrap().as_deref(), Some(TYPED));
        // The footer says so too, a frame later.
        until(&mut h, |h| h.query_by_label(NEXUS_SAVED).is_some());
        assert!(!leaks(&h), "the saved key is on screen");
        // The field is empty again, and the status shows no account yet.
        assert!(h.query_all_by_label(NEXUS_NOT_CHECKED).count() > 0);

        h.get_by_label(NEXUS_CHECK).click();
        until(&mut h, |h| h.query_by_label("Courier6").is_some());
        assert!(h.query_all_by_label(NEXUS_PREMIUM).count() > 0, "premium");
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
            exec.calls.lock().unwrap().is_empty(),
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
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        h.run_steps(4);
        assert!(h.query_by_label_contains(NO_DIALOG).is_some());
        assert!(exec.calls.lock().unwrap().is_empty());
    }
}
