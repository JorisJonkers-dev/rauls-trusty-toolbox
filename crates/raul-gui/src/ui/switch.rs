// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSwitch.vue`: the one switch. Its model is on, off or mixed; a click on mixed turns it on.

use super::tokens;
use eframe::egui::{self, Stroke};

/// The width of the switch.
pub const WIDTH: f32 = 42.0;
/// The height of the switch.
pub const HEIGHT: f32 = 24.0;
/// The side of the knob.
pub const KNOB: f32 = 18.0;
/// The left of the knob in the track when off, mixed and on.
pub const KNOB_LEFT: (f32, f32, f32) = (3.0, 11.0, 19.0);
/// The top of the knob in the track.
pub const KNOB_TOP: f32 = 2.0;

/// The model of a switch that can be mixed (`true | false | 'mixed'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Checked {
    /// Off. The default.
    #[default]
    Off,
    /// On.
    On,
    /// Some of what it stands for is on.
    Mixed,
}

impl Checked {
    /// The model after a click: on turns off, off and mixed turn on.
    #[must_use]
    pub fn clicked(self) -> Checked {
        if self == Checked::On {
            Checked::Off
        } else {
            Checked::On
        }
    }
}

impl From<bool> for Checked {
    fn from(on: bool) -> Self {
        if on { Checked::On } else { Checked::Off }
    }
}

/// The `v-model` of the switch.
#[derive(Debug)]
enum Model<'a> {
    Bool(&'a mut bool),
    Tri(&'a mut Checked),
}

/// The switch (`UiSwitch`).
#[derive(Debug)]
#[must_use]
pub struct Switch<'a> {
    model: Model<'a>,
    label: String,
    dis: bool,
}

impl<'a> Switch<'a> {
    /// A switch over `on`, named `label`.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            model: Model::Bool(on),
            label: label.into(),
            dis: false,
        }
    }

    /// A switch over a model that can be mixed, named `label`.
    pub fn tri(checked: &'a mut Checked, label: impl Into<String>) -> Self {
        Self {
            model: Model::Tri(checked),
            label: label.into(),
            dis: false,
        }
    }

    /// `dis`: the switch cannot be used.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// Draws the switch and returns its response: `changed()` after a click moved the model.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let enabled = !self.dis && ui.is_enabled();
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(egui::vec2(WIDTH, HEIGHT), sense);
        let mut checked = match &self.model {
            Model::Bool(on) => Checked::from(**on),
            Model::Tri(checked) => **checked,
        };
        if response.clicked() {
            checked = checked.clicked();
            match self.model {
                Model::Bool(on) => *on = checked == Checked::On,
                Model::Tri(model) => *model = checked,
            }
            response.mark_changed();
        }
        let label = self.label.clone();
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Switch, enabled, checked == Checked::On, &label)
        });
        if checked == Checked::Mixed {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_toggled(egui::accesskit::Toggled::Mixed);
            });
        }
        if ui.is_rect_visible(rect) {
            let (track, edge, knob, left) = match checked {
                Checked::Off => (c.sunk, c.line, c.muted, KNOB_LEFT.0),
                Checked::Mixed => (c.tint_acc_strong, c.accent, c.accent, KNOB_LEFT.1),
                Checked::On => (c.accent, c.accent, c.on_accent, KNOB_LEFT.2),
            };
            let edge = if c.high_contrast { c.line } else { edge };
            let time = tokens::motion(ui).switch;
            let left = ui
                .ctx()
                .animate_value_with_time(response.id.with("knob"), left, time);
            // A disabled switch is the whole control at half opacity; a disabled `Ui` fades its painter itself.
            let opacity = if self.dis && ui.is_enabled() {
                tokens::DISABLED
            } else {
                1.0
            };
            let painter = ui.painter();
            painter.rect_filled(rect, tokens::R_PILL, tokens::faded(track, opacity));
            painter.rect_stroke(
                rect,
                tokens::R_PILL,
                Stroke::new(1.0, tokens::faded(edge, opacity)),
                egui::StrokeKind::Inside,
            );
            // The knob is placed inside the 1 px border.
            let inset = egui::vec2(1.0 + left, 1.0 + KNOB_TOP);
            let centre = rect.min + inset + egui::Vec2::splat(KNOB / 2.0);
            painter.circle_filled(centre, KNOB / 2.0, tokens::faded(knob, opacity));
            if response.has_focus() {
                painter.rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::R_PILL,
                    Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
        }
        let response = if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };
        response.on_hover_text(self.label)
    }
}

