// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSite.vue`: where a mod comes from, as muted text; `mark` puts the site's first letter in a small
//! square in front of it (a mod on a site of its own, not Nexus Mods).

use super::tokens;
use eframe::egui;

/// The side of the square with the site's first letter.
pub const MARK: f32 = 16.0;
/// The text size of the letter in the square.
pub const MARK_FONT: f32 = tokens::rem(0.66);

/// Where a mod comes from (`UiSite`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Site {
    name: String,
    mark: bool,
    title: Option<String>,
}

impl Site {
    /// The site `name`, without a mark.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            mark: false,
            title: None,
        }
    }

    /// `mark`: the site's first letter in a small square in front of the name.
    pub fn mark(mut self, mark: bool) -> Self {
        self.mark = mark;
        self
    }

    /// `title`: the tooltip; the name when none is given.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The letter in the square: the first of the name, in upper case; none without a mark or a name.
    fn letter(&self) -> Option<String> {
        let first = self.name.trim().chars().next()?;
        self.mark.then(|| first.to_uppercase().to_string())
    }

    /// Draws the site and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let font = ui
            .style()
            .override_font_id
            .clone()
            .unwrap_or_else(|| tokens::regular(ui, tokens::FS));
        let galley = ui
            .painter()
            .layout_no_wrap(self.name.clone(), font, c.muted);
        let letter = self.letter();
        let (lead, least) = if letter.is_some() {
            (MARK + tokens::BTN_IG, MARK)
        } else {
            (0.0, 0.0)
        };
        let size = egui::vec2(lead + galley.size().x, galley.size().y.max(least));
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.name));
        if ui.is_rect_visible(rect) {
            let mid = rect.center().y;
            if let Some(letter) = letter {
                let square = egui::Rect::from_min_size(
                    egui::pos2(rect.left(), mid - MARK / 2.0),
                    egui::Vec2::splat(MARK),
                );
                ui.painter().rect_filled(square, tokens::R_BAR, c.raise2);
                ui.painter().text(
                    square.center(),
                    egui::Align2::CENTER_CENTER,
                    letter,
                    tokens::semibold(ui, MARK_FONT),
                    c.muted,
                );
            }
            ui.painter().galley(
                egui::pos2(rect.left() + lead, mid - galley.size().y / 2.0),
                galley,
                c.muted,
            );
        }
        let title = self.title.unwrap_or(self.name);
        if title.is_empty() {
            response
        } else {
            response.on_hover_text(title)
        }
    }
}

crate::texts!(DEMO {
    DEMO_NEXUS = "Nexus Mods";
    DEMO_OWN = "example.org";
    DEMO_TITLE = "Downloaded from example.org";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        Site::new(DEMO_NEXUS).show(ui);
        Site::new(DEMO_OWN).mark(true).show(ui);
        Site::new(DEMO_OWN).mark(true).title(DEMO_TITLE).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;

    #[test]
    fn the_letter_is_the_first_of_the_name_in_upper_case() {
        assert_eq!(Site::new("example.org").letter(), None);
        assert_eq!(
            Site::new("example.org").mark(true).letter().as_deref(),
            Some("E")
        );
        assert_eq!(
            Site::new("  moddb").mark(true).letter().as_deref(),
            Some("M")
        );
        assert_eq!(Site::new("   ").mark(true).letter(), None);
        assert_eq!(Site::new("").mark(true).letter(), None);
    }

    #[test]
    fn the_site_is_muted_text_named_in_the_tree() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Site::new("Nexus Mods").show(ui);
        });
        testing::node(&h, egui::Role::Label, "Nexus Mods");
        assert_eq!(testing::text_colour(&h, "Nexus Mods"), Some(c.muted));
        assert!(!testing::painted(&h, c.raise2), "no mark");
    }

    #[test]
    fn a_mark_puts_the_letter_in_a_square_before_the_name() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Site::new("Nexus Mods").show(ui);
                Site::new("example.org")
                    .mark(true)
                    .title("Its own site")
                    .show(ui);
            });
        });
        let plain = testing::node(&h, egui::Role::Label, "Nexus Mods").rect();
        let marked = testing::node(&h, egui::Role::Label, "example.org").rect();
        let square = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .expect("the square is painted");
        testing::assert_close(square.rect.width(), MARK);
        testing::assert_close(square.rect.height(), MARK);
        assert_eq!(
            square.corner_radius,
            egui::CornerRadius::from(tokens::R_BAR)
        );
        testing::assert_close(square.rect.left(), marked.left());
        assert_eq!(testing::text_colour(&h, "E"), Some(c.muted));
        assert!(marked.height() >= MARK && plain.height() <= marked.height());
        assert!(marked.width() > MARK + tokens::BTN_IG);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
