// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiDragGhost.vue`: what follows the pointer while a row is dragged: the handle, the name and a tag
//! (Moving). `x` and `y` are where the pointer is, in the window's own points.
//!
//! The demo tilts the ghost by 1.2 degrees; egui does not turn a layer, so the ghost is level.

use super::icon::Icon;
use super::tag::Tag;
use super::tokens;
use super::types::{IconName, Tone};
use eframe::egui;

/// The width of the ghost.
pub const WIDTH: f32 = 520.0;
/// The vertical padding of the ghost.
pub const PAD_Y: f32 = 10.0;
/// Where the ghost's corner sits from the pointer.
pub const OFFSET: egui::Vec2 = egui::vec2(12.0, -18.0);
/// The side of the handle.
pub const GRIP: f32 = 16.0;
/// The name in the code font is this much of the text size.
const MONO_EM: f32 = 0.9;

/// The drag ghost (`UiDragGhost`).
#[derive(Debug, Clone)]
#[must_use]
pub struct DragGhost {
    x: f32,
    y: f32,
    label: String,
    tag: String,
    mono: bool,
}

impl DragGhost {
    /// The ghost of the row called `label` with the pointer at `x`, `y`, saying `tag`.
    pub fn new(x: f32, y: f32, label: impl Into<String>, tag: impl Into<String>) -> Self {
        Self {
            x,
            y,
            label: label.into(),
            tag: tag.into(),
            mono: false,
        }
    }

    /// `mono`: the name in the code font (a file name).
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Draws the ghost over everything else; it takes no room in `ui` and no clicks.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let font = if self.mono {
            tokens::mono(ui, MONO_EM * tokens::FS)
        } else {
            tokens::semibold(ui, tokens::FS)
        };
        let at = egui::pos2(self.x, self.y) + OFFSET;
        egui::Area::new(ui.scope_id().with("raul-ui-drag-ghost"))
            .order(egui::Order::Tooltip)
            .fixed_pos(at)
            .constrain(false)
            .interactable(false)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(c.sel)
                    .corner_radius(tokens::R_TILE)
                    .shadow(tokens::shadow_drag())
                    .inner_margin(egui::Margin::symmetric(tokens::PAD_CARD as i8, PAD_Y as i8))
                    .show(ui, |ui| {
                        ui.set_width(WIDTH - 2.0 * tokens::PAD_CARD);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = tokens::GAP_L;
                            Icon::new(IconName::Grip).size(GRIP).color(c.text).show(ui);
                            ui.label(egui::RichText::new(self.label).font(font).color(c.text));
                            Tag::new(self.tag).tone(Tone::Acc).show(ui);
                        });
                    });
            })
            .response
    }
}

crate::texts!(DEMO {
    DEMO_FILE = "WFO.esp";
    DEMO_MOD = "Wasteland Flora Overhaul";
    DEMO_MOVING = "Moving";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let (stage, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 120.0),
        egui::Sense::hover(),
    );
    ui.push_id("file", |ui| {
        DragGhost::new(stage.left(), stage.top() + 20.0, DEMO_FILE, DEMO_MOVING)
            .mono(true)
            .show(ui);
    });
    ui.push_id("mod", |ui| {
        DragGhost::new(stage.left(), stage.top() + 76.0, DEMO_MOD, DEMO_MOVING).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn the_ghost_sits_by_the_pointer_and_shows_the_name_and_the_tag() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut seen = None;
        let mut h = testing::harness(|ui| {
            let top = ui.cursor().top();
            let ghost = DragGhost::new(100.0, 200.0, "WFO.esp", "Moving")
                .mono(true)
                .show(ui);
            seen = Some((ghost.rect, ui.cursor().top() - top));
        });
        h.run_steps(2);
        assert!(h.query_by_label("WFO.esp").is_some());
        assert!(
            h.query_by_role_and_label(egui::Role::Label, "Moving")
                .is_some()
        );
        assert!(testing::painted(&h, c.sel));
        assert_eq!(testing::text_colour(&h, "Moving"), Some(c.accent));
        drop(h);
        let (rect, taken) = seen.expect("drawn");
        testing::assert_close(rect.left(), 100.0 + OFFSET.x);
        testing::assert_close(rect.top(), 200.0 + OFFSET.y);
        testing::assert_close(rect.width(), WIDTH);
        testing::assert_close(taken, 0.0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
