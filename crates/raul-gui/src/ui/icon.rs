// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiIcon.vue`: the one icon, on a 24 px grid with a 1.6 px stroke and round caps. It is hidden from
//! assistive technology: the words next to an icon name it.
//!
//! The demo draws an icon in the current text colour; egui has no inherited colour, so the caller passes one with
//! [`Icon::color`] (or a [`Icon::tone`]), and the text colour of the `Ui` is used otherwise.

use super::tokens;
use super::types::{IconName, Tone};
use eframe::egui::{self, Color32};

/// The size of an icon when none is given.
pub const SIZE: f32 = 18.0;
/// How faint the pulse of a spinner gets with reduced motion (`ui-icon-pulse`).
const PULSE_LOW: f32 = 0.35;

/// Every icon by its key in the demo's `icons.ts`.
pub const NAMES: &[(&str, IconName)] = &[
    ("app", IconName::App),
    ("archive", IconName::Archive),
    ("audio", IconName::Audio),
    ("back", IconName::Back),
    ("bolt", IconName::Bolt),
    ("box", IconName::Box),
    ("camera", IconName::Camera),
    ("check", IconName::Check),
    ("chev", IconName::Chev),
    ("chevd", IconName::Chevd),
    ("chevu", IconName::Chevu),
    ("chip", IconName::Chip),
    ("clock", IconName::Clock),
    ("code", IconName::Code),
    ("copy", IconName::Copy),
    ("display", IconName::Display),
    ("dl", IconName::Dl),
    ("doctor", IconName::Doctor),
    ("down", IconName::Down),
    ("drive", IconName::Drive),
    ("dup", IconName::Dup),
    ("edit", IconName::Edit),
    ("err", IconName::Err),
    ("ext", IconName::Ext),
    ("eye", IconName::Eye),
    ("flag", IconName::Flag),
    ("flask", IconName::Flask),
    ("folder", IconName::Folder),
    ("folderplus", IconName::Folderplus),
    ("game", IconName::Game),
    ("grip", IconName::Grip),
    ("hand", IconName::Hand),
    ("help", IconName::Help),
    ("home", IconName::Home),
    ("info", IconName::Info),
    ("key", IconName::Key),
    ("link", IconName::Link),
    ("load", IconName::Load),
    ("lock", IconName::Lock),
    ("lod", IconName::Lod),
    ("mods", IconName::Mods),
    ("more", IconName::More),
    ("off", IconName::Off),
    ("ok", IconName::Ok),
    ("pad", IconName::Pad),
    ("pin", IconName::Pin),
    ("play", IconName::Play),
    ("plus", IconName::Plus),
    ("redo", IconName::Redo),
    ("refresh", IconName::Refresh),
    ("run", IconName::Run),
    ("search", IconName::Search),
    ("settings", IconName::Settings),
    ("shield", IconName::Shield),
    ("sliders", IconName::Sliders),
    ("star", IconName::Star),
    ("stop", IconName::Stop),
    ("term", IconName::Term),
    ("trash", IconName::Trash),
    ("ttw", IconName::Ttw),
    ("undo", IconName::Undo),
    ("up", IconName::Up),
    ("user", IconName::User),
    ("versions", IconName::Versions),
    ("warn", IconName::Warn),
    ("x", IconName::X),
];

/// The icon the demo calls `name`, if it has one.
pub fn by_name(name: &str) -> Option<IconName> {
    NAMES.iter().find(|(n, _)| *n == name).map(|(_, icon)| *icon)
}

/// The turn of a spinner now and how visible it is: `(angle in radians, opacity)`. It turns once a `spin_period`;
/// with reduced motion it stands still and pulses instead. Asks for the repaints that keep it moving.
pub fn spin(ui: &egui::Ui) -> (f32, f32) {
    let motion = tokens::motion(ui);
    let time = ui.input(|i| i.time);
    ui.ctx().request_repaint();
    if motion.spin_pulses {
        let phase = (time / f64::from(motion.pulse_period)).fract() as f32;
        // 1 at the ends of the cycle, PULSE_LOW in the middle.
        let wave = (phase * std::f32::consts::TAU).cos() * 0.5 + 0.5;
        (0.0, PULSE_LOW + (1.0 - PULSE_LOW) * wave)
    } else {
        let turns = (time / f64::from(motion.spin_period)).fract() as f32;
        (turns * std::f32::consts::TAU, 1.0)
    }
}

/// The one icon (`UiIcon`).
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Icon {
    name: IconName,
    size: f32,
    spin: bool,
    tone: Option<Tone>,
    color: Option<Color32>,
    shift: egui::Vec2,
    opacity: f32,
}

impl Icon {
    /// The icon `name` at 18 px.
    pub fn new(name: IconName) -> Self {
        Self {
            name,
            size: SIZE,
            spin: false,
            tone: None,
            color: None,
            shift: egui::Vec2::ZERO,
            opacity: 1.0,
        }
    }

    /// `size`: the side of the icon in px.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `cls="spin"`: the turning icon of work that goes on.
    pub fn spin(mut self, spin: bool) -> Self {
        self.spin = spin;
        self
    }

    /// `tone`: the icon in a colour of its own (the meaning of a line: done, a warning, a failure, quiet).
    pub fn tone(mut self, tone: impl Into<Option<Tone>>) -> Self {
        self.tone = tone.into();
        self
    }

