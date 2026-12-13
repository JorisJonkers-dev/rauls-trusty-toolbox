// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSetGap.vue`: the space between two groups of settings in one section, a band in the colour of
//! the page with a line under it. It is decoration: it reports nothing to assistive technology.

use super::tokens;
use eframe::egui::{self, Stroke};

/// The height of the band, its line included.
pub const HEIGHT: f32 = 8.0;

/// The space between two groups of settings (`UiSetGap`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct SetGap;

impl SetGap {
    /// The band.
    pub fn new() -> Self {
        Self
    }

    /// Draws the band over the width of the section and returns the response of its rectangle.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), HEIGHT),
            egui::Sense::hover(),
        );
        if ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, 0.0, c.bg);
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0, c.line),
            );
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_ABOVE = "The group above";
    DEMO_BELOW = "The group below";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.label(DEMO_ABOVE);
    SetGap::new().show(ui);
    ui.label(DEMO_BELOW);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    /// Whether the last frame painted a line segment in `colour`.
    fn line_painted(h: &egui_kittest::Harness<'_>, colour: egui::Color32) -> bool {
        fn walk(shape: &egui::Shape, colour: egui::Color32) -> bool {
            match shape {
                egui::Shape::LineSegment { stroke, .. } => stroke.color == colour,
                egui::Shape::Vec(all) => all.iter().any(|s| walk(s, colour)),
                _ => false,
            }
        }
        h.output()
            .shapes
            .iter()
            .any(|clipped| walk(&clipped.shape, colour))
    }

    #[test]
    fn the_band_is_as_wide_as_its_section_and_eight_high() {
        let (rect, room) = testing::probe(|ui| {
            let room = ui.available_width();
            (SetGap::new().show(ui).rect, room)
        });
        testing::assert_close(rect.height(), HEIGHT);
        testing::assert_close(rect.width(), room);
    }

    #[test]
    fn the_band_is_the_colour_of_the_page_and_reports_nothing() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            SetGap.show(ui);
        });
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.fill == c.bg && (r.rect.height() - HEIGHT).abs() < 0.1),
            "the band"
        );
        assert!(line_painted(&h, c.line), "the line under it");
        assert_eq!(h.query_all_by_role(egui::Role::Label).count(), 0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_ABOVE).is_some());
    }
}