crate::texts!(DEMO {
    DEMO_OFF = "Off";
    DEMO_ON = "On";
    DEMO_MIXED = "Mixed";
    DEMO_DISABLED = "Disabled";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("switch-demo");
    let init = || (false, true, Checked::Mixed);
    super::state::with(ui, id, init, |ui, (off, on, mixed)| {
        ui.horizontal(|ui| {
            Switch::new(off, DEMO_OFF).show(ui);
            Switch::new(on, DEMO_ON).show(ui);
            Switch::tri(mixed, DEMO_MIXED).show(ui);
            let mut fixed = true;
            Switch::new(&mut fixed, DEMO_DISABLED).dis(true).show(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn a_click_on_mixed_or_off_turns_on_and_on_turns_off() {
        assert_eq!(Checked::Off.clicked(), Checked::On);
        assert_eq!(Checked::Mixed.clicked(), Checked::On);
        assert_eq!(Checked::On.clicked(), Checked::Off);
        assert_eq!(Checked::from(true), Checked::On);
        assert_eq!(Checked::from(false), Checked::default());
    }

    #[test]
    fn the_switch_has_its_size_role_and_state_and_a_click_toggles_it() {
        let mut h = testing::harness_state((false, 0_u32), |ui, (on, changes)| {
            if Switch::new(on, "Dark mode").show(ui).changed() {
                *changes += 1;
            }
        });
        let node = testing::node(&h, egui::Role::Switch, "Dark mode");
        testing::assert_close(node.rect().width(), WIDTH);
        testing::assert_close(node.rect().height(), HEIGHT);
        assert_eq!(node.accesskit_node().toggled(), Some(Toggled::False));
        node.click();
        h.run_steps(3);
        assert_eq!(*h.state(), (true, 1));
        let node = h.get_by_role_and_label(egui::Role::Switch, "Dark mode");
        assert_eq!(node.accesskit_node().toggled(), Some(Toggled::True));
        node.click();
        h.run_steps(3);
        assert_eq!(*h.state(), (false, 2));
    }

    #[test]
    fn a_mixed_switch_says_so_and_a_click_turns_it_on() {
        let mut h = testing::harness_state(Checked::Mixed, |ui, checked| {
            Switch::tri(checked, "All mods").show(ui);
        });
        let node = h.get_by_role_and_label(egui::Role::Switch, "All mods");
        assert_eq!(node.accesskit_node().toggled(), Some(Toggled::Mixed));
        node.click();
        h.run_steps(3);
        assert_eq!(*h.state(), Checked::On);
        h.get_by_role_and_label(egui::Role::Switch, "All mods")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), Checked::Off);
    }

    #[test]
    fn a_disabled_switch_does_not_fire() {
        let mut h = testing::harness_state(true, |ui, on| {
            Switch::new(on, "Locked").dis(true).show(ui);
        });
        let node = h.get_by_role_and_label(egui::Role::Switch, "Locked");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(3);
        assert!(*h.state());
        let mut h = testing::harness_state(true, |ui, on| {
            ui.disable();
            Switch::new(on, "Locked").show(ui);
        });
        h.get_by_role_and_label(egui::Role::Switch, "Locked")
            .click();
        h.run_steps(3);
        assert!(*h.state());
    }

    #[test]
    fn each_state_has_its_track_and_the_keyboard_rings_it() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            let (mut off, mut on, mut mixed) = (false, true, Checked::Mixed);
            Switch::new(&mut off, "Off").show(ui);
            Switch::new(&mut on, "On").show(ui);
            Switch::tri(&mut mixed, "Mixed").show(ui);
        });
        for fill in [c.sunk, c.accent, c.tint_acc_strong] {
            assert!(testing::painted(&h, fill), "{fill:?}");
        }
        h.get_by_label("On").focus();
        h.run_steps(2);
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let line = tokens::Colors::of(hc).line;
        let h = testing::harness_in(hc, |ui| {
            let mut on = true;
            Switch::new(&mut on, "On").show(ui);
        });
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws_and_its_switches_move() {
        let mut h = testing::harness(demo);
        h.get_by_role_and_label(egui::Role::Switch, "Off").click();
        h.run_steps(3);
        let node = h.get_by_role_and_label(egui::Role::Switch, "Off");
        assert_eq!(node.accesskit_node().toggled(), Some(Toggled::True));
    }
}
