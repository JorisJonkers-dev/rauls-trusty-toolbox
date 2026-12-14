// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiStepNav.vue`: the footer of a Setup step: Back, then Skip (only when `skip` is set, for optional
//! steps), then Next. It owns the order; the step decides what each one does. Next is the shared one
//! ([`NextButton`]): never disabled, red and shaking when pressed early (blocked). Two variants for a step that works
//! differently: `hold` is a plain Next that is greyed out until the step lets it go (`hold(true)`, with `hold_title`
//! as its title), and `alt` swaps Next for one secondary action (`alt` is its label).
//!
//! Skip sits in the `extra` slot of the [`WizNav`], right before Next as in the demo, so that it is centred on the
//! line of the taller Next.

use super::button::{Button, Kind};
use super::next_button::{self, NextButton};
use super::types::IconName;
use super::wiz_nav::WizNav;
use eframe::egui;

crate::texts!(TEXTS {
    BACK = "Back";
    SKIP = "Skip";
});

/// What [`StepNav::show`] returns: the response of the row and one field per event of the demo.
#[derive(Debug)]
pub struct StepNavOutput {
    /// The response of the row.
    pub response: egui::Response,
    /// `@back`: Back was pressed.
    pub back: bool,
    /// `@skip`: Skip was pressed.
    pub skip: bool,
    /// `@next`: Next was pressed and the step can go on.
    pub next: bool,
    /// `@blocked`: Next was pressed while the step is not ready.
    pub blocked: bool,
    /// `@alt`: the action that stands in for Next was pressed.
    pub alt: bool,
}

/// The footer of a Setup step (`UiStepNav`).
#[derive(Debug, Clone)]
#[must_use]
pub struct StepNav {
    ready: bool,
    label: Option<String>,
    busy: bool,
    skip: bool,
    back: bool,
    hold: Option<bool>,
    hold_title: Option<String>,
    alt: Option<String>,
}

impl StepNav {
    /// The footer of a step that can go on (`ready`) or cannot yet, with Back and Next.
    pub fn new(ready: bool) -> Self {
        Self {
            ready,
            label: None,
            busy: false,
            skip: false,
            back: true,
            hold: None,
            hold_title: None,
            alt: None,
        }
    }

    /// `label`: the words of Next; "Next" without it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `busy`: the work of the step goes on.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// `skip`: the step is optional: Skip sits before Next.
    pub fn skip(mut self, skip: bool) -> Self {
        self.skip = skip;
        self
    }

    /// `back`: whether there is a Back; there is by default.
    pub fn back(mut self, back: bool) -> Self {
        self.back = back;
        self
    }

    /// `hold`: a plain Next that is greyed out while `hold` is true.
    pub fn hold(mut self, hold: bool) -> Self {
        self.hold = Some(hold);
        self
    }

    /// `holdTitle`: why Next is held; its tooltip while it is.
    pub fn hold_title(mut self, hold_title: impl Into<String>) -> Self {
        self.hold_title = Some(hold_title.into());
        self
    }

    /// `alt`: one secondary action with this label in place of Next.
    pub fn alt(mut self, alt: impl Into<String>) -> Self {
        self.alt = Some(alt.into());
        self
    }

    /// Draws the footer; the fields of what it returns are the demo's events.
    pub fn show(self, ui: &mut egui::Ui) -> StepNavOutput {
        let (mut back, mut skip, mut next, mut blocked, mut alt) =
            (false, false, false, false, false);
        let mut nav = WizNav::new();
        if self.back {
            nav = nav.back(|ui| {
                back = Button::new()
                    .kind(Kind::Ghost)
                    .icon(IconName::Back)
                    .label(BACK)
                    .show(ui)
                    .clicked();
            });
        }
        if self.skip {
            nav = nav.extra(|ui| {
                skip = Button::new()
                    .kind(Kind::Ghost)
                    .label(SKIP)
                    .show(ui)
                    .clicked();
            });
        }
        let label = self.label;
        let action = self.alt.filter(|text| !text.is_empty());
        let (ready, busy, hold, hold_title) = (self.ready, self.busy, self.hold, self.hold_title);
        let response = nav.show(ui, |ui| {
            if let Some(text) = action {
                alt = Button::new()
                    .kind(Kind::Sec)
                    .icon(IconName::Plus)
                    .label(text)
                    .show(ui)
                    .clicked();
            } else if let Some(held) = hold {
                let mut button = Button::new()
                    .kind(Kind::Primary)
                    .label(label.unwrap_or_else(|| next_button::NEXT.to_owned()))
                    .trail(IconName::Chev)
                    .dis(held)
                    .last(true);
                if let Some(title) = hold_title.filter(|_| held) {
                    button = button.title(title);
                }
                next = button.show(ui).clicked();
            } else {
                let mut button = NextButton::new(ready).busy(busy);
                if let Some(label) = label {
                    button = button.label(label);
                }
                let out = button.show(ui);
                next = out.next;
                blocked = out.blocked;
            }
        });
        StepNavOutput {
            response,
            back,
            skip,
            next,
            blocked,
            alt,
        }
    }
}

