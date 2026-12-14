// SPDX-License-Identifier: GPL-3.0-only
//! The game and storage folders, shared by Settings (General) and System (Folders): the configuration `raul config`
//! keeps, a path that saves when its field is left or a folder is picked, Find for the games, and the room where the
//! storage is. Both pages show the same `UiFolder`s of the demo (`SettingsPage.vue`, `SystemPage.vue`), so the state
//! they read, the jobs they run and the way a folder is drawn live here once.
//!
//! A page owns a [`Folders`], calls [`Folders::read`] when it opens, [`Folders::step`] every frame and
//! [`Folders::apply`] with the [`Act`]s its slots collected; it builds a [`FolderView`] for each row it shows with
//! [`folder_view`] and draws it with [`show`].

use super::PageCx;
use super::shared::{
    Pending, config_answer, failure_of, read_config, share_config, start, without_command_hints,
};
use crate::picker::{Ask, Reply};
use crate::ui::folder::{Folder, Space, State as FolderState};
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::types::IconName;
use eframe::egui;
use raul_ui_model::pages::settings::{Answer, Command, Config, Fetch, Field, Key, Save, State};
use raul_ui_model::pages::setup::{detect_command, parse_detect};
use raul_ui_model::pages::ttw;

crate::texts!(TEXTS {
    FOLDER_FNV = "Fallout: New Vegas";
    FOLDER_FO3 = "Fallout 3";
    FOLDER_STORE = "Toolbox storage";
    FOLDER_NONE = "Not set";
    FOLDER_FOUND = "Found";
    FOLDER_NOT_FOUND = "Not found";
    FOLDER_OPTIONAL = "Optional";
    FOLDER_SAVING = "Saving";
    FOLDER_LOOKING = "Looking…";
    FIND_NOT_HERE = "Find is not in this build yet. Browse for the folder instead.";
    SPACE_READING = "Checking the free space…";
    SPACE_UNKNOWN = "Free space unknown";
    READ_AGAIN = "Read again";
    FOLDERS_READING = "Reading the folders";
    FOLDERS_RETRY = "Try again";
    NO_DIALOG = "No file dialog can open here. Type the path in the field instead.";
    NOT_FOUND = "No {game} folder found.";
    SAVED_NEW_VEGAS = "New Vegas folder saved.";
    SAVED_FALLOUT3 = "Fallout 3 folder saved.";
    SAVED_STORAGE = "Storage folder saved.";
    CLEARED_NEW_VEGAS = "New Vegas folder cleared.";
    CLEARED_FALLOUT3 = "Fallout 3 folder cleared.";
    CLEARED_STORAGE = "Storage folder cleared.";
});

crate::errors!(ERRORS {
    FOLDERS_UNREAD = (
        "The folders could not be read",
        "Nothing changed. The line below says why."
    );
});

/// What the storage and its folders need, in GB (the demo's `need`).
pub const STORAGE_NEED_GB: f32 = 30.0;

/// Free space under this many GB is low (the same line the setup wizard draws).
pub const LOW_SPACE_GB: u64 = 20;

/// The folders of the configuration a page can show, in the demo's order.
pub const KEYS: [Key; 3] = [Key::NewVegas, Key::Fallout3, Key::StorageRoot];

/// What a folder's job is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    /// The configuration.
    Config,
    /// A folder's save.
    Save(Key),
    /// The free room where the storage is.
    Space,
    /// The detection that finds a game.
    Find(Key),
}

/// What the person did in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// A folder's field was left with a path.
    Commit(Key, String),
    /// A folder's Browse.
    Browse(Key),
    /// A folder's Find.
    Find(Key),
    /// A folder's open button.
    Open(Key),
    /// Read the configuration again.
    Retry,
    /// Read the free room again.
    RetrySpace,
}

/// What a frame's [`Folders::step`] took in.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stepped {
    /// A read of the configuration landed this frame.
    pub config_read: bool,
}

/// What the folders know about the room where the storage is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Free {
    /// Nothing was asked for.
    Idle,
    /// The read runs.
    Reading,
    /// The bytes that are free.
    Read(u64),
    /// The read failed.
    Failed,
}

/// The folders: the configuration as read, what runs and the room where the storage is.
#[derive(Debug, Default)]
pub struct Folders {
    /// The configuration and its path fields.
    pub state: State,
    /// The free bytes where the storage is; `None` until read.
    free: Option<u64>,
    /// Whether the read of the room failed, until it is read again.
    space_failed: bool,
    /// The storage folder the room was asked for, so one read runs per folder.
    space_asked: Option<String>,
    /// What runs.
    pending: Pending<Job>,
}

