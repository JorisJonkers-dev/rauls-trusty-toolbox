// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPanel.vue`: the raised card a Setup step's body sits in: rounded, the raise background, padded;
//! its parts sit one gap apart. It is the `panel` place: the rows in a panel are boxes like the folder field.

use super::context::{self, Place};
use super::tokens;
use eframe::egui;

/// The raised card of a Setup step (`UiPanel`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Panel;

impl Panel {
    /// The panel.
    pub fn new() -> Self {
        Self
    }

    /// Draws the panel around the default slot and returns the response of the panel.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        context::in_place(ui, Place::Panel, |ui| {
            let builder = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
            ui.scope_builder(builder, |ui| {
                egui::Frame::new()
                    .fill(c.raise)
                    .corner_radius(tokens::R_CARD)
                    .inner_margin(egui::Margin::same(tokens::PAD_CARD as i8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = tokens::GAP_L;
                        slot(ui);
                    });
            })
            .response
        })
    }
}

crate::texts!(DEMO {
    DEMO_FIRST = "The game folder was found";
    DEMO_SECOND = "The mod folder is not set yet";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Panel::new().show(ui, |ui| {
        ui.label(DEMO_FIRST);
        ui.label(DEMO_SECOND);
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
        panel: Option<egui::Rect>,
        place: Option<Place>,
        clicks: u32,
    }

    fn harness<'a>() -> egui_kittest::Harness<'a, Seen> {
        testing::harness_state(Seen::default(), |ui, seen| {
            seen.room = Some(ui.max_rect());
            let (place, clicks) = (&mut seen.place, &mut seen.clicks);
            let response = Panel::new().show(ui, |ui| {
                *place = context::place(ui);
                if Button::new().label("One").show(ui).clicked() {
                    *clicks += 1;
                }
                Button::new().label("Two").show(ui);
            });
            seen.panel = Some(response.rect);
        })
    }

    #[test]
    fn the_panel_is_a_raised_rounded_card_as_wide_as_the_room() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = harness();
        let (room, panel) = (
            h.state().room.expect("drawn"),
            h.state().panel.expect("drawn"),
        );
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise)
            .expect("the card is painted");
        assert_eq!(card.corner_radius, egui::CornerRadius::from(tokens::R_CARD));
        testing::assert_close(card.rect.width(), room.width());
        testing::assert_close(panel.width(), room.width());
        testing::assert_close(panel.height(), card.rect.height());
    }

    #[test]
    fn its_parts_are_padded_and_one_gap_apart_in_the_panel_place() {
        let h = harness();
        let panel = h.state().panel.expect("drawn");
        assert_eq!(h.state().place, Some(Place::Panel));
        let one = testing::node(&h, egui::Role::Button, "One").rect();
        let two = testing::node(&h, egui::Role::Button, "Two").rect();
        testing::assert_close(one.left() - panel.left(), tokens::PAD_CARD);
        testing::assert_close(one.top() - panel.top(), tokens::PAD_CARD);
        testing::assert_close(two.top() - one.bottom(), tokens::GAP_L);
        testing::assert_close(panel.bottom() - two.bottom(), tokens::PAD_CARD);
    }

    #[test]
    fn a_click_in_the_panel_reaches_the_page() {
        let mut h = harness();
        testing::node(&h, egui::Role::Button, "One").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
