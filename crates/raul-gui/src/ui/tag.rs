// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTag.vue`: a quiet label without a state (Latest, Current, Bundle). A state is a status, not a tag.

use super::context::{self, Place};
use super::icon::Icon;
use super::tokens::{self, Colors};
use super::types::{IconName, Tone};
use eframe::egui::{self, Color32, Stroke};

/// The height of a tag.
pub const HEIGHT: f32 = 20.0;
/// The side padding of a tag.
pub const PAD_X: f32 = 7.0;
/// The size of a tag's icon when none is given.
pub const ICON_SIZE: f32 = 14.0;
/// The text size of a tag in rem.
pub const FONT_REM: f32 = 0.84;

/// The tag (`UiTag`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Tag {
    label: String,
    tone: Option<Tone>,
    icon: Option<IconName>,
    icon_size: f32,
}

impl Tag {
    /// A neutral tag that says `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: None,
            icon: None,
            icon_size: ICON_SIZE,
        }
    }

    /// `tone`: acc, ok, info, warn or err; without one the tag is neutral. Muted is neutral too.
    pub fn tone(mut self, tone: impl Into<Option<Tone>>) -> Self {
        self.tone = tone.into();
        self
    }

    /// `icon`: the icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `iconSize`: the side of the icon in px.
    pub fn icon_size(mut self, size: f32) -> Self {
        self.icon_size = size;
        self
    }

    /// The fill and the text colour of the tag; in a list row every tag is one step above the row.
    fn paint(&self, c: &Colors, in_row: bool) -> (Color32, Color32) {
        let (fill, text) = match self.tone {
            Some(Tone::Ok) => (c.tint_ok, c.ok),
            Some(Tone::Warn) => (c.tint_warn, c.warn),
            Some(Tone::Err) => (c.tint_err, c.err),
            Some(Tone::Acc) => (c.tint_acc, c.accent),
            Some(Tone::Info) => (c.raise2, c.muted),
            Some(Tone::Muted) | None => (c.bg, c.muted),
        };
        (if in_row { c.raise2 } else { fill }, text)
    }

    /// Draws the tag and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let in_row = matches!(context::place(ui), Some(Place::Row | Place::RowOpen));
        let (fill, colour) = self.paint(&c, in_row);
        let font = tokens::semibold(ui, tokens::rem(FONT_REM));
        let galley = ui
            .painter()
            .layout_no_wrap(self.label.clone(), font, colour);
        let lead = self.icon.map_or(0.0, |_| self.icon_size + tokens::BTN_IG);
        let size = egui::vec2(lead + galley.size().x + 2.0 * PAD_X, HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        let label = self.label.clone();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
        if ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, tokens::R_TAG, fill);
            if c.high_contrast {
                ui.painter().rect_stroke(
                    rect,
                    tokens::R_TAG,
                    Stroke::new(1.0, c.line),
                    egui::StrokeKind::Inside,
                );
            }
            let mut x = rect.left() + PAD_X;
            if let Some(name) = self.icon {
                let square = egui::Rect::from_min_size(
                    egui::pos2(x, rect.center().y - self.icon_size / 2.0),
                    egui::Vec2::splat(self.icon_size),
                );
                Icon::new(name).color(colour).paint(ui, square);
                x += lead;
            }
            let top = rect.center().y - galley.size().y / 2.0;
            ui.painter().galley(egui::pos2(x, top), galley, colour);
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_NEUTRAL = "Neutral";
    DEMO_ACCENT = "Accent";
    DEMO_BUNDLE = "Bundle";
    DEMO_PREMIUM = "Premium";
    DEMO_FREE = "Free";
    DEMO_NOT_CHECKED = "Not checked";
    DEMO_FAILED = "Failed";
    DEMO_IN_ROW = "In a row";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        Tag::new(DEMO_NEUTRAL).show(ui);
        Tag::new(DEMO_ACCENT).tone(Tone::Acc).show(ui);
        Tag::new(DEMO_BUNDLE).icon(IconName::Box).show(ui);
        Tag::new(DEMO_PREMIUM)
            .tone(Tone::Ok)
            .icon(IconName::Star)
            .show(ui);
        Tag::new(DEMO_FREE).tone(Tone::Info).show(ui);
        Tag::new(DEMO_NOT_CHECKED).tone(Tone::Warn).show(ui);
        Tag::new(DEMO_FAILED).tone(Tone::Err).show(ui);
        context::in_place(ui, Place::Row, |ui| {
            Tag::new(DEMO_IN_ROW).tone(Tone::Ok).show(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn each_tone_has_its_fill_and_text_colour() {
        let c = Colors::of(theme::Display::default());
        let look = |tone: Option<Tone>, in_row| Tag::new("x").tone(tone).paint(&c, in_row);
        assert_eq!(look(None, false), (c.bg, c.muted));
        assert_eq!(look(Some(Tone::Muted), false), (c.bg, c.muted));
        assert_eq!(look(Some(Tone::Ok), false), (c.tint_ok, c.ok));
        assert_eq!(look(Some(Tone::Warn), false), (c.tint_warn, c.warn));
        assert_eq!(look(Some(Tone::Err), false), (c.tint_err, c.err));
        assert_eq!(look(Some(Tone::Acc), false), (c.tint_acc, c.accent));
        assert_eq!(look(Some(Tone::Info), false), (c.raise2, c.muted));
        assert_eq!(look(Some(Tone::Ok), true), (c.raise2, c.ok));
        assert_eq!(look(None, true), (c.raise2, c.muted));
    }

    #[test]
    fn the_tag_is_a_label_as_high_as_the_token_and_grows_by_its_icon() {
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Tag::new("Bundle").show(ui);
                Tag::new("Bundle").icon(IconName::Box).show(ui);
                Tag::new("Bundle")
                    .icon(IconName::Box)
                    .icon_size(18.0)
                    .show(ui);
            });
        });
        let mut rects = Vec::new();
        for node in h.get_all_by_role_and_label(egui::Role::Label, "Bundle") {
            rects.push(node.rect());
        }
        assert_eq!(rects.len(), 3);
        testing::assert_close(rects[0].height(), HEIGHT);
        assert!(rects[0].width() > 2.0 * PAD_X);
        testing::assert_close(
            rects[1].width(),
            rects[0].width() + ICON_SIZE + tokens::BTN_IG,
        );
        testing::assert_close(rects[2].width(), rects[0].width() + 18.0 + tokens::BTN_IG);
    }

    #[test]
    fn the_place_and_the_display_reach_the_paint() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Tag::new("Free").tone(Tone::Ok).show(ui);
        });
        assert!(testing::painted(&h, c.tint_ok));
        assert_eq!(testing::text_colour(&h, "Free"), Some(c.ok));
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::RowOpen, |ui| {
                Tag::new("Free").tone(Tone::Ok).show(ui);
            });
        });
        assert!(testing::painted(&h, c.raise2) && !testing::painted(&h, c.tint_ok));
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            Tag::new("Free").show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
