// SPDX-License-Identifier: GPL-3.0-only
//! The palette (Ctrl K) and the Shortcuts overlay: the keys that open them, the palette's rows and what a pick runs.

use super::App;
use super::helpers::about;
use super::profiles::PROFILE_NEW;
use crate::pages::Task;
use eframe::egui;
use raul_ui_model::keymap::Keymap;
use raul_ui_model::pages::{PageId, View};
use raul_ui_model::palette::{
    self, Action as PaletteAction, Do, Entry, Page as PalettePage, Palette,
};
use raul_ui_model::profiles::NEW_PROFILE_BODY;

impl App {
    /// Ctrl K (Cmd K on macOS) opens the palette, or closes it again, wherever the keyboard is; "?" opens the
    /// Shortcuts overlay unless a text field or an overlay has the keyboard. A dialog holds both back.
    pub(super) fn overlay_keys(&mut self, ctx: &egui::Context) {
        if self.dialogs.is_open() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            if self.overlays.palette_open() {
                self.overlays.close_palette();
            } else {
                self.open_palette();
            }
            return;
        }
        let question = ctx.input(|i| {
            i.key_pressed(egui::Key::Questionmark)
                || i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Text(t) if t == "?"))
        });
        if question && !self.overlays.is_open() && !ctx.egui_wants_keyboard_input() {
            self.overlays.open_shortcuts();
        }
    }

    /// The palette's rows (F-OVERLAY-08): the pages and actions this window can open or run, "Switch to" each
    /// profile, and every mod. A page the window has no screen for (Real data) is left out.
    pub(super) fn palette_entries(&self) -> Vec<Entry> {
        let mut all: Vec<Entry> = palette::entries(&Keymap::default(), false)
            .into_iter()
            .filter(|e| match &e.action {
                Do::Page(p) => page_view(*p).is_some(),
                _ => true,
            })
            .collect();
        let profiles: Vec<(String, String)> = self
            .profiles
            .list()
            .iter()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        all.extend(palette::profile_entries(&profiles));
        let mods: Vec<_> = self.pages.iter().flat_map(|p| p.palette_mods()).collect();
        all.extend(palette::mod_entries(&mods));
        // About is not in the status bar any more; the palette keeps it reachable.
        all.push(palette::about_entry());
        all
    }

    /// Opens the palette with an empty query.
    pub(super) fn open_palette(&mut self) {
        let all = self.palette_entries();
        self.overlays.open_palette(Palette::new(all));
    }

    /// Runs the row the person picked, through the same handlers the buttons use.
    pub(super) fn run_pick(&mut self, pick: Do) {
        let open = |app: &mut App, page: PageId, task: Option<Task>| {
            app.view = View::Page(page);
            app.shell.task = task;
        };
        match pick {
            Do::Page(p) => {
                if let Some(view) = page_view(p) {
                    self.view = view;
                }
            }
            // A switch shows no toast: the demo has none for it.
            Do::Profile(id) => {
                self.profiles.switch(&id);
            }
            Do::About => self.dialogs.open(about()),
            Do::OpenMod(name) => open(self, PageId::Mods, Some(Task::OpenMod(name))),
            Do::Action(action) => match action {
                PaletteAction::Play => self.play(self.play_block()),
                PaletteAction::InstallMod => open(self, PageId::Mods, Some(Task::InstallMod)),
                PaletteAction::SortLoadOrder => {
                    open(self, PageId::LoadOrder, Some(Task::SortLoadOrder));
                }
                PaletteAction::BuildLod => open(self, PageId::Lod, Some(Task::BuildLod)),
                PaletteAction::CheckForUpdates => {
                    open(self, PageId::Versions, Some(Task::CheckForUpdates));
                }
                PaletteAction::NewProfile => self.open_new_profile(),
                PaletteAction::RunStabilityTest => {
                    open(self, PageId::Stability, Some(Task::RunStabilityTest));
                }
                PaletteAction::RunBenchmark => {
                    open(self, PageId::Benchmarks, Some(Task::RunBenchmark));
                }
            },
        }
    }

    /// The New profile dialog.
    pub(super) fn open_new_profile(&mut self) {
        self.dialogs.open(self.name_dialog(
            PROFILE_NEW,
            "New profile",
            NEW_PROFILE_BODY,
            "Create",
            String::new(),
            None,
        ));
    }
}

/// The palette page of a window page, `None` when the window has no screen for it yet.
pub(super) fn page_view(page: PalettePage) -> Option<View> {
    let id = match page {
        PalettePage::Home => PageId::Home,
        PalettePage::Mods => PageId::Mods,
        PalettePage::LoadOrder => PageId::LoadOrder,
        PalettePage::Lod => PageId::Lod,
        PalettePage::System => PageId::Versions,
        PalettePage::Settings => PageId::Settings,
        PalettePage::Doctor => PageId::Doctor,
        PalettePage::RealData => return None,
    };
    Some(View::Page(id))
}
