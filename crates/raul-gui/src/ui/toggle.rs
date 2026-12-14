// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiToggle.vue`: a switch with its words in front of it (Show disabled), the tool of a list that has
//! two views. A press on the words moves the switch too.

use super::state;
use super::switch::Switch;
use super::tokens;
use eframe::egui;

/// A switch with its words in front of it (`UiToggle`).
#[derive(Debug)]
#[must_use]
pub struct Toggle<'a> {
    on: &'a mut bool,
    label: String,
}

impl<'a> Toggle<'a> {
    /// A switch over the page's `on` (the `v-model`) with the words `label`.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            on,
            label: label.into(),
        }
    }

    /// Draws the words and the switch, and returns the response of the switch: `changed()` is the `v-model`
    /// update, also after a press on the words.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let enabled = ui.is_enabled();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = tokens::GAP_M;
            let galley = ui.painter().layout_no_wrap(
                self.label.clone(),
                tokens::regular(ui, tokens::FS),
                c.text,
            );
            // The words are the label of the switch: a press on them is a press on it, without a stop of their
            // own for the keyboard.
            let sense = if enabled {
                egui::Sense::CLICK
            } else {
                egui::Sense::hover()
            };
            let (rect, words) = ui.allocate_exact_size(galley.size(), sense);
            ui.painter().galley(rect.min, galley, c.text);
            let pressed = words.clicked();
            if pressed {
                *self.on = !*self.on;
            }
            if enabled {
                words.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            let mut response = Switch::new(self.on, self.label).show(ui);
            if pressed {
                response.mark_changed();
            }
            response
        })
        .inner
    }
}

crate::texts!(DEMO {
    DEMO_SHOW_DISABLED = "Show disabled";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("toggle-demo");
    state::with(
        ui,
        id,
        || false,
        |ui, on| {
            Toggle::new(on, DEMO_SHOW_DISABLED).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::{NodeT, Queryable};

    type State = (bool, u32);

    fn page(ui: &mut egui::Ui, (on, changes): &mut State) {
        if Toggle::new(on, "Show disabled").show(ui).changed() {
            *changes += 1;
        }
    }

    /// Where the words end, from the text painted in the last frame.
    fn words_right(h: &egui_kittest::Harness<'_, State>) -> f32 {
        h.output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == "Show disabled" => {
                    Some(text.pos.x + text.galley.size().x)
                }
                _ => None,
            })
            .expect("the words")
    }

    #[test]
    fn the_words_stand_before_a_switch_named_by_them() {
        let h = testing::harness_state((false, 0), page);
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(testing::text_colour(&h, "Show disabled"), Some(c.text));
        let switch = testing::node(&h, egui::Role::Switch, "Show disabled");
        assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::False));
        testing::assert_close(switch.rect().left() - words_right(&h), tokens::GAP_M);
        assert_eq!(
            h.query_all_by_label("Show disabled").count(),
            1,
            "the words are not named twice"
        );
    }

    #[test]
    fn a_press_on_the_switch_moves_it() {
        let mut h = testing::harness_state((false, 0), page);
        h.get_by_role_and_label(egui::Role::Switch, "Show disabled")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), (true, 1));
        let switch = testing::node(&h, egui::Role::Switch, "Show disabled");
        assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::True));
    }

    #[test]
    fn a_press_on_the_words_moves_the_switch_too() {
        let mut h = testing::harness_state((false, 0), page);
        let switch = testing::node(&h, egui::Role::Switch, "Show disabled").rect();
        let at = egui::pos2(words_right(&h) - 4.0, switch.center().y);
        for expected in [(true, 1), (false, 2)] {
            h.hover_at(at);
            h.drag_at(at);
            h.drop_at(at);
            h.run_steps(2);
            assert_eq!(*h.state(), expected);
        }
    }

    #[test]
    fn a_disabled_ui_does_not_move_it() {
        let mut h = testing::harness_state((false, 0), |ui, state: &mut State| {
            ui.disable();
            page(ui, state);
        });
        let switch = testing::node(&h, egui::Role::Switch, "Show disabled").rect();
        let at = egui::pos2(words_right(&h) - 4.0, switch.center().y);
        h.hover_at(at);
        h.drag_at(at);
        h.drop_at(at);
        h.get_by_role_and_label(egui::Role::Switch, "Show disabled")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), (false, 0));
    }

    #[test]
    fn the_demo_draws_and_its_switch_moves() {
        let mut h = testing::harness(demo);
        h.get_by_role_and_label(egui::Role::Switch, "Show disabled")
            .click();
        h.run_steps(2);
        let switch = testing::node(&h, egui::Role::Switch, "Show disabled");
        assert_eq!(switch.accesskit_node().toggled(), Some(Toggled::True));
    }
}
