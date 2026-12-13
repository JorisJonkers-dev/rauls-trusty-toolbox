// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSlider.vue`: a range with its value on the right. `names` gives a word per value, `unit` stands
//! after the number.
//!
//! The demo draws the browser's own range in the accent colour; egui has none, so the range here is a sunk rail,
//! filled with the accent up to a round thumb. A press or a drag sets the value; with the focus, the arrow keys
//! step it and Home and End go to the ends.

use super::state;
use super::tokens;
use eframe::egui::{self, Color32, Stroke};

/// The width of the range.
pub const WIDTH: f32 = 220.0;
/// The gap between the range and its value.
pub const GAP: f32 = 10.0;
/// The least width of the value.
pub const VALUE_MIN_W: f32 = 64.0;
/// The diameter of the thumb, and the height of the range.
pub const THUMB: f32 = 16.0;
/// The height of the rail.
pub const RAIL: f32 = 4.0;

/// The slider (`UiSlider`).
#[derive(Debug)]
#[must_use]
pub struct Slider<'a> {
    v: &'a mut f64,
    min: f64,
    max: f64,
    step: f64,
    label: String,
    unit: String,
    names: Vec<String>,
    dis: bool,
}

impl<'a> Slider<'a> {
    /// A slider over the page's value `v` (the `v-model`) from `min` to `max`, named `label` for assistive
    /// technology.
    pub fn new(v: &'a mut f64, min: f64, max: f64, label: impl Into<String>) -> Self {
        Self {
            v,
            min,
            max,
            step: 1.0,
            label: label.into(),
            unit: String::new(),
            names: Vec::new(),
            dis: false,
        }
    }

