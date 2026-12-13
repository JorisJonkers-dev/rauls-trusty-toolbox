// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiLogBox.vue`: a box of plain log text. Monospace, selectable, scrolling when it is long. `text` is
//! the whole log.

use super::tokens;
use eframe::egui;

crate::texts!(TEXTS {
    LOG = "Log";
});

/// The most height the box takes before it scrolls.
pub const MAX_H: f32 = 160.0;
/// The padding of the box: at the sides, and over and under the text.
pub const PAD: (i8, i8) = (10, 8);
/// The text size in rem.
pub const TEXT_REM: f32 = 0.85;

/// A box of plain log text (`UiLogBox`).
#[derive(Debug, Clone)]
#[must_use]
pub struct LogBox {
    text: String,
    label: String,
}

impl LogBox {
    /// A box that holds the whole log `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            label: LOG.to_owned(),
        }
    }

    /// `label`: what assistive technology calls the box; "Log" without one.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Draws the box and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Log)
            .accessibility_label(self.label.clone());
        let scroll = ui.next_auto_id();
        let response = ui
            .scope_builder(builder, |ui| {
                egui::Frame::new()
                    .fill(c.sunk)
                    .corner_radius(tokens::R_CARD)
                    .inner_margin(egui::Margin::symmetric(PAD.0, PAD.1))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::vertical()
                            .id_salt(scroll)
                            .max_height(MAX_H - 2.0 * f32::from(PAD.1))
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                let text = egui::RichText::new(&self.text)
                                    .font(tokens::mono(ui, tokens::rem(TEXT_REM)))
                                    .color(c.text);
                                ui.add(egui::Label::new(text).wrap().selectable(true));
                            });
                    });
            })
            .response;
        // The node of the box gets its place on the screen.
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Log, true, &self.label));
        response
    }
}

crate::texts!(DEMO {
    DEMO_TEXT = "error: scene: location novac was not reached within 120 s\nscene: goodsprings ready; picture kept";
    DEMO_LABEL = "Log of the failed pictures";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    LogBox::new(DEMO_TEXT).label(DEMO_LABEL).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn the_box_is_a_log_that_holds_the_text_on_the_sunk_colour() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            LogBox::new("first line\nsecond line").show(ui);
        });
        let log = testing::node(&h, egui::Role::Log, LOG).rect();
        let text = h.get_by_label_contains("second line").rect();
        testing::assert_close(text.left(), log.left() + f32::from(PAD.0));
        testing::assert_close(text.top(), log.top() + f32::from(PAD.1));
        testing::assert_close(log.bottom(), text.bottom() + f32::from(PAD.1));
        let frame = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.sunk)
            .expect("the box");
        assert_eq!(
            frame.corner_radius,
            egui::CornerRadius::from(tokens::R_CARD)
        );
        assert_eq!(
            testing::text_colour(&h, "first line\nsecond line"),
            Some(c.text)
        );
    }

    #[test]
    fn a_long_log_scrolls_inside_a_box_that_stays_low() {
        let long = (0..80)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let h = testing::harness(|ui| {
            LogBox::new(long.clone()).label("Build log").show(ui);
        });
        let log = testing::node(&h, egui::Role::Log, "Build log").rect();
        testing::assert_close(log.height(), MAX_H);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Log, DEMO_LABEL)
                .is_some()
        );
    }
}
