// SPDX-License-Identifier: GPL-3.0-only
//! The command palette (F-OVERLAY-08) and the Shortcuts overlay, drawn after the dialog layer as the demo's `.pal`
//! and the shortcuts dialog. They only draw and read keys; what a picked row does is the shell's.

use crate::icons::Icon;
use crate::ui::button::{Button, Kind};
use crate::ui::dialog::Dialog;
use crate::ui::grid::Track;
use crate::ui::kbd::Kbd;
use crate::ui::palette::Palette as UiPalette;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::types::PaletteItem;
use eframe::egui::{self, Key, Modifiers};
use raul_ui_model::palette::{Action, Do, Page, Palette};

/// The palette's search field hint.
const PLACEHOLDER: &str = "Pages, actions, profiles, mods";
/// What a screen reader calls the palette.
const PALETTE_LABEL: &str = "Search or go to\u{2026}";
/// The width of the key column of the Shortcuts overlay (`lw: 120px`).
const KEYS_WIDTH: f32 = 120.0;
/// The title of the Shortcuts overlay.
pub const SHORTCUTS_TITLE: &str = "Shortcuts";
/// The overlay's rows: the keys and what they do.
const SHORTCUTS: [(&str, &str); 6] = [
    ("Ctrl K", "Search or go to a page"),
    ("?", "This list"),
    ("Alt ↑ / Alt ↓", "Move the focused mod, group or plugin"),
    ("Space", "Switch or tick the focused control"),
    ("Enter", "Open the focused row"),
    ("Esc", "Close a menu or dialog"),
];

/// The palette and the Shortcuts overlay.
#[derive(Debug, Default)]
pub struct Overlays {
    palette: Option<Palette>,
    shortcuts: bool,
}

impl Overlays {
    /// Whether either overlay is shown.
    pub fn is_open(&self) -> bool {
        self.palette.as_ref().is_some_and(Palette::is_open) || self.shortcuts
    }

    /// Whether the palette is shown.
    pub fn palette_open(&self) -> bool {
        self.palette.as_ref().is_some_and(Palette::is_open)
    }

    /// Whether the Shortcuts overlay is shown.
    pub fn shortcuts_open(&self) -> bool {
        self.shortcuts
    }

    /// Opens the palette over `palette` (closed or open), with an empty query; the Shortcuts overlay closes.
    pub fn open_palette(&mut self, mut palette: Palette) {
        palette.open();
        self.palette = Some(palette);
        self.shortcuts = false;
    }

    /// Closes the palette.
    pub fn close_palette(&mut self) {
        self.palette = None;
    }

    /// Opens the Shortcuts overlay; the palette closes.
    pub fn open_shortcuts(&mut self) {
        self.shortcuts = true;
        self.palette = None;
    }

    /// The id of the palette's search field.
    pub fn palette_field() -> egui::Id {
        egui::Id::unique("palette-field")
    }

    /// Draws the palette when open (`UiPalette`). Up and Down move the highlight and Enter picks it; the pick is
    /// returned and the palette closes. Esc and a click outside close it.
    pub fn palette(&mut self, ui: &mut egui::Ui) -> Option<Do> {
        let ctx = ui.ctx().clone();
        let palette = self.palette.as_mut()?;
        let (down, up, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::Enter),
            )
        });
        if down {
            palette.move_selection(true);
        }
        if up {
            palette.move_selection(false);
        }
        if enter && let Some(pick) = palette.run_selected() {
            self.palette = None;
            return Some(pick);
        }
        let selected = palette.selected().cloned();
        let results = palette.results();
        let cur = results
            .iter()
            .position(|e| selected.as_ref() == Some(*e))
            .unwrap_or(0);
        let items: Vec<PaletteItem> = results
            .iter()
            .map(|e| PaletteItem {
                icon: entry_icon(&e.action),
                label: e.title.clone(),
                kind: e.kind.label().to_owned(),
            })
            .collect();
        let mut query = palette.query().to_owned();
        let field = Self::palette_field();
        // The box takes the typing from the moment it opens.
        ctx.memory_mut(|m| m.request_focus(field));
        let out = UiPalette::new(&mut query, PALETTE_LABEL, PLACEHOLDER, &items, cur)
            .k(field)
            .show(ui);
        if query != palette.query() {
            palette.set_query(query);
        }
        if let Some(i) = out.go {
            palette.select(i);
            let pick = palette.run_selected();
            self.palette = None;
            return pick;
        }
        if out.close {
            self.palette = None;
        }
        None
    }

    /// Draws the Shortcuts overlay when open (the demo's `ShortcutsDialog`): the keys and what they do, and Close.
    pub fn shortcuts(&mut self, ui: &mut egui::Ui) {
        if !self.shortcuts {
            return;
        }
        let mut close = false;
        let out = Dialog::new(SHORTCUTS_TITLE)
            .actions(|ui| {
                close |= Button::new()
                    .kind(Kind::Primary)
                    .label(crate::catalogue::CLOSE)
                    .show(ui)
                    .clicked();
            })
            .show(ui, |ui| {
                Rows::new().show(ui, |ui| {
                    for (keys, what) in SHORTCUTS {
                        Row::new()
                            .lw(Track::Px(KEYS_WIDTH))
                            .name(what)
                            .lead_slot(|ui| {
                                Kbd::new().show(ui, |ui| {
                                    ui.add(egui::Label::new(keys).selectable(false));
                                });
                            })
                            .show(ui);
                    }
                });
            });
        if close || out.close {
            self.shortcuts = false;
        }
    }
}

/// The demo's icon of a palette row: the page's own, the action's, a user for a profile, the box for a mod.
fn entry_icon(action: &Do) -> Icon {
    match action {
        Do::Page(Page::Home) => Icon::Home,
        Do::Page(Page::Mods) | Do::OpenMod(_) => Icon::Mods,
        Do::Page(Page::LoadOrder) | Do::Action(Action::SortLoadOrder) => Icon::Load,
        Do::Page(Page::Lod) | Do::Action(Action::BuildLod) => Icon::Lod,
        Do::Page(Page::System) => Icon::Versions,
        Do::Page(Page::Doctor) => Icon::Doctor,
        Do::Page(Page::Settings) => Icon::Settings,
        Do::Page(Page::RealData) => Icon::Eye,
        Do::Action(Action::Play) => Icon::Play,
        Do::Action(Action::InstallMod | Action::NewProfile) => Icon::Plus,
        Do::Action(Action::RunStabilityTest) => Icon::Shield,
        Do::Action(Action::RunBenchmark) => Icon::Bolt,
        Do::Action(Action::CheckForUpdates) => Icon::Refresh,
        Do::Profile(_) => Icon::User,
        Do::About => Icon::Info,
    }
}
