// SPDX-License-Identifier: GPL-3.0-only
//! The Folders tab: where the game and the storage are (`SystemPage.vue`'s `UiFolder`s). The paths are the
//! configuration `raul config` keeps, the same ones Settings edits; a path saves when its field is left or a folder is
//! picked, and the storage says how much room is free where it is.

use super::view::{FolderView, FoldersView};
use super::{
    FOLDER_FNV, FOLDER_FO3, FOLDER_FOUND, FOLDER_NOT_FOUND, FOLDER_OPTIONAL, FOLDER_SAVING,
    FOLDER_STORE, Job, NO_DIALOG, Versions,
};
use crate::pages::PageCx;
use crate::pages::settings::{
    config_answer, read_config, share_config, start, without_command_hints,
};
use crate::picker::{Ask, Reply};
use crate::ui::folder::State as FolderState;
use raul_ui_model::pages::settings::{Answer, Command, Config, Fetch, Key, Save, State};
use raul_ui_model::pages::ttw;

/// What the storage and its folders need, in GB (the demo's `need`).
pub const STORAGE_NEED_GB: f32 = 30.0;

/// The folders the tab lists, in the demo's order: the key of each and whether the game can do without it.
pub const FOLDERS: [(Key, bool); 3] = [
    (Key::NewVegas, false),
    (Key::Fallout3, true),
    (Key::StorageRoot, false),
];

/// What the Folders tab holds: the configuration as read and the room where the storage is.
#[derive(Debug, Default)]
pub struct Folders {
    /// The configuration and its path fields.
    pub state: State,
    /// The free bytes where the storage is; `None` until read.
    free: Option<u64>,
    /// The storage folder the free space was asked for, so one read runs per folder.
    space_asked: Option<String>,
}

impl Folders {
    /// The tab while its configuration is read, as a fixture shows it.
    pub fn reading() -> Folders {
        Folders {
            state: State {
                config: Fetch::Loading,
                fields: Vec::new(),
            },
            ..Folders::default()
        }
    }

    /// The tab whose configuration could not be read, as a fixture shows it.
    pub fn failed(why: &str) -> Folders {
        Folders {
            state: State {
                config: Fetch::Failed(without_command_hints(why)),
                fields: Vec::new(),
            },
            ..Folders::default()
        }
    }

    /// The tab showing `config`, as a fixture shows it.
    pub fn with(config: Config, free: Option<u64>) -> Folders {
        Folders {
            state: State::loaded(config),
            free,
            space_asked: None,
        }
    }
}

/// The name of a folder.
fn label_of(key: Key) -> &'static str {
    match key {
        Key::NewVegas => FOLDER_FNV,
        Key::Fallout3 => FOLDER_FO3,
        Key::StorageRoot | Key::TtwPackage | Key::Instance => FOLDER_STORE,
    }
}

/// The tag a folder's dialog is asked for under.
fn tag_of(key: Key) -> String {
    format!("system.{}", key.name())
}

/// The gigabytes in `bytes`.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
fn gigabytes(bytes: u64) -> f32 {
    (bytes as f64 / 1e9) as f32
}

/// How one folder reads: the state of its field and what that means.
pub fn folder_view(
    key: Key,
    optional: bool,
    field: Option<&raul_ui_model::pages::settings::Field>,
    free: Option<u64>,
) -> FolderView {
    let (draft, saved, save) = field.map_or((String::new(), None, Save::Idle), |f| {
        (f.draft.clone(), f.saved.clone(), f.save.clone())
    });
    let storage = key == Key::StorageRoot;
    let (state, why) = match (&save, &saved) {
        (Save::Saving, _) => (FolderState::Run, Some(FOLDER_SAVING.to_owned())),
        (Save::Refused(why) | Save::Failed(why), _) => (FolderState::Err, Some(why.clone())),
        (Save::Idle, Some(_)) if storage => (FolderState::Ok, None),
        (Save::Idle, Some(_)) => (FolderState::Ok, Some(FOLDER_FOUND.to_owned())),
        (Save::Idle, None) if storage => (FolderState::Off, None),
        (Save::Idle, None) if optional => (FolderState::Warn, Some(FOLDER_OPTIONAL.to_owned())),
        (Save::Idle, None) => (FolderState::Err, Some(FOLDER_NOT_FOUND.to_owned())),
    };
    let space = if storage && saved.is_some() {
        free.map(|bytes| (gigabytes(bytes), STORAGE_NEED_GB))
    } else {
        None
    };
    FolderView {
        key,
        label: label_of(key).to_owned(),
        path: draft,
        state,
        why,
        space,
    }
}

