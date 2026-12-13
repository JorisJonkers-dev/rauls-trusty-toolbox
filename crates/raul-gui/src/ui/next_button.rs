// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiNextButton.vue`: THE Next of a wizard: primary, a chevron after the text, never greyed out. Pressed
//! while not ready it turns red, shakes once and reports [`NextButtonOutput::blocked`], so the step can say what is
//! missing; it stays red until ready. `busy` shows the work running (label Installing and so on).
//!
//! It is the last button of its row, so in Setup's Back and Next ([`super::context::Place::Wiznav`]) it is the
//! larger one.

use super::button::{Button, Kind};
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui;

crate::texts!(TEXTS {
    NEXT = "Next";
});

/// How long the shake of a blocked press takes, in seconds.
pub const SHAKE: f32 = 0.36;
/// How far the button moves to each side while it shakes.
pub const SHAKE_BY: f32 = 5.0;

/// What the button remembers between frames.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Memory {
    /// It was pressed while not ready, and has not been ready since.
    tried: bool,
    /// When the shake started.
    shake: Option<f64>,
}

/// What [`NextButton::show`] returns.
#[derive(Debug)]
pub struct NextButtonOutput {
    /// The response of the button.
    pub response: egui::Response,
    /// `@next`: pressed while ready.
    pub next: bool,
    /// `@blocked`: pressed while not ready.
    pub blocked: bool,
}

/// The Next of a wizard (`UiNextButton`).
#[derive(Debug, Clone)]
#[must_use]
pub struct NextButton {
    ready: bool,
    label: Option<String>,
    busy: bool,
}

impl NextButton {
    /// The Next of a step that can go on (`ready`) or cannot yet.
    pub fn new(ready: bool) -> Self {
        Self {
            ready,
            label: None,
            busy: false,
        }
    }

    /// `label`: the words; "Next" without it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `busy`: the work goes on.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Draws the button; `next` and `blocked` of what it returns are the demo's events.
    pub fn show(self, ui: &mut egui::Ui) -> NextButtonOutput {
        let id = ui.next_auto_id();
        let key = id.with("ui-next-button");
        let mut memory = state::get::<Memory>(ui.ctx(), key).unwrap_or_default();
        if self.ready {
            memory.tried = false;
        }
        let danger = memory.tried && !self.ready;
        if !danger {
            memory.shake = None;
        }
        let by = shake_offset(ui, &mut memory);
        let button = Button::new()
            .kind(Kind::Primary)
            .label(self.label.unwrap_or_else(|| NEXT.to_owned()))
            .trail(IconName::Chev)
            .busy(self.busy)
            .danger(danger)
            .last(true)
            .k(id);
        // The shake moves what is painted, not where the button is.
        let shift = egui::emath::TSTransform::from_translation(egui::vec2(by, 0.0));
        let response = ui.with_visual_transform(shift, |ui| button.show(ui)).inner;
        let pressed = response.clicked();
        let next = pressed && self.ready;
        let blocked = pressed && !self.ready;
        if blocked {
            memory.tried = true;
            memory.shake = Some(ui.input(|i| i.time));
            ui.ctx().request_repaint();
        }
        state::set(ui.ctx(), key, memory);
        NextButtonOutput {
            response,
            next,
            blocked,
        }
    }
}

/// How far the button stands off its place now. The shake ends by itself; reduced motion has none.
fn shake_offset(ui: &egui::Ui, memory: &mut Memory) -> f32 {
    let Some(start) = memory.shake else {
        return 0.0;
    };
    let phase = ((ui.input(|i| i.time) - start) / f64::from(SHAKE)) as f32;
    if tokens::motion(ui).spin_pulses || !(0.0..1.0).contains(&phase) {
        memory.shake = None;
        return 0.0;
    }
    ui.ctx().request_repaint();
    SHAKE_BY * sway(phase)
}

/// The place of the button at `phase` (0 to 1) of the shake, from -1 (left) to 1 (right): the demo's keyframes, to
/// the left at 20 % and 60 %, to the right at 40 % and 80 %.
fn sway(phase: f32) -> f32 {
    const STOPS: [f32; 6] = [0.0, -1.0, 1.0, -1.0, 1.0, 0.0];
    let scaled = phase.clamp(0.0, 1.0) * 5.0;
    let from = (scaled.floor() as usize).min(4);
    let part = scaled - from as f32;
    // Eased from one keyframe to the next.
    let eased = part * part * (3.0 - 2.0 * part);
    STOPS[from] + (STOPS[from + 1] - STOPS[from]) * eased
}