impl Folders {
    /// The folders showing `state` and the room `free`, as a fixture shows them.
    pub fn shown(state: State, free: Option<u64>) -> Folders {
        Folders {
            state,
            free,
            ..Folders::default()
        }
    }

    /// The folders while their configuration is read, as a fixture shows them.
    pub fn reading() -> Folders {
        Folders {
            state: State {
                config: Fetch::Loading,
                fields: Vec::new(),
            },
            ..Folders::default()
        }
    }

    /// The folders whose configuration could not be read, as a fixture shows them.
    pub fn failed(why: &str) -> Folders {
        Folders {
            state: State {
                config: Fetch::Failed(without_command_hints(why)),
                fields: Vec::new(),
            },
            ..Folders::default()
        }
    }

    /// The folders showing `config`, as a fixture shows them.
    pub fn with(config: Config, free: Option<u64>) -> Folders {
        Folders {
            state: State::loaded(config),
            free,
            ..Folders::default()
        }
    }

    /// What the folders know about the room where the storage is.
    pub fn room(&self) -> Free {
        if self.pending.has(Job::Space) {
            Free::Reading
        } else if self.space_failed {
            Free::Failed
        } else {
            self.free.map_or(Free::Idle, Free::Read)
        }
    }

    /// Whether a save or a read is on its way.
    pub fn busy(&self) -> bool {
        self.state.saving() || self.state.config.is_pending()
    }

    /// Whether Find runs for `key`.
    pub fn finding(&self, key: Key) -> bool {
        self.pending.has(Job::Find(key))
    }

    /// Whether a read of the room is on its way.
    pub fn reading_room(&self) -> bool {
        self.pending.has(Job::Space)
    }

    /// Forgets what was read, so the next [`Folders::read`] starts clean.
    pub fn forget(&mut self) {
        self.state.config = Fetch::Idle;
    }

