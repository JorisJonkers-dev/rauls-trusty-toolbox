// SPDX-License-Identifier: GPL-3.0-only
//! From the page's state to what one frame draws: pure functions of the state, tested without drawing.

use super::view::{
    BarView, Body, Extra, FoldersView, GeneralView, Group, LocGroup, LocView, MoreView, Problem,
    Snapshot, SwitchRow, Tab, Toggle,
};
use super::{
    Ask, CACHE_NONE, CACHE_SET, HINT_AUTO_CHECK, HINT_HIGH_CONTRAST, HINT_REDUCE_MOTION,
    LABEL_AUTO_CHECK, LABEL_AUTO_CHECK_SWITCH, LABEL_DOWNLOAD_CACHE, LABEL_HIGH_CONTRAST,
    LABEL_LARGER_TEXT, LABEL_REDUCE_MOTION, LABEL_STORAGE, LABEL_TTW_MOD, NEXUS_REMOVE_ACTION,
    NEXUS_REMOVE_BODY, NEXUS_REMOVE_TITLE, NOTE_DOWNLOAD_CACHE, NOTE_FALLOUT3, NOTE_REQUIRED,
    NOTE_STORAGE, RUN_SETUP_ACTION, RUN_SETUP_BODY, RUN_SETUP_TITLE, SECTION_GAMES,
    SECTION_STORAGE, STATE_READING, STATE_SAVES, STATE_SAVING, STATE_UNREADABLE, Settings,
    TTW_INSTALLED, TTW_NOT_INSTALLED, TTW_READING, TTW_UNKNOWN, channel_hint, is_open,
};
use crate::pages::folders::{FIND_NOT_HERE, FOLDER_FNV, FOLDER_FO3, FolderView, Free, folder_view};
use crate::pages::parts::confirm::Confirm;
use crate::pages::parts::nexus_row::view_of;
use crate::pages::shared::available;
use crate::ui::folder::State as FolderState;
use crate::ui::status::Kind as StatusKind;
use eframe::egui;
use raul_ui_model::pages::settings::{Fetch, Key};
use raul_ui_model::pages::setup::detect_command;
use raul_ui_service::parts::Channel;

/// The words of a folder's name with what it is for: "Fallout: New Vegas · Required".
fn named(name: &str, note: &str) -> String {
    format!("{name} · {note}")
}

impl Settings {
    /// What this frame draws.
    pub(super) fn snapshot(&self, ctx: &egui::Context) -> Snapshot {
        let body = match self.tab {
            Tab::General => Body::General(self.general_view(ctx)),
            Tab::More => Body::More(self.more_view(ctx)),
        };
        Snapshot {
            bar: self.bar_view(),
            body,
            dialog: self.ask.map(dialog_of),
        }
    }

    /// The bar: the tab and what the page is doing.
    pub(super) fn bar_view(&self) -> BarView {
        let (kind, words) = match &self.folders.state.config {
            Fetch::Idle | Fetch::Loading => (StatusKind::Run, STATE_READING),
            Fetch::Failed(_) => (StatusKind::Err, STATE_UNREADABLE),
            Fetch::Ready(_) if self.folders.state.saving() => (StatusKind::Run, STATE_SAVING),
            Fetch::Ready(_) => (StatusKind::Off, STATE_SAVES),
        };
        BarView {
            tab: self.tab,
            status: (kind, words.to_owned()),
        }
    }

    /// General: the folders and the Nexus account.
    fn general_view(&self, ctx: &egui::Context) -> GeneralView {
        let folders = match &self.folders.state.config {
            Fetch::Idle | Fetch::Loading => FoldersView::Reading,
            Fetch::Failed(why) => FoldersView::Failed(why.clone()),
            Fetch::Ready(_) => FoldersView::Listed(vec![
                LocGroup {
                    group: Group::Games,
                    title: SECTION_GAMES,
                    open: is_open(ctx, Group::Games),
                    rows: self.game_rows(),
                },
                LocGroup {
                    group: Group::Storage,
                    title: SECTION_STORAGE,
                    open: is_open(ctx, Group::Storage),
                    rows: self.storage_rows(),
                },
            ]),
        };
        GeneralView {
            folders,
            nexus: view_of(&self.nexus, self.nexus_replacing),
        }
    }

    /// A game folder: found or not, with Find.
    fn game_row(&self, key: Key, name: &str, note: &str) -> LocView {
        let mut folder = folder_view(
            key,
            named(name, note),
            false,
            self.folders.finding(key),
            self.folders.state.field(key),
            Free::Idle,
        );
        folder.find = true;
        if !available(&detect_command()) {
            folder.find_off = Some(FIND_NOT_HERE.to_owned());
        }
        LocView {
            folder,
            extra: Extra::None,
        }
    }

    /// The game installations: New Vegas, Fallout 3 and Tale of Two Wastelands.
    pub(super) fn game_rows(&self) -> Vec<LocView> {
        vec![
            self.game_row(Key::NewVegas, FOLDER_FNV, NOTE_REQUIRED),
            self.game_row(Key::Fallout3, FOLDER_FO3, NOTE_FALLOUT3),
            self.ttw_row(),
        ]
    }

