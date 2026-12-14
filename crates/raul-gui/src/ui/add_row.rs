// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiAddRow.vue`: the quiet add row at the end of a list (New group, Install a collection): a
//! full-width dashed button with a plus and a label.
//!
//! Not ported: `act`, `arg` (hooks of the demo's legacy script; a page reads `clicked()` from the response). The
//! dashes run along a square outline: egui does not dash a rounded corner.

use super::icon::Icon;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Stroke};

/// The least height of the row.
pub const MIN_H: f32 = 40.0;
/// The side of the icon.
pub const ICON: f32 = 16.0;
/// The length of a dash of the outline, and of the gap after it.
const DASH: f32 = 3.0;

/// `pop`: what the button opens (`aria-haspopup`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pop {
    /// A dialog.
    Dialog,
}

/// The add row (`UiAddRow`).
#[derive(Debug, Clone)]
#[must_use]
pub struct AddRow {
    label: String,
    icon: IconName,
    k: Option<egui::Id>,
    pop: Option<Pop>,
}

impl AddRow {
    /// An add row that says `label`, with a plus.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: IconName::Plus,
            k: None,
            pop: None,
        }
    }

    /// `icon`: the icon before the label (a plus).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// `k`: the id of the button, which a page can ask to focus.
    pub fn k(mut self, id: egui::Id) -> Self {
        self.k = Some(id);
        self
    }

    /// `pop`: the button opens a dialog.
    pub fn pop(mut self, pop: Pop) -> Self {
        self.pop = Some(pop);
        self
    }

    /// Draws the row and returns its response: `clicked()` is the demo's `@click`.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let size = egui::vec2(ui.available_width(), MIN_H);
        let (rect, response) = if let Some(id) = self.k {
            let (_, rect) = ui.allocate_space(size);
            (rect, ui.interact(rect, id, egui::Sense::click()))
        } else {
            ui.allocate_exact_size(size, egui::Sense::click())
        };
        ui.add_space(tokens::PAD_CARD);
        let label = self.label.clone();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
        if self.pop.is_some() {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_has_popup(egui::accesskit::HasPopup::Dialog);
            });
        }
        if ui.is_rect_visible(rect) {
            let hovered = response.hovered();
            let (text, line) = if hovered {
                (c.text, c.muted)
            } else {
                (c.muted, c.line)
            };
            let edge = rect.shrink(0.5);
            let outline = [
                edge.left_top(),
                edge.right_top(),
                edge.right_bottom(),
                edge.left_bottom(),
                edge.left_top(),
            ];
            ui.painter().extend(egui::Shape::dashed_line(
                &outline,
                Stroke::new(1.0, line),
                DASH,
                DASH,
            ));
            if response.has_focus() {
                super::row::focus_ring(ui, rect);
            }
            let galley =
                ui.painter()
                    .layout_no_wrap(self.label, tokens::regular(ui, tokens::FS), text);
            let width = ICON + tokens::GAP_M + galley.size().x;
            let left = rect.center().x - width / 2.0;
            let square = egui::Rect::from_min_size(
                egui::pos2(left, rect.center().y - ICON / 2.0),
                egui::Vec2::splat(ICON),
            );
            Icon::new(self.icon).color(text).paint(ui, square);
            let at = egui::pos2(
                left + ICON + tokens::GAP_M,
                rect.center().y - galley.size().y / 2.0,
            );
            ui.painter().galley(at, galley, text);
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

crate::texts!(DEMO {
    DEMO_NEW_GROUP = "New group";
    DEMO_COLLECTION = "Install a collection";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    AddRow::new(DEMO_NEW_GROUP).show(ui);
    AddRow::new(DEMO_COLLECTION)
        .icon(IconName::Dl)
        .pop(Pop::Dialog)
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn a_click_reaches_the_page_and_the_row_is_as_wide_as_its_room() {
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let top = ui.cursor().top();
            if AddRow::new("New group").show(ui).clicked() {
                *clicks += 1;
            }
            testing::assert_close(ui.cursor().top() - top, MIN_H + tokens::PAD_CARD);
        });
        let node = h.get_by_role_and_label(egui::Role::Button, "New group");
        testing::assert_close(node.rect().height(), MIN_H);
        testing::assert_close(node.rect().width(), testing::SIZE[0] - 16.0);
        assert_eq!(node.accesskit_node().data().has_popup(), None);
        node.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(
            testing::text_colour(&h, "New group"),
            Some(c.text),
            "lit under the pointer"
        );
    }

    #[test]
    fn the_row_is_muted_at_rest_takes_a_key_and_says_what_it_opens() {
        let id = egui::Id::unique("add");
        let mut h = testing::harness(move |ui| {
            let response = AddRow::new("Install a collection")
                .icon(IconName::Dl)
                .k(id)
                .pop(Pop::Dialog)
                .show(ui);
            assert_eq!(response.id, id);
        });
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(
            testing::text_colour(&h, "Install a collection"),
            Some(c.muted)
        );
        let node = h.get_by_role_and_label(egui::Role::Button, "Install a collection");
        assert_eq!(
            node.accesskit_node().data().has_popup(),
            Some(egui::accesskit::HasPopup::Dialog)
        );
        node.focus();
        h.run_steps(2);
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