    /// Reads the configuration, unless that is on its way. A configuration read before keeps showing until the new
    /// one lands.
    pub fn read(&mut self, cx: &mut PageCx<'_>) {
        if self.pending.has(Job::Config) {
            return;
        }
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::Config, id);
                if !matches!(self.state.config, Fetch::Ready(_)) {
                    self.state.config = Fetch::Loading;
                }
            }
            Err(e) => self.state.config = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Does what the person did. `tag` names the page: its dialogs are asked and answered under it.
    pub fn apply(&mut self, cx: &mut PageCx<'_>, tag: &str, act: Act) {
        match act {
            Act::Commit(key, path) => self.commit(cx, key, path),
            Act::Browse(key) => self.browse(cx, tag, key),
            Act::Find(key) => self.find(cx, key),
            Act::Open(key) => self.open(cx, key),
            Act::Retry => {
                self.state.config = Fetch::Idle;
                self.read(cx);
            }
            Act::RetrySpace => {
                self.space_asked = None;
                self.space_failed = false;
            }
        }
    }

    /// What the folders do every frame: take in the answers that landed, save the folder a dialog the page `tag`
    /// asked gave and, when `room` is wanted, read the room where the storage is.
    pub fn step(&mut self, cx: &mut PageCx<'_>, tag: &str, room: bool) -> Stepped {
        let mut stepped = Stepped::default();
        let mut found = Vec::new();
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Config => {
                    self.state = match read_config(&result) {
                        Ok(config) => State::loaded(config),
                        Err(why) => State {
                            config: Fetch::Failed(without_command_hints(&why)),
                            fields: Vec::new(),
                        },
                    };
                    if let Some(config) = self.state.config.ready() {
                        share_config(cx, config);
                    }
                    // The storage may have moved: its room is asked again.
                    self.space_asked = None;
                    stepped.config_read = true;
                }
                Job::Save(key) => match config_answer(&result) {
                    Ok(answer) => {
                        if key == Key::StorageRoot {
                            self.space_asked = None;
                            self.free = None;
                        }
                        self.state.saved(key, &answer);
                        if let Answer::Entries(c) = &answer {
                            cx.shell.status =
                                Some(saved_text(key, c.get(key).is_some()).to_owned());
                        }
                        if let Some(config) = self.state.config.ready() {
                            share_config(cx, config);
                        }
                    }
                    Err(why) => {
                        if let Some(f) = self.state.field_mut(key) {
                            f.save = Save::Failed(why);
                        }
                    }
                },
                Job::Space => {
                    let read = result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|out| ttw::free_bytes_of(&out.stdout));
                    if let Ok(bytes) = read {
                        self.free = Some(bytes);
                        self.space_failed = false;
                    } else {
                        self.free = None;
                        self.space_failed = true;
                    }
                }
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
            }
        }
        for (key, path) in found {
            self.commit(cx, key, path);
        }
        self.take_picked(cx, tag);
        if room {
            self.read_room(cx);
        }
        stepped
    }

    /// Saves the path of `key`, when it changed and no save runs for it.
    fn commit(&mut self, cx: &mut PageCx<'_>, key: Key, path: String) {
        let Some(field) = self.state.field_mut(key) else {
            return;
        };
        if field.save == Save::Saving {
            return;
        }
        field.draft = path;
        field.save = Save::Idle;
        if field.changed() {
            self.save(cx, key);
        }
    }

    /// Saves the draft of `key` through `raul config set`, or `unset` when it is emptied.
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

    /// Runs the detection the setup wizard uses and, when it finds the game, saves what it found.
    fn find(&mut self, cx: &mut PageCx<'_>, key: Key) {
        if self.finding(key) {
            return;
        }
        match start(cx, &detect_command()) {
            Ok(id) => self.pending.add(Job::Find(key), id),
            Err(e) => {
                if let Some(f) = self.state.field_mut(key) {
                    f.save = Save::Failed(e.what.to_owned());
                }
            }
        }
    }

    /// Opens the system dialog for the folder of `key`.
    fn browse(&mut self, cx: &mut PageCx<'_>, tag: &str, key: Key) {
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
        cx.shell.picker.ask(
            &picker_tag(tag, key),
            Ask::folder(label_of(key), start),
            cx.repaint.clone(),
        );
    }

    /// Saves the folder a dialog gave, as if it had been typed; Cancel changes nothing.
    fn take_picked(&mut self, cx: &mut PageCx<'_>, tag: &str) {
        for key in KEYS {
            match cx.shell.picker.take(&picker_tag(tag, key)) {
                Some(Reply::Chosen(path)) => {
                    self.commit(cx, key, path.to_string_lossy().into_owned());
                }
                // The field stays on the page: say so, and the field is where to type.
                Some(Reply::Unavailable) => cx.shell.status = Some(NO_DIALOG.to_owned()),
                Some(Reply::Cancelled) | None => {}
            }
        }
    }

    /// Opens the folder of `key` in the file manager.
    fn open(&self, cx: &PageCx<'_>, key: Key) {
        let Some(path) = self
            .state
            .field(key)
            .map(|f| f.draft.trim().to_owned())
            .filter(|p| !p.is_empty())
        else {
            return;
        };
        if let Some(ctx) = &cx.repaint {
            super::bug_report::open_folder(ctx, std::path::Path::new(&path));
        }
    }

    /// Reads the room where the storage is, once its folder is known.
    fn read_room(&mut self, cx: &mut PageCx<'_>) {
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
}

/// The tag a folder's dialog is asked for under on the page `tag`.
fn picker_tag(tag: &str, key: Key) -> String {
    format!("{tag}.{}", key.name())
}

/// The name of a folder.
pub fn label_of(key: Key) -> &'static str {
    match key {
        Key::NewVegas => FOLDER_FNV,
        Key::Fallout3 => FOLDER_FO3,
        Key::StorageRoot | Key::TtwPackage | Key::Instance => FOLDER_STORE,
    }
}

/// The footer line of a save: saved, or cleared when the path was emptied.
fn saved_text(key: Key, set: bool) -> &'static str {
    match (key, set) {
        (Key::NewVegas, true) => SAVED_NEW_VEGAS,
        (Key::NewVegas, false) => CLEARED_NEW_VEGAS,
        (Key::Fallout3, true) => SAVED_FALLOUT3,
        (Key::Fallout3, false) => CLEARED_FALLOUT3,
        (Key::StorageRoot | Key::TtwPackage | Key::Instance, true) => SAVED_STORAGE,
        (Key::StorageRoot | Key::TtwPackage | Key::Instance, false) => CLEARED_STORAGE,
    }
}

