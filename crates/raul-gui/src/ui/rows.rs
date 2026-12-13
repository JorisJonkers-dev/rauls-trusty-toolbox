// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiRows.vue`: a list of rows without a group around it: the same square rows with dividers that a
//! group holds. `scroll`: a list that stops growing at 200 px (`tall`: 56 % of the window's height) and scrolls;
//! `spaced`: room above and below, for a list between two sentences; `divided`: a line and room above; `label`
//! names it for a screen reader. Where it sits (a panel, a download run) is a place its parent provides: the rows
//! are then boxes with a gap between them.

use super::context::{self, Area, Place};
use super::tokens;
use eframe::egui;

/// The height at which a scrolling list stops growing.
pub const SCROLL_H: f32 = 200.0;
/// The share of the window's height at which a tall scrolling list stops growing (`56vh`).
pub const TALL_SHARE: f32 = 0.56;
/// The room above and below a spaced list.
pub const SPACED: f32 = 10.0;

/// A list of rows (`UiRows`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Rows {
    scroll: bool,
    tall: bool,
    spaced: bool,
    divided: bool,
    label: Option<String>,
}

/// The gap between the rows of a list in `place` and `area`, in the order the demo's rules win.
pub fn gap(place: Option<Place>, area: Option<Area>) -> f32 {
    if area == Some(Area::Page) {
        return 0.0;
    }
    match place {
        Some(Place::Panel) => tokens::GAP_M,
        Some(Place::Run) => tokens::GAP_S,
        _ if area == Some(Area::Setup) => tokens::GAP_M,
        _ => 0.0,
    }
}

impl Rows {
    /// A list that grows with its rows.
    pub fn new() -> Self {
        Self::default()
    }

    /// `scroll`: the list stops growing at 200 px and scrolls.
    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    /// `tall`: a scrolling list stops growing at 56 % of the window's height instead.
    pub fn tall(mut self, tall: bool) -> Self {
        self.tall = tall;
        self
    }

    /// `spaced`: room above and below, for a list between two sentences.
    pub fn spaced(mut self, spaced: bool) -> Self {
        self.spaced = spaced;
        self
    }

    /// `divided`: a line and room above, for a list after another section in a card.
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// `label`: names the list for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The height at which the list starts to scroll, if it scrolls, in a window `window` high.
    fn max_height(&self, window: f32) -> Option<f32> {
        match (self.scroll, self.tall) {
            (false, _) => None,
            (true, false) => Some(SCROLL_H),
            (true, true) => Some(TALL_SHARE * window),
        }
    }

