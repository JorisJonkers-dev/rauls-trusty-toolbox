// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTaskCards.vue`: task cards ([`TaskCard`](super::task_card::TaskCard)) side by side, in three
//! columns of the same width.
//!
//! The cards of the slot follow each other and wrap after the third; the row tells them how wide a column is
//! ([`task_card::COLUMN`]). A column is a whole number of points wide, so a row never wraps a card too early.

use super::context;
use super::task_card;
use super::tokens;
use eframe::egui;

/// How many cards sit side by side.
pub const COLUMNS: usize = 3;

/// The width of one column of a row that is `width` wide (`repeat(3, minmax(0, 1fr))`).
pub fn column(width: f32) -> f32 {
    let gaps = tokens::GAP_L * (COLUMNS - 1) as f32;
    ((width - gaps) / COLUMNS as f32).floor().max(0.0)
}

/// Task cards side by side (`UiTaskCards`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct TaskCards;

impl TaskCards {
    /// The row of cards.
    pub fn new() -> Self {
        Self
    }

    /// Draws the cards of the default slot side by side and returns the response of the row.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let width = ui.available_width();
        let layout = egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true);
        let response = ui
            .allocate_ui_with_layout(egui::vec2(width, 0.0), layout, |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::splat(tokens::GAP_L);
                context::provide(ui, task_card::COLUMN, column(width), slot);
            })
            .response;
        ui.add_space(tokens::GAP_L);
        response
    }
}

crate::texts!(DEMO {
    DEMO_NEXT = "Next step";
    DEMO_NEXT_SUB = "Download 287 mods";
    DEMO_OPEN = "Open";
    DEMO_LAST = "Last run";
    DEMO_LAST_SUB = "No run yet";
    DEMO_LOG = "Run log";
    DEMO_CHOICES = "Installer choices";
    DEMO_CHOICES_SUB = "1 not configured";
    DEMO_CONFIGURE = "Configure";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    use super::task_card::TaskCard;
    use super::types::IconName;
    TaskCards::new().show(ui, |ui| {
        TaskCard::new(IconName::Play, DEMO_NEXT, DEMO_NEXT_SUB).show(ui, |ui| {
            Button::new()
                .sm(true)
                .icon(IconName::Dl)
                .label(DEMO_OPEN)
                .show(ui);
        });
        TaskCard::new(IconName::Term, DEMO_LAST, DEMO_LAST_SUB).show(ui, |ui| {
            Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .label(DEMO_LOG)
                .show(ui);
        });
        TaskCard::new(IconName::Sliders, DEMO_CHOICES, DEMO_CHOICES_SUB).show(ui, |ui| {
            Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .label(DEMO_CONFIGURE)
                .show(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::task_card::TaskCard;
    use crate::ui::testing;
    use crate::ui::types::IconName;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_column_is_a_third_of_the_row_less_the_gaps() {
        assert_eq!(column(624.0), 200.0);
        assert_eq!(column(625.5), 200.0);
        assert_eq!(column(10.0), 0.0);
        let used = column(700.0) * 3.0 + 2.0 * tokens::GAP_L;
        assert!(used <= 700.0 && 700.0 - used < 3.0);
    }

    #[test]
    fn three_cards_sit_side_by_side_and_a_fourth_wraps() {
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.allocate_ui(egui::vec2(624.0, 400.0), |ui| {
                TaskCards::new().show(ui, |ui| {
                    assert_eq!(context::inject::<f32>(ui, task_card::COLUMN), Some(200.0));
                    for name in ["One", "Two", "Three", "Four"] {
                        TaskCard::new(IconName::Play, name, "To do").show(ui, |_| {});
                    }
                });
                ui.label("Under");
            });
        });
        h.run_steps(2);
        let at: Vec<egui::Rect> = ["One", "Two", "Three", "Four"]
            .into_iter()
            .map(|name| testing::node(&h, egui::Role::Label, name).rect())
            .collect();
        testing::assert_close(at[0].top(), at[1].top());
        testing::assert_close(at[1].top(), at[2].top());
        testing::assert_close(at[1].left() - at[0].left(), 200.0 + tokens::GAP_L);
        testing::assert_close(at[2].left() - at[1].left(), 200.0 + tokens::GAP_L);
        testing::assert_close(at[3].left(), at[0].left());
        assert!(at[3].top() > at[0].bottom() + tokens::GAP_L);
        // The space under the row: the card ends its padding under its second line.
        let under = h.get_by_label("Under").rect();
        let last = h
            .get_all_by_label("To do")
            .map(|n| n.rect().bottom())
            .fold(0.0, f32::max);
        testing::assert_close(under.top() - last, 2.0 * tokens::GAP_L);
    }

    #[test]
    fn the_demo_draws_its_three_cards_in_one_row() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        let first = h.get_by_label(DEMO_NEXT).rect();
        let third = h.get_by_label(DEMO_CHOICES).rect();
        testing::assert_close(first.top(), third.top());
        assert!(third.left() > first.left());
    }
}
