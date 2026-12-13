// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiDropLine.vue`: the accent line that shows where a dragged row will land, between two rows of a
//! list.

use super::tokens;
use eframe::egui;

/// The height of the line.
pub const HEIGHT: f32 = 4.0;
/// How far the line reaches over the row above it and the row below it (the demo's negative margin).
pub const OVERLAP: f32 = 1.0;

/// The drop line (`UiDropLine`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct DropLine;

impl DropLine {
    /// The drop line.
    pub fn new() -> Self {
        Self
    }

    /// Draws the line and returns the response of the room it takes between the rows.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let size = egui::vec2(ui.available_width(), HEIGHT - 2.0 * OVERLAP);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        let line = rect.expand2(egui::vec2(-tokens::GAP_M, OVERLAP));
        ui.painter()
            .rect_filled(line, tokens::R_RAIL, tokens::colors(ui).accent);
        response
    }
}

crate::texts!(DEMO {
    DEMO_ABOVE = "The row above";
    DEMO_BELOW = "The row below";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::row::Row;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        Row::new().name(DEMO_ABOVE).show(ui);
        DropLine::new().show(ui);
        Row::new().name(DEMO_BELOW).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;

    #[test]
    fn the_line_is_an_accent_rail_inset_from_the_rows_edges() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut room = None;
        let h = testing::harness(|ui| {
            room = Some(DropLine::new().show(ui).rect);
        });
        let line = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.accent)
            .expect("the line");
        drop(h);
        let room = room.expect("drawn");
        testing::assert_close(line.rect.height(), HEIGHT);
        testing::assert_close(room.height(), HEIGHT - 2.0 * OVERLAP);
        testing::assert_close(line.rect.left(), room.left() + tokens::GAP_M);
        testing::assert_close(line.rect.right(), room.right() - tokens::GAP_M);
        assert_eq!(line.corner_radius, egui::CornerRadius::from(tokens::R_RAIL));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
