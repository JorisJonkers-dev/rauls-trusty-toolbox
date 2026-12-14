// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiToolbar.vue`: the tool line over a list: its search and switches on the left (the default slot),
//! its buttons on the right (`end`).
//!
//! The demo wraps a line that is too long and its end follows onto the last line; here the default slot wraps in
//! the room left of the end, and the end stays at the right of the line, centred on its height. The line is at
//! least one control high.
//!
//! [`end_aligned`] is how a slot is pushed to the right edge (`margin-left: auto`): the components of the shell
//! (the footer, the tabs, the page bar, the action bar, the top bar) use it too.

use super::state;
use super::tokens;
use eframe::egui;

/// A slot of a component: what the caller draws in it.
pub(crate) type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The room an end-aligned slot is laid out in: its own width is known once it is drawn.
const ROOM: f32 = 4096.0;

/// The size the slot kept under `id` had when [`end_aligned`] last drew it, if it was drawn before.
pub(crate) fn end_size(ctx: &egui::Context, id: egui::Id) -> Option<egui::Vec2> {
    state::get::<egui::Vec2>(ctx, id)
}

/// Draws `add` left to right so that it ends at the right edge of `rect`, centred on its height (the demo's
/// `margin-left: auto`). The width of a slot is known once it is drawn: a pass that meets a slot it has not measured
/// lays it out unseen and asks egui to throw the pass away, and the pass egui runs again at once draws it in place, so
/// the first frame that is shown has it. A slot whose size changed is drawn where the old size put it, and in place
/// from the next frame. Takes no room in `ui`; returns the response of the slot's `Ui` and what `add` returned.
pub(crate) fn end_aligned<R>(
    ui: &mut egui::Ui,
    id: egui::Id,
    rect: egui::Rect,
    builder: egui::UiBuilder,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (egui::Response, R) {
    let known = end_size(ui.ctx(), id);
    let width = known.map_or(0.0, |size| size.x);
    let room = egui::Rect::from_min_max(
        egui::pos2(rect.right() - width, rect.top()),
        egui::pos2(rect.right() + ROOM, rect.bottom()),
    );
    let mut builder = builder
        .max_rect(room)
        .layout(egui::Layout::left_to_right(egui::Align::Center));
    if known.is_none() {
        builder = builder.invisible();
    }
    let mut child = ui.new_child(builder);
    let child_id = child.unique_id();
    let out = add(&mut child);
    let drawn = child.min_rect();
    drop(child);
    if known.is_none_or(|size| (size - drawn.size()).abs().max_elem() > 0.5) {
        state::set(ui.ctx(), id, drawn.size());
        if known.is_none() {
            ui.ctx().request_discard("the end of a row was measured");
        }
        ui.ctx().request_repaint();
    }
    let response = ui
        .ctx()
        .read_response(child_id)
        .unwrap_or_else(|| ui.interact(drawn, child_id, egui::Sense::hover()));
    (response, out)
}

/// The tool line over a list (`UiToolbar`).
#[derive(Default)]
#[must_use]
pub struct Toolbar<'a> {
    end: Option<Slot<'a>>,
}

impl<'a> Toolbar<'a> {
    /// A tool line without an end.
    pub fn new() -> Self {
        Self::default()
    }

    /// `#end`: the buttons at the right of the line.
    pub fn end(mut self, end: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.end = Some(Box::new(end));
        self
    }

