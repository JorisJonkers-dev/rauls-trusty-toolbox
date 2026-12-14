// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiDetail.vue`: the detail under an open row (the `detail` slot of the row): an optional muted
//! title, label and value pairs, then the row's actions (the `acts` slot) on the right, at the bottom.
//!
//! The demo's detail fades and rises in when the row opens; here it is simply there. The actions are laid out
//! from the right, so what the slot draws first sits rightmost; their width is known once they are drawn, so
//! the pairs give them room from the second frame on.

use super::kv::{Kv, KvItem};
use super::state;
use super::tokens;
use eframe::egui;

/// The room left of the detail: it starts under the name of its row.
pub const PAD_LEFT: f32 = 80.0;
/// The room right of the detail.
pub const PAD_RIGHT: f32 = 16.0;
/// The room over the detail.
pub const PAD_TOP: f32 = 2.0;
/// The room over and under the title.
pub const TITLE_GAP: f32 = 4.0;

/// A slot of the detail.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The detail of an open row (`UiDetail`).
#[must_use]
pub struct Detail<'a> {
    items: Vec<KvItem>,
    title: Option<String>,
    acts: Option<Slot<'a>>,
}

impl<'a> Detail<'a> {
    /// A detail with the pairs `items`.
    pub fn new(items: impl Into<Vec<KvItem>>) -> Self {
        Self {
            items: items.into(),
            title: None,
            acts: None,
        }
    }

    /// `title`: a muted line over the pairs.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The `acts` slot: the row's actions.
    pub fn acts(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.acts = Some(Box::new(slot));
        self
    }

    /// Draws the detail and returns the response of its room.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let spacing = ui.ctx().global_style().spacing.item_spacing;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(PAD_TOP);
            let left = ui.cursor().left() + PAD_LEFT;
            let right = (ui.cursor().left() + ui.available_width() - PAD_RIGHT).max(left);
            if let Some(title) = self.title.filter(|t| !t.is_empty()) {
                ui.add_space(TITLE_GAP);
                let galley = super::row::one_line(
                    ui,
                    &[(
                        title.as_str(),
                        super::row::text_format(tokens::regular(ui, tokens::FS), c.muted),
                    )],
                    right - left,
                );
                let (line, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), galley.size().y),
                    egui::Sense::hover(),
                );
                let at = egui::pos2(left, line.top());
                super::row::text_node(
                    ui,
                    egui::Rect::from_min_size(at, galley.size()),
                    ui.scope_id().with("title"),
                    &title,
                );
                ui.painter().galley(at, galley, c.muted);
                ui.add_space(TITLE_GAP + tokens::GAP_L);
            }
            let top = ui.cursor().top();
            let key = ui.scope_id().with("acts");
            let was = state::get::<f32>(ui.ctx(), key).unwrap_or(0.0);
            let taken = if self.acts.is_some() {
                was + tokens::GAP_L
            } else {
                0.0
            };
            let room = egui::Rect::from_min_max(
                egui::pos2(left, top),
                egui::pos2((right - taken).max(left), top),
            );
            let mut pairs = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("pairs")
                    .max_rect(room)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            pairs.spacing_mut().item_spacing = spacing;
            Kv::new(self.items).narrow(true).show(&mut pairs);
            let mut bottom = pairs.min_rect().bottom();
            if let Some(slot) = self.acts {
                let room = egui::Rect::from_min_max(
                    egui::pos2(left, top),
                    egui::pos2(right, bottom.max(top + tokens::BTN_HS)),
                );
                let mut acts = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("acts")
                        .max_rect(room)
                        .layout(egui::Layout::right_to_left(egui::Align::Max)),
                );
                acts.spacing_mut().item_spacing = egui::vec2(tokens::GAP_M, tokens::GAP_M);
                slot(&mut acts);
                let drawn = acts.min_rect();
                bottom = bottom.max(drawn.bottom());
                if (drawn.width() - was).abs() > 0.5 {
                    state::set(ui.ctx(), key, drawn.width());
                    ui.ctx().request_repaint();
                }
            }
            let whole = egui::Rect::from_min_max(
                egui::pos2(left - PAD_LEFT, top),
                egui::pos2(right + PAD_RIGHT, bottom),
            );
            ui.allocate_rect(whole, egui::Sense::hover());
            ui.add_space(tokens::GAP_M);
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "What is new";
    DEMO_FIX = "Fix";
    DEMO_FIX_VALUE = "The reticle sits on the stock sights";
    DEMO_VERSION = "Version";
    DEMO_VERSION_VALUE = "0.5.0";
    DEMO_SOURCE = "Source";
    DEMO_SOURCE_VALUE = "Nexus Mods";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    Detail::new([
        KvItem::new(DEMO_VERSION, DEMO_VERSION_VALUE),
        KvItem::new(DEMO_SOURCE, DEMO_SOURCE_VALUE),
    ])
    .show(ui);
    Detail::new([
        KvItem::new(DEMO_FIX, DEMO_FIX_VALUE),
        KvItem::new(DEMO_VERSION, DEMO_VERSION_VALUE),
    ])
    .title(DEMO_TITLE)
    .acts(|ui| {
        Button::new()
            .verb(Verb::Delete)
            .kind(Kind::Ghost)
            .sm(true)
            .show(ui);
        Button::new().verb(Verb::Update).sm(true).show(ui);
    })
    .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::kv;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn the_pairs_start_under_the_name_with_narrow_labels() {
        let mut taken = 0.0;
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let top = ui.cursor().top();
            Detail::new([KvItem::new("Version", "24")]).show(ui);
            taken = ui.cursor().top() - top;
        });
        h.run_steps(2);
        let label = h.get_by_label("Version").rect();
        let value = h.get_by_label("24").rect();
        testing::assert_close(label.left(), 8.0 + PAD_LEFT);
        testing::assert_close(label.top(), 8.0 + PAD_TOP);
        testing::assert_close(
            value.left() - label.left(),
            kv::LABEL_W_NARROW + kv::COL_GAP,
        );
        drop(h);
        testing::assert_close(taken, PAD_TOP + label.height() + tokens::GAP_M);
    }

    #[test]
    fn the_title_is_muted_over_the_pairs_and_the_actions_sit_at_the_right() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            Detail::new([KvItem::new("Version", "24"), KvItem::new("Size", "1.2 GB")])
                .title("What is new")
                .acts(|ui| {
                    if Button::new().label("Update").sm(true).show(ui).clicked() {
                        *clicks += 1;
                    }
                })
                .show(ui);
            Detail::new([KvItem::new("Other", "x")]).title("").show(ui);
        });
        h.run_steps(3);
        let title = h
            .get_by_role_and_label(egui::Role::Label, "What is new")
            .rect();
        assert!(title.bottom() <= h.get_by_label("Version").rect().top());
        testing::assert_close(title.left(), 8.0 + PAD_LEFT);
        assert_eq!(testing::text_colour(&h, "What is new"), Some(c.muted));
        let button = h.get_by_role_and_label(egui::Role::Button, "Update");
        testing::assert_close(button.rect().right(), testing::SIZE[0] - 8.0 - PAD_RIGHT);
        testing::assert_close(
            button.rect().bottom(),
            h.get_by_label("Size").rect().bottom(),
        );
        button.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
