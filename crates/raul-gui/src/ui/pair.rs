// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPair.vue`: one or two panes side by side (two pictures to compare), the same width. `one`:
//! only the one pane, the full width.
//!
//! The demo's slot holds the panes as its children; here the slot is given the panes, one `Ui` each, and draws
//! in them.

use super::tokens;
use eframe::egui;

/// The panes (`UiPair`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct Pair {
    one: bool,
}

impl Pair {
    /// Two panes side by side.
    pub fn new() -> Self {
        Self::default()
    }

    /// `one`: only the one pane, the full width.
    pub fn one(mut self, one: bool) -> Self {
        self.one = one;
        self
    }

    /// Draws the panes: the slot gets one `Ui` for each, left to right, and they start at the same height.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut [egui::Ui]) -> R,
    ) -> egui::InnerResponse<R> {
        let count: usize = if self.one { 1 } else { 2 };
        let gaps = tokens::GAP_L * (count - 1) as f32;
        let width = ((ui.available_width() - gaps) / count as f32).max(0.0);
        let top_left = ui.cursor().min;
        let mut panes: Vec<egui::Ui> = (0..count)
            .map(|n| {
                let left = top_left.x + n as f32 * (width + tokens::GAP_L);
                let room =
                    egui::Rect::from_min_size(egui::pos2(left, top_left.y), egui::vec2(width, 0.0));
                ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt(("pane", n))
                        .max_rect(room)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                )
            })
            .collect();
        let inner = slot(&mut panes);
        let bottom = panes
            .iter()
            .map(|pane| pane.min_rect().bottom())
            .fold(top_left.y, f32::max);
        let whole = egui::Rect::from_min_max(
            top_left,
            egui::pos2(top_left.x + width * count as f32 + gaps, bottom),
        );
        let response = ui.allocate_rect(whole, egui::Sense::hover());
        egui::InnerResponse::new(inner, response)
    }
}

crate::texts!(DEMO {
    DEMO_BEFORE = "Before";
    DEMO_AFTER = "After";
    DEMO_ONE = "Only the one pane, the full width";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let pane = |ui: &mut egui::Ui, text: &str| {
        let c = tokens::colors(ui);
        egui::Frame::new()
            .fill(c.raise2)
            .corner_radius(tokens::R_ROW)
            .inner_margin(tokens::PAD_CARD)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(text);
            });
    };
    Pair::new().show(ui, |panes| {
        pane(&mut panes[0], DEMO_BEFORE);
        pane(&mut panes[1], DEMO_AFTER);
    });
    ui.add_space(tokens::GAP_L);
    Pair::new().one(true).show(ui, |panes| {
        pane(&mut panes[0], DEMO_ONE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;

    #[test]
    fn two_panes_share_the_width_and_one_pane_takes_it_all() {
        let mut seen = Vec::new();
        let h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let top = ui.cursor().top();
            let two = Pair::new().show(ui, |panes| {
                assert_eq!(panes.len(), 2);
                let left = panes[0].label("Before").rect;
                panes[0].add_space(40.0);
                let right = panes[1].label("After").rect;
                (left, right, panes[0].available_width(), panes[1].max_rect())
            });
            let after_two = ui.cursor().top() - top;
            let one = Pair::new().one(true).show(ui, |panes| {
                assert_eq!(panes.len(), 1);
                panes[0].available_width()
            });
            seen.push((two.inner, two.response.rect, after_two, one.inner));
        });
        drop(h);
        let ((left, right, pane_w, second), whole, taken, one_w) = seen.pop().expect("drawn");
        let room = testing::SIZE[0] - 16.0;
        testing::assert_close(pane_w, (room - tokens::GAP_L) / 2.0);
        testing::assert_close(second.left() - left.left(), pane_w + tokens::GAP_L);
        testing::assert_close(right.top(), left.top());
        testing::assert_close(whole.width(), room);
        testing::assert_close(taken, left.height() + 40.0);
        testing::assert_close(whole.height(), taken);
        testing::assert_close(one_w, room);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