    /// Draws the line with only its end and returns the response of the line.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.draw(ui, None)
    }

    /// Draws the line with the default slot (the search and the switches of the list) on the left.
    pub fn show_with(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(self, ui: &mut egui::Ui, slot: Option<Slot<'_>>) -> egui::Response {
        let builder = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_builder(builder, |ui| {
            let avail = ui.available_rect_before_wrap();
            let id = ui.unique_id().with("end");
            let end = self
                .end
                .as_ref()
                .map(|_| end_size(ui.ctx(), id).unwrap_or(egui::Vec2::ZERO));
            let taken = end.map_or(0.0, |size| size.x + tokens::GAP_L);
            let mut height = end.map_or(0.0, |size| size.y);
            if let Some(slot) = slot {
                let room = egui::Rect::from_min_size(
                    avail.min,
                    egui::vec2((avail.width() - taken).max(0.0), tokens::H),
                );
                let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true);
                let mut left = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("start")
                        .max_rect(room)
                        .layout(layout),
                );
                left.spacing_mut().item_spacing = egui::Vec2::splat(tokens::GAP_L);
                slot(&mut left);
                height = height.max(left.min_rect().bottom() - avail.top());
            }
            let height = height.max(tokens::H);
            let line = egui::Rect::from_min_size(avail.min, egui::vec2(avail.width(), height));
            if let Some(end) = self.end {
                end_aligned(ui, id, line, egui::UiBuilder::new().id_salt("end"), |ui| {
                    ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                    end(ui);
                });
            }
            // The line and the gap under it (`margin-bottom`).
            let whole = egui::Rect::from_min_size(
                avail.min,
                egui::vec2(avail.width(), height + tokens::GAP_L),
            );
            ui.allocate_rect(whole, egui::Sense::hover());
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_FILTER = "Only enabled";
    DEMO_SORT = "Sort by name";
    DEMO_ADD = "Add a mod";
    DEMO_DONE = "Done";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    Toolbar::new()
        .end(|ui| {
            Button::new().verb(Verb::Add).label(DEMO_ADD).show(ui);
            Button::new()
                .verb(Verb::Rebuild)
                .kind(Kind::Primary)
                .show(ui);
        })
        .show_with(ui, |ui| {
            Button::new().label(DEMO_FILTER).pressed(true).show(ui);
            Button::new().label(DEMO_SORT).pressed(false).show(ui);
        });
    Toolbar::new()
        .end(|ui| {
            Button::new().label(DEMO_DONE).kind(Kind::Primary).show(ui);
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[derive(Default)]
    struct Seen {
        room: Option<egui::Rect>,
        line: Option<egui::Rect>,
        clicks: u32,
    }

    fn harness<'a>(with_slot: bool) -> egui_kittest::Harness<'a, Seen> {
        let mut h = testing::harness_state(Seen::default(), move |ui, seen| {
            seen.room = Some(ui.max_rect());
            let clicks = &mut seen.clicks;
            let bar = Toolbar::new().end(|ui| {
                if Button::new().label("Add").show(ui).clicked() {
                    *clicks += 1;
                }
                Button::new().label("Done").show(ui);
            });
            let response = if with_slot {
                bar.show_with(ui, |ui| {
                    Button::new().label("Filter").show(ui);
                    Button::new().label("Sort").show(ui);
                })
            } else {
                bar.show(ui)
            };
            seen.line = Some(response.rect);
        });
        h.run_steps(3);
        h
    }

    #[test]
    fn the_slot_sits_left_and_the_end_sits_right_on_one_line() {
        let h = harness(true);
        let room = h.state().room.expect("drawn");
        let filter = testing::node(&h, egui::Role::Button, "Filter").rect();
        let sort = testing::node(&h, egui::Role::Button, "Sort").rect();
        let add = testing::node(&h, egui::Role::Button, "Add").rect();
        let done = testing::node(&h, egui::Role::Button, "Done").rect();
        assert!((filter.left() - room.left()).abs() <= 1.0, "{filter:?}");
        testing::assert_close(sort.left() - filter.right(), tokens::GAP_L);
        assert!((done.right() - room.right()).abs() <= 1.0, "{done:?}");
        testing::assert_close(done.left() - add.right(), tokens::GAP_M);
        assert!((filter.center().y - add.center().y).abs() <= 1.0);
        assert!(sort.right() < add.left());
    }

    #[test]
    fn the_line_is_one_control_high_with_the_gap_under_it() {
        for with_slot in [true, false] {
            let h = harness(with_slot);
            let (room, line) = (
                h.state().room.expect("drawn"),
                h.state().line.expect("drawn"),
            );
            testing::assert_close(line.height(), tokens::H + tokens::GAP_L);
            testing::assert_close(line.width(), room.width());
            let add = testing::node(&h, egui::Role::Button, "Add").rect();
            testing::assert_close(add.center().y, line.top() + tokens::H / 2.0);
            assert_eq!(h.query_by_label("Filter").is_some(), with_slot);
        }
    }

    #[test]
    fn a_click_in_the_end_reaches_the_page() {
        let mut h = harness(true);
        testing::node(&h, egui::Role::Button, "Add").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn an_end_aligned_slot_is_measured_first_and_then_drawn_in_place() {
        let id = egui::Id::unique("measured");
        let mut h =
            testing::harness_state(Vec::new(), move |ui, seen: &mut Vec<Option<egui::Vec2>>| {
                seen.push(end_size(ui.ctx(), id));
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(300.0, 40.0), egui::Sense::hover());
                let (response, n) = end_aligned(ui, id, rect, egui::UiBuilder::new(), |ui| {
                    ui.allocate_exact_size(egui::vec2(50.0, 20.0), egui::Sense::hover());
                    7
                });
                assert_eq!(n, 7);
                if seen.len() > 1 {
                    testing::assert_close(response.rect.right(), rect.right());
                    testing::assert_close(response.rect.center().y, rect.center().y);
                }
            });
        h.run_steps(2);
        let seen = h.state();
        assert_eq!(seen[0], None);
        // A row that centres its content is as high as its room.
        assert_eq!(seen.last().copied().flatten(), Some(egui::vec2(50.0, 40.0)));
    }

    #[test]
    fn an_end_aligned_slot_is_in_place_in_the_first_frame_that_is_shown() {
        let id = egui::Id::unique("first-frame");
        let mut h = egui_kittest::Harness::builder()
            .with_size(testing::SIZE)
            .with_context_setup(crate::set_up)
            .build_ui_state(
                move |ui, seen: &mut Vec<(u64, bool, f32, f32)>| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(300.0, 40.0), egui::Sense::hover());
                    let frame = ui.ctx().cumulative_frame_nr();
                    let (response, visible) =
                        end_aligned(ui, id, rect, egui::UiBuilder::new(), |ui| {
                            ui.allocate_exact_size(egui::vec2(50.0, 20.0), egui::Sense::hover());
                            ui.is_visible()
                        });
                    seen.push((frame, visible, response.rect.right(), rect.right()));
                },
                Vec::new(),
            );
        h.step();
        let seen = h.state();
        let first = seen[0].0;
        let shown = seen
            .iter()
            .rev()
            .find(|s| s.0 == first)
            .expect("the first frame drew the slot");
        assert!(shown.1, "the pass that is shown draws the slot: {seen:?}");
        testing::assert_close(shown.2, shown.3);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
