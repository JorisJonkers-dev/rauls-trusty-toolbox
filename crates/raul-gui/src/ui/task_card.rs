// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTaskCard.vue`: one thing of a collection's overview as a card: its icon, a bold line with a muted
//! line under it, and its one button (the default slot) at the end. Put several in the task cards.
//!
//! The button sits in [`Place::Task`]. Its size is known once it is drawn, so the card remembers it from the frame
//! before: the button is not shown in the first frame of a card.

use super::context::{self, Place};
use super::icon::{self, Icon};
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};
use std::sync::Arc;

/// The key the task cards provide the width of their columns under (an `f32`).
pub const COLUMN: &str = "raul-ui-task-cards-column";
/// The line height of the text (`base.css`).
const LINE: f32 = 1.35;

/// A task card (`UiTaskCard`).
#[derive(Debug, Clone)]
#[must_use]
pub struct TaskCard {
    icon: IconName,
    title: String,
    sub: String,
}

impl TaskCard {
    /// A card with its icon, its bold line and the muted line under it.
    pub fn new(icon: IconName, title: impl Into<String>, sub: impl Into<String>) -> Self {
        Self {
            icon,
            title: title.into(),
            sub: sub.into(),
        }
    }

    /// Draws the card with its button in the default slot and returns the response of the card.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let key = ui.next_auto_id().with("ui-task-card");
        let known = state::get::<egui::Vec2>(ui.ctx(), key);
        let action = known.unwrap_or_default();
        let width = context::inject::<f32>(ui, COLUMN).unwrap_or_else(|| ui.available_width());
        let inner = (width - 2.0 * tokens::PAD_CARD).max(0.0);
        let taken = if action.x > 0.0 {
            action.x + tokens::GAP_L
        } else {
            0.0
        };
        let room = (inner - icon::SIZE - tokens::GAP_L - taken).max(0.0);
        let title = words(
            ui,
            &self.title,
            tokens::semibold(ui, tokens::FS),
            c.text,
            room,
        );
        let sub = words(
            ui,
            &self.sub,
            tokens::regular(ui, tokens::FS),
            c.muted,
            room,
        );
        let text_height = title.size().y + sub.size().y;
        let content = text_height.max(icon::SIZE).max(action.y);
        let size = egui::vec2(width, content + 2.0 * tokens::GAP_L);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        ui.painter().rect_filled(rect, tokens::R_ROW, c.raise);
        if c.high_contrast {
            ui.painter().rect_stroke(
                rect,
                tokens::R_ROW,
                Stroke::new(1.0, c.line),
                egui::StrokeKind::Inside,
            );
        }
        let left = rect.left() + tokens::PAD_CARD;
        let middle = rect.center().y;
        let square = egui::Rect::from_min_size(
            egui::pos2(left, middle - icon::SIZE / 2.0),
            egui::Vec2::splat(icon::SIZE),
        );
        Icon::new(self.icon).color(c.muted).paint(ui, square);
        let text_left = left + icon::SIZE + tokens::GAP_L;
        let title_at = egui::pos2(text_left, middle - text_height / 2.0);
        let sub_at = egui::pos2(text_left, title_at.y + title.size().y);
        put(ui, response.id.with("title"), title_at, title);
        put(ui, response.id.with("sub"), sub_at, sub);
        // The button ends at the right edge, centred on the card by the height it had.
        let right = rect.right() - tokens::PAD_CARD;
        let top = (middle - action.y / 2.0).max(rect.top());
        let slot_room = egui::Rect::from_min_max(
            egui::pos2(text_left.min(right), top),
            egui::pos2(right, top + action.y),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(slot_room)
                .layout(egui::Layout::right_to_left(egui::Align::Min)),
        );
        if known.is_none() {
            child.set_invisible();
        }
        context::in_place(&mut child, Place::Task, slot);
        let drawn = child.min_rect().size();
        if known != Some(drawn) {
            state::set(ui.ctx(), key, drawn);
            ui.ctx().request_repaint();
        }
        response
    }
}

/// Lays `text` out in the app's line height, wrapped at `width`.
fn words(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut format = egui::TextFormat::simple(font, colour);
    format.line_height = Some(format.font_id.size * LINE);
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap = egui::text::TextWrapping::wrap_at_width(width);
    ui.painter().layout_job(job)
}

/// Paints a text at `at` and reports it to assistive technology.
fn put(ui: &egui::Ui, id: egui::Id, at: egui::Pos2, galley: Arc<egui::Galley>) -> egui::Response {
    let rect = egui::Rect::from_min_size(at, galley.size());
    let response = ui.interact(rect, id, egui::Sense::hover());
    let text = galley.text().to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
    ui.painter().galley(at, galley, Color32::PLACEHOLDER);
    response
}

