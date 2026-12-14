// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiFindBar.vue`: the search bar under a folder field. While looking (`p` from 0 to 1) it names each
//! place it looks in; then it fills green with where the thing was found, or red with what to do. It shares the
//! look of the folder block's space bar.

use super::bar::{self, Bar};
use super::status::{Kind, Status};
use super::types::{BarSeg, SegKind};
use eframe::egui;

crate::texts!(TEXTS {
    LOOKING_IN = "Looking in";
});

/// The gap between the bar and the line under it (`.ui-folder-space`).
pub const GAP: f32 = 6.0;

/// What the bar shows now.
#[derive(Debug, Clone, PartialEq)]
enum Phase {
    /// Looking: how far, and where.
    Looking(f32, String),
    /// Found, with where.
    Found(String),
    /// Not found, with what to do.
    Failed(String),
}

/// The search bar under a folder field (`UiFindBar`).
#[derive(Debug, Clone)]
#[must_use]
pub struct FindBar {
    p: Option<f32>,
    places: Vec<String>,
    ok: Option<String>,
    fail: String,
}

impl FindBar {
    /// A bar that is looking when `p` is a share from 0 to 1 and done when it is `None`; `places` are the places
    /// it looks in, in order, and `fail` says what to do when the thing was not found.
    pub fn new(
        p: Option<f32>,
        places: impl IntoIterator<Item = impl Into<String>>,
        fail: impl Into<String>,
    ) -> Self {
        Self {
            p,
            places: places.into_iter().map(Into::into).collect(),
            ok: None,
            fail: fail.into(),
        }
    }

    /// `ok`: where the thing was found; without it a finished search has failed.
    pub fn ok(mut self, ok: impl Into<Option<String>>) -> Self {
        self.ok = ok.into().filter(|found| !found.is_empty());
        self
    }

    /// The place the search is in at `p`: the places share the way evenly.
    fn place(&self, p: f32) -> &str {
        let at = (p.max(0.0) * self.places.len() as f32).floor() as usize;
        let last = self.places.len().saturating_sub(1);
        self.places.get(at.min(last)).map_or("", String::as_str)
    }

    fn phase(&self) -> Phase {
        match (self.p, &self.ok) {
            (Some(p), _) => Phase::Looking(p, format!("{LOOKING_IN} {}", self.place(p))),
            (None, Some(found)) => Phase::Found(found.clone()),
            (None, None) => Phase::Failed(self.fail.clone()),
        }
    }

