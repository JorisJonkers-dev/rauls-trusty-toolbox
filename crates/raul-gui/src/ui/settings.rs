// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSettings.vue`: a settings page body, one scroll of sections ([`super::set_section::SetSection`]),
//! at most 920 px wide and in the middle of the page. It provides the place `gset`, so the drop-downs inside it are
//! all one width.
//!
//! The demo parts two sections with the margin of the second (`& + &`); egui has no sibling rule, so the body sets
//! the gap between the sections it holds.

use super::context::{self, Place};
use super::tokens;
use eframe::egui;

/// The most a settings page is wide.
pub const MAX_WIDTH: f32 = 920.0;

/// A settings page body (`UiSettings`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Settings;

impl Settings {
    /// The body of a settings page.
    pub fn new() -> Self {
        Self
    }

    /// Draws the sections of `slot` in the middle of the room and returns what `slot` returned.
    pub fn show<R>(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let room = ui.available_rect_before_wrap();
        let width = room.width().min(MAX_WIDTH);
        let left = room.center().x - width / 2.0;
        let rect = egui::Rect::from_min_max(
            egui::pos2(left, room.top()),
            egui::pos2(left + width, room.bottom()),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.spacing_mut().item_spacing.y = tokens::GAP_L;
        let out = context::in_place(&mut child, Place::Gset, slot);
        let used = child.min_rect();
        ui.allocate_rect(
            egui::Rect::from_min_max(
                egui::pos2(room.left(), room.top()),
                egui::pos2(room.right(), used.bottom().max(room.top())),
            ),
            egui::Sense::hover(),
        );
        out
    }
}

crate::texts!(DEMO {
    DEMO_FIRST = "The sections of a settings page stand here";
    DEMO_SECOND = "At most 920 px wide, in the middle of the page";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Settings::new().show(ui, |ui| {
        ui.label(DEMO_FIRST);
        ui.label(DEMO_SECOND);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn the_slot_sits_in_the_settings_place_and_gets_the_room() {
        let (place, width, room, gap) = testing::probe(|ui| {
            let room = ui.available_width();
            let (place, width, gap) = Settings::new().show(ui, |ui| {
                (
                    context::place(ui),
                    ui.available_width(),
                    ui.spacing().item_spacing.y,
                )
            });
            (place, width, room, gap)
        });
        assert_eq!(place, Some(Place::Gset));
        assert!(room < MAX_WIDTH, "the test window is narrower than a page");
        testing::assert_close(width, room);
        testing::assert_close(gap, tokens::GAP_L);
    }

    #[test]
    fn a_wide_page_keeps_the_body_at_its_width_in_the_middle() {
        let (left, width, after) = testing::probe(|ui| {
            let wide = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1200.0, 400.0));
            let mut page = ui.new_child(egui::UiBuilder::new().max_rect(wide));
            let (left, width) = Settings::new().show(&mut page, |ui| {
                ui.label("x");
                (ui.max_rect().left(), ui.available_width())
            });
            (left, width, page.min_rect())
        });
        testing::assert_close(width, MAX_WIDTH);
        testing::assert_close(left, (1200.0 - MAX_WIDTH) / 2.0);
        testing::assert_close(after.width(), 1200.0);
        assert!(after.height() > 0.0, "the page moves on below the body");
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_FIRST).is_some());
    }
}