    /// `step`: how far apart the values are (1 by default).
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// `unit`: what stands after the number.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = unit.into();
        self
    }

    /// `names`: a word per value, shown in place of the number.
    pub fn names(mut self, names: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.names = names.into_iter().map(Into::into).collect();
        self
    }

    /// `dis`: disabled.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// The value as the slider shows it: its name when it has one, the number and the unit otherwise.
    fn shown(&self) -> String {
        let v = *self.v;
        let name = if v >= 0.0 && v.fract() == 0.0 {
            self.names.get(v as usize)
        } else {
            None
        };
        name.cloned().unwrap_or_else(|| format!("{v}{}", self.unit))
    }

    /// The value of the range nearest to `x`: a whole number of steps from the least value, never past the ends.
    fn snap(&self, x: f64) -> f64 {
        let x = x.clamp(self.min, self.max.max(self.min));
        if self.step <= 0.0 {
            return x;
        }
        let steps = ((x - self.min) / self.step).round();
        let most = ((self.max - self.min) / self.step).floor().max(0.0);
        self.min + steps.min(most) * self.step
    }

    /// Where on the range the value stands, from 0 at the least value to 1 at the greatest.
    fn share(&self) -> f32 {
        if self.max > self.min {
            ((*self.v - self.min) / (self.max - self.min)).clamp(0.0, 1.0) as f32
        } else {
            0.0
        }
    }

    /// Takes what the pointer, the keys and assistive technology ask of the range `rect`.
    fn interact(&mut self, ui: &egui::Ui, rect: egui::Rect, response: &egui::Response) {
        use egui::accesskit::{Action, ActionData};
        let id = response.id;
        let mut value = *self.v;
        if let Some(pos) = response.interact_pointer_pos() {
            let (left, right) = (rect.left() + THUMB / 2.0, rect.right() - THUMB / 2.0);
            let share = ((pos.x - left) / (right - left)).clamp(0.0, 1.0);
            value = self.snap(self.min + f64::from(share) * (self.max - self.min));
        }
        if response.has_focus() {
            // The arrow keys step the value: they do not move the focus on.
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..Default::default()
                    },
                );
            });
            let (down, up, home, end) = ui.input(|i| {
                (
                    i.num_presses(egui::Key::ArrowLeft) + i.num_presses(egui::Key::ArrowDown),
                    i.num_presses(egui::Key::ArrowRight) + i.num_presses(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::Home),
                    i.key_pressed(egui::Key::End),
                )
            });
            value = self.snap(value + (up as f64 - down as f64) * self.step);
            if home {
                value = self.min;
            }
            if end {
                value = self.snap(self.max);
            }
        }
        let (steps, set) = ui.input(|i| {
            let steps = i.num_accesskit_action_requests(id, Action::Increment) as f64
                - i.num_accesskit_action_requests(id, Action::Decrement) as f64;
            let set = i
                .accesskit_action_requests(id, Action::SetValue)
                .filter_map(|request| match request.data {
                    Some(ActionData::NumericValue(value)) => Some(value),
                    _ => None,
                })
                .last();
            (steps, set)
        });
        if steps != 0.0 {
            value = self.snap(value + steps * self.step);
        }
        if let Some(set) = set {
            value = self.snap(set);
        }
        *self.v = value;
    }

    /// Draws the slider and returns the response of its range: `changed()` is the `v-model` update.
    pub fn show(mut self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let enabled = ui.is_enabled() && !self.dis;
        let sense = if enabled {
            egui::Sense::click_and_drag()
        } else {
            egui::Sense::hover()
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let (rect, mut response) = ui.allocate_exact_size(egui::vec2(WIDTH, THUMB), sense);
            let before = *self.v;
            if enabled {
                self.interact(ui, rect, &response);
            }
            if *self.v != before {
                response.mark_changed();
            }
            let value = *self.v;
            let label = self.label.clone();
            response.widget_info(|| egui::WidgetInfo::slider(enabled, value, &label));
            let (min, max, step) = (self.min, self.max, self.step);
            ui.ctx().accesskit_node_builder(response.id, |node| {
                use egui::accesskit::Action;
                node.set_min_numeric_value(min);
                node.set_max_numeric_value(max);
                node.set_numeric_value_step(step);
                if enabled {
                    node.add_action(Action::SetValue);
                    node.add_action(Action::Increment);
                    node.add_action(Action::Decrement);
                }
            });
            // A disabled control is drawn at half opacity; a disabled `Ui` fades its painter itself.
            let opacity = if enabled || !ui.is_enabled() {
                1.0
            } else {
                tokens::DISABLED
            };
            let dim = |colour: Color32| tokens::faded(colour, opacity);
            if ui.is_rect_visible(rect) {
                let mid = rect.center().y;
                let rail = egui::Rect::from_min_max(
                    egui::pos2(rect.left(), mid - RAIL / 2.0),
                    egui::pos2(rect.right(), mid + RAIL / 2.0),
                );
                let x = egui::lerp(
                    (rect.left() + THUMB / 2.0)..=(rect.right() - THUMB / 2.0),
                    self.share(),
                );
                let painter = ui.painter();
                painter.rect_filled(rail, tokens::R_RAIL, dim(c.sunk));
                if c.high_contrast {
                    painter.rect_stroke(
                        rail,
                        tokens::R_RAIL,
                        Stroke::new(1.0, dim(c.line)),
                        egui::StrokeKind::Outside,
                    );
                }
                let filled = egui::Rect::from_min_max(rail.min, egui::pos2(x, rail.bottom()));
                painter.rect_filled(filled, tokens::R_RAIL, dim(c.accent));
                painter.circle_filled(egui::pos2(x, mid), THUMB / 2.0, dim(c.accent));
                if response.has_focus() {
                    painter.rect_stroke(
                        rect.expand(tokens::FOCUS_OFFSET),
                        tokens::R_RAIL,
                        Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                        egui::StrokeKind::Outside,
                    );
                }
            }
            let galley = ui.painter().layout_no_wrap(
                self.shown(),
                tokens::regular(ui, tokens::FS),
                dim(c.text),
            );
            let size = egui::vec2(galley.size().x.max(VALUE_MIN_W), galley.size().y);
            let (words, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            // The value stands against the right edge of its room.
            let at = egui::pos2(words.right() - galley.size().x, words.top());
            ui.painter().galley(at, galley, dim(c.text));
            if enabled {
                response.on_hover_cursor(egui::CursorIcon::PointingHand)
            } else {
                response.on_hover_cursor(egui::CursorIcon::NotAllowed)
            }
        })
        .inner
    }
}

