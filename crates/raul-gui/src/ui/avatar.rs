// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiAvatar.vue`: an account's picture: a circle with the first letter of its name, or an icon when
//! there is no account yet. It is hidden from assistive technology: the words next to it name the account.

use super::icon::Icon;
use super::tokens;
use super::types::IconName;
use eframe::egui;

/// The side of the circle.
pub const SIZE: f32 = 40.0;
/// The side of the icon of an avatar without a name.
pub const ICON: f32 = 18.0;
/// How much of the accent is in the fill of an avatar with a name, in percent.
pub const ACCENT_SHARE: f32 = 16.0;

/// An account's picture (`UiAvatar`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Avatar {
    name: Option<String>,
    icon: Option<IconName>,
}

impl Avatar {
    /// The avatar of no account: the user icon.
    pub fn new() -> Self {
        Self::default()
    }

    /// `name`: the account's name; its first letter is shown.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// `icon`: the icon shown when there is no name.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The letter in the circle: the first of the name, in upper case.
    fn letter(&self) -> Option<String> {
        let first = self.name.as_deref()?.chars().next()?;
        Some(first.to_uppercase().to_string())
    }

    /// Draws the avatar and returns the response of its circle.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(SIZE), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            let centre = rect.center();
            if let Some(letter) = self.letter() {
                let fill = tokens::mix(c.accent, ACCENT_SHARE, c.raise2);
                ui.painter().circle_filled(centre, SIZE / 2.0, fill);
                ui.painter().text(
                    centre,
                    egui::Align2::CENTER_CENTER,
                    letter,
                    tokens::semibold(ui, tokens::REM),
                    c.accent,
                );
            } else {
                ui.painter().circle_filled(centre, SIZE / 2.0, c.ctl);
                Icon::new(self.icon.unwrap_or(IconName::User))
                    .size(ICON)
                    .color(c.muted)
                    .paint(
                        ui,
                        egui::Rect::from_center_size(centre, egui::Vec2::splat(ICON)),
                    );
            }
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_ACCOUNT = "Example account";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        Avatar::new().name(DEMO_ACCOUNT).show(ui);
        Avatar::new().show(ui);
        Avatar::new().icon(IconName::Key).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    /// The circles of the avatars painted in the last frame (an icon may paint dots of its own).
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
        all.retain(|(radius, _)| *radius == SIZE / 2.0);
        all
    }

    #[test]
    fn the_letter_is_the_first_of_the_name_in_upper_case() {
        assert_eq!(Avatar::new().letter(), None);
        assert_eq!(Avatar::new().name("").letter(), None);
        assert_eq!(
            Avatar::new().name("example account").letter().as_deref(),
            Some("E")
        );
    }

    #[test]
    fn the_avatar_is_a_circle_of_its_size() {
        let sizes = testing::probe(|ui| {
            (
                Avatar::new().name("Example").show(ui).rect.size(),
                Avatar::new().show(ui).rect.size(),
            )
        });
        assert_eq!(sizes.0, egui::Vec2::splat(SIZE));
        assert_eq!(sizes.1, egui::Vec2::splat(SIZE));
    }

    #[test]
    fn a_name_shows_its_letter_in_the_accent_on_an_accent_wash() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Avatar::new().name("example account").show(ui);
        });
        assert_eq!(
            circles(&h),
            [(SIZE / 2.0, tokens::mix(c.accent, ACCENT_SHARE, c.raise2))]
        );
        assert_eq!(testing::text_colour(&h, "E"), Some(c.accent));
    }

    #[test]
    fn no_name_shows_an_icon_on_the_control_colour() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Avatar::new().show(ui);
            Avatar::new().icon(IconName::Key).show(ui);
            Avatar::new().name("").show(ui);
        });
        assert_eq!(circles(&h), [(SIZE / 2.0, c.ctl); 3]);
        assert!(testing::texts(&h).is_empty(), "no letter");
    }

    #[test]
    fn the_avatar_is_hidden_from_the_accessibility_tree() {
        let h = testing::harness(|ui| {
            Avatar::new().name("Example").show(ui);
            Avatar::new().show(ui);
        });
        assert_eq!(h.query_all_by_role(egui::Role::Image).count(), 0);
        assert!(h.query_by_label("E").is_none());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
