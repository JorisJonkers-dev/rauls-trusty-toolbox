// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSearch.vue`: the search field (compact: icon and placeholder, no visible label). The model holds
//! the text; `k` is the id a page can ask to focus.
//!
//! The demo sizes the field with flex rules; here it takes its width from the room that is left: 240 px on its
//! own, the whole width when `wide`, what is left up to 360 px when `grow` or in a filter bar.

use super::context::{self, Place};
use super::icon::Icon;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, CornerRadius, Stroke};

/// The least width of the field.
pub const MIN_WIDTH: f32 = 240.0;
/// The most a growing field takes.
pub const MAX_GROW: f32 = 360.0;
/// The least width of the field in a filter bar.
pub const FBAR_MIN: f32 = 160.0;
/// The side of the search icon.
pub const ICON_SIZE: f32 = 16.0;
/// The line under the field in the list tools of a page bar.
pub const PBAR_LINE: f32 = 2.0;

crate::texts!(TEXTS {
    PLACEHOLDER = "Search";
});

/// The search field (`UiSearch`).
#[derive(Debug)]
#[must_use]
pub struct Search<'a> {
    q: &'a mut String,
    label: String,
    ph: String,
    k: Option<egui::Id>,
    wide: bool,
    grow: bool,
}

impl<'a> Search<'a> {
    /// A search field over `q`, named `label` for a screen reader.
    pub fn new(q: &'a mut String, label: impl Into<String>) -> Self {
        Self {
            q,
            label: label.into(),
            ph: PLACEHOLDER.to_owned(),
            k: None,
            wide: false,
            grow: false,
        }
    }

    /// `ph`: the placeholder; "Search" without one.
    pub fn ph(mut self, ph: impl Into<String>) -> Self {
        self.ph = ph.into();
        self
    }

    /// `k`: the id of the input, which a page can ask to focus.
    pub fn k(mut self, k: egui::Id) -> Self {
        self.k = Some(k);
        self
    }

    /// `wide`: the field takes the whole width of its parent, with room under it (the palette).
    pub fn wide(mut self, wide: bool) -> Self {
        self.wide = wide;
        self
    }

    /// `grow`: the field takes the room that is left, to 360 px (a list header).
    pub fn grow(mut self, grow: bool) -> Self {
        self.grow = grow;
        self
    }

    /// The width of the field in `available` room at `place`.
    fn width(&self, place: Option<Place>, available: f32) -> f32 {
        if self.wide {
            return available.max(MIN_WIDTH);
        }
        match place {
            Some(Place::Fbar) => available.clamp(FBAR_MIN, MAX_GROW),
            Some(Place::FbarCompact) => available.clamp(0.0, MAX_GROW),
            _ if self.grow => available.clamp(MIN_WIDTH, MAX_GROW),
            _ => MIN_WIDTH,
        }
    }