crate::texts!(DEMO {
    DEMO_HOLD = "Install the mods first, or press Skip";
    DEMO_IMPORT = "Import a collection\u{2026}";
    DEMO_HOME = "Go to Home";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    StepNav::new(true).show(ui);
    StepNav::new(true)
        .hold(true)
        .hold_title(DEMO_HOLD)
        .skip(true)
        .show(ui);
    StepNav::new(false).alt(DEMO_IMPORT).skip(true).show(ui);
    StepNav::new(true).skip(true).label(DEMO_HOME).show(ui);
    StepNav::new(false).back(false).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::button;
    use crate::ui::testing;
    use crate::ui::tokens;
    use crate::ui::wiz_nav;
    use egui_kittest::kittest::{NodeT, Queryable};

    /// How often each event came: back, skip, next, blocked, alt.
    type Seen = [u32; 5];

    fn count(seen: &mut Seen, out: &StepNavOutput) {
        for (n, came) in seen
            .iter_mut()
            .zip([out.back, out.skip, out.next, out.blocked, out.alt])
        {
            *n += u32::from(came);
        }
    }

    fn press(h: &mut egui_kittest::Harness<'_, Seen>, label: &str) {
        testing::node(h, egui::Role::Button, label).click();
        h.run_steps(2);
    }

    #[test]
    fn back_and_next_report_their_presses() {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            count(seen, &StepNav::new(true).show(ui));
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Skip")
                .is_none()
        );
        press(&mut h, "Back");
        assert_eq!(*h.state(), [1, 0, 0, 0, 0]);
        press(&mut h, "Next");
        assert_eq!(*h.state(), [1, 0, 1, 0, 0]);
    }

    #[test]
    fn next_pressed_early_is_blocked_and_never_greyed_out() {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            count(seen, &StepNav::new(false).show(ui));
        });
        h.run_steps(2);
        let next = testing::node(&h, egui::Role::Button, "Next");
        assert!(!next.accesskit_node().is_disabled());
        press(&mut h, "Next");
        assert_eq!(*h.state(), [0, 0, 0, 1, 0]);
    }

    #[test]
    fn the_order_is_back_skip_next_on_one_line() {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            count(seen, &StepNav::new(true).skip(true).show(ui));
        });
        h.run_steps(3);
        let nav = testing::node(&h, egui::Role::Navigation, wiz_nav::LABEL).rect();
        let back = testing::node(&h, egui::Role::Button, "Back").rect();
        let skip = testing::node(&h, egui::Role::Button, "Skip").rect();
        let next = testing::node(&h, egui::Role::Button, "Next").rect();
        assert!(back.right() < skip.left() && skip.right() < next.left());
        testing::assert_close(back.left(), nav.left());
        testing::assert_close(next.right(), nav.right());
        testing::assert_close(next.left() - skip.right(), wiz_nav::GAP);
        testing::assert_close(next.height(), button::NEXT_H);
        testing::assert_close(skip.height(), tokens::BTN_H);
        testing::assert_close(skip.center().y, next.center().y);
        testing::assert_close(back.center().y, next.center().y);
        press(&mut h, "Skip");
        assert_eq!(*h.state(), [0, 1, 0, 0, 0]);
    }

    #[test]
    fn a_step_without_back_has_none_and_next_starts_at_the_left() {
        let mut h = testing::harness(|ui| {
            StepNav::new(true).back(false).show(ui);
        });
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Back")
                .is_none()
        );
        let nav = testing::node(&h, egui::Role::Navigation, wiz_nav::LABEL).rect();
        let next = testing::node(&h, egui::Role::Button, "Next").rect();
        testing::assert_close(next.left(), nav.left());
    }

    #[test]
    fn a_held_next_is_greyed_out_until_the_step_lets_it_go() {
        let mut h = testing::harness_state((true, Seen::default()), |ui, (held, seen)| {
            let out = StepNav::new(false)
                .hold(*held)
                .hold_title("Install the mods first")
                .show(ui);
            count(seen, &out);
        });
        h.run_steps(2);
        let next = testing::node(&h, egui::Role::Button, "Next");
        assert!(next.accesskit_node().is_disabled());
        testing::assert_close(next.rect().height(), button::NEXT_H);
        next.click();
        h.run_steps(2);
        assert_eq!(h.state().1, [0; 5], "neither next nor blocked");
        h.state_mut().0 = false;
        h.run_steps(2);
        let next = testing::node(&h, egui::Role::Button, "Next");
        assert!(!next.accesskit_node().is_disabled());
        next.click();
        h.run_steps(2);
        assert_eq!(h.state().1, [0, 0, 1, 0, 0], "a plain Next: not blocked");
    }

    #[test]
    fn alt_swaps_next_for_one_secondary_action() {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            let out = StepNav::new(false)
                .alt("Import a collection")
                .hold(true)
                .skip(true)
                .show(ui);
            count(seen, &out);
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Next")
                .is_none()
        );
        let alt = testing::node(&h, egui::Role::Button, "Import a collection").rect();
        testing::assert_close(alt.height(), tokens::BTN_H);
        press(&mut h, "Import a collection");
        assert_eq!(*h.state(), [0, 0, 0, 0, 1]);
        let mut h = testing::harness(|ui| {
            StepNav::new(true).alt("").show(ui);
        });
        h.run_steps(2);
        testing::node(&h, egui::Role::Button, "Next");
    }

    #[test]
    fn the_label_and_busy_reach_next_and_the_demo_draws() {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            let out = StepNav::new(true).label("Installing").busy(true).show(ui);
            count(seen, &out);
        });
        h.run_steps(2);
        let next = testing::node(&h, egui::Role::Button, "Installing");
        assert!(next.accesskit_node().is_disabled());
        next.click();
        h.run_steps(2);
        assert_eq!(*h.state(), [0; 5]);
        let mut h = testing::harness(|ui| {
            StepNav::new(true).hold(false).label("Go to Home").show(ui);
        });
        h.run_steps(2);
        testing::node(&h, egui::Role::Button, "Go to Home");
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Navigation).count(), 5);
    }
}