/// The gigabytes in `bytes`.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn gigabytes(bytes: u64) -> f32 {
    (bytes as f64 / 1e9) as f32
}

/// One folder as the page shows it (`UiFolder`).
#[derive(Debug, Clone, PartialEq)]
pub struct FolderView {
    /// What the row is called in ids, and what a test finds it by.
    pub id: &'static str,
    /// Its key in the configuration; `None` for a folder the Toolbox decides.
    pub key: Option<Key>,
    /// Its name.
    pub label: String,
    /// Its path, as typed.
    pub path: String,
    /// How it is.
    pub state: FolderState,
    /// What the state means.
    pub why: Option<String>,
    /// The hint while there is no path.
    pub none: String,
    /// The free room in GB and what the folder needs, for the storage.
    pub space: Option<(f32, f32)>,
    /// The field has Find.
    pub find: bool,
    /// Why Find cannot run now; Find is off while this is set.
    pub find_off: Option<String>,
    /// The Toolbox decides this folder: it shows and opens, it is not typed in.
    pub fixed: bool,
}

/// How the folder of `key` reads: the state of its field and what that means. `optional` is a game the Toolbox can do
/// without; `finding` says Find runs for it; `free` is what is known about the room where the storage is.
pub fn folder_view(
    key: Key,
    label: String,
    optional: bool,
    finding: bool,
    field: Option<&Field>,
    free: Free,
) -> FolderView {
    let (draft, saved, save) = field.map_or((String::new(), None, Save::Idle), |f| {
        (f.draft.clone(), f.saved.clone(), f.save.clone())
    });
    let storage = key == Key::StorageRoot;
    let low = matches!(free, Free::Read(bytes) if bytes / 1_000_000_000 < LOW_SPACE_GB);
    let (state, why) = match (&save, &saved) {
        _ if finding => (FolderState::Run, Some(FOLDER_LOOKING.to_owned())),
        (Save::Saving, _) => (FolderState::Run, Some(FOLDER_SAVING.to_owned())),
        (Save::Refused(why) | Save::Failed(why), _) => (FolderState::Err, Some(why.clone())),
        (Save::Idle, Some(_)) if storage => match free {
            Free::Reading => (FolderState::Ok, Some(SPACE_READING.to_owned())),
            Free::Failed => (FolderState::Warn, Some(SPACE_UNKNOWN.to_owned())),
            _ if low => (FolderState::Warn, None),
            _ => (FolderState::Ok, None),
        },
        (Save::Idle, Some(_)) => (FolderState::Ok, Some(FOLDER_FOUND.to_owned())),
        (Save::Idle, None) if storage => (FolderState::Off, None),
        (Save::Idle, None) if optional => (FolderState::Warn, Some(FOLDER_OPTIONAL.to_owned())),
        (Save::Idle, None) => (FolderState::Err, Some(FOLDER_NOT_FOUND.to_owned())),
    };
    let space = match free {
        Free::Read(bytes) if storage && saved.is_some() => {
            Some((gigabytes(bytes), STORAGE_NEED_GB))
        }
        _ => None,
    };
    FolderView {
        id: key_id(key),
        key: Some(key),
        label,
        path: draft,
        state,
        why,
        none: FOLDER_NONE.to_owned(),
        space,
        find: false,
        find_off: None,
        fixed: false,
    }
}

/// The id of a folder row.
fn key_id(key: Key) -> &'static str {
    match key {
        Key::NewVegas => "fnv",
        Key::Fallout3 => "fo3",
        Key::StorageRoot | Key::TtwPackage | Key::Instance => "store",
    }
}

/// What the person pressed in a folder this frame.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Pressed {
    /// The typed path, when the field was left with another one.
    pub commit: Option<String>,
    /// Browse.
    pub browse: bool,
    /// Find.
    pub find: bool,
    /// The open button.
    pub open: bool,
}

impl Pressed {
    /// The acts of a press in the folder of `key`.
    pub fn acts(self, key: Key) -> Vec<Act> {
        let mut acts = Vec::new();
        if let Some(path) = self.commit {
            acts.push(Act::Commit(key, path));
        }
        if self.browse {
            acts.push(Act::Browse(key));
        }
        if self.find {
            acts.push(Act::Find(key));
        }
        if self.open {
            acts.push(Act::Open(key));
        }
        acts
    }
}

/// The `extra` slot of a folder: what stands between Find and Browse.
pub type ExtraSlot<'a> = Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>;