    /// Draws the field and returns the response of its input: `changed()` when the text moved.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let place = context::place(ui);
        let in_pbar = place == Some(Place::Pbar);
        let id = self.k.unwrap_or_else(|| ui.next_auto_id().with("search"));
        let size = egui::vec2(self.width(place, ui.available_width()), tokens::H);
        let (_, rect) = ui.allocate_space(size);
        let focused = ui.memory(|m| m.has_focus(id));
        let hovered = ui.is_enabled() && ui.rect_contains_pointer(rect);
        if ui.is_rect_visible(rect) {
            let radius = if in_pbar {
                CornerRadius {
                    nw: tokens::R_ROW as u8,
                    ne: tokens::R_ROW as u8,
                    sw: 0,
                    se: 0,
                }
            } else {
                CornerRadius::from(tokens::R_PILL)
            };
            let painter = ui.painter();
            painter.rect_filled(rect, radius, c.raise2);
            if focused {
                // The frame shows the focus.
                painter.rect_stroke(
                    rect,
                    radius,
                    Stroke::new(1.0, c.accent),
                    egui::StrokeKind::Inside,
                );
            }
            if in_pbar {
                let line = egui::Rect::from_min_max(
                    egui::pos2(rect.left(), rect.bottom() - PBAR_LINE),
                    rect.max,
                );
                let colour = if focused { c.accent } else { c.underline };
                painter.rect_filled(line, 0.0, colour);
            }
        }
        let inner = rect.shrink2(egui::vec2(tokens::PAD_CARD + 1.0, 1.0));
        let square = egui::Rect::from_center_size(
            egui::pos2(inner.left() + ICON_SIZE / 2.0, inner.center().y),
            egui::Vec2::splat(ICON_SIZE),
        );
        let colour = if hovered || focused { c.text } else { c.muted };
        Icon::new(IconName::Search).color(colour).paint(ui, square);
        let room = egui::Rect::from_min_max(
            egui::pos2(square.right() + tokens::GAP_M, inner.top()),
            inner.max,
        );
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(layout));
        child.visuals_mut().weak_text_color = Some(c.muted);
        let font = tokens::regular(&child, tokens::FS);
        let edit = egui::TextEdit::singleline(self.q)
            .id(id)
            .hint_text(self.ph)
            .font(font)
            .text_color(c.text)
            .margin(egui::Margin::ZERO)
            .desired_width(room.width());
        let response = child.add(crate::widgets::centred_edit(edit, room.height()));
        let label = self.label;
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_role(egui::accesskit::Role::SearchInput);
            node.set_label(label);
        });
        // A click on the icon or the rim of the field goes to the input, as on the demo's label.
        let pressed = ui.input(|i| i.pointer.primary_clicked());
        if hovered && pressed && !response.hovered() {
            response.request_focus();
        }
        if self.wide {
            ui.add_space(tokens::GAP_M);
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Search the mods";
    DEMO_GROW = "Search the list";
    DEMO_WIDE = "Search everything";
    DEMO_WIDE_PH = "Type a page or an action";
    DEMO_PBAR = "Search the page";
    DEMO_FBAR = "Search the filters";
    DEMO_COMPACT = "Search the compact filters";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("search-demo");
    super::state::with(ui, id, <[String; 6]>::default, |ui, q| {
        let [plain, grow, wide, pbar, fbar, compact] = q;
        ui.set_max_width(520.0);
        ui.spacing_mut().item_spacing.y = tokens::GAP_M;
        Search::new(plain, DEMO_LABEL).show(ui);
        Search::new(grow, DEMO_GROW).grow(true).show(ui);
        Search::new(wide, DEMO_WIDE)
            .ph(DEMO_WIDE_PH)
            .wide(true)
            .show(ui);
        context::in_place(ui, Place::Pbar, |ui| {
            Search::new(pbar, DEMO_PBAR).show(ui);
        });
        context::in_place(ui, Place::Fbar, |ui| {
            Search::new(fbar, DEMO_FBAR).show(ui);
        });
        context::in_place(ui, Place::FbarCompact, |ui| {
            Search::new(compact, DEMO_COMPACT).show(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    const ROLE: egui::Role = egui::Role::SearchInput;

    #[test]
    fn the_width_follows_the_props_and_the_place() {
        let mut q = String::new();
        let plain = Search::new(&mut q, "x");
        assert_eq!(plain.width(None, 900.0), MIN_WIDTH);
        assert_eq!(plain.width(Some(Place::Pbar), 900.0), MIN_WIDTH);
        assert_eq!(plain.width(Some(Place::Fbar), 900.0), MAX_GROW);
        assert_eq!(plain.width(Some(Place::Fbar), 300.0), 300.0);
        assert_eq!(plain.width(Some(Place::Fbar), 20.0), FBAR_MIN);
        assert_eq!(plain.width(Some(Place::FbarCompact), 20.0), 20.0);
        assert_eq!(plain.width(Some(Place::FbarCompact), 900.0), MAX_GROW);
        let grow = Search::new(&mut q, "x").grow(true);
        assert_eq!(grow.width(None, 900.0), MAX_GROW);
        assert_eq!(grow.width(None, 300.0), 300.0);
        assert_eq!(grow.width(None, 100.0), MIN_WIDTH);
        let wide = Search::new(&mut q, "x").wide(true);
        assert_eq!(wide.width(None, 900.0), 900.0);
    }

    #[test]
    fn the_field_is_a_named_search_input_with_a_placeholder_that_takes_text() {
        let mut h = testing::harness_state((String::new(), 0_u32), |ui, (q, changes)| {
            if Search::new(q, "Search the mods").show(ui).changed() {
                *changes += 1;
            }
        });
        let node = h.get_by_role_and_label(ROLE, "Search the mods");
        let placeholder = node
            .accesskit_node()
            .data()
            .placeholder()
            .map(str::to_owned);
        assert_eq!(placeholder.as_deref(), Some("Search"));
        node.focus();
        h.run_steps(2);
        h.get_by_role_and_label(ROLE, "Search the mods")
            .type_text("armor");
        h.run_steps(2);
        assert_eq!(*h.state(), ("armor".to_owned(), 1));
        let node = h.get_by_role_and_label(ROLE, "Search the mods");
        assert_eq!(node.value().as_deref(), Some("armor"));
    }

    #[test]
    fn the_pill_has_the_token_height_and_the_frame_shows_the_focus() {
        let c = tokens::Colors::of(theme::Display::default());
        let key = egui::Id::unique("find");
        let mut h = testing::harness_state(String::new(), move |ui, q| {
            Search::new(q, "Find").ph("Find a mod").k(key).show(ui);
        });
        let pill = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .unwrap();
        testing::assert_close(pill.rect.width(), MIN_WIDTH);
        testing::assert_close(pill.rect.height(), tokens::H);
        assert!(
            !testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == c.accent)
        );
        h.get_by_role_and_label(ROLE, "Find").focus();
        h.run_steps(2);
        assert!(h.get_by_role_and_label(ROLE, "Find").is_focused());
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == c.accent)
        );
    }

    #[test]
    fn a_wide_field_fills_its_parent_and_a_page_bar_draws_the_line_under_it() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness_state(String::new(), |ui, q| {
            ui.set_max_width(500.0);
            Search::new(q, "Wide").wide(true).show(ui);
        });
        let pill = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .unwrap();
        testing::assert_close(pill.rect.width(), 500.0);
        h.run_steps(1);
        let mut h = testing::harness_state(String::new(), |ui, q| {
            context::in_place(ui, Place::Pbar, |ui| {
                Search::new(q, "Page").show(ui);
            });
        });
        let line = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.underline)
            .unwrap();
        testing::assert_close(line.rect.height(), PBAR_LINE);
        testing::assert_close(line.rect.width(), MIN_WIDTH);
        h.get_by_role_and_label(ROLE, "Page").focus();
        h.run_steps(2);
        assert!(!testing::painted(&h, c.underline));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
