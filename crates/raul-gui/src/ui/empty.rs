// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiEmpty.vue`: the empty and loading states of a list. One centred line, with an action after it (the
//! default slot) and an optional muted detail line under it. `drop` makes an empty group the slot a dragged mod lands
//! in; `over` says the mod is above it.

use super::context::{self, Place};
use super::icon::Icon;
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Stroke};

/// The padding around the line.
pub const PAD: f32 = 22.0;
/// The room over the detail line.
pub const DETAIL_GAP: f32 = 6.0;
/// The least height of a drop slot.
pub const DROP_MIN_H: f32 = 45.0;
/// The width of the border of a drop slot a mod is over.
pub const OVER_BORDER: f32 = 2.0;
/// The size of the spinner of a loading line.
pub const SPINNER: f32 = 16.0;
/// The length of a dash of the border, and of the gap after it.
pub const DASH: f32 = 3.0;
/// The line height of the app (`line-height` in `base.css`).
const LINE_HEIGHT: f32 = 1.35;
/// The room the slot is laid out in: its own size is known once it is drawn.
const SLOT_ROOM: f32 = 4096.0;
/// How many segments draw one corner of the dashed border.
const ARC: usize = 6;

/// The empty or loading state of a list (`UiEmpty`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Empty {
    text: String,
    loading: bool,
    detail: Option<String>,
    drop: bool,
    over: bool,
}

/// The outline of `rect` with corners of radius `r`, closed, clockwise from the top right corner.
fn outline(rect: egui::Rect, r: f32) -> Vec<egui::Pos2> {
    let r = r.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    let corners = [
        (rect.right() - r, rect.top() + r, -90.0_f32),
        (rect.right() - r, rect.bottom() - r, 0.0),
        (rect.left() + r, rect.bottom() - r, 90.0),
        (rect.left() + r, rect.top() + r, 180.0),
    ];
    let mut points = Vec::with_capacity(4 * (ARC + 1) + 1);
    for (cx, cy, start) in corners {
        for step in 0..=ARC {
            let angle = (start + 90.0 * step as f32 / ARC as f32).to_radians();
            points.push(egui::pos2(cx + r * angle.cos(), cy + r * angle.sin()));
        }
    }
    points.push(points[0]);
    points
}

/// The size the slot kept under `key` had when it was last drawn; nothing before it was ever drawn.
pub(crate) fn kept_size(ctx: &egui::Context, key: egui::Id) -> egui::Vec2 {
    state::get::<egui::Vec2>(ctx, key).unwrap_or(egui::Vec2::ZERO)
}

/// Draws `slot` in `room` with `layout` and returns where it drew. Its size is kept under `key`: a slot's size is
/// known once it is drawn, so the next frame lays its parent out with it.
pub(crate) fn draw_slot(
    ui: &mut egui::Ui,
    key: egui::Id,
    room: egui::Rect,
    layout: egui::Layout,
    slot: impl FnOnce(&mut egui::Ui),
) -> egui::Rect {
    let before = kept_size(ui.ctx(), key);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(layout));
    slot(&mut child);
    let drawn = child.min_rect();
    if (drawn.size() - before).abs().max_elem() > 0.5 {
        state::set(ui.ctx(), key, drawn.size());
        ui.ctx().request_repaint();
    }
    drawn
}