impl Versions {
    /// The Folders tab.
    pub(super) fn folders_view(&self) -> FoldersView {
        match &self.folders.state.config {
            Fetch::Idle | Fetch::Loading => FoldersView::Reading,
            Fetch::Failed(why) => FoldersView::Failed(why.clone()),
            Fetch::Ready(_) => FoldersView::Listed(
                FOLDERS
                    .iter()
                    .map(|(key, optional)| {
                        folder_view(
                            *key,
                            *optional,
                            self.folders.state.field(*key),
                            self.folders.free,
                        )
                    })
                    .collect(),
            ),
        }
    }

    /// Reads the configuration the tab shows, unless that is on its way. A configuration read before keeps showing
    /// until the new one lands.
    pub(super) fn read_folders(&mut self, cx: &mut PageCx<'_>) {
        if self.pending.has(Job::Config) {
            return;
        }
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::Config, id);
                if !matches!(self.folders.state.config, Fetch::Ready(_)) {
                    self.folders.state.config = Fetch::Loading;
                }
            }
            Err(e) => self.folders.state.config = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Saves the path typed into the field of `key`.
    fn save_folder(&mut self, cx: &mut PageCx<'_>, key: Key) {
        let Some(field) = self.folders.state.field_mut(key) else {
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

    /// A path was typed into the field of `key` and the field left: it saves.
    pub(super) fn commit_folder(&mut self, cx: &mut PageCx<'_>, key: Key, path: String) {
        let Some(field) = self.folders.state.field_mut(key) else {
            return;
        };
        if field.save == Save::Saving {
            return;
        }
        field.draft = path;
        field.save = Save::Idle;
        if field.changed() {
            self.save_folder(cx, key);
        }
    }

    /// Opens the system dialog for the folder of `key`.
    pub(super) fn browse_folder(&mut self, cx: &mut PageCx<'_>, key: Key) {
        let start = self
            .folders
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
            &tag_of(key),
            Ask::folder(label_of(key), start),
            cx.repaint.clone(),
        );
    }

    /// Opens the folder of `key` in the file manager.
    pub(super) fn open_folder(&self, cx: &PageCx<'_>, key: Key) {
        let Some(path) = self
            .folders
            .state
            .field(key)
            .map(|f| f.draft.trim().to_owned())
            .filter(|p| !p.is_empty())
        else {
            return;
        };
        if let Some(ctx) = &cx.repaint {
            super::super::bug_report::open_folder(ctx, std::path::Path::new(&path));
        }
    }

    /// What the tab does every frame: saves the folder a dialog gave, and reads the room where the storage is.
    pub(super) fn folders_step(&mut self, cx: &mut PageCx<'_>) {
        for (key, _) in FOLDERS {
            match cx.shell.picker.take(&tag_of(key)) {
                Some(Reply::Chosen(path)) => {
                    self.commit_folder(cx, key, path.to_string_lossy().into_owned());
                }
                // The field stays on the page: say so, and the field is where to type.
                Some(Reply::Unavailable) => cx.shell.status = Some(NO_DIALOG.to_owned()),
                Some(Reply::Cancelled) | None => {}
            }
        }
        self.read_space(cx);
    }

    /// Reads the free room where the storage is, once its folder is known and the tab is the one that shows.
    fn read_space(&mut self, cx: &mut PageCx<'_>) {
        if self.tab != super::Tab::Folders {
            return;
        }
        let Some(folder) = self
            .folders
            .state
            .field(Key::StorageRoot)
            .and_then(|f| f.saved.clone())
        else {
            return;
        };
        if self.folders.space_asked.as_ref() == Some(&folder) {
            return;
        }
        if let Ok(id) = start(cx, &ttw::space_command(&folder)) {
            self.pending.add(Job::Space, id);
            self.folders.space_asked = Some(folder);
        }
    }

    /// Takes in the answer of a job of the tab. Answers whether the job was one of its own.
    pub(super) fn take_folder_answer(
        &mut self,
        cx: &mut PageCx<'_>,
        job: Job,
        result: &Result<raul_ui_service::Output, String>,
    ) -> bool {
        match job {
            Job::Config => {
                self.folders.state = match read_config(result) {
                    Ok(config) => State::loaded(config),
                    Err(why) => State {
                        config: Fetch::Failed(without_command_hints(&why)),
                        fields: Vec::new(),
                    },
                };
                if let Some(config) = self.folders.state.config.ready() {
                    share_config(cx, config);
                }
                // The storage may have moved: its room is asked again.
                self.folders.space_asked = None;
            }
            Job::Save(key) => match config_answer(result) {
                Ok(answer) => {
                    if key == Key::StorageRoot {
                        self.folders.space_asked = None;
                        self.folders.free = None;
                    }
                    self.folders.state.saved(key, &answer);
                    if let Answer::Entries(_) = &answer
                        && let Some(config) = self.folders.state.config.ready()
                    {
                        share_config(cx, config);
                    }
                }
                Err(why) => {
                    if let Some(f) = self.folders.state.field_mut(key) {
                        f.save = Save::Failed(why);
                    }
                }
            },
            Job::Space => {
                self.folders.free = result
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|out| ttw::free_bytes_of(&out.stdout))
                    .ok();
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::pages::settings::Field;

    #[test]
    fn a_found_folder_says_found_and_a_missing_game_says_not_found() {
        let found = Field::new(Key::NewVegas, Some("/g/nv"));
        let view = folder_view(Key::NewVegas, false, Some(&found), None);
        assert_eq!(view.state, FolderState::Ok);
        assert_eq!(view.why.as_deref(), Some(FOLDER_FOUND));
        assert_eq!(view.path, "/g/nv");
        let missing = Field::new(Key::NewVegas, None);
        let view = folder_view(Key::NewVegas, false, Some(&missing), None);
        assert_eq!(view.state, FolderState::Err);
        assert_eq!(view.why.as_deref(), Some(FOLDER_NOT_FOUND));
    }

    #[test]
    fn fallout_3_is_optional_and_a_refusal_says_why() {
        let none = Field::new(Key::Fallout3, None);
        let view = folder_view(Key::Fallout3, true, Some(&none), None);
        assert_eq!(view.state, FolderState::Warn);
        assert_eq!(view.why.as_deref(), Some(FOLDER_OPTIONAL));
        let refused = Field::typed(
            Key::Fallout3,
            None,
            "/nowhere",
            Save::Refused("That is not a game folder.".to_owned()),
        );
        let view = folder_view(Key::Fallout3, true, Some(&refused), None);
        assert_eq!(view.state, FolderState::Err);
        assert_eq!(view.why.as_deref(), Some("That is not a game folder."));
        let saving = Field::typed(Key::Fallout3, None, "/g/fo3", Save::Saving);
        let view = folder_view(Key::Fallout3, true, Some(&saving), None);
        assert_eq!(view.state, FolderState::Run);
        assert_eq!(view.why.as_deref(), Some(FOLDER_SAVING));
    }

    #[test]
    fn the_storage_shows_its_room_once_it_is_known() {
        let field = Field::new(Key::StorageRoot, Some("/s"));
        let view = folder_view(Key::StorageRoot, false, Some(&field), Some(142_000_000_000));
        assert_eq!(view.state, FolderState::Ok);
        assert_eq!(view.why, None);
        let (free, need) = view.space.expect("the room is known");
        assert!((free - 142.0).abs() < 0.01);
        assert!((need - STORAGE_NEED_GB).abs() < 0.01);
        // Before the room is read the storage says nothing more than its path.
        let view = folder_view(Key::StorageRoot, false, Some(&field), None);
        assert_eq!(view.space, None);
        // A storage that is not set is not wrong, only not chosen yet.
        let unset = Field::new(Key::StorageRoot, None);
        let view = folder_view(Key::StorageRoot, false, Some(&unset), None);
        assert_eq!(view.state, FolderState::Off);
        assert_eq!(view.space, None);
    }

    #[test]
    fn a_key_the_tab_does_not_list_is_named_after_the_storage() {
        assert_eq!(label_of(Key::NewVegas), FOLDER_FNV);
        assert_eq!(label_of(Key::Fallout3), FOLDER_FO3);
        assert_eq!(label_of(Key::StorageRoot), FOLDER_STORE);
        assert_eq!(tag_of(Key::NewVegas), "system.game.newvegas");
    }
}
