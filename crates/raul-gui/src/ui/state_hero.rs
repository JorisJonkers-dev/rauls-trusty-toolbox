// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiStateHero.vue`: the state of a thing at the top of a page. A big icon in the tone of the state, the
//! state as a large title and one muted line under it; at the right end the next thing to do (`aside` and the
//! `action` slot).

use super::empty::{draw_slot, kept_size};
use super::icon::Icon;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32};

/// The side of the icon.
pub const ICON: f32 = 44.0;
/// The gap between the icon, the words and the right end.
pub const GAP: f32 = 24.0;
/// The text size of the title in rem.
pub const TITLE_REM: f32 = 1.9;
/// The line height of the title.
pub const TITLE_LINE: f32 = 1.1;
/// The line height of the app (`line-height` in `base.css`).
const LINE_HEIGHT: f32 = 1.35;
/// The room the slot is laid out in: its own size is known once it is drawn.
const SLOT_ROOM: f32 = 4096.0;

/// `tone`: the colour of the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeroTone {
    /// Good: green.
    Ok,
    /// A warning: amber.
    Warn,
    /// A failure: red.
    Err,
    /// No state yet: muted.
    Off,
}

impl HeroTone {
    /// The colour of the icon.
    pub fn color(self, c: &Colors) -> Color32 {
        match self {
            HeroTone::Ok => c.ok,
            HeroTone::Warn => c.warn,
            HeroTone::Err => c.err,
            HeroTone::Off => c.muted,
        }
    }
}

/// The state of a thing at the top of a page (`UiStateHero`).
#[must_use]
pub struct StateHero<'a> {
    icon: IconName,
    tone: HeroTone,
    title: String,
    sub: Option<String>,
    aside: Option<String>,
    action: Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>,
}

impl<'a> StateHero<'a> {
    /// The state `title` with its `icon` in `tone`.
    pub fn new(icon: IconName, tone: HeroTone, title: impl Into<String>) -> Self {
        Self {
            icon,
            tone,
            title: title.into(),
            sub: None,
            aside: None,
            action: None,
        }
    }

    /// `sub`: the muted line under the title.
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// `aside`: a muted line at the right end, beside the action.
    pub fn aside(mut self, aside: impl Into<String>) -> Self {
        self.aside = Some(aside.into());
        self
    }

