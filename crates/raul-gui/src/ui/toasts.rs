// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiToasts.vue`: where toasts ([`super::toast::Toast`]) stack, at the bottom of the window, over
//! everything else, announced politely.
//!
//! The demo's stack is as wide as its widest toast (`max-content`), between 440 and 720 px. A toast here is as wide
//! as the room it gets, so each toast tells the stack how wide it wants to be and the stack follows a frame later.

use super::context;
use super::state;
use super::toast;
use super::tokens;
use eframe::egui;

/// How far the stack stands off the bottom of the window.
pub const BOTTOM: f32 = 40.0;
/// The least width of the stack.
pub const MIN_WIDTH: f32 = 440.0;
/// The most width of the stack.
pub const MAX_WIDTH: f32 = 720.0;
/// The room the stack leaves to the sides of a narrow window, both sides together.
pub const WINDOW_MARGIN: f32 = 32.0;

/// Where toasts stack (`UiToasts`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Toasts;

impl Toasts {
    /// The stack of the window.
    pub fn new() -> Self {
        Self
    }

    /// The id of the stack's area.
    pub fn id() -> egui::Id {
        egui::Id::unique("ui-toasts")
    }

    /// The width of the stack in a window `window` wide, whose toasts want to be `wanted` wide.
    fn width(window: f32, wanted: f32) -> f32 {
        let most = (window - WINDOW_MARGIN).max(0.0);
        wanted.max(MIN_WIDTH.min(most)).min(MAX_WIDTH.min(most))
    }

    /// Draws the toasts of `slot` one under the other and returns what `slot` returned.
    pub fn show<R>(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let ctx = ui.ctx().clone();
        let key = Self::id().with("width");
        let wanted = state::get::<f32>(&ctx, key).unwrap_or(0.0);
        state::set(&ctx, key, 0.0_f32);
        let width = Self::width(ctx.content_rect().width(), wanted);
        let out = egui::Area::new(Self::id())
            .order(egui::Order::Tooltip)
            .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -BOTTOM))
            .show(&ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = tokens::GAP_M;
                ctx.accesskit_node_builder(ui.unique_id(), |node| {
                    node.set_live(egui::accesskit::Live::Polite);
                });
                context::provide(ui, toast::STACK, key, slot)
            })
            .inner;
        let now = state::get::<f32>(&ctx, key).unwrap_or(0.0);
        if (Self::width(ctx.content_rect().width(), now) - width).abs() > 0.5 {
            ctx.request_repaint();
        }
        out
    }
}

crate::texts!(DEMO {
    DEMO_SAVED = "The load order is saved.";
    DEMO_FAILED = "The download of Frontier Signs failed.";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Toasts::new().show(ui, |ui| {
        toast::Toast::new(DEMO_SAVED).show(ui);
        toast::Toast::new(DEMO_FAILED).bad(true).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use crate::ui::toast::Toast;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_width_is_the_widest_toasts_between_the_least_and_the_most() {
        testing::assert_close(Toasts::width(1280.0, 0.0), MIN_WIDTH);
        testing::assert_close(Toasts::width(1280.0, 500.0), 500.0);
        testing::assert_close(Toasts::width(1280.0, 4000.0), MAX_WIDTH);
        testing::assert_close(Toasts::width(400.0, 0.0), 400.0 - WINDOW_MARGIN);
        testing::assert_close(Toasts::width(400.0, 4000.0), 400.0 - WINDOW_MARGIN);
        testing::assert_close(Toasts::width(700.0, 4000.0), 700.0 - WINDOW_MARGIN);
        testing::assert_close(Toasts::width(10.0, 50.0), 0.0);
    }

    #[test]
    fn the_toasts_stack_at_the_bottom_in_the_middle_of_the_window() {
        let mut h = testing::harness(|ui| {
            Toasts::new().show(ui, |ui| {
                Toast::new("First.").show(ui);
                Toast::new("Second.").show(ui);
            });
        });
        h.run_steps(4);
        let first = testing::node(&h, egui::Role::Status, "First.").rect();
        let second = testing::node(&h, egui::Role::Status, "Second.").rect();
        testing::assert_close(first.width(), MIN_WIDTH);
        testing::assert_close(first.center().x, testing::SIZE[0] / 2.0);
        testing::assert_close(second.top() - first.bottom(), tokens::GAP_M);
        testing::assert_close(second.bottom(), testing::SIZE[1] - BOTTOM);
    }

    #[test]
    fn the_stack_grows_to_a_long_toast_and_is_announced_politely() {
        let mut h = testing::harness(|ui| {
            Toasts.show(ui, |ui| {
                Toast::new("many words ".repeat(30)).show(ui);
            });
        });
        h.run_steps(4);
        let toast = h.get_by_role(egui::Role::Status);
        testing::assert_close(toast.rect().width(), MAX_WIDTH);
        let mut at = toast.accesskit_node().parent();
        let mut polite = false;
        while let Some(node) = at {
            polite |= node.data().live() == Some(egui::accesskit::Live::Polite);
            at = node.parent();
        }
        assert!(polite, "the stack is a polite live region");
    }

    #[test]
    fn a_dismissed_toast_reports_from_inside_the_stack() {
        let mut h = testing::harness_state(0_u32, |ui, closes| {
            let closed = Toasts::new().show(ui, |ui| Toast::new("Saved.").show(ui).close);
            if closed {
                *closes += 1;
            }
        });
        h.run_steps(3);
        testing::node(&h, egui::Role::Button, toast::DISMISS).click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Status, DEMO_SAVED)
                .is_some()
        );
    }
}