crate::texts!(DEMO {
    DEMO_DISTANCE = "View distance";
    DEMO_RATE = "Frame rate";
    DEMO_RATE_UNIT = " fps";
    DEMO_SHADOW = "Shadow distance";
    DEMO_LOWEST = "Lowest";
    DEMO_LOW = "Low";
    DEMO_NORMAL = "Normal";
    DEMO_FAR = "Far";
    DEMO_FARTHEST = "Farthest";
    DEMO_VOLUME = "Volume";
    DEMO_VOLUME_UNIT = " %";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("slider-demo");
    state::with(
        ui,
        id,
        || [4.0_f64, 60.0, 3.0],
        |ui, values| {
            let [distance, rate, shadow] = values;
            Slider::new(distance, 0.0, 10.0, DEMO_DISTANCE).show(ui);
            Slider::new(rate, 30.0, 144.0, DEMO_RATE)
                .unit(DEMO_RATE_UNIT)
                .show(ui);
            Slider::new(shadow, 1.0, 5.0, DEMO_SHADOW)
                .names([
                    "",
                    DEMO_LOWEST,
                    DEMO_LOW,
                    DEMO_NORMAL,
                    DEMO_FAR,
                    DEMO_FARTHEST,
                ])
                .show(ui);
            let mut fixed = 40.0;
            Slider::new(&mut fixed, 0.0, 100.0, DEMO_VOLUME)
                .unit(DEMO_VOLUME_UNIT)
                .dis(true)
                .show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_value_is_shown_as_its_name_or_as_the_number_and_the_unit() {
        let shown = |mut v: f64, unit: &str, names: &[&str]| {
            Slider::new(&mut v, 0.0, 10.0, "x")
                .unit(unit)
                .names(names.iter().copied())
                .shown()
        };
        assert_eq!(shown(4.0, "", &[]), "4");
        assert_eq!(shown(60.0, " fps", &[]), "60 fps");
        assert_eq!(shown(0.5, " %", &[]), "0.5 %");
        assert_eq!(shown(2.0, "", &["", "Lowest", "Low"]), "Low");
        assert_eq!(
            shown(0.0, " x", &["", "Lowest"]),
            "",
            "an empty name is a name"
        );
        assert_eq!(shown(3.0, "°", &["", "Lowest", "Low"]), "3°");
        assert_eq!(shown(1.5, "", &["", "Lowest", "Low"]), "1.5");
    }

    #[test]
    fn a_value_snaps_to_a_step_inside_the_range() {
        let mut v = 0.0;
        let whole = Slider::new(&mut v, 30.0, 144.0, "x");
        assert_eq!(whole.snap(59.6), 60.0);
        assert_eq!(whole.snap(-5.0), 30.0);
        assert_eq!(whole.snap(900.0), 144.0);
        let mut v = 0.0;
        let tens = Slider::new(&mut v, 0.0, 25.0, "x").step(10.0);
        assert_eq!(tens.snap(14.0), 10.0);
        assert_eq!(tens.snap(25.0), 20.0, "the last whole step");
        let mut v = 0.0;
        let free = Slider::new(&mut v, 0.0, 1.0, "x").step(0.0);
        assert_eq!(free.snap(0.37), 0.37);
        let mut v = 5.0;
        assert_eq!(Slider::new(&mut v, 0.0, 10.0, "x").share(), 0.5);
        let mut v = 5.0;
        assert_eq!(Slider::new(&mut v, 3.0, 3.0, "x").share(), 0.0);
    }

    #[test]
    fn the_tree_names_the_range_and_says_its_value_and_ends() {
        let h = testing::harness(|ui| {
            let mut v = 60.0;
            Slider::new(&mut v, 30.0, 144.0, "Frame rate")
                .unit(" fps")
                .show(ui);
        });
        let node = testing::node(&h, egui::Role::Slider, "Frame rate");
        let range = node.accesskit_node();
        assert_eq!(range.numeric_value(), Some(60.0));
        assert_eq!(range.min_numeric_value(), Some(30.0));
        assert_eq!(range.max_numeric_value(), Some(144.0));
        assert_eq!(range.numeric_value_step(), Some(1.0));
        assert!(!range.is_disabled());
        testing::assert_close(node.rect().width(), WIDTH);
        testing::assert_close(node.rect().height(), THUMB);
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(testing::text_colour(&h, "60 fps"), Some(c.text));
        assert!(testing::painted(&h, c.sunk) && testing::painted(&h, c.accent));
    }

    #[test]
    fn a_press_on_the_range_sets_the_value_and_a_drag_moves_it() {
        let mut h = testing::harness_state((0.0_f64, 0_u32), |ui, (v, changes)| {
            if Slider::new(v, 0.0, 10.0, "Distance").show(ui).changed() {
                *changes += 1;
            }
        });
        let rect = h
            .get_by_role_and_label(egui::Role::Slider, "Distance")
            .rect();
        h.get_by_role_and_label(egui::Role::Slider, "Distance")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().0, 5.0);
        assert!(h.state().1 >= 1);
        h.hover_at(rect.center());
        h.drag_at(rect.center());
        h.run_steps(1);
        h.hover_at(rect.right_center() + egui::vec2(40.0, 0.0));
        h.run_steps(1);
        h.drop_at(rect.right_center() + egui::vec2(40.0, 0.0));
        h.run_steps(2);
        assert_eq!(h.state().0, 10.0, "past the end is the end");
    }

    #[test]
    fn the_arrow_keys_step_the_focused_range_and_home_and_end_go_to_the_ends() {
        let mut h = testing::harness_state(4.0_f64, |ui, v| {
            Slider::new(v, 0.0, 10.0, "Distance").step(2.0).show(ui);
        });
        h.get_by_role_and_label(egui::Role::Slider, "Distance")
            .focus();
        h.run_steps(3);
        let c = tokens::Colors::of(theme::Display::default());
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        for (key, value) in [
            (egui::Key::ArrowRight, 6.0),
            (egui::Key::ArrowUp, 8.0),
            (egui::Key::ArrowLeft, 6.0),
            (egui::Key::ArrowDown, 4.0),
            (egui::Key::End, 10.0),
            (egui::Key::ArrowRight, 10.0),
            (egui::Key::Home, 0.0),
        ] {
            h.key_press(key);
            h.run_steps(2);
            assert_eq!(*h.state(), value, "{key:?}");
            assert!(
                h.get_by_role_and_label(egui::Role::Slider, "Distance")
                    .is_focused(),
                "{key:?} leaves the focus where it is"
            );
        }
    }

    #[test]
    fn assistive_technology_steps_and_sets_the_value() {
        let mut h = testing::harness_state(4.0_f64, |ui, v| {
            Slider::new(v, 0.0, 10.0, "Distance").show(ui);
        });
        h.get_by_role_and_label(egui::Role::Slider, "Distance")
            .increment_accesskit();
        h.run_steps(2);
        assert_eq!(*h.state(), 5.0);
        h.get_by_role_and_label(egui::Role::Slider, "Distance")
            .decrement_accesskit();
        h.run_steps(2);
        assert_eq!(*h.state(), 4.0);
        h.get_by_role_and_label(egui::Role::Slider, "Distance")
            .set_value_accesskit(8.4);
        h.run_steps(2);
        assert_eq!(*h.state(), 8.0);
    }

    #[test]
    fn a_disabled_range_does_not_move() {
        let mut h = testing::harness_state(4.0_f64, |ui, v| {
            Slider::new(v, 0.0, 10.0, "Distance").dis(true).show(ui);
        });
        let node = h.get_by_role_and_label(egui::Role::Slider, "Distance");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 4.0);
        let c = tokens::Colors::of(theme::Display::default());
        assert!(testing::painted(
            &h,
            tokens::faded(c.accent, tokens::DISABLED)
        ));
    }

    #[test]
    fn the_value_stands_right_of_the_range_in_its_least_width() {
        let h = testing::harness(|ui| {
            let mut v = 4.0;
            Slider::new(&mut v, 0.0, 10.0, "Distance").show(ui);
        });
        let range = testing::node(&h, egui::Role::Slider, "Distance").rect();
        let words = h
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.text() == "4" => {
                    Some(text.pos.x + text.galley.size().x)
                }
                _ => None,
            })
            .expect("the value");
        testing::assert_close(words, range.right() + GAP + VALUE_MIN_W);
    }

    #[test]
    fn high_contrast_borders_the_rail() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            let mut v = 4.0;
            Slider::new(&mut v, 0.0, 10.0, "Distance").show(ui);
        });
        let line = tokens::Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::Slider).count(), 4);
    }
}