crate::texts!(DEMO {
    DEMO_NEXT = "Next step";
    DEMO_NEXT_SUB = "Download 287 mods";
    DEMO_OPEN = "Open";
    DEMO_LAST = "Last run";
    DEMO_LAST_SUB = "No run yet";
    DEMO_LOG = "Run log";
});

/// The width of a card in the gallery.
const DEMO_WIDTH: f32 = 300.0;

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    ui.horizontal_wrapped(|ui| {
        context::provide(ui, COLUMN, DEMO_WIDTH, |ui| {
            TaskCard::new(IconName::Play, DEMO_NEXT, DEMO_NEXT_SUB).show(ui, |ui| {
                Button::new()
                    .sm(true)
                    .icon(IconName::Dl)
                    .label(DEMO_OPEN)
                    .show(ui);
            });
            TaskCard::new(IconName::Term, DEMO_LAST, DEMO_LAST_SUB).show(ui, |ui| {
                Button::new()
                    .kind(Kind::Ghost)
                    .sm(true)
                    .label(DEMO_LOG)
                    .show(ui);
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::{self, Button, Kind};
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::Queryable;

    fn card(ui: &mut egui::Ui) -> egui::Response {
        TaskCard::new(IconName::Term, "Last run", "No run yet").show(ui, |ui| {
            Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .label("Run log")
                .show(ui);
        })
    }

    fn block<S>(h: &egui_kittest::Harness<'_, S>, c: &Colors) -> egui::Rect {
        testing::rects(h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_ROW)
            })
            .expect("the card")
            .rect
    }

    #[test]
    fn the_card_has_its_icon_its_two_lines_and_its_button_at_the_end() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(360.0, 200.0), |ui| {
                card(ui);
            });
        });
        h.run_steps(2);
        let card = block(&h, &c);
        testing::assert_close(card.width(), 360.0);
        let title = testing::node(&h, egui::Role::Label, "Last run").rect();
        let sub = testing::node(&h, egui::Role::Label, "No run yet").rect();
        let button = testing::node(&h, egui::Role::Button, "Run log").rect();
        testing::assert_close(
            title.left() - card.left(),
            tokens::PAD_CARD + icon::SIZE + tokens::GAP_L,
        );
        testing::assert_close(sub.left(), title.left());
        testing::assert_close(sub.top(), title.bottom());
        testing::assert_close(title.top() - card.top(), tokens::GAP_L);
        testing::assert_close(card.bottom() - sub.bottom(), tokens::GAP_L);
        testing::assert_close(card.right() - button.right(), tokens::PAD_CARD);
        testing::assert_close(button.center().y, card.center().y);
        testing::assert_close(button.height(), tokens::BTN_HS);
        testing::assert_close(button.width(), button::TASK_MIN_W);
        assert_eq!(testing::text_colour(&h, "Last run"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "No run yet"), Some(c.muted));
    }

    #[test]
    fn a_press_on_the_button_reaches_the_page() {
        let mut h = testing::harness_state(0_u32, |ui, presses| {
            TaskCard::new(IconName::Play, "Next step", "Download 287 mods").show(ui, |ui| {
                assert_eq!(context::place(ui), Some(Place::Task));
                if Button::new().sm(true).label("Open").show(ui).clicked() {
                    *presses += 1;
                }
            });
        });
        h.run_steps(2);
        testing::node(&h, egui::Role::Button, "Open").click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn long_lines_wrap_before_the_button() {
        let long = "Download a great many mods and install them one after the other ".repeat(3);
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            context::provide(ui, COLUMN, 300.0_f32, |ui| {
                TaskCard::new(IconName::Play, "Next step", long.clone()).show(ui, |ui| {
                    Button::new().sm(true).label("Open").show(ui);
                });
            });
        });
        h.run_steps(3);
        let card = block(&h, &c);
        testing::assert_close(card.width(), 300.0);
        let sub = testing::node(&h, egui::Role::Label, &long).rect();
        let button = testing::node(&h, egui::Role::Button, "Open").rect();
        assert!(
            sub.right() <= button.left() - tokens::GAP_L + 0.5,
            "{sub:?}"
        );
        assert!(sub.height() > 2.0 * tokens::FS * LINE, "several lines");
        testing::assert_close(card.bottom() - sub.bottom(), tokens::GAP_L);
        testing::assert_close(button.center().y, card.center().y);
    }

    #[test]
    fn high_contrast_adds_a_border_and_the_demo_draws() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let mut h = testing::harness_in(hc, |ui| {
            card(ui);
        });
        h.run_steps(2);
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| {
            r.stroke.color == line
                && r.rect.width() > 200.0
                && r.corner_radius == egui::CornerRadius::from(tokens::R_ROW)
        }));
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DEMO_LOG)
                .is_some()
        );
    }
}