crate::texts!(DEMO {
    DEMO_INSTALL = "Install the engine";
    DEMO_INSTALLING = "Installing";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        NextButton::new(true).show(ui);
        NextButton::new(false).label(DEMO_INSTALL).show(ui);
        NextButton::new(true)
            .label(DEMO_INSTALLING)
            .busy(true)
            .show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button;
    use crate::ui::context::{self, Place};
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::{NodeT, Queryable};

    /// What the page keeps: whether the step is ready, and how often each event came.
    #[derive(Debug, Default, PartialEq)]
    struct Page {
        ready: bool,
        next: u32,
        blocked: u32,
    }

    fn page(ui: &mut egui::Ui, page: &mut Page) {
        let out = NextButton::new(page.ready).show(ui);
        page.next += u32::from(out.next);
        page.blocked += u32::from(out.blocked);
    }

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    /// How far the painted button stands off its place: the red fill against the node.
    fn offset(h: &egui_kittest::Harness<'_, Page>) -> f32 {
        let c = colours();
        let painted = testing::rects(h)
            .into_iter()
            .find(|r| r.fill == c.err)
            .expect("the red button");
        painted.rect.left() - testing::node(h, egui::Role::Button, NEXT).rect().left()
    }

    #[test]
    fn a_press_while_ready_goes_on() {
        let c = colours();
        let ready = Page {
            ready: true,
            ..Page::default()
        };
        let mut h = testing::harness_state(ready, page);
        let node = testing::node(&h, egui::Role::Button, "Next");
        assert!(!node.accesskit_node().is_disabled());
        testing::assert_close(node.rect().height(), tokens::BTN_H);
        assert!(testing::painted(&h, c.accent));
        node.click();
        h.run_steps(2);
        assert_eq!((h.state().next, h.state().blocked), (1, 0));
        assert!(!testing::painted(&h, c.err));
    }

    #[test]
    fn a_press_while_not_ready_is_blocked_and_the_button_stays_red_until_ready() {
        let c = colours();
        let mut h = testing::harness_state(Page::default(), page);
        let node = testing::node(&h, egui::Role::Button, "Next");
        assert!(!node.accesskit_node().is_disabled(), "never greyed out");
        assert!(testing::painted(&h, c.accent) && !testing::painted(&h, c.err));
        node.click();
        h.run_steps(2);
        assert_eq!((h.state().next, h.state().blocked), (0, 1));
        assert!(testing::painted(&h, c.err));
        assert_eq!(testing::text_colour(&h, "Next"), Some(c.on_danger));
        h.run_steps(8);
        assert!(testing::painted(&h, c.err), "red until ready");
        h.state_mut().ready = true;
        h.run_steps(2);
        assert!(!testing::painted(&h, c.err), "the accent again");
        testing::node(&h, egui::Role::Button, "Next").click();
        h.run_steps(2);
        assert_eq!((h.state().next, h.state().blocked), (1, 1));
        h.state_mut().ready = false;
        h.run_steps(2);
        assert!(!testing::painted(&h, c.err), "not red again by itself");
    }

    #[test]
    fn a_blocked_press_shakes_the_button_once() {
        let mut h = testing::harness_state(Page::default(), page);
        testing::node(&h, egui::Role::Button, "Next").click();
        h.step();
        let mut moved: f32 = 0.0;
        for _ in 0..3 {
            h.step();
            moved = moved.max(offset(&h).abs());
        }
        assert!(moved > 0.01 && moved <= SHAKE_BY + 0.01, "{moved}");
        h.run_steps(40);
        testing::assert_close(offset(&h), 0.0);
        assert_eq!(h.state().blocked, 1);
    }

    #[test]
    fn reduced_motion_does_not_shake() {
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let c = colours();
        let mut h = testing::harness_in(reduced, |ui| {
            NextButton::new(false).show(ui);
        });
        testing::node(&h, egui::Role::Button, "Next").click();
        for _ in 0..4 {
            h.step();
            if let Some(painted) = testing::rects(&h).into_iter().find(|r| r.fill == c.err) {
                let node = testing::node(&h, egui::Role::Button, "Next").rect();
                testing::assert_close(painted.rect.left(), node.left());
            }
        }
        assert!(testing::painted(&h, c.err));
    }

    #[test]
    fn the_shake_follows_the_keyframes() {
        for (phase, at) in [
            (0.0, 0.0),
            (0.2, -1.0),
            (0.4, 1.0),
            (0.6, -1.0),
            (0.8, 1.0),
            (1.0, 0.0),
            (7.0, 0.0),
        ] {
            assert!((sway(phase) - at).abs() < 1e-4, "{phase}: {}", sway(phase));
        }
        assert!(sway(0.1) < 0.0 && sway(0.1) > -1.0);
        assert!(sway(0.3).abs() < 1e-4, "half way from left to right");
    }

    #[test]
    fn a_busy_button_does_not_fire_and_a_label_replaces_next() {
        let mut h = testing::harness_state(Page::default(), |ui, page| {
            let out = NextButton::new(true)
                .label("Installing")
                .busy(true)
                .show(ui);
            page.next += u32::from(out.next);
            page.blocked += u32::from(out.blocked);
        });
        h.run_steps(2);
        let node = testing::node(&h, egui::Role::Button, "Installing");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(2);
        assert_eq!(*h.state(), Page::default());
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Next")
                .is_none()
        );
    }

    #[test]
    fn under_a_step_it_is_the_larger_button_and_the_demo_draws() {
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::Wiznav, |ui| {
                NextButton::new(true).show(ui);
            });
        });
        let node = testing::node(&h, egui::Role::Button, "Next").rect();
        testing::assert_close(node.height(), button::NEXT_H);
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