    /// The Tale of Two Wastelands row: a Mod (a way to it in Installed), not installed (the way to install it), or
    /// not known because the mod list could not be read (read it again).
    pub(super) fn ttw_row(&self) -> LocView {
        let reading = self.pending.has(super::Job::Mods);
        let (state, why, extra) = match self.ttw_installed {
            Some(true) => (FolderState::Ok, TTW_INSTALLED, Extra::ShowTtw),
            Some(false) | None if reading => (FolderState::Run, TTW_READING, Extra::None),
            Some(false) | None if self.ttw_failed => {
                (FolderState::Warn, TTW_UNKNOWN, Extra::ReadTtw)
            }
            // Not installed, or not read yet: both offer the install.
            Some(false) | None => (FolderState::Off, TTW_NOT_INSTALLED, Extra::InstallTtw),
        };
        LocView {
            folder: FolderView {
                id: "ttw",
                key: None,
                label: LABEL_TTW_MOD.to_owned(),
                path: String::new(),
                state,
                why: Some(why.to_owned()),
                none: why.to_owned(),
                space: None,
                find: false,
                find_off: None,
                fixed: true,
            },
            extra,
        }
    }

    /// The Toolbox storage: the storage folder and the download cache.
    fn storage_rows(&self) -> Vec<LocView> {
        let storage = LocView {
            folder: folder_view(
                Key::StorageRoot,
                named(LABEL_STORAGE, NOTE_STORAGE),
                false,
                false,
                self.folders.state.field(Key::StorageRoot),
                self.folders.room(),
            ),
            extra: if self.folders.room() == Free::Failed {
                Extra::RetryRoom
            } else {
                Extra::None
            },
        };
        vec![storage, self.cache_row()]
    }

    /// The download cache: where the archives wait, shown and opened, never typed.
    pub(super) fn cache_row(&self) -> LocView {
        let path = self
            .cache_folder()
            .map_or_else(String::new, |p| p.display().to_string());
        let set = !path.is_empty();
        LocView {
            folder: FolderView {
                id: "cache",
                key: None,
                label: named(LABEL_DOWNLOAD_CACHE, NOTE_DOWNLOAD_CACHE),
                path,
                state: if set {
                    FolderState::Ok
                } else {
                    FolderState::Off
                },
                why: Some(CACHE_SET.to_owned()),
                none: CACHE_NONE.to_owned(),
                space: None,
                find: false,
                find_off: None,
                fixed: true,
            },
            extra: Extra::None,
        }
    }

    /// More: appearance, updates and the advanced rows.
    pub(super) fn more_view(&self, ctx: &egui::Context) -> MoreView {
        let display = crate::theme::display(ctx);
        let switch = |toggle, name, sub, on| SwitchRow {
            toggle,
            name,
            label: name,
            sub,
            on,
            dis: false,
        };
        let shown = self.auto_check_pending.or(self.auto_check);
        let update = SwitchRow {
            dis: shown.is_none(),
            label: LABEL_AUTO_CHECK_SWITCH,
            ..switch(
                Toggle::AutoCheck,
                LABEL_AUTO_CHECK,
                Some(HINT_AUTO_CHECK),
                shown.unwrap_or(false),
            )
        };
        let hint = channel_hint(self.channel);
        let sub = if self.channel.is_some() {
            format!("{hint} {}", super::CHANNEL_READ_ONLY)
        } else {
            hint.to_owned()
        };
        let problem = self
            .auto_check_failed
            .as_ref()
            .filter(|_| {
                !self.pending.has(super::Job::AutoCheck)
                    && !self.pending.has(super::Job::SetAutoCheck)
            })
            .map(|(error, why)| Problem {
                what: error.what,
                detail: error.detail,
                said: crate::pages::shared::without_command_hints(why),
                retry: true,
            });
        MoreView {
            look: vec![
                switch(
                    Toggle::Motion,
                    LABEL_REDUCE_MOTION,
                    Some(HINT_REDUCE_MOTION),
                    display.reduce_motion,
                ),
                switch(
                    Toggle::Contrast,
                    LABEL_HIGH_CONTRAST,
                    Some(HINT_HIGH_CONTRAST),
                    display.high_contrast,
                ),
                switch(Toggle::Larger, LABEL_LARGER_TEXT, None, display.larger_text),
            ],
            look_open: is_open(ctx, Group::Look),
            update,
            channel: (sub, self.channel == Some(Channel::Rolling)),
            updates_open: is_open(ctx, Group::Updates),
            problem,
            advanced_open: is_open(ctx, Group::Advanced),
        }
    }
}

/// The confirmation a question asks.
fn dialog_of(ask: Ask) -> Confirm {
    match ask {
        Ask::RemoveKey => Confirm {
            title: NEXUS_REMOVE_TITLE.to_owned(),
            text: NEXUS_REMOVE_BODY.to_owned(),
            more: Vec::new(),
            ok: NEXUS_REMOVE_ACTION.to_owned(),
            danger: true,
        },
        Ask::StartAgain => Confirm {
            title: RUN_SETUP_TITLE.to_owned(),
            text: RUN_SETUP_BODY.to_owned(),
            more: Vec::new(),
            ok: RUN_SETUP_ACTION.to_owned(),
            danger: true,
        },
    }
}