    /// The colour of the text the icon sits in (the demo's `currentColor`). A tone wins over it.
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// A class of the caller's own that moves the icon (the arrow of a running download): drawn `by` off its place.
    pub fn shift(mut self, by: egui::Vec2) -> Self {
        self.shift = by;
        self
    }

    /// A class of the caller's own that fades the icon: drawn at `opacity`.
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    /// The colour the icon is drawn in inside `ui`.
    pub fn resolved_color(&self, ui: &egui::Ui) -> Color32 {
        let c = tokens::colors(ui);
        self.tone
            .map(|tone| tone.color(&c))
            .or(self.color)
            .unwrap_or_else(|| ui.visuals().text_color())
    }

    /// Paints the icon in `rect` without taking room in the layout: for a component that places its own parts.
    pub fn paint(self, ui: &egui::Ui, rect: egui::Rect) {
        let (angle, pulse) = if self.spin { spin(ui) } else { (0.0, 1.0) };
        let colour = self
            .resolved_color(ui)
            .gamma_multiply((self.opacity * pulse).clamp(0.0, 1.0));
        crate::icons::paint_turned(
            ui.painter(),
            rect.translate(self.shift),
            self.name,
            colour,
            angle,
        );
    }

    /// Draws the icon and returns the response of its square.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(self.size), egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            self.paint(ui, rect);
        }
        response
    }
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        for (_, name) in NAMES {
            Icon::new(*name).show(ui);
        }
    });
    ui.horizontal(|ui| {
        for size in [14.0, 16.0, 18.0, 24.0] {
            Icon::new(IconName::Settings).size(size).show(ui);
        }
        for tone in [
            Tone::Ok,
            Tone::Warn,
            Tone::Err,
            Tone::Info,
            Tone::Acc,
            Tone::Muted,
        ] {
            Icon::new(IconName::Ok).tone(tone).show(ui);
        }
        Icon::new(IconName::Refresh).spin(true).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;

    #[test]
    fn every_key_of_the_demo_names_one_icon() {
        assert_eq!(NAMES.len(), 66);
        let mut keys: Vec<&str> = NAMES.iter().map(|(n, _)| *n).collect();
        keys.dedup();
        assert_eq!(keys.len(), NAMES.len(), "no key twice");
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "in the demo's order");
        let mut icons: Vec<String> = NAMES.iter().map(|(_, i)| format!("{i:?}")).collect();
        icons.sort();
        icons.dedup();
        assert_eq!(icons.len(), NAMES.len(), "no icon under two keys");
        assert_eq!(by_name("hand"), Some(IconName::Hand));
        assert_eq!(by_name("folderplus"), Some(IconName::Folderplus));
        assert_eq!(by_name("nope"), None);
    }

    #[test]
    fn the_icon_takes_a_square_of_its_size() {
        let sizes = testing::probe(|ui| {
            let default = Icon::new(IconName::Ok).show(ui).rect.size();
            let small = Icon::new(IconName::Ok).size(14.0).show(ui).rect.size();
            (default, small)
        });
        assert_eq!(sizes.0, egui::vec2(SIZE, SIZE));
        assert_eq!(sizes.1, egui::vec2(14.0, 14.0));
    }

    #[test]
    fn the_colour_is_the_tone_then_the_given_colour_then_the_text() {
        let c = tokens::Colors::of(theme::Display::default());
        let seen = testing::probe(|ui| {
            let given = Color32::from_rgb(1, 2, 3);
            (
                Icon::new(IconName::Ok).resolved_color(ui),
                Icon::new(IconName::Ok).color(given).resolved_color(ui),
                Icon::new(IconName::Ok)
                    .color(given)
                    .tone(Tone::Err)
                    .resolved_color(ui),
                Icon::new(IconName::Ok).tone(Tone::Acc).resolved_color(ui),
            )
        });
        assert_eq!(seen, (c.text, Color32::from_rgb(1, 2, 3), c.err, c.accent));
    }

    #[test]
    fn the_icon_is_hidden_from_the_accessibility_tree() {
        use egui_kittest::kittest::Queryable;
        let h = testing::harness(|ui| {
            Icon::new(IconName::Ok).show(ui);
        });
        assert_eq!(h.query_all_by_role(egui::Role::Image).count(), 0);
    }

    #[test]
    fn a_spinner_turns_and_pulses_instead_with_reduced_motion() {
        let mut turning = Vec::new();
        let mut h = testing::harness(|ui| {
            turning.push(spin(ui));
            Icon::new(IconName::Refresh)
                .spin(true)
                .shift(egui::vec2(0.0, 1.0))
                .opacity(0.5)
                .show(ui);
        });
        h.run_steps(3);
        drop(h);
        assert!(turning.iter().all(|(_, opacity)| (*opacity - 1.0).abs() < f32::EPSILON));
        assert!(
            turning.windows(2).any(|w| (w[0].0 - w[1].0).abs() > 0.01),
            "the angle moves: {turning:?}"
        );
        let mut pulsing = Vec::new();
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut h = testing::harness_in(reduced, |ui| pulsing.push(spin(ui)));
        h.run_steps(3);
        drop(h);
        assert!(pulsing.iter().all(|(angle, _)| angle.abs() < f32::EPSILON));
        assert!(
            pulsing
                .iter()
                .all(|(_, opacity)| (PULSE_LOW..=1.0).contains(opacity)),
            "{pulsing:?}"
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
