// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiKbd.vue`: a key or a shortcut, drawn as a key cap. The slot holds the keys, in the monospace
//! face and the muted colour of the cap.
//!
//! Not ported: the demo's `margin-left: auto`, which moves the cap to the end of a flex row; in egui the parent
//! places it.

use super::tokens;
use eframe::egui::{self, Stroke};

/// The side padding of the cap.
pub const PAD_X: i8 = 6;
/// The padding over and under the keys.
pub const PAD_Y: i8 = 1;
/// The width of the cap's border.
pub const BORDER: f32 = 1.0;
/// The text size of the keys in rem.
pub const FONT_REM: f32 = 0.78;

/// A key cap (`UiKbd`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Kbd;

impl Kbd {
    /// A key cap.
    pub fn new() -> Self {
        Self
    }

    /// Draws the cap around the slot (the keys) and returns the response of the cap.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let font = tokens::mono(ui, tokens::rem(FONT_REM));
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(PAD_X, PAD_Y))
            .stroke(Stroke::new(BORDER, c.line))
            .corner_radius(tokens::R_ROW)
            .show(ui, |ui| {
                ui.style_mut().override_font_id = Some(font);
                ui.visuals_mut().override_text_color = Some(c.muted);
                slot(ui);
            })
            .response
    }
}

crate::texts!(DEMO {
    DEMO_PALETTE = "Ctrl K";
    DEMO_BACK = "Alt \u{2190}";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        for keys in [DEMO_PALETTE, DEMO_BACK] {
            Kbd::new().show(ui, |ui| {
                ui.add(egui::Label::new(keys).selectable(false));
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn the_cap_is_a_bordered_box_around_its_keys() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness_state(None, |ui, cap| {
            *cap = Some(
                Kbd::new()
                    .show(ui, |ui| {
                        ui.label("Ctrl K");
                    })
                    .rect,
            );
        });
        let cap: egui::Rect = h.state().expect("the cap was drawn");
        let keys = h.get_by_label("Ctrl K").rect();
        let side = f32::from(PAD_X) + BORDER;
        let edge = f32::from(PAD_Y) + BORDER;
        testing::assert_close(cap.width(), keys.width() + 2.0 * side);
        testing::assert_close(cap.height(), keys.height() + 2.0 * edge);
        testing::assert_close(keys.left() - cap.left(), side);
        let border = testing::rects(&h)
            .into_iter()
            .find(|r| r.stroke.color == c.line)
            .expect("the border");
        assert_eq!(border.stroke.width, BORDER);
        assert_eq!(
            border.corner_radius,
            egui::CornerRadius::from(tokens::R_ROW)
        );
        assert_eq!(testing::text_colour(&h, "Ctrl K"), Some(c.muted));
    }

    #[test]
    fn the_keys_are_set_in_the_small_monospace_face() {
        let font = testing::probe(|ui| {
            let mut seen = None;
            Kbd::new().show(ui, |ui| {
                seen = ui.style().override_font_id.clone();
            });
            (seen, tokens::mono(ui, tokens::rem(FONT_REM)))
        });
        assert_eq!(font.0, Some(font.1.clone()));
        assert_eq!(font.1.family, egui::FontFamily::Monospace);
        testing::assert_close(font.1.size, 0.78 * tokens::REM);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label("Ctrl K").is_some());
    }
}