    /// The `action` slot: the next thing to do, at the right end.
    pub fn action(mut self, action: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    /// Draws the hero and returns the response of its card.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let width = ui.available_width();
        let title_font = tokens::semibold(ui, tokens::rem(TITLE_REM));
        let text_font = tokens::regular(ui, tokens::FS);
        let id = ui.next_auto_id();
        let slot_key = id.with("action");
        let slot = if self.action.is_some() {
            kept_size(ui.ctx(), slot_key)
        } else {
            egui::Vec2::ZERO
        };
        let aside = self.aside.as_ref().map(|aside| {
            ui.painter()
                .layout_no_wrap(aside.clone(), text_font.clone(), c.muted)
        });
        // The right end: the aside, then the action, a gap between them.
        let end_parts = [
            aside.as_ref().map(|a| a.size().x),
            self.action.as_ref().map(|_| slot.x),
        ];
        let end = end_parts.iter().flatten().sum::<f32>()
            + tokens::GAP_L * end_parts.iter().flatten().count().saturating_sub(1) as f32;
        let has_end = end_parts.iter().any(Option::is_some);
        let room = (width
            - tokens::PAD_CARD
            - tokens::GAP_L
            - ICON
            - GAP
            - if has_end { end + GAP } else { 0.0 })
        .max(0.0);
        let title = ui
            .painter()
            .layout(self.title.clone(), title_font.clone(), c.text, room);
        let sub = self.sub.as_ref().map(|sub| {
            ui.painter()
                .layout(sub.clone(), text_font.clone(), c.muted, room)
        });
        let title_height = title.size().y.max(TITLE_LINE * title_font.size);
        let sub_height = sub
            .as_ref()
            .map_or(0.0, |s| s.size().y.max(LINE_HEIGHT * text_font.size));
        let content = ICON.max(title_height + sub_height).max(slot.y);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(width, content + 2.0 * tokens::PAD_CARD),
            egui::Sense::hover(),
        );
        // What assistive technology reads under the title: the line under it, then the line at the right end.
        let name = self.title.clone();
        let description = [self.sub.clone(), self.aside.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(". ");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Status, true, &name));
        if !description.is_empty() {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_description(description);
            });
        }
        if !ui.is_rect_visible(rect) {
            return response;
        }
        ui.painter().rect_filled(rect, tokens::R_CARD, c.raise);
        let mid = rect.center().y;
        let left = rect.left() + tokens::PAD_CARD;
        let square =
            egui::Rect::from_min_size(egui::pos2(left, mid - ICON / 2.0), egui::Vec2::splat(ICON));
        Icon::new(self.icon)
            .color(self.tone.color(&c))
            .paint(ui, square);
        let words = left + ICON + GAP;
        let top = mid - f32::midpoint(title_height, sub_height);
        ui.painter().galley(
            egui::pos2(words, top + (title_height - title.size().y) / 2.0),
            title,
            c.text,
        );
        if let Some(sub) = sub {
            ui.painter()
                .galley(egui::pos2(words, top + title_height), sub, c.muted);
        }
        let mut x = rect.right() - tokens::GAP_L - end;
        if let Some(aside) = aside {
            let after = x + aside.size().x + tokens::GAP_L;
            ui.painter()
                .galley(egui::pos2(x, mid - aside.size().y / 2.0), aside, c.muted);
            x = after;
        }
        if let Some(action) = self.action {
            let room = egui::Rect::from_min_max(
                egui::pos2(x, rect.top() + tokens::PAD_CARD),
                egui::pos2(x + SLOT_ROOM, rect.bottom() - tokens::PAD_CARD),
            );
            let layout = egui::Layout::left_to_right(egui::Align::Center);
            draw_slot(ui, slot_key, room, layout, action);
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_STABLE = "Stable";
    DEMO_STABLE_SUB = "9 Dec \u{b7} Extended \u{b7} 7 min \u{b7} 2 hitches";
    DEMO_WARNINGS = "Stable with warnings";
    DEMO_WARNINGS_SUB = "9 Dec \u{b7} Extended \u{b7} 7 min \u{b7} 3 locations with problems";
    DEMO_NOT_TESTED = "Not tested";
    DEMO_CRASHED = "Crashed";
    DEMO_CRASHED_SUB = "The last test stopped in Freeside";
    DEMO_NEXT = "Next: test again";
    DEMO_TEST = "Test now";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    ui.spacing_mut().item_spacing.y = tokens::GAP;
    StateHero::new(IconName::Ok, HeroTone::Ok, DEMO_STABLE)
        .sub(DEMO_STABLE_SUB)
        .show(ui);
    StateHero::new(IconName::Warn, HeroTone::Warn, DEMO_WARNINGS)
        .sub(DEMO_WARNINGS_SUB)
        .show(ui);
    StateHero::new(IconName::Warn, HeroTone::Off, DEMO_NOT_TESTED).show(ui);
    StateHero::new(IconName::Err, HeroTone::Err, DEMO_CRASHED)
        .sub(DEMO_CRASHED_SUB)
        .aside(DEMO_NEXT)
        .action(|ui| {
            Button::new().label(DEMO_TEST).kind(Kind::Primary).show(ui);
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn each_tone_has_its_colour() {
        let c = colours();
        assert_eq!(HeroTone::Ok.color(&c), c.ok);
        assert_eq!(HeroTone::Warn.color(&c), c.warn);
        assert_eq!(HeroTone::Err.color(&c), c.err);
        assert_eq!(HeroTone::Off.color(&c), c.muted);
    }

    #[test]
    fn the_hero_is_a_status_named_by_its_title_on_a_card() {
        let c = colours();
        let h = testing::harness(|ui| {
            StateHero::new(IconName::Ok, HeroTone::Ok, "Stable")
                .sub("9 Dec, 7 min")
                .show(ui);
        });
        let node = testing::node(&h, egui::Role::Status, "Stable");
        assert_eq!(
            node.accesskit_node().description().as_deref(),
            Some("9 Dec, 7 min")
        );
        let rect = node.rect();
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise)
            .expect("the card");
        assert_eq!(card.corner_radius, egui::CornerRadius::from(tokens::R_CARD));
        testing::assert_close(card.rect.height(), rect.height());
        // The title and the line under it are higher than the icon, and the card pads them.
        let title = TITLE_LINE * tokens::rem(TITLE_REM);
        assert!(rect.height() >= title + 2.0 * tokens::PAD_CARD, "{rect:?}");
        assert!(rect.height() > ICON + 2.0 * tokens::PAD_CARD, "{rect:?}");
        assert_eq!(testing::text_colour(&h, "Stable"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "9 Dec, 7 min"), Some(c.muted));
    }

    #[test]
    fn the_aside_is_read_after_the_line_under_the_title() {
        let h = testing::harness(|ui| {
            StateHero::new(IconName::Err, HeroTone::Err, "Crashed")
                .sub("Hardcore")
                .aside("Next: test again")
                .show(ui);
        });
        let node = testing::node(&h, egui::Role::Status, "Crashed");
        assert_eq!(
            node.accesskit_node().description().as_deref(),
            Some("Hardcore. Next: test again")
        );
        let h = testing::harness(|ui| {
            StateHero::new(IconName::Err, HeroTone::Err, "Crashed")
                .aside("Next: test again")
                .show(ui);
        });
        let node = testing::node(&h, egui::Role::Status, "Crashed");
        assert_eq!(
            node.accesskit_node().description().as_deref(),
            Some("Next: test again")
        );
    }

    #[test]
    fn without_a_line_under_it_the_icon_sets_the_height() {
        let h = testing::harness(|ui| {
            StateHero::new(IconName::Warn, HeroTone::Off, "Not tested").show(ui);
        });
        let node = testing::node(&h, egui::Role::Status, "Not tested");
        assert_eq!(node.accesskit_node().description(), None);
        testing::assert_close(node.rect().height(), ICON + 2.0 * tokens::PAD_CARD);
    }

    #[test]
    fn the_aside_and_the_action_sit_at_the_right_end() {
        let c = colours();
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            StateHero::new(IconName::Err, HeroTone::Err, "Crashed")
                .aside("Next: test again")
                .action(|ui| {
                    if Button::new().label("Test now").show(ui).clicked() {
                        *clicks += 1;
                    }
                })
                .show(ui);
        });
        h.run_steps(3);
        let card = testing::node(&h, egui::Role::Status, "Crashed").rect();
        let button = testing::node(&h, egui::Role::Button, "Test now");
        testing::assert_close(button.rect().right(), card.right() - tokens::GAP_L);
        testing::assert_close(button.rect().center().y, card.center().y);
        assert_eq!(testing::text_colour(&h, "Next: test again"), Some(c.muted));
        button.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn an_aside_alone_ends_at_the_right_edge() {
        let h = testing::harness_state(egui::Rect::NOTHING, |ui, card| {
            *card = StateHero::new(IconName::Ok, HeroTone::Ok, "Stable")
                .aside("Tested today")
                .show(ui)
                .rect;
        });
        assert!(testing::text_colour(&h, "Tested today").is_some());
        assert!(h.state().width() > 400.0, "as wide as the room");
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DEMO_TEST)
                .is_some()
        );
        assert_eq!(h.query_all_by_role(egui::Role::Status).count(), 4);
    }
}
