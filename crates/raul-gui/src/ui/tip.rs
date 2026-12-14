// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTip.vue`: a short hint on hover and focus for what its slot holds. The hint itself is drawn by
//! the one tooltip layer of the app (`UiTipLayer`), which this component offers its tip to while the pointer is
//! over the slot or the keyboard focus is in it.

use super::button::{Button, Kind};
use super::tip_layer::{self, Target, TipLayer};
use super::types::IconName;
use eframe::egui;

/// `edge`: the edge of the window the target stands at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Edge {
    /// `l`: the left edge.
    L,
}

/// A hint for its slot (`UiTip`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Tip {
    tip: String,
    edge: Option<Edge>,
}

impl Tip {
    /// A hint that says `tip`.
    pub fn new(tip: impl Into<String>) -> Self {
        Self {
            tip: tip.into(),
            edge: None,
        }
    }

    /// `edge`: keeps the hint inside the window at that edge. The layer keeps every hint inside the window, so
    /// this changes nothing.
    pub fn edge(mut self, edge: Edge) -> Self {
        self.edge = Some(edge);
        self
    }

    /// Draws the slot and offers the hint for it; returns the response of the slot's room.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let response = ui.scope(slot).response;
        let rect = response.rect;
        let hovered = ui.rect_contains_pointer(rect);
        let layer = ui.layer_id();
        let focused = ui
            .memory(egui::Memory::focused)
            .and_then(|id| ui.ctx().read_response(id))
            .is_some_and(|inside| inside.layer_id == layer && rect.contains_rect(inside.rect));
        if hovered || focused {
            let target = Target {
                id: response.id,
                rect,
                tip: self.tip,
                below: false,
            };
            tip_layer::offer(ui.ctx(), target, !hovered);
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_HELP = "Help";
    DEMO_TIP = "A tooltip, kept inside the window at the edges";
    DEMO_MORE = "More help";
    DEMO_EDGE_TIP = "A tooltip at the left edge";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        Tip::new(DEMO_TIP).show(ui, |ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Info)
                .title(DEMO_HELP)
                .show(ui);
        });
        Tip::new(DEMO_EDGE_TIP).edge(Edge::L).show(ui, |ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Info)
                .title(DEMO_MORE)
                .show(ui);
        });
    });
    TipLayer::new().show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn page(ui: &mut egui::Ui) {
        ui.add_space(100.0);
        ui.horizontal(|ui| {
            Tip::new("A hint").show(ui, |ui| {
                Button::new().label("Target").show(ui);
            });
            Tip::new("Another").edge(Edge::L).show(ui, |ui| {
                Button::new().label("Next").show(ui);
            });
            Button::new().label("Plain").show(ui);
        });
        TipLayer::new().show(ui);
    }

    #[test]
    fn the_hint_shows_while_the_pointer_is_over_the_slot() {
        let mut h = testing::harness(page);
        assert!(h.query_by_label("A hint").is_none());
        h.get_by_label("Target").hover();
        h.run_steps(5);
        assert!(h.query_by_label("A hint").is_some());
        assert!(h.query_by_label("Another").is_none());
        // From one hint to the next there is no wait.
        h.get_by_label("Next").hover();
        h.run_steps(2);
        assert!(h.query_by_label("Another").is_some());
        assert!(h.query_by_label("A hint").is_none());
        h.get_by_label("Plain").hover();
        h.run_steps(3);
        assert!(h.query_by_label("Another").is_none());
    }

    #[test]
    fn the_hint_shows_for_the_keyboard_focus_in_the_slot() {
        let mut h = testing::harness(page);
        h.get_by_label("Target").focus();
        h.run_steps(4);
        assert!(h.query_by_label("A hint").is_some());
        h.get_by_label("Plain").focus();
        h.run_steps(3);
        assert!(h.query_by_label("A hint").is_none());
    }

    #[test]
    fn the_slot_is_drawn_and_the_response_is_its_room() {
        let h = testing::harness_state(None, |ui, room| {
            *room = Some(
                Tip::new("A hint")
                    .show(ui, |ui| {
                        Button::new().label("Target").show(ui);
                    })
                    .rect,
            );
        });
        let room: egui::Rect = h.state().expect("the slot was drawn");
        let button = h.get_by_label("Target").rect();
        assert!(room.contains_rect(button), "{room:?} {button:?}");
        testing::assert_close(room.height(), button.height());
        assert_eq!(Tip::new("x").edge(Edge::L).edge, Some(Edge::L));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        h.get_by_label("Help").hover();
        h.run_steps(5);
        assert!(
            h.query_by_label("A tooltip, kept inside the window at the edges")
                .is_some()
        );
    }
}