    /// Draws the bar and the line under it, and returns the response of the whole block.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        // The bar stands over its line whatever the layout of the parent is.
        let status = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Status)
            .layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_builder(status, |ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            let (bar, kind, words) = match self.phase() {
                Phase::Looking(p, words) => (Bar::new().p(p), Kind::Run, words),
                Phase::Found(words) => (
                    Bar::new()
                        .segs(vec![BarSeg::new(SegKind::Ok, 1.0)])
                        .total(1.0),
                    Kind::Ok,
                    words,
                ),
                Phase::Failed(words) => (Bar::new().p(1.0).tone(bar::Tone::Err), Kind::Fail, words),
            };
            bar.show(ui);
            ui.vertical_centered(|ui| Status::new().kind(kind).label(words).wrap(true).show(ui));
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_STEAM = "Steam library";
    DEMO_GOG = "GOG Galaxy";
    DEMO_DRIVES = "other folders on C:, D: and E:";
    DEMO_FOUND = "Found Fallout: New Vegas in your Steam library";
    DEMO_NOT_FOUND = "Not found.";
    DEMO_BROWSE = "Not found in Steam, GOG, Epic or on your drives. Browse for the folder.";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let none: [&str; 0] = [];
    FindBar::new(
        Some(0.4),
        [DEMO_STEAM, DEMO_GOG, DEMO_DRIVES],
        DEMO_NOT_FOUND,
    )
    .show(ui);
    FindBar::new(None, none, DEMO_NOT_FOUND)
        .ok(DEMO_FOUND.to_owned())
        .show(ui);
    FindBar::new(None, none, DEMO_BROWSE).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens;
    use egui_kittest::kittest::{NodeT, Queryable};

    const PLACES: [&str; 3] = ["Steam", "GOG", "the drives"];
    const NONE: [&str; 0] = [];

    #[test]
    fn the_places_share_the_way_evenly() {
        let bar = FindBar::new(Some(0.0), PLACES, "Not found.");
        assert_eq!(bar.place(0.0), "Steam");
        assert_eq!(bar.place(0.33), "Steam");
        assert_eq!(bar.place(0.4), "GOG");
        assert_eq!(bar.place(0.67), "the drives");
        assert_eq!(bar.place(1.0), "the drives", "never past the last place");
        assert_eq!(bar.place(-1.0), "Steam");
        assert_eq!(FindBar::new(Some(0.5), NONE, "x").place(0.5), "");
    }

    #[test]
    fn the_bar_is_looking_then_found_or_failed() {
        let looking = FindBar::new(Some(0.4), PLACES, "Not found.").ok("Found".to_owned());
        assert_eq!(
            looking.phase(),
            Phase::Looking(0.4, "Looking in GOG".to_owned()),
            "looking wins over an earlier find"
        );
        let found = FindBar::new(None, NONE, "Not found.").ok("Found".to_owned());
        assert_eq!(found.phase(), Phase::Found("Found".to_owned()));
        let failed = FindBar::new(None, NONE, "Not found.");
        assert_eq!(failed.phase(), Phase::Failed("Not found.".to_owned()));
        let empty = FindBar::new(None, NONE, "Not found.").ok(String::new());
        assert_eq!(empty.phase(), Phase::Failed("Not found.".to_owned()));
        let cleared = FindBar::new(None, NONE, "Not found.").ok(None);
        assert_eq!(cleared.phase(), Phase::Failed("Not found.".to_owned()));
    }

    /// The value and the greatest value of the one bar in `h`.
    fn progress(h: &egui_kittest::Harness<'_>) -> (Option<f64>, Option<f64>) {
        let bar = h.get_by_role(egui::Role::ProgressIndicator);
        let node = bar.accesskit_node();
        (node.numeric_value(), node.max_numeric_value())
    }

    #[test]
    fn while_looking_the_bar_fills_and_the_line_names_the_place() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            FindBar::new(Some(0.4), PLACES, "Not found.").show(ui);
        });
        assert_eq!(h.query_all_by_role(egui::Role::Status).count(), 1);
        assert_eq!(progress(&h), (Some(40.0), Some(100.0)));
        assert_eq!(testing::text_colour(&h, "Looking in GOG"), Some(c.accent));
        assert!(testing::painted(&h, c.accent));
        let bar = h.get_by_role(egui::Role::ProgressIndicator).rect();
        let line = h.get_by_label("Looking in GOG").rect();
        testing::assert_close(line.top() - bar.bottom(), GAP);
        assert!(
            (line.center().x - bar.center().x).abs() < 1.0,
            "the line stands in the middle: {line:?} {bar:?}"
        );
    }

    #[test]
    fn found_fills_the_bar_green_and_says_where() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            FindBar::new(None, NONE, "Not found.")
                .ok("Found in Steam".to_owned())
                .show(ui);
        });
        h.run_steps(4);
        assert_eq!(progress(&h), (Some(1.0), Some(1.0)));
        assert_eq!(testing::text_colour(&h, "Found in Steam"), Some(c.ok));
        assert!(testing::painted(&h, c.ok));
    }

    #[test]
    fn not_found_fills_the_bar_red_and_says_what_to_do() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            FindBar::new(None, NONE, "Browse for the folder.").show(ui);
        });
        h.run_steps(4);
        assert_eq!(progress(&h), (Some(100.0), Some(100.0)));
        assert_eq!(
            testing::text_colour(&h, "Browse for the folder."),
            Some(c.err)
        );
        assert!(testing::painted(&h, c.err));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Status).count(), 3);
    }
}