/// Draws one folder (`UiFolder`); `extra` is its `extra` slot, between Find and Browse.
pub fn show(ui: &mut egui::Ui, view: &FolderView, extra: ExtraSlot<'_>) -> Pressed {
    let id = egui::Id::NULL.with("folder-field").with(view.id);
    let mut folder = Folder::new(id, view.label.clone(), view.path.clone(), view.state)
        .none(view.none.clone())
        .find(view.find)
        .fixed(view.fixed);
    if let Some(off) = &view.find_off {
        folder = folder.find_off(off.clone());
    }
    if let Some(why) = &view.why {
        folder = folder.why(why.clone());
    }
    if let Some((free, need)) = view.space {
        folder = folder.space(Space::new(free, need));
    }
    if let Some(extra) = extra {
        folder = folder.extra(extra);
    }
    let out = folder.show(ui);
    Pressed {
        commit: out.commit,
        browse: out.browse,
        find: out.find,
        open: out.open,
    }
}

/// The notice of a read on its way.
pub fn reading(ui: &mut egui::Ui) {
    Notice::new(NoticeKind::Acc, FOLDERS_READING)
        .spin(true)
        .show(ui);
}

/// The notice of a read that failed, with Try again; answers whether that was pressed.
pub fn failed(ui: &mut egui::Ui, why: &str) -> bool {
    let mut retry = false;
    Notice::new(NoticeKind::Err, FOLDERS_UNREAD.what)
        .details(format!("{}\n{why}", FOLDERS_UNREAD.detail))
        .action(|ui| {
            retry = crate::ui::button::Button::new()
                .kind(crate::ui::button::Kind::Ghost)
                .sm(true)
                .label(FOLDERS_RETRY)
                .show(ui)
                .clicked();
        })
        .show(ui);
    retry
}

