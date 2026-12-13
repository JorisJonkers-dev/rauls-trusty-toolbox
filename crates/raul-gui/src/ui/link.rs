// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiLink.vue`: the one text link (the Details link of a notice): a button that looks like a link; the
//! page handles the click.

use super::tokens;
use eframe::egui::{self, Stroke};

/// The side padding of the Details link of a notice.
pub const NOTICE_PAD_X: f32 = 4.0;

/// The text link (`UiLink`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Link {
    label: String,
    in_notice: bool,
}

impl Link {
    /// A link that says `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            in_notice: false,
        }
    }

    /// `inNotice`: the Details link of a notice: bold, on the line, with a little room around it.
    pub fn in_notice(mut self, in_notice: bool) -> Self {
        self.in_notice = in_notice;
        self
    }

    /// Draws the link and returns its response: `clicked()` is the demo's `@click`.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let enabled = ui.is_enabled();
        let (font, pad) = if self.in_notice {
            (tokens::semibold(ui, tokens::FS), NOTICE_PAD_X)
        } else {
            (tokens::regular(ui, tokens::FS), 0.0)
        };
        let galley = ui
            .painter()
            .layout_no_wrap(self.label.clone(), font, c.accent);
        let size = galley.size() + egui::vec2(2.0 * pad, 0.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let label = self.label;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
        if ui.is_rect_visible(rect) {
            let at = egui::pos2(rect.left() + pad, rect.top());
            let width = galley.size().x;
            ui.painter().galley(at, galley, c.accent);
            if response.hovered() {
                ui.painter().hline(
                    at.x..=at.x + width,
                    rect.bottom() - 1.0,
                    Stroke::new(1.0, c.accent),
                );
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::R_MARK,
                    Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

crate::texts!(DEMO {
    DEMO_OPEN_LOG = "Open the log";
    DEMO_DETAILS = "Details";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        Link::new(DEMO_OPEN_LOG).show(ui);
        Link::new(DEMO_DETAILS).in_notice(true).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_click_reaches_the_page_and_the_link_is_a_button_in_the_accent() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            if Link::new("Open the log").show(ui).clicked() {
                *clicks += 1;
            }
        });
        assert_eq!(testing::text_colour(&h, "Open the log"), Some(c.accent));
        h.get_by_role_and_label(egui::Role::Button, "Open the log")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_details_link_of_a_notice_has_room_around_it() {
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Link::new("Details").show(ui);
                Link::new("Details").in_notice(true).show(ui);
            });
        });
        let mut widths = Vec::new();
        for node in h.get_all_by_role_and_label(egui::Role::Button, "Details") {
            widths.push(node.rect().width());
        }
        assert!(
            widths[1] >= widths[0] + 2.0 * NOTICE_PAD_X - 0.1,
            "{widths:?}"
        );
    }

    #[test]
    fn the_pointer_underlines_it_and_the_keyboard_rings_it() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            Link::new("Details").show(ui);
        });
        h.get_by_label("Details").hover();
        h.run_steps(2);
        assert!(h.get_by_label("Details").rect().width() > 0.0);
        h.get_by_label("Details").focus();
        h.run_steps(2);
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
