// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSection.vue`: a part of a page: the heading, then its body (the default slot). `card` puts the
//! body in a raised card. Without a title the body stands alone: its content names itself.
//!
//! Use this for a part of an ordinary page or dialog; the rows of a settings page are `UiSetSection`.

use super::tokens;
use eframe::egui;

/// The side padding of the heading.
pub const HEAD_PX: f32 = 6.0;
/// The text size of the heading.
pub const HEAD_FONT: f32 = tokens::rem(0.86);
/// The level of the heading (`h3`).
pub const HEAD_LEVEL: usize = 3;

/// A part of a page (`UiSection`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Section {
    title: Option<String>,
    card: bool,
}

impl Section {
    /// A part without a heading, its body on the page.
    pub fn new() -> Self {
        Self::default()
    }

    /// `title`: the heading over the body.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `card`: the body sits in a raised card.
    pub fn card(mut self, card: bool) -> Self {
        self.card = card;
        self
    }

    /// Draws the part with the default slot as its body and returns the response of the part.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let builder = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_builder(builder, |ui| {
            let width = ui.available_width();
            ui.set_min_width(width);
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(title) = self.title.filter(|title| !title.is_empty()) {
                let galley = ui.painter().layout_no_wrap(
                    title.clone(),
                    tokens::semibold(ui, HEAD_FONT),
                    c.muted,
                );
                let (rect, response) = ui
                    .allocate_exact_size(egui::vec2(width, galley.size().y), egui::Sense::hover());
                response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, &title));
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_level(HEAD_LEVEL));
                ui.painter().galley(
                    egui::pos2(rect.left() + HEAD_PX, rect.top()),
                    galley,
                    c.muted,
                );
                ui.add_space(tokens::GAP_S);
            }
            if self.card {
                egui::Frame::new()
                    .fill(c.raise)
                    .corner_radius(tokens::R_CARD)
                    .inner_margin(egui::Margin::same(tokens::PAD_CARD as i8))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = tokens::GAP_M;
                        slot(ui);
                    });
            } else {
                ui.spacing_mut().item_spacing.y = tokens::GAP_M;
                slot(ui);
            }
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "Installers";
    DEMO_CARD = "About";
    DEMO_FIRST = "The first line of the part";
    DEMO_SECOND = "The second line of the part";
    DEMO_ALONE = "A part without a heading";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Section::new().title(DEMO_TITLE).show(ui, |ui| {
        ui.label(DEMO_FIRST);
        ui.label(DEMO_SECOND);
    });
    Section::new().title(DEMO_CARD).card(true).show(ui, |ui| {
        ui.label(DEMO_FIRST);
        ui.label(DEMO_SECOND);
    });
    Section::new().card(true).show(ui, |ui| {
        ui.label(DEMO_ALONE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[derive(Default)]
    struct Seen {
        room: Option<egui::Rect>,
        part: Option<egui::Rect>,
        clicks: u32,
    }

    fn harness(title: Option<&str>, card: bool) -> egui_kittest::Harness<'_, Seen> {
        testing::harness_state(Seen::default(), move |ui, seen| {
            seen.room = Some(ui.max_rect());
            let clicks = &mut seen.clicks;
            let mut part = Section::new().card(card);
            if let Some(title) = title {
                part = part.title(title);
            }
            let response = part.show(ui, |ui| {
                if Button::new().label("One").show(ui).clicked() {
                    *clicks += 1;
                }
                Button::new().label("Two").show(ui);
            });
            seen.part = Some(response.rect);
        })
    }

    #[test]
    fn the_heading_is_a_muted_heading_of_level_three_over_the_body() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = harness(Some("Checks"), false);
        let part = h.state().part.expect("drawn");
        let head = testing::node(&h, egui::Role::Heading, "Checks");
        assert_eq!(head.accesskit_node().level(), Some(HEAD_LEVEL));
        let head = head.rect();
        let one = testing::node(&h, egui::Role::Button, "One").rect();
        let two = testing::node(&h, egui::Role::Button, "Two").rect();
        testing::assert_close(head.top(), part.top());
        testing::assert_close(one.top() - head.bottom(), tokens::GAP_S);
        testing::assert_close(two.top() - one.bottom(), tokens::GAP_M);
        testing::assert_close(one.left(), part.left());
        assert_eq!(testing::text_colour(&h, "Checks"), Some(c.muted));
        assert!(!testing::painted(&h, c.raise), "no card");
    }

    #[test]
    fn without_a_title_the_body_stands_alone() {
        for title in [None, Some("")] {
            let h = harness(title, false);
            let part = h.state().part.expect("drawn");
            assert_eq!(h.query_all_by_role(egui::Role::Heading).count(), 0);
            let one = testing::node(&h, egui::Role::Button, "One").rect();
            testing::assert_close(one.top(), part.top());
        }
    }

    #[test]
    fn a_card_is_raised_rounded_padded_and_as_wide_as_the_room() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = harness(None, true);
        let (room, part) = (
            h.state().room.expect("drawn"),
            h.state().part.expect("drawn"),
        );
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise)
            .expect("the card is painted");
        assert_eq!(card.corner_radius, egui::CornerRadius::from(tokens::R_CARD));
        testing::assert_close(card.rect.width(), room.width());
        testing::assert_close(part.width(), room.width());
        let one = testing::node(&h, egui::Role::Button, "One").rect();
        let two = testing::node(&h, egui::Role::Button, "Two").rect();
        testing::assert_close(one.left() - card.rect.left(), tokens::PAD_CARD);
        testing::assert_close(one.top() - card.rect.top(), tokens::PAD_CARD);
        testing::assert_close(card.rect.bottom() - two.bottom(), tokens::PAD_CARD);
        testing::assert_close(two.top() - one.bottom(), tokens::GAP_M);
    }

    #[test]
    fn a_click_in_the_body_reaches_the_page() {
        let mut h = harness(Some("Checks"), true);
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