/// The button that reads the room again, in the `extra` slot of the storage.
pub fn retry_room(ui: &mut egui::Ui) -> bool {
    crate::ui::button::Button::new()
        .kind(crate::ui::button::Kind::Ghost)
        .sm(true)
        .icon(IconName::Refresh)
        .title(READ_AGAIN)
        .show(ui)
        .clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(key: Key, optional: bool, field: Option<&Field>, free: Free) -> FolderView {
        folder_view(key, label_of(key).to_owned(), optional, false, field, free)
    }

    #[test]
    fn a_found_folder_says_found_and_a_missing_game_says_not_found() {
        let found = Field::new(Key::NewVegas, Some("/g/nv"));
        let found = view(Key::NewVegas, false, Some(&found), Free::Idle);
        assert_eq!(found.state, FolderState::Ok);
        assert_eq!(found.why.as_deref(), Some(FOLDER_FOUND));
        assert_eq!(found.path, "/g/nv");
        let missing = Field::new(Key::NewVegas, None);
        let missing = view(Key::NewVegas, false, Some(&missing), Free::Idle);
        assert_eq!(missing.state, FolderState::Err);
        assert_eq!(missing.why.as_deref(), Some(FOLDER_NOT_FOUND));
    }

    #[test]
    fn an_optional_game_is_not_an_error_and_a_refusal_says_why() {
        let none = Field::new(Key::Fallout3, None);
        let none = view(Key::Fallout3, true, Some(&none), Free::Idle);
        assert_eq!(none.state, FolderState::Warn);
        assert_eq!(none.why.as_deref(), Some(FOLDER_OPTIONAL));
        let refused = Field::typed(
            Key::Fallout3,
            None,
            "/nowhere",
            Save::Refused("That is not a game folder.".to_owned()),
        );
        let refused = view(Key::Fallout3, true, Some(&refused), Free::Idle);
        assert_eq!(refused.state, FolderState::Err);
        assert_eq!(refused.why.as_deref(), Some("That is not a game folder."));
        let saving = Field::typed(Key::Fallout3, None, "/g/fo3", Save::Saving);
        let saving = view(Key::Fallout3, true, Some(&saving), Free::Idle);
        assert_eq!(saving.state, FolderState::Run);
        assert_eq!(saving.why.as_deref(), Some(FOLDER_SAVING));
        let field = Field::new(Key::Fallout3, None);
        let looking = folder_view(
            Key::Fallout3,
            "x".to_owned(),
            true,
            true,
            Some(&field),
            Free::Idle,
        );
        assert_eq!(looking.state, FolderState::Run);
        assert_eq!(looking.why.as_deref(), Some(FOLDER_LOOKING));
    }

    #[test]
    fn the_storage_shows_its_room_once_it_is_known() {
        let field = Field::new(Key::StorageRoot, Some("/s"));
        let room = view(
            Key::StorageRoot,
            false,
            Some(&field),
            Free::Read(142_000_000_000),
        );
        assert_eq!(room.state, FolderState::Ok);
        assert_eq!(room.why, None);
        let (free, need) = room.space.expect("the room is known");
        assert!((free - 142.0).abs() < 0.01);
        assert!((need - STORAGE_NEED_GB).abs() < 0.01);
        // Before the room is read the storage says nothing more than its path.
        let unread = view(Key::StorageRoot, false, Some(&field), Free::Idle);
        assert_eq!(unread.space, None);
        assert_eq!(unread.state, FolderState::Ok);
        // A storage that is not set is not wrong, only not chosen yet.
        let unset = Field::new(Key::StorageRoot, None);
        let unset = view(Key::StorageRoot, false, Some(&unset), Free::Idle);
        assert_eq!(unset.state, FolderState::Off);
        assert_eq!(unset.space, None);
    }

    #[test]
    fn the_storage_is_low_under_twenty_gigabytes_and_says_when_the_room_is_not_known() {
        let field = Field::new(Key::StorageRoot, Some("/s"));
        let low = view(
            Key::StorageRoot,
            false,
            Some(&field),
            Free::Read(11_000_000_000),
        );
        assert_eq!(low.state, FolderState::Warn);
        assert!(low.space.is_some());
        let reading = view(Key::StorageRoot, false, Some(&field), Free::Reading);
        assert_eq!(reading.why.as_deref(), Some(SPACE_READING));
        let failed = view(Key::StorageRoot, false, Some(&field), Free::Failed);
        assert_eq!(failed.state, FolderState::Warn);
        assert_eq!(failed.why.as_deref(), Some(SPACE_UNKNOWN));
        assert_eq!(failed.space, None);
    }

    #[test]
    fn a_key_the_page_does_not_list_is_named_after_the_storage_and_a_save_says_what_it_did() {
        assert_eq!(label_of(Key::NewVegas), FOLDER_FNV);
        assert_eq!(label_of(Key::Fallout3), FOLDER_FO3);
        assert_eq!(label_of(Key::StorageRoot), FOLDER_STORE);
        assert_eq!(label_of(Key::Instance), FOLDER_STORE);
        assert_eq!(picker_tag("system", Key::NewVegas), "system.game.newvegas");
        for (key, set, said) in [
            (Key::NewVegas, true, SAVED_NEW_VEGAS),
            (Key::NewVegas, false, CLEARED_NEW_VEGAS),
            (Key::Fallout3, true, SAVED_FALLOUT3),
            (Key::Fallout3, false, CLEARED_FALLOUT3),
            (Key::StorageRoot, true, SAVED_STORAGE),
            (Key::StorageRoot, false, CLEARED_STORAGE),
        ] {
            assert_eq!(saved_text(key, set), said);
        }
    }

    #[test]
    fn a_press_in_a_folder_becomes_its_acts() {
        let pressed = Pressed {
            commit: Some("/p".to_owned()),
            browse: true,
            find: true,
            open: true,
        };
        assert_eq!(
            pressed.acts(Key::Fallout3),
            vec![
                Act::Commit(Key::Fallout3, "/p".to_owned()),
                Act::Browse(Key::Fallout3),
                Act::Find(Key::Fallout3),
                Act::Open(Key::Fallout3),
            ]
        );
        assert_eq!(Pressed::default().acts(Key::NewVegas).len(), 0);
    }

    #[test]
    fn the_room_and_the_reads_are_told_from_what_runs() {
        let folders = Folders::with(Config::with("/c", &[]), Some(5_000_000_000));
        assert_eq!(folders.room(), Free::Read(5_000_000_000));
        assert!(!folders.busy());
        assert!(!folders.finding(Key::NewVegas));
        assert!(!folders.reading_room());
        assert!(Folders::reading().busy());
        let failed = Folders::failed("no");
        assert!(matches!(failed.state.config, Fetch::Failed(_)));
        let mut forgotten = Folders::with(Config::with("/c", &[]), None);
        forgotten.forget();
        assert_eq!(forgotten.state.config, Fetch::Idle);
    }
}
