// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiCatCard.vue`: the gallery's catalog card: icon and title, one description of two lines at most,
//! meta on the left and the action in a fixed slot. In a dialog the card is lifted off the dialog's own fill; the
//! action in its slot fills the slot ([`Place::Catcard`]).
//!
//! A card is as wide as the column of the grid it sits in ([`COLUMN`], provided by the catalog grid), or as the
//! room it gets outside a grid.

use super::context::{self, Place};
use super::icon::{self, Icon};
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};
use std::sync::Arc;

/// The key the catalog grid provides the width of its columns under (an `f32`).
pub const COLUMN: &str = "raul-ui-cat-grid-column";
/// The least height of a card.
pub const MIN_H: f32 = 150.0;
/// The padding left and right of a card.
pub const PAD_X: f32 = 16.0;
/// The gap between the parts of a card, and between its icon and its title.
pub const GAP: f32 = 10.0;
/// The width of the action slot.
pub const ACTION_W: f32 = 128.0;
/// The most lines of a description.
pub const DESC_LINES: usize = 2;
/// The line height of the text (`base.css`).
const LINE: f32 = 1.35;

/// A catalog card (`UiCatCard`).
#[derive(Debug, Clone)]
#[must_use]
pub struct CatCard {
    icon: IconName,
    title: String,
    desc: String,
    meta: String,
}

impl CatCard {
    /// A card with a title, a description and a meta line, and the box icon.
    pub fn new(title: impl Into<String>, desc: impl Into<String>, meta: impl Into<String>) -> Self {
        Self {
            icon: IconName::Box,
            title: title.into(),
            desc: desc.into(),
            meta: meta.into(),
        }
    }

    /// `icon`: the icon before the title.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Draws the card with its action in the default slot and returns the response of the card.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let lifted = context::place(ui) == Some(Place::Dialog);
        let width = context::inject::<f32>(ui, COLUMN).unwrap_or_else(|| ui.available_width());
        let inner = (width - 2.0 * PAD_X).max(0.0);
        let title = words(
            ui,
            &self.title,
            tokens::semibold(ui, tokens::rem(1.05)),
            c.text,
            egui::text::TextWrapping::wrap_at_width((inner - icon::SIZE - GAP).max(0.0)),
        );
        let desc = words(
            ui,
            &self.desc,
            tokens::regular(ui, tokens::rem(0.9)),
            c.muted,
            egui::text::TextWrapping {
                max_width: inner,
                max_rows: DESC_LINES,
                ..Default::default()
            },
        );
        let meta = words(
            ui,
            &self.meta,
            tokens::regular(ui, tokens::rem(0.85)),
            c.muted,
            egui::text::TextWrapping::truncate_at_width(
                (inner - tokens::GAP_L - ACTION_W).max(0.0),
            ),
        );
        let head = title.size().y.max(icon::SIZE);
        let natural = 2.0 * tokens::PAD_CARD + head + GAP + desc.size().y + GAP + tokens::H;
        let size = egui::vec2(width, natural.max(MIN_H));
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        let fill = if lifted { c.raise2 } else { c.raise };
        ui.painter().rect_filled(rect, tokens::R_BLOCK, fill);
        if c.high_contrast {
            ui.painter().rect_stroke(
                rect,
                tokens::R_BLOCK,
                Stroke::new(1.0, c.line),
                egui::StrokeKind::Inside,
            );
        }
        let left = rect.left() + PAD_X;
        let top = rect.top() + tokens::PAD_CARD;
        let square = egui::Rect::from_min_size(
            egui::pos2(left, top + (head - icon::SIZE) / 2.0),
            egui::Vec2::splat(icon::SIZE),
        );
        Icon::new(self.icon).color(c.muted).paint(ui, square);
        let title_at = egui::pos2(left + icon::SIZE + GAP, top + (head - title.size().y) / 2.0);
        put(ui, response.id.with("title"), title_at, title);
        let desc_at = egui::pos2(left, top + head + GAP);
        put(ui, response.id.with("desc"), desc_at, desc).on_hover_text(self.desc.as_str());
        // The foot stays at the bottom of the card, however short the description is.
        let foot = egui::Rect::from_min_max(
            egui::pos2(left, rect.bottom() - tokens::PAD_CARD - tokens::H),
            egui::pos2(rect.right() - PAD_X, rect.bottom() - tokens::PAD_CARD),
        );
        let meta_at = egui::pos2(left, foot.center().y - meta.size().y / 2.0);
        put(ui, response.id.with("meta"), meta_at, meta);
        let action = egui::Rect::from_min_max(
            egui::pos2((foot.right() - ACTION_W).max(foot.left()), foot.top()),
            foot.max,
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(action)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        context::in_place(&mut child, Place::Catcard, slot);
        response
    }
}

/// Lays `text` out in the app's line height.
fn words(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    wrap: egui::text::TextWrapping,
) -> Arc<egui::Galley> {
    let mut format = egui::TextFormat::simple(font, colour);
    format.line_height = Some(format.font_id.size * LINE);
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap = wrap;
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
    DEMO_BEAUTIFUL = "Beautiful";
    DEMO_BEAUTIFUL_DESC = "Tale of Two Wastelands with textures, light and weather turned up.";
    DEMO_BEAUTIFUL_META = "328 mods \u{b7} 96 GB";
    DEMO_LEAN = "Lean";
    DEMO_LEAN_DESC = "Fixes and performance only.";
    DEMO_LEAN_META = "42 mods \u{b7} 4 GB";
    DEMO_ADDED = "Added";
});

