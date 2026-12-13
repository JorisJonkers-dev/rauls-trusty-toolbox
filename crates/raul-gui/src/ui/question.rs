// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiQuestion.vue`: Setup's step heading, one question per step, its icon in a tile, and at most one
//! line under it.

use super::icon::Icon;
use super::tokens;
use super::types::IconName;
use eframe::egui;

/// The side of the icon's tile.
pub const TILE: f32 = 40.0;
/// The size of the icon in its tile.
pub const ICON_SIZE: f32 = 22.0;
/// The size of the question in rem.
pub const Q_REM: f32 = 1.25;
/// The size of the line under the question in rem.
pub const SUB_REM: f32 = 0.9;
/// The room between the question and the line under it.
pub const SUB_GAP: f32 = 2.0;

/// Setup's step heading (`UiQuestion`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Question {
    icon: IconName,
    q: String,
    sub: Option<String>,
}

impl Question {
    /// The question `q` of a step, with its `icon`.
    pub fn new(icon: IconName, q: impl Into<String>) -> Self {
        Self {
            icon,
            q: q.into(),
            sub: None,
        }
    }

    /// `sub`: the one line under the question.
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// Draws the heading over the width of the step and returns the response of the question's words.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let sub = self.sub.filter(|s| !s.is_empty());
        let room = (ui.available_width() - TILE - tokens::GAP_L).max(0.0);
        let q = ui.painter().layout(
            self.q.clone(),
            tokens::semibold(ui, tokens::rem(Q_REM)),
            c.text,
            room,
        );
        let line = sub.as_ref().map(|s| {
            ui.painter().layout(
                s.clone(),
                tokens::regular(ui, tokens::rem(SUB_REM)),
                c.muted,
                room,
            )
        });
        let words = q.size().y + line.as_ref().map_or(0.0, |l| SUB_GAP + l.size().y);
        let height = words.max(TILE);
        let (outer, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), tokens::GAP_S + height + tokens::GAP_L),
            egui::Sense::hover(),
        );
        let row = egui::Rect::from_min_size(
            egui::pos2(outer.left(), outer.top() + tokens::GAP_S),
            egui::vec2(outer.width(), height),
        );
        let text_left = row.left() + TILE + tokens::GAP_L;
        let text_top = row.center().y - words / 2.0;
        let q_rect = egui::Rect::from_min_size(egui::pos2(text_left, text_top), q.size());
        let response = ui.interact(q_rect, ui.next_auto_id(), egui::Sense::hover());
        ui.skip_ahead_auto_ids(1);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, &self.q));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_level(2);
            if let Some(sub) = &sub {
                node.set_description(sub.clone());
            }
        });
        if ui.is_rect_visible(outer) {
            let tile = egui::Rect::from_min_size(
                egui::pos2(row.left(), row.center().y - TILE / 2.0),
                egui::Vec2::splat(TILE),
            );
            ui.painter().rect_filled(tile, tokens::R_TILE, c.raise2);
            if c.high_contrast {
                ui.painter().rect_stroke(
                    tile,
                    tokens::R_TILE,
                    egui::Stroke::new(1.0, c.line),
                    egui::StrokeKind::Inside,
                );
            }
            Icon::new(self.icon).color(c.accent).paint(
                ui,
                egui::Rect::from_center_size(tile.center(), egui::Vec2::splat(ICON_SIZE)),
            );
            let below = q_rect.bottom() + SUB_GAP;
            ui.painter().galley(q_rect.min, q, c.text);
            if let Some(line) = line {
                ui.painter()
                    .galley(egui::pos2(text_left, below), line, c.muted);
            }
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_Q = "Where is Fallout: New Vegas?";
    DEMO_SUB = "The Toolbox reads the game from this folder and never changes it.";
    DEMO_SHORT = "How do you want to download?";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Question::new(IconName::Folder, DEMO_Q)
        .sub(DEMO_SUB)
        .show(ui);
    Question::new(IconName::Dl, DEMO_SHORT).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_question_is_a_heading_with_its_line_as_the_description() {
        let h = testing::harness(|ui| {
            Question::new(IconName::Folder, "Where is the game?")
                .sub("It is never changed.")
                .show(ui);
            Question::new(IconName::Dl, "How?").show(ui);
        });
        let with = testing::node(&h, egui::Role::Heading, "Where is the game?");
        assert_eq!(with.accesskit_node().data().level(), Some(2));
        assert_eq!(
            with.accesskit_node().description().as_deref(),
            Some("It is never changed.")
        );
        let without = testing::node(&h, egui::Role::Heading, "How?");
        assert_eq!(without.accesskit_node().description(), None);
        assert_eq!(h.query_all_by_role(egui::Role::Image).count(), 0);
    }

    #[test]
    fn the_tile_the_colours_and_the_room_follow_the_tokens() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Question::new(IconName::Folder, "Where?")
                .sub("Under it.")
                .show(ui);
        });
        let tile = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .expect("the tile");
        testing::assert_close(tile.rect.width(), TILE);
        testing::assert_close(tile.rect.height(), TILE);
        assert_eq!(tile.corner_radius, egui::CornerRadius::from(tokens::R_TILE));
        assert_eq!(testing::text_colour(&h, "Where?"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Under it."), Some(c.muted));
        let q = testing::node(&h, egui::Role::Heading, "Where?").rect();
        testing::assert_close(q.left() - tile.rect.right(), tokens::GAP_L);
    }

    #[test]
    fn the_heading_is_as_high_as_the_tile_with_its_margins_and_wraps_long_words() {
        let (short, long, room) = testing::probe(|ui| {
            let room = ui.available_width();
            let top = ui.cursor().top();
            Question::new(IconName::Folder, "Short").show(ui);
            let mid = ui.cursor().top();
            Question::new(IconName::Folder, "A long question ".repeat(12))
                .sub("And a line.")
                .show(ui);
            (mid - top, ui.cursor().top() - mid, room)
        });
        let gap = testing::probe(|ui| ui.spacing().item_spacing.y);
        testing::assert_close(short - gap, tokens::GAP_S + TILE + tokens::GAP_L);
        assert!(long > short, "{long} {short} in {room}");
    }

    #[test]
    fn high_contrast_borders_the_tile() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let line = tokens::Colors::of(hc).line;
        let h = testing::harness_in(hc, |ui| {
            Question::new(IconName::Folder, "Where?").show(ui);
        });
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_Q).is_some());
    }
}
