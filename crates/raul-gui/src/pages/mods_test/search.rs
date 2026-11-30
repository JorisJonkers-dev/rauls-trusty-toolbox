// SPDX-License-Identifier: GPL-3.0-only
//! The Test tab's search bar: the shared [`crate::blocks::search_bar`] look, with the field named for assistive
//! technology (the shared one carries a hint only, and the tab's fields are found by their name).

use crate::icons::{self, Icon};
use crate::layout;
use crate::theme::Tokens;
use eframe::egui;

/// A toolbar row with a search field named `hint`, then what `after` draws; the sizes are the shared layout constants.
#[allow(clippy::cast_possible_truncation)]
pub fn bar<R>(
    ui: &mut egui::Ui,
    t: &Tokens,
    query: &mut String,
    hint: &str,
    min_width: f32,
    after: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let out = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(layout::BAR_GAP, layout::BAR_GAP);
            egui::Frame::new()
                .fill(t.raise.color())
                .corner_radius(layout::SEARCH_HEIGHT / 2.0)
                .inner_margin(egui::Margin::symmetric(layout::SEARCH_PADDING_X as i8, 0))
                .show(ui, |ui| {
                    ui.set_height(layout::SEARCH_HEIGHT);
                    ui.set_width(min_width - 2.0 * layout::SEARCH_PADDING_X);
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = layout::SEARCH_GAP;
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        icons::paint(ui.painter(), rect, Icon::Search, t.muted.color());
                        let width = ui.available_width();
                        ui.add_sized(
                            [width, 24.0],
                            egui::TextEdit::singleline(query)
                                .hint_text(hint)
                                .frame(egui::Frame::NONE)
                                .align(egui::Align2::LEFT_CENTER),
                        )
                        .accessible_name(hint);
                    });
                });
            after(ui)
        })
        .inner;
    ui.add_space((layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0));
    out
}
