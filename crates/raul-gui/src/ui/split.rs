// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSplit.vue`: a list to choose from on the left (`list`) and the chosen one on the right (the
//! default slot), under one line.

use super::tokens;
use super::toolbar::Slot;
use eframe::egui;

/// The width of the list's column, its padding and its line included.
pub const LIST_W: f32 = 380.0;
/// The least height of the list's column.
pub const LIST_MIN_H: f32 = 320.0;
/// The width of the line between the two.
pub const LINE: f32 = 1.0;

/// A list and the chosen one beside it (`UiSplit`).
#[derive(Default)]
#[must_use]
pub struct Split<'a> {
    list: Option<Slot<'a>>,
}

impl<'a> Split<'a> {
    /// A split without a list.
    pub fn new() -> Self {
        Self::default()
    }

    /// `#list`: the list to choose from, on the left.
    pub fn list(mut self, list: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.list = Some(Box::new(list));
        self
    }

    /// Draws the split with the default slot (the chosen one) on the right and returns the response of the split.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let builder = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_builder(builder, |ui| {
            let avail = ui.available_rect_before_wrap();
            let top = avail.min;
            let column = egui::Layout::top_down(egui::Align::Min);
            let list_room = egui::Rect::from_min_max(
                top,
                egui::pos2(top.x + LIST_W - tokens::GAP_L - LINE, avail.bottom()),
            );
            let mut left = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("list")
                    .max_rect(list_room)
                    .layout(column),
            );
            if let Some(list) = self.list {
                list(&mut left);
            }
            let list_h = (left.min_rect().bottom() - top.y).max(LIST_MIN_H);
            drop(left);
            let chosen_x = top.x + LIST_W + tokens::PAD_CARD;
            let chosen_room = egui::Rect::from_min_max(
                egui::pos2(chosen_x, top.y),
                egui::pos2(avail.right().max(chosen_x), avail.bottom()),
            );
            let mut right = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("chosen")
                    .max_rect(chosen_room)
                    .layout(column),
            );
            right.spacing_mut().item_spacing.y = tokens::GAP_M;
            slot(&mut right);
            let chosen_h = right.min_rect().bottom() - top.y;
            drop(right);
            ui.painter().vline(
                top.x + LIST_W - LINE / 2.0,
                egui::Rangef::new(top.y, top.y + list_h),
                egui::Stroke::new(LINE, c.line),
            );
            let whole =
                egui::Rect::from_min_size(top, egui::vec2(avail.width(), list_h.max(chosen_h)));
            ui.allocate_rect(whole, egui::Sense::hover());
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_FIRST = "Beautiful";
    DEMO_SECOND = "Performance";
    DEMO_CHOSEN = "The versions of Beautiful";
    DEMO_DETAIL = "Three versions, the newest from today";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Split::new()
        .list(|ui| {
            ui.label(DEMO_FIRST);
            ui.label(DEMO_SECOND);
        })
        .show(ui, |ui| {
            ui.label(DEMO_CHOSEN);
            ui.label(DEMO_DETAIL);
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
        split: Option<egui::Rect>,
        picks: u32,
        tall: bool,
    }

    fn harness<'a>(tall: bool) -> egui_kittest::Harness<'a, Seen> {
        let seen = Seen {
            tall,
            ..Seen::default()
        };
        testing::harness_state(seen, |ui, seen| {
            seen.room = Some(ui.max_rect());
            let (picks, tall) = (&mut seen.picks, seen.tall);
            let response = Split::new()
                .list(|ui| {
                    if Button::new().label("Pick").show(ui).clicked() {
                        *picks += 1;
                    }
                })
                .show(ui, |ui| {
                    Button::new().label("One").show(ui);
                    Button::new().label("Two").show(ui);
                    if tall {
                        ui.allocate_exact_size(egui::vec2(10.0, 400.0), egui::Sense::hover());
                    }
                });
            seen.split = Some(response.rect);
        })
    }

    #[test]
    fn the_list_is_left_and_the_chosen_one_right_of_the_line() {
        let h = harness(false);
        let split = h.state().split.expect("drawn");
        let pick = testing::node(&h, egui::Role::Button, "Pick").rect();
        let one = testing::node(&h, egui::Role::Button, "One").rect();
        let two = testing::node(&h, egui::Role::Button, "Two").rect();
        testing::assert_close(pick.left(), split.left());
        testing::assert_close(pick.top(), split.top());
        testing::assert_close(one.left() - split.left(), LIST_W + tokens::PAD_CARD);
        testing::assert_close(one.top(), split.top());
        testing::assert_close(two.top() - one.bottom(), tokens::GAP_M);
    }

    #[test]
    fn the_split_is_as_wide_as_the_room_and_as_high_as_its_taller_side() {
        let h = harness(false);
        let (room, split) = (
            h.state().room.expect("drawn"),
            h.state().split.expect("drawn"),
        );
        testing::assert_close(split.width(), room.width());
        testing::assert_close(split.height(), LIST_MIN_H);
        let h = harness(true);
        let split = h.state().split.expect("drawn");
        assert!(split.height() > LIST_MIN_H + 60.0, "{split:?}");
    }

    #[test]
    fn a_line_runs_down_the_right_edge_of_the_list() {
        fn lines(h: &egui_kittest::Harness<'_, Seen>) -> Vec<([egui::Pos2; 2], egui::Stroke)> {
            fn walk(shape: &egui::Shape, out: &mut Vec<([egui::Pos2; 2], egui::Stroke)>) {
                match shape {
                    egui::Shape::LineSegment { points, stroke } => out.push((*points, *stroke)),
                    egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, out)),
                    _ => {}
                }
            }
            let mut all = Vec::new();
            for clipped in &h.output().shapes {
                walk(&clipped.shape, &mut all);
            }
            all
        }
        let c = tokens::Colors::of(theme::Display::default());
        let h = harness(false);
        let split = h.state().split.expect("drawn");
        let (points, stroke) = lines(&h)
            .into_iter()
            .find(|(_, stroke)| stroke.color == c.line)
            .expect("the line is painted");
        assert_eq!(stroke.width, LINE);
        testing::assert_close(points[0].x, split.left() + LIST_W - LINE / 2.0);
        testing::assert_close((points[1].y - points[0].y).abs(), LIST_MIN_H);
    }

    #[test]
    fn a_click_in_the_list_reaches_the_page() {
        let mut h = harness(false);
        testing::node(&h, egui::Role::Button, "Pick").click();
        h.run_steps(2);
        assert_eq!(h.state().picks, 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