impl Empty {
    /// An empty state that says `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            loading: false,
            detail: None,
            drop: false,
            over: false,
        }
    }

    /// `loading`: the spinner before the line; the line is a status.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// `detail`: a muted line under the text.
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// `drop`: an empty group is itself the slot a dragged mod lands in.
    pub fn drop(mut self, drop: bool) -> Self {
        self.drop = drop;
        self
    }

    /// `over`: the dragged mod is above the drop slot.
    pub fn over(mut self, over: bool) -> Self {
        self.over = over;
        self
    }

    /// The corner of the box: a row's in a group and for a drop slot, the empty picture's otherwise.
    fn radius(&self, grouped: bool) -> f32 {
        if self.drop || grouped {
            tokens::R_ROW
        } else {
            tokens::R_EMPTY
        }
    }

    /// Draws the line and returns the response of its box.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.draw(ui, None)
    }

    /// [`Empty::show`] with the default slot: an action after the line.
    pub fn show_with(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(
        self,
        ui: &mut egui::Ui,
        slot: Option<Box<dyn FnOnce(&mut egui::Ui) + '_>>,
    ) -> egui::Response {
        let c = tokens::colors(ui);
        let grouped = context::place(ui) == Some(Place::Grouped);
        let margin = if grouped { tokens::GAP_M } else { 0.0 };
        let lit = self.drop && self.over;
        let pad = if self.drop { 0.0 } else { PAD };
        let border = if lit { OVER_BORDER } else { 1.0 };
        let radius = self.radius(grouped);
        let width = (ui.available_width() - 2.0 * margin).max(0.0);
        let inner = (width - 2.0 * (pad + border)).max(0.0);
        let (colour, font) = if lit {
            (c.text, tokens::semibold(ui, tokens::FS))
        } else {
            (c.muted, tokens::regular(ui, tokens::FS))
        };
        let line = LINE_HEIGHT * font.size;
        let id = ui.next_auto_id();
        let slot_key = id.with("slot");
        let slot_size = if slot.is_some() {
            kept_size(ui.ctx(), slot_key)
        } else {
            egui::Vec2::ZERO
        };
        let lead = if self.loading {
            SPINNER + tokens::GAP_M
        } else {
            0.0
        };
        let trail = if slot.is_some() {
            slot_size.x + tokens::GAP_S
        } else {
            0.0
        };
        let mut job = egui::text::LayoutJob::simple(
            self.text.clone(),
            font,
            colour,
            (inner - lead - trail).max(0.0),
        );
        job.halign = egui::Align::Center;
        let galley = ui.painter().layout_job(job);
        let detail = self.detail.as_ref().map(|detail| {
            let mut job = egui::text::LayoutJob::simple(
                detail.clone(),
                tokens::regular(ui, tokens::FS),
                colour,
                inner,
            );
            job.halign = egui::Align::Center;
            ui.painter().layout_job(job)
        });
        let row = galley.size().y.max(line).max(slot_size.y);
        let detail_height = detail
            .as_ref()
            .map_or(0.0, |d| DETAIL_GAP + d.size().y.max(line));
        let mut height = row + detail_height + 2.0 * (pad + border);
        if self.drop {
            height = height.max(DROP_MIN_H);
        }
        let (outer, response) = ui.allocate_exact_size(
            egui::vec2(width + 2.0 * margin, height + 2.0 * margin),
            egui::Sense::hover(),
        );
        let rect = outer.shrink(margin);
        let role = if self.loading {
            egui::Role::Status
        } else {
            egui::Role::Label
        };
        let text = self.text.clone();
        response.widget_info(|| egui::WidgetInfo::labeled(role, true, &text));
        if let Some(detail) = &self.detail {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_description(detail.clone());
            });
        }
        if !ui.is_rect_visible(outer) {
            return response;
        }
        if lit {
            ui.painter().rect_filled(rect, radius, c.tint);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(OVER_BORDER, c.accent),
                egui::StrokeKind::Inside,
            );
        } else {
            let edge = outline(rect.shrink(0.5), radius);
            ui.painter().extend(egui::Shape::dashed_line(
                &edge,
                Stroke::new(1.0, c.line),
                DASH,
                DASH,
            ));
        }
        let content = lead + galley.size().x + trail;
        let top = rect.center().y - f32::midpoint(row, detail_height);
        let mid = top + row / 2.0;
        let mut x = rect.center().x - content / 2.0;
        if self.loading {
            let square = egui::Rect::from_min_size(
                egui::pos2(x, mid - SPINNER / 2.0),
                egui::Vec2::splat(SPINNER),
            );
            Icon::new(IconName::Refresh)
                .color(colour)
                .spin(true)
                .paint(ui, square);
            x += lead;
        }
        let text_width = galley.size().x;
        let text_top = mid - galley.size().y / 2.0;
        ui.painter()
            .galley(egui::pos2(x + text_width / 2.0, text_top), galley, colour);
        x += text_width + tokens::GAP_S;
        if let Some(slot) = slot {
            let room =
                egui::Rect::from_min_max(egui::pos2(x, top), egui::pos2(x + SLOT_ROOM, top + row));
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            draw_slot(ui, slot_key, room, layout, slot);
        }
        if let Some(detail) = detail {
            ui.painter().galley(
                egui::pos2(rect.center().x, top + row + DETAIL_GAP),
                detail,
                colour,
            );
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_EMPTY_GROUP = "Empty group. Drag mods here, or use Move to group in a mod\u{2019}s details.";
    DEMO_NO_MATCH = "No mods match \u{201c}zzz\u{201d}.";
    DEMO_CLEAR = "Clear filters";
    DEMO_LOADING = "Loading\u{2026}";
    DEMO_CHECKS = "Run the checks to see how your setup is doing";
    DEMO_CHECK_NAMES = "Game folder \u{b7} Engine \u{b7} Load order";
    DEMO_LAND = "Mods without a group land here.";
    DEMO_DROP = "Drop here";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    ui.spacing_mut().item_spacing.y = tokens::GAP_M;
    Empty::new(DEMO_NO_MATCH).show_with(ui, |ui| {
        Button::new()
            .kind(Kind::Ghost)
            .sm(true)
            .label(DEMO_CLEAR)
            .show(ui);
    });
    Empty::new(DEMO_LOADING).loading(true).show(ui);
    Empty::new(DEMO_CHECKS).detail(DEMO_CHECK_NAMES).show(ui);
    context::in_place(ui, Place::Grouped, |ui| {
        Empty::new(DEMO_EMPTY_GROUP).show(ui);
        Empty::new(DEMO_LAND).drop(true).show(ui);
        Empty::new(DEMO_DROP).drop(true).over(true).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_outline_is_closed_and_stays_inside_the_box() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(100.0, 40.0));
        let points = outline(rect, 12.0);
        assert_eq!(points.len(), 4 * (ARC + 1) + 1);
        assert_eq!(points.first(), points.last());
        assert!(points.iter().all(|p| rect.expand(0.01).contains(*p)));
        testing::assert_close(points[0].y, rect.top());
        testing::assert_close(points[0].x, rect.right() - 12.0);
        // A radius larger than the box is cut to half its height.
        let pill = outline(rect, 500.0);
        testing::assert_close(pill[0].x, rect.right() - 20.0);
    }

    #[test]
    fn the_line_is_a_label_as_wide_as_the_room_with_the_demos_padding() {
        let h = testing::harness(|ui| {
            Empty::new("No version matches.").show(ui);
        });
        let node = testing::node(&h, egui::Role::Label, "No version matches.");
        let rect = node.rect();
        assert!(rect.width() > testing::SIZE[0] - 40.0, "{rect:?}");
        let line = LINE_HEIGHT * tokens::FS;
        assert!(rect.height() >= 2.0 * (PAD + 1.0) + line - 0.1, "{rect:?}");
        assert!(rect.height() < 2.0 * (PAD + 1.0) + 2.0 * line, "{rect:?}");
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(
            testing::text_colour(&h, "No version matches."),
            Some(c.muted)
        );
    }

    #[test]
    fn a_loading_line_is_a_status_and_a_detail_describes_it() {
        let mut h = testing::harness(|ui| {
            Empty::new("Loading").loading(true).show(ui);
            Empty::new("Run the checks").detail("Game folder").show(ui);
        });
        h.run_steps(2);
        let status = testing::node(&h, egui::Role::Status, "Loading");
        assert!(!status.accesskit_node().is_disabled());
        let plain = testing::node(&h, egui::Role::Label, "Run the checks");
        assert_eq!(
            plain.accesskit_node().description().as_deref(),
            Some("Game folder")
        );
        assert!(plain.rect().height() > status.rect().height());
        assert!(testing::text_colour(&h, "Game folder").is_some());
    }

    #[test]
    fn a_drop_slot_is_low_and_lights_up_under_a_mod() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Empty::new("Land here").drop(true).show(ui);
        });
        let rect = testing::node(&h, egui::Role::Label, "Land here").rect();
        testing::assert_close(rect.height(), DROP_MIN_H);
        assert!(!testing::painted(&h, c.tint));
        assert_eq!(testing::text_colour(&h, "Land here"), Some(c.muted));
        let h = testing::harness(|ui| {
            Empty::new("Drop here").drop(true).over(true).show(ui);
        });
        assert!(testing::painted(&h, c.tint));
        assert!(
            testing::rects(&h).iter().any(|r| r.stroke.color == c.accent
                && (r.stroke.width - OVER_BORDER).abs() < f32::EPSILON)
        );
        assert_eq!(testing::text_colour(&h, "Drop here"), Some(c.text));
        // `over` without `drop` changes nothing.
        let h = testing::harness(|ui| {
            Empty::new("Plain").over(true).show(ui);
        });
        assert!(!testing::painted(&h, c.tint));
    }

    #[test]
    fn in_a_group_the_line_has_room_around_it_and_a_rows_corner() {
        assert_eq!(Empty::new("x").radius(false), tokens::R_EMPTY);
        assert_eq!(Empty::new("x").radius(true), tokens::R_ROW);
        assert_eq!(Empty::new("x").drop(true).radius(false), tokens::R_ROW);
        let h = testing::harness(|ui| {
            Empty::new("Free").drop(true).show(ui);
            context::in_place(ui, Place::Grouped, |ui| {
                Empty::new("Grouped").drop(true).show(ui);
            });
        });
        let free = testing::node(&h, egui::Role::Label, "Free").rect();
        let grouped = testing::node(&h, egui::Role::Label, "Grouped").rect();
        testing::assert_close(grouped.height(), free.height() + 2.0 * tokens::GAP_M);
    }

    #[test]
    fn the_slot_holds_an_action_that_reaches_the_page() {
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            Empty::new("No mods match.").show_with(ui, |ui| {
                if Button::new().label("Clear filters").show(ui).clicked() {
                    *clicks += 1;
                }
            });
        });
        h.run_steps(3);
        let line = testing::node(&h, egui::Role::Label, "No mods match.").rect();
        let button = testing::node(&h, egui::Role::Button, "Clear filters");
        assert!(line.contains_rect(button.rect()), "{line:?}");
        button.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DEMO_CLEAR)
                .is_some()
        );
    }
}
