// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiCatGrid.vue`: the catalog's grid of cards ([`CatCard`](super::cat_card::CatCard) inside), as the
//! catalog dialog lays them out: as many columns of at least 300 px as fit, all the same width.
//!
//! The cards of the slot follow each other and wrap; the grid tells them how wide a column is
//! ([`cat_card::COLUMN`]). A column is a whole number of points wide, so a row never wraps a card too early.

use super::cat_card;
use super::context;
use eframe::egui;

/// The least width of a column.
pub const MIN_COLUMN: f32 = 300.0;
/// The gap between the cards, across and down.
pub const GAP: f32 = 16.0;

/// How many columns fit in `width` and how wide each is (`repeat(auto-fill, minmax(300px, 1fr))`).
pub fn columns(width: f32) -> (usize, f32) {
    let count = (((width + GAP) / (MIN_COLUMN + GAP)).floor() as usize).max(1);
    let column = ((width - GAP * (count - 1) as f32) / count as f32).floor();
    (count, column.max(0.0))
}

/// The catalog's grid of cards (`UiCatGrid`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct CatGrid;

impl CatGrid {
    /// The grid.
    pub fn new() -> Self {
        Self
    }

    /// Draws the cards of the default slot in the grid and returns the response of the grid.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let width = ui.available_width();
        let (_, column) = columns(width);
        let layout = egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true);
        ui.allocate_ui_with_layout(egui::vec2(width, 0.0), layout, |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::splat(GAP);
            context::provide(ui, cat_card::COLUMN, column, slot);
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_BEAUTIFUL = "Beautiful";
    DEMO_BEAUTIFUL_DESC = "Tale of Two Wastelands with textures, light and weather turned up.";
    DEMO_BEAUTIFUL_META = "328 mods \u{b7} 96 GB";
    DEMO_LEAN = "Lean";
    DEMO_LEAN_DESC = "Fixes and performance only.";
    DEMO_LEAN_META = "42 mods \u{b7} 4 GB";
    DEMO_VIVA = "Viva";
    DEMO_VIVA_DESC = "New Vegas only, the full look.";
    DEMO_VIVA_META = "210 mods \u{b7} 60 GB";
    DEMO_ADDED = "Added";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    use super::cat_card::CatCard;
    use super::types::IconName;
    CatGrid::new().show(ui, |ui| {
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
        CatCard::new(DEMO_LEAN, DEMO_LEAN_DESC, DEMO_LEAN_META)
            .icon(IconName::Bolt)
            .show(ui, |ui| {
                Button::new().verb(Verb::Add).sm(true).show(ui);
            });
        CatCard::new(DEMO_VIVA, DEMO_VIVA_DESC, DEMO_VIVA_META)
            .icon(IconName::Lod)
            .show(ui, |ui| {
                Button::new().verb(Verb::Add).sm(true).show(ui);
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::cat_card::CatCard;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn as_many_columns_of_the_least_width_as_fit() {
        assert_eq!(columns(300.0), (1, 300.0));
        assert_eq!(columns(615.0), (1, 615.0));
        assert_eq!(columns(616.0), (2, 300.0));
        assert_eq!(columns(800.0), (2, 392.0));
        assert_eq!(columns(948.0), (3, 305.0));
        assert_eq!(columns(200.0), (1, 200.0), "one column, however narrow");
        assert_eq!(columns(0.0), (1, 0.0));
        for width in [300.0, 640.0, 801.5, 1280.0] {
            let (count, column) = columns(width);
            let used = column * count as f32 + GAP * (count - 1) as f32;
            assert!(used <= width && width - used < count as f32, "{width}");
        }
    }

    /// Where the cards named `names` are: the left, top and bottom of each, from its title and its meta.
    fn cards(h: &egui_kittest::Harness<'_>, names: &[&'static str]) -> Vec<(f32, f32, f32)> {
        names
            .iter()
            .map(|name| {
                let title = testing::node(h, egui::Role::Label, name).rect();
                (title.left(), title.top(), title.bottom())
            })
            .collect()
    }

    #[test]
    fn the_cards_fill_the_rows_and_wrap() {
        let mut width = 0.0;
        let h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(700.0, 500.0), |ui| {
                let grid = CatGrid::new().show(ui, |ui| {
                    for name in ["One", "Two", "Three"] {
                        CatCard::new(name, "A starting setup.", "40 mods").show(ui, |_| {});
                    }
                });
                width = grid.rect.width();
            });
            ui.label("Under");
        });
        let at = cards(&h, &["One", "Two", "Three"]);
        let (count, column) = columns(700.0);
        assert_eq!(count, 2);
        testing::assert_close(at[0].1, at[1].1);
        testing::assert_close(at[1].0 - at[0].0, column + GAP);
        testing::assert_close(at[2].0, at[0].0);
        testing::assert_close(at[2].1 - at[0].1, cat_card::MIN_H + GAP);
        let under = h.get_by_label("Under").rect();
        assert!(
            under.top() > at[2].2,
            "the grid takes the room of both rows"
        );
        drop(h);
        assert!(width > 2.0 * column && width <= 700.0, "{width}");
    }

    #[test]
    fn a_narrow_grid_has_one_column_and_the_demo_draws() {
        let h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(320.0, 500.0), |ui| {
                CatGrid::new().show(ui, |ui| {
                    assert_eq!(context::inject::<f32>(ui, cat_card::COLUMN), Some(320.0));
                    for name in ["One", "Two"] {
                        CatCard::new(name, "A starting setup.", "40 mods").show(ui, |_| {});
                    }
                });
            });
        });
        let at = cards(&h, &["One", "Two"]);
        testing::assert_close(at[1].0, at[0].0);
        testing::assert_close(at[1].1 - at[0].1, cat_card::MIN_H + GAP);
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_VIVA).is_some());
    }
}
