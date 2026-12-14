// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiDot.vue`: the attention dot, amber for a warning and red for a problem; the title says why.
//!
//! The demo pushes the dot to the right edge of its row with `margin-left: auto`; here the parent's layout does
//! that, and the dot only takes its own room.

use super::tokens;
use super::types::Sev;
use eframe::egui;

/// The side of the dot.
pub const SIZE: f32 = 9.0;
/// The room before a dot that follows the spinner of a running job.
pub const AFTER_GAP: f32 = 8.0;

/// The attention dot (`UiDot`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Dot {
    sev: Sev,
    why: String,
    after: bool,
}

impl Dot {
    /// A dot of severity `sev` that is there because of `why`.
    pub fn new(sev: Sev, why: impl Into<String>) -> Self {
        Self {
            sev,
            why: why.into(),
            after: false,
        }
    }

    /// `after`: after the spinner of a running job (the sidebar): a little room before it.
    pub fn after(mut self, after: bool) -> Self {
        self.after = after;
        self
    }

    /// Draws the dot and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let before = if self.after { AFTER_GAP } else { 0.0 };
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(before + SIZE, SIZE), egui::Sense::hover());
        let why = self.why.clone();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &why));
        if ui.is_rect_visible(rect) {
            let colour = match self.sev {
                Sev::Warn => c.warn,
                Sev::Err => c.err,
            };
            let centre = egui::pos2(rect.right() - SIZE / 2.0, rect.center().y);
            ui.painter().circle_filled(centre, SIZE / 2.0, colour);
        }
        response.on_hover_text(self.why)
    }
}

crate::texts!(DEMO {
    DEMO_WARNING = "1 warning: A warning";
    DEMO_PROBLEM = "1 problem: A problem";
    DEMO_AFTER = "1 warning: After a spinner";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        Dot::new(Sev::Warn, DEMO_WARNING).show(ui);
        Dot::new(Sev::Err, DEMO_PROBLEM).show(ui);
        Dot::new(Sev::Warn, DEMO_AFTER).after(true).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;

    fn circles(h: &egui_kittest::Harness<'_>) -> Vec<(f32, egui::Color32)> {
        fn walk(shape: &egui::Shape, out: &mut Vec<(f32, egui::Color32)>) {
            match shape {
                egui::Shape::Circle(c) => out.push((c.radius, c.fill)),
                egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut all = Vec::new();
        for clipped in &h.output().shapes {
            walk(&clipped.shape, &mut all);
        }
        all
    }

    #[test]
    fn the_dot_is_an_image_that_says_why_in_the_colour_of_its_severity() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Dot::new(Sev::Warn, "1 warning").show(ui);
                Dot::new(Sev::Err, "1 problem").show(ui);
                Dot::new(Sev::Err, "After").after(true).show(ui);
            });
        });
        let warn = testing::node(&h, egui::Role::Image, "1 warning").rect();
        testing::assert_close(warn.width(), SIZE);
        testing::assert_close(warn.height(), SIZE);
        let after = testing::node(&h, egui::Role::Image, "After").rect();
        testing::assert_close(after.width(), SIZE + AFTER_GAP);
        assert_eq!(
            circles(&h),
            [
                (SIZE / 2.0, c.warn),
                (SIZE / 2.0, c.err),
                (SIZE / 2.0, c.err)
            ]
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
