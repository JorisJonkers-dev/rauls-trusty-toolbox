// SPDX-License-Identifier: GPL-3.0-only
//! The command palette (F-OVERLAY-08) and the Shortcuts overlay, drawn after the dialog layer as the demo's `.pal`
//! and the shortcuts dialog. They only draw and read keys; what a picked row does is the shell's.

use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};
use eframe::egui::{self, Align2, Color32, Key, Modifiers, RichText, Stroke};
use raul_ui_model::palette::{Action, Do, NOTHING_FOUND, Page, Palette};

/// The palette's search field hint.
const PLACEHOLDER: &str = "Pages, actions, profiles, mods";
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

    /// Draws the palette when open. Up and Down move the highlight and Enter picks it; the pick is returned and the
    /// palette closes. Esc and a click outside close it.
    pub fn palette(&mut self, ctx: &egui::Context, t: &Tokens) -> Option<Do> {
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
        let screen = ctx.content_rect();
        let area = egui::Modal::default_area(egui::Id::unique("palette")).anchor(
            Align2::CENTER_TOP,
            egui::vec2(0.0, (screen.height() * 0.12).max(16.0)),
        );
        let selected = palette.selected().cloned();
        let rows: Vec<(String, &'static str, Icon, bool)> = palette
            .results()
            .iter()
            .map(|e| {
                (
                    e.title.clone(),
                    e.kind.label(),
                    entry_icon(&e.action),
                    selected.as_ref() == Some(*e),
                )
            })
            .collect();
        let mut query = palette.query().to_owned();
        let mut clicked = None;
        let response = egui::Modal::new(egui::Id::unique("palette"))
            .area(area)
            .frame(modal_frame(t, 12))
            .backdrop_color(Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_width(576.0_f32.min(screen.width() - 56.0));
                ui.spacing_mut().item_spacing.y = 0.0;
                search_field(ui, t, &mut query);
                ui.add_space(8.0);
                if rows.is_empty() {
                    ui.add_space(10.0);
                    ui.label(RichText::new(NOTHING_FOUND).color(t.muted.color()));
                    ui.add_space(10.0);
                }
                for (i, (title, kind, icon, on)) in rows.iter().enumerate() {
                    if row(ui, t, title, kind, *icon, *on).clicked() {
                        clicked = Some(i);
                    }
                }
            });
        if query != palette.query() {
            palette.set_query(query);
        }
        if let Some(i) = clicked {
            palette.select(i);
            let pick = palette.run_selected();
            self.palette = None;
            return pick;
        }
        if response.should_close() {
            self.palette = None;
        }
        None
    }

    /// Draws the Shortcuts overlay when open: the keys and what they do, and Close.
    pub fn shortcuts(&mut self, ctx: &egui::Context, t: &Tokens) {
        if !self.shortcuts {
            return;
        }
        let mut close = false;
        let response = egui::Modal::new(egui::Id::unique("shortcuts"))
            .frame(modal_frame(t, 22))
            .backdrop_color(Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_width(476.0_f32.min(ctx.content_rect().width() - 70.0));
                ui.label(
                    RichText::new(SHORTCUTS_TITLE)
                        .text_style(theme::title_style())
                        .size(theme::base(ctx) * 1.25),
                );
                ui.add_space(10.0);
                for (keys, what) in SHORTCUTS {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 14.0;
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(110.0, 28.0), egui::Sense::hover());
                        ui.painter().rect_stroke(
                            rect,
                            6.0,
                            Stroke::new(1.0, t.line.color()),
                            egui::StrokeKind::Inside,
                        );
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            keys,
                            egui::FontId::monospace(12.5),
                            t.muted.color(),
                        );
                        ui.label(what);
                    });
                    ui.add_space(6.0);
                }
                ui.add_space(6.0);
                crate::widgets::dialog_footer(ui, |ui| {
                    close = crate::widgets::button(
                        ui,
                        crate::widgets::ButtonKind::Primary,
                        crate::catalogue::CLOSE,
                    )
                    .clicked();
                });
            });
        if close || response.should_close() {
            self.shortcuts = false;
        }
    }
}

/// The frame of an overlay (the demo's `.dlg`): `raise`, 20 round, a heavy shadow.
fn modal_frame(t: &Tokens, side: i8) -> egui::Frame {
    egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(side, 12))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(150),
        })
}

/// The demo's `search` icon at 16, in `muted`, centred at `centre`.
fn magnifier(ui: &egui::Ui, centre: egui::Pos2, t: &Tokens) {
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(centre, egui::vec2(16.0, 16.0)),
        Icon::Search,
        t.muted.color(),
    );
}

/// The search field of the palette (`.srch`): a magnifier and the query, focused while the palette is open.
fn search_field(ui: &mut egui::Ui, t: &Tokens, query: &mut String) {
    ui.horizontal(|ui| {
        ui.set_height(40.0);
        ui.add_space(14.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        magnifier(ui, rect.center(), t);
        let width = ui.available_width();
        let edit = ui.add(
            crate::widgets::centred_edit(
                egui::TextEdit::singleline(query)
                    .hint_text(PLACEHOLDER)
                    .margin(egui::Margin::symmetric(4, 0)),
                28.0,
            )
            .desired_width(width),
        );
        // The field's name for the accessibility tree: the hint is only drawn, so a reader would not find it.
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, PLACEHOLDER));
        edit.request_focus();
    });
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

/// One result row (`.pi`): 42 high, the title and at the right the kind, filled `sel` when highlighted.
fn row(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    kind: &str,
    icon: Icon,
    on: bool,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), egui::Sense::click());
    let response = crate::widgets::hand(response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    if on || response.hovered() {
        ui.painter().rect_filled(rect, 10.0, t.sel.color());
    }
    let base = theme::base(ui.ctx());
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 12.0 + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        icon,
        t.text.color(),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 12.0 + 16.0 + 10.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        egui::FontId::proportional(base),
        t.text.color(),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 12.0, rect.center().y),
        Align2::RIGHT_CENTER,
        kind,
        egui::FontId::proportional(base * 0.84),
        t.muted.color(),
    );
    response
}