    /// Draws the list; the slot draws its rows.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let c = tokens::colors(ui);
        let gap = gap(context::place(ui), context::area(ui));
        let max_height = self.max_height(ui.ctx().content_rect().height());
        let mut builder = egui::UiBuilder::new();
        if let Some(label) = self.label {
            builder = builder
                .accessibility_role(egui::Role::List)
                .accessibility_label(label);
        }
        let (spaced, divided) = (self.spaced, self.divided);
        ui.scope_builder(builder, |ui| {
            let outer = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            if spaced {
                ui.add_space(SPACED);
            }
            if divided {
                ui.add_space(tokens::GAP_S);
                let (line, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(line, 0.0, c.line);
                ui.add_space(tokens::PAD_CARD);
            }
            ui.spacing_mut().item_spacing.y = gap;
            let inner = if let Some(max_height) = max_height {
                egui::ScrollArea::vertical()
                    .id_salt(ui.next_auto_id())
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .show(ui, slot)
                    .inner
            } else {
                slot(ui)
            };
            ui.spacing_mut().item_spacing.y = 0.0;
            if spaced {
                ui.add_space(SPACED);
            }
            ui.spacing_mut().item_spacing.y = outer;
            inner
        })
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Sample rows";
    DEMO_FIRST = "Wasteland Flora Overhaul";
    DEMO_SECOND = "Interior Lighting Overhaul";
    DEMO_THIRD = "Weapon Mods Expanded";
    DEMO_ROW = "Row";
    DEMO_BETWEEN = "A spaced, divided list that scrolls:";
    DEMO_PANEL = "In a panel the rows are boxes:";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::row::Row;
    Rows::new().label(DEMO_LABEL).show(ui, |ui| {
        for name in [DEMO_FIRST, DEMO_SECOND, DEMO_THIRD] {
            Row::new().name(name).show(ui);
        }
    });
    ui.label(DEMO_BETWEEN);
    Rows::new()
        .scroll(true)
        .spaced(true)
        .divided(true)
        .show(ui, |ui| {
            for n in 1..=12 {
                Row::new().name(format!("{DEMO_ROW} {n}")).show(ui);
            }
        });
    ui.label(DEMO_PANEL);
    context::in_place(ui, Place::Panel, |ui| {
        Rows::new().show(ui, |ui| {
            for name in [DEMO_FIRST, DEMO_SECOND] {
                Row::new().name(name).show(ui);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::row::Row;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn the_gap_follows_the_place_and_the_area() {
        assert_eq!(gap(None, None), 0.0);
        assert_eq!(gap(Some(Place::Grouped), None), 0.0);
        assert_eq!(gap(Some(Place::Panel), None), tokens::GAP_M);
        assert_eq!(gap(Some(Place::Run), None), tokens::GAP_S);
        assert_eq!(gap(None, Some(Area::Setup)), tokens::GAP_M);
        assert_eq!(gap(Some(Place::Run), Some(Area::Setup)), tokens::GAP_S);
        assert_eq!(gap(Some(Place::Panel), Some(Area::Page)), 0.0);
        assert_eq!(gap(Some(Place::Run), Some(Area::Page)), 0.0);
    }

    #[test]
    fn a_named_list_is_a_list_in_the_tree_and_an_unnamed_one_is_not() {
        let h = testing::harness(|ui| {
            Rows::new().label("Mods").show(ui, |ui| {
                Row::new().name("Flora").show(ui);
            });
            Rows::new().show(ui, |ui| {
                Row::new().name("Lights").show(ui);
            });
        });
        assert!(
            h.query_by_role_and_label(egui::Role::List, "Mods")
                .is_some()
        );
        assert_eq!(h.query_all_by_role(egui::Role::List).count(), 1);
        assert!(h.query_by_label("Lights").is_some());
    }

    #[test]
    fn the_rows_follow_each_other_without_a_gap_and_with_one_in_a_panel() {
        let mut tops = Vec::new();
        let mut h = testing::harness(|ui| {
            let mut seen = Vec::new();
            let inner = Rows::new().show(ui, |ui| {
                seen.push(Row::new().name("a").show(ui).response.rect);
                seen.push(Row::new().name("b").show(ui).response.rect);
                7
            });
            assert_eq!(inner.inner, 7, "the slot's value comes back");
            context::in_place(ui, Place::Panel, |ui| {
                Rows::new().show(ui, |ui| {
                    seen.push(Row::new().name("c").show(ui).response.rect);
                    seen.push(Row::new().name("d").show(ui).response.rect);
                });
            });
            tops = seen;
        });
        h.run_steps(2);
        drop(h);
        // A row is its grid line and the line under it.
        testing::assert_close(tops[1].top() - tops[0].bottom(), 1.0);
        testing::assert_close(tops[3].top() - tops[2].bottom(), 1.0 + tokens::GAP_M);
    }

    #[test]
    fn a_scrolling_list_stops_growing_and_a_tall_one_later() {
        let mut heights = Vec::new();
        let mut h = testing::harness(|ui| {
            let many = |ui: &mut egui::Ui| {
                for n in 0..40 {
                    Row::new().name(format!("Row {n}")).show(ui);
                }
            };
            let short = Rows::new().scroll(true).show(ui, many).response.rect;
            let tall = Rows::new()
                .scroll(true)
                .tall(true)
                .show(ui, many)
                .response
                .rect;
            let few = Rows::new()
                .scroll(true)
                .show(ui, |ui| {
                    Row::new().name("Only").show(ui);
                })
                .response
                .rect;
            heights = vec![short.height(), tall.height(), few.height()];
        });
        h.run_steps(2);
        drop(h);
        testing::assert_close(heights[0], SCROLL_H);
        testing::assert_close(heights[1], TALL_SHARE * testing::SIZE[1]);
        assert!(
            heights[2] < SCROLL_H / 2.0,
            "a short list is as high as its rows"
        );
        assert!(Rows::new().tall(true).max_height(600.0).is_none());
        assert_eq!(
            Rows::new().scroll(true).tall(true).max_height(1000.0),
            Some(560.0)
        );
    }

    #[test]
    fn spaced_and_divided_add_their_room_and_the_line() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut heights = Vec::new();
        let h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let empty = |_: &mut egui::Ui| {};
            let plain = Rows::new().show(ui, empty).response.rect.height();
            let spaced = Rows::new()
                .spaced(true)
                .show(ui, empty)
                .response
                .rect
                .height();
            let divided = Rows::new()
                .divided(true)
                .show(ui, empty)
                .response
                .rect
                .height();
            heights = vec![plain, spaced, divided];
        });
        assert!(testing::painted(&h, c.line));
        drop(h);
        testing::assert_close(heights[0], 0.0);
        testing::assert_close(heights[1], 2.0 * SPACED);
        testing::assert_close(heights[2], tokens::GAP_S + 1.0 + tokens::PAD_CARD);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
