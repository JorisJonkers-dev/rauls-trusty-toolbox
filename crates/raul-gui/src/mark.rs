// SPDX-License-Identifier: GPL-3.0-only
//! The status mark, shared by the setup path pages and the wizard (UI-RULES C3: colour, icon and word).

use crate::icons::{self, Icon};
use crate::shell;
use crate::theme::{self, Tokens};
use crate::widgets;
use eframe::egui::{self, RichText};
use raul_ui_model::pages::Severity;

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