/// The width of a card in the gallery.
const DEMO_WIDTH: f32 = 340.0;

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    ui.horizontal_wrapped(|ui| {
        context::provide(ui, COLUMN, DEMO_WIDTH, |ui| {
            CatCard::new(DEMO_BEAUTIFUL, DEMO_BEAUTIFUL_DESC, DEMO_BEAUTIFUL_META)
                .icon(IconName::Mods)
                .show(ui, |ui| {
                    Button::new()
                        .kind(Kind::Ghost)
                        .sm(true)
                        .label(DEMO_ADDED)
                        .dis(true)
                        .show(ui);
                });
            context::in_place(ui, Place::Dialog, |ui| {
                CatCard::new(DEMO_LEAN, DEMO_LEAN_DESC, DEMO_LEAN_META)
                    .icon(IconName::Bolt)
                    .show(ui, |ui| {
                        Button::new().verb(Verb::Add).sm(true).show(ui);
                    });
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::{Button, Verb};
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::Queryable;

    fn card(ui: &mut egui::Ui) -> egui::Response {
        CatCard::new("Lean", "Fixes and performance only.", "42 mods")
            .icon(IconName::Bolt)
            .show(ui, |ui| {
                Button::new().verb(Verb::Add).sm(true).show(ui);
            })
    }

    fn block(h: &egui_kittest::Harness<'_>, fill: Color32) -> Option<egui::Rect> {
        testing::rects(h)
            .into_iter()
            .find(|r| {
                r.fill == fill && r.corner_radius == egui::CornerRadius::from(tokens::R_BLOCK)
            })
            .map(|r| r.rect)
    }

    #[test]
    fn the_card_names_its_texts_and_keeps_its_least_height() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(400.0, 300.0), |ui| {
                card(ui);
            });
        });
        let card = block(&h, c.raise).expect("the card");
        testing::assert_close(card.width(), 400.0);
        testing::assert_close(card.height(), MIN_H);
        let title = testing::node(&h, egui::Role::Label, "Lean").rect();
        let desc = testing::node(&h, egui::Role::Label, "Fixes and performance only.").rect();
        let meta = testing::node(&h, egui::Role::Label, "42 mods").rect();
        testing::assert_close(title.left() - card.left(), PAD_X + icon::SIZE + GAP);
        testing::assert_close(desc.left() - card.left(), PAD_X);
        testing::assert_close(meta.left() - card.left(), PAD_X);
        assert!(title.top() >= card.top() + tokens::PAD_CARD - 0.1);
        assert!(desc.top() > title.bottom() && meta.top() > desc.bottom());
        assert_eq!(testing::text_colour(&h, "Lean"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "42 mods"), Some(c.muted));
        assert_eq!(
            testing::text_colour(&h, "Fixes and performance only."),
            Some(c.muted)
        );
    }

    #[test]
    fn the_action_fills_its_slot_at_the_foot_and_a_press_reaches_the_page() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness_state(0_u32, |ui, presses| {
            ui.allocate_ui(egui::vec2(400.0, 300.0), |ui| {
                CatCard::new("Lean", "Fixes", "42 mods").show(ui, |ui| {
                    assert_eq!(context::place(ui), Some(Place::Catcard));
                    if Button::new().verb(Verb::Add).sm(true).show(ui).clicked() {
                        *presses += 1;
                    }
                });
            });
        });
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_BLOCK)
            })
            .expect("the card")
            .rect;
        let add = testing::node(&h, egui::Role::Button, "Add");
        let at = add.rect();
        testing::assert_close(at.width(), ACTION_W);
        testing::assert_close(at.height(), tokens::BTN_HS);
        testing::assert_close(card.right() - at.right(), PAD_X);
        testing::assert_close(
            at.center().y,
            card.bottom() - tokens::PAD_CARD - tokens::H / 2.0,
        );
        let meta = testing::node(&h, egui::Role::Label, "42 mods").rect();
        testing::assert_close(meta.center().y, at.center().y);
        add.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn a_long_description_stops_after_two_lines_and_a_long_meta_is_cut_off() {
        let long = "A starting setup with its mods and its load order. ".repeat(12);
        let meta = "328 mods and a great many gigabytes ".repeat(6);
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(320.0, 400.0), |ui| {
                CatCard::new("Beautiful", long.clone(), meta.clone()).show(ui, |_| {});
            });
        });
        let card = block(&h, c.raise).expect("the card");
        let desc = testing::node(&h, egui::Role::Label, &long).rect();
        let line = tokens::rem(0.9) * LINE;
        assert!(
            desc.height() > 1.5 * line && desc.height() < 2.5 * line,
            "{desc:?}"
        );
        assert!(desc.right() <= card.right() - PAD_X + 0.5);
        testing::assert_close(card.height(), MIN_H);
        let meta = testing::node(&h, egui::Role::Label, &meta).rect();
        assert!(
            meta.right() <= card.right() - PAD_X - ACTION_W - tokens::GAP_L + 0.5,
            "{meta:?}"
        );
    }

    #[test]
    fn in_a_grid_the_card_is_as_wide_as_a_column_and_in_a_dialog_it_is_lifted() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            context::provide(ui, COLUMN, 310.0_f32, |ui| {
                context::in_place(ui, Place::Dialog, |ui| {
                    card(ui);
                });
            });
        });
        assert!(block(&h, c.raise).is_none());
        let card = block(&h, c.raise2).expect("the lifted card");
        testing::assert_close(card.width(), 310.0);
    }

    #[test]
    fn high_contrast_adds_a_border_and_the_demo_draws() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            card(ui);
        });
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| {
            r.stroke.color == line && r.corner_radius == egui::CornerRadius::from(tokens::R_BLOCK)
        }));
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_LEAN).is_some());
    }
}
