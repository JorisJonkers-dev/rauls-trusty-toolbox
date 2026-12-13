// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiFooter.vue`: the footer of the app: no status, only the design notes and the shortcuts, at the
//! right (the default slot). It is the `foot` place.
//!
//! The demo's footer gets its height from the grid of the app (`App.vue`: a row of 28 px); here it is
//! [`HEIGHT`].

use super::context::{self, Place};
use super::tokens;
use super::toolbar;
use eframe::egui;

/// The height of the footer: the last row of the app's grid.
pub const HEIGHT: f32 = 28.0;
/// The gap between the parts of the footer.
pub const GAP: f32 = 10.0;
/// The text size of the footer.
pub const FONT: f32 = tokens::rem(0.86);

/// The footer of the app (`UiFooter`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Footer;

impl Footer {
    /// The footer.
    pub fn new() -> Self {
        Self
    }

    /// Draws the footer with the default slot at its right and returns the response of the footer.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let font = tokens::regular(ui, FONT);
        context::in_place(ui, Place::Foot, |ui| {
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), HEIGHT),
                egui::Sense::hover(),
            );
            let inner = rect.shrink2(egui::vec2(tokens::PAD, 0.0));
            let id = response.id.with("end");
            toolbar::end_aligned(ui, id, inner, egui::UiBuilder::new(), |ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                ui.visuals_mut().override_text_color = Some(c.muted);
                ui.style_mut().override_font_id = Some(font);
                slot(ui);
            });
            response
        })
    }
}

crate::texts!(DEMO {
    DEMO_VERSIONS = "Engine 0.20.0, Toolbox 1.4.0";
    DEMO_NOTES = "Design notes";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    Footer::new().show(ui, |ui| {
        ui.label(DEMO_VERSIONS);
    });
    Footer::new().show(ui, |ui| {
        ui.label(DEMO_VERSIONS);
        Button::new()
            .label(DEMO_NOTES)
            .kind(Kind::Ghost)
            .sm(true)
            .show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;

    #[derive(Default)]
    struct Seen {
        room: Option<egui::Rect>,
        foot: Option<egui::Rect>,
        place: Option<Place>,
        clicks: u32,
    }

    fn harness<'a>() -> egui_kittest::Harness<'a, Seen> {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            seen.room = Some(ui.max_rect());
            let (place, clicks) = (&mut seen.place, &mut seen.clicks);
            let response = Footer::new().show(ui, |ui| {
                *place = context::place(ui);
                ui.label("Engine 0.20.0");
                if Button::new().label("Notes").sm(true).show(ui).clicked() {
                    *clicks += 1;
                }
            });
            seen.foot = Some(response.rect);
        });
        h.run_steps(3);
        h
    }

    #[test]
    fn the_footer_is_one_row_as_wide_as_the_room() {
        let h = harness();
        let (room, foot) = (
            h.state().room.expect("drawn"),
            h.state().foot.expect("drawn"),
        );
        testing::assert_close(foot.height(), HEIGHT);
        testing::assert_close(foot.width(), room.width());
        assert_eq!(FONT, 0.86 * tokens::REM);
    }

    #[test]
    fn the_slot_sits_at_the_right_in_the_foot_place_in_muted_text() {
        let h = harness();
        let foot = h.state().foot.expect("drawn");
        assert_eq!(h.state().place, Some(Place::Foot));
        let notes = testing::node(&h, egui::Role::Button, "Notes").rect();
        assert!(
            (notes.right() - (foot.right() - tokens::PAD)).abs() <= 1.0,
            "{notes:?} in {foot:?}"
        );
        assert!((notes.center().y - foot.center().y).abs() <= 1.0);
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(testing::text_colour(&h, "Engine 0.20.0"), Some(c.muted));
    }

    #[test]
    fn a_click_in_the_slot_reaches_the_page() {
        let mut h = harness();
        testing::node(&h, egui::Role::Button, "Notes").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
