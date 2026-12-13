// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiChangelog.vue`: the release notes under an open row (the detail of a row). An optional muted
//! title, then each release with its version, its date, an optional status (Installed, With the update) and its
//! lines, each a Feature or a Fix.

use super::state;
use super::status::{self, Status};
use super::tag::Tag;
use super::tokens;
use super::types::Tone;
use eframe::egui::{self, vec2};

crate::texts!(TEXTS {
    FEATURE = "Feature";
    FIX = "Fix";
});

/// The padding of the notes: over, right and left of them; under them it is the middle gap.
pub const PAD: (f32, i8, i8) = (2.0, 16, 48);
/// The room over and under the title.
pub const TITLE_GAP: f32 = 4.0;
/// The room over and under the head of a release.
pub const HEAD_GAPS: (f32, f32) = (8.0, 4.0);
/// The gap between the parts of the head of a release.
pub const HEAD_GAP: f32 = 10.0;
/// The gap between the tag and the text of a line.
pub const LINE_GAP: f32 = 8.0;
/// The room over and under a line.
pub const LINE_PAD: f32 = 3.0;
/// The size of the version against the text around it.
pub const VERSION_EM: f32 = 0.9;
/// How long the notes take to fade in, in seconds.
pub const FADE: f32 = 0.18;
/// How far the notes rise while they fade in.
pub const RISE: f32 = 6.0;

/// What a line of a release is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LineKind {
    /// Something new.
    Feat,
    /// Something repaired.
    Fix,
}

impl LineKind {
    /// The word on the tag.
    pub fn word(self) -> &'static str {
        match self {
            LineKind::Feat => FEATURE,
            LineKind::Fix => FIX,
        }
    }
}

/// The status of a release (`tag`): the demo uses the kinds ok, info and warn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseTag {
    /// The words of the status.
    pub label: String,
    /// Its kind.
    pub kind: status::Kind,
}

/// One release (`Release`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    /// The version.
    pub version: String,
    /// The day it came out.
    pub date: String,
    /// Its status, when it has one.
    pub tag: Option<ReleaseTag>,
    /// What changed.
    pub lines: Vec<(LineKind, String)>,
}

impl Release {
    /// The release `version` of `date`, with what changed in `lines`.
    pub fn new(
        version: impl Into<String>,
        date: impl Into<String>,
        lines: Vec<(LineKind, String)>,
    ) -> Self {
        Self {
            version: version.into(),
            date: date.into(),
            tag: None,
            lines,
        }
    }

    /// `tag`: the status of the release.
    #[must_use]
    pub fn tag(mut self, label: impl Into<String>, kind: status::Kind) -> Self {
        self.tag = Some(ReleaseTag {
            label: label.into(),
            kind,
        });
        self
    }
}

/// How far the fade is after the share `t` of its time: fast first, then slower (`ease-out`).
fn eased(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

/// The release notes (`UiChangelog`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Changelog<'a> {
    releases: &'a [Release],
    title: Option<String>,
}

impl<'a> Changelog<'a> {
    /// The notes of `releases`.
    pub fn new(releases: &'a [Release]) -> Self {
        Self {
            releases,
            title: None,
        }
    }

    /// `title`: a muted line over the releases.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// How much of the notes shows this frame: they fade in each time they come back after a frame without them.
    fn shown(ui: &egui::Ui) -> f32 {
        let id = ui.next_auto_id().with("changelog");
        let frame = ui.ctx().cumulative_frame_nr();
        let last = state::get::<u64>(ui.ctx(), id);
        state::set(ui.ctx(), id, frame);
        let here = last.is_some_and(|last| frame <= last + 1);
        if tokens::motion(ui).spin_pulses {
            return 1.0;
        }
        eased(ui.ctx().animate_bool_with_time(id, here, FADE))
    }

    /// Draws the notes and returns their response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let shown = Self::shown(ui);
        let rise = RISE * (1.0 - shown);
        ui.scope(|ui| {
            ui.multiply_opacity(shown);
            let margin = egui::Margin {
                left: PAD.2,
                right: PAD.1,
                top: 0,
                bottom: 0,
            };
            egui::Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                // The notes rise into place; the room under them shrinks so that what follows stands still.
                ui.add_space(PAD.0 + rise);
                let font = tokens::regular(ui, tokens::FS);
                let words =
                    |text: &str, colour| egui::RichText::new(text).font(font.clone()).color(colour);
                if let Some(title) = &self.title {
                    ui.add_space(TITLE_GAP);
                    ui.add(egui::Label::new(words(title, c.muted)).selectable(false));
                    ui.add_space(TITLE_GAP);
                }
                for release in self.releases {
                    ui.add_space(HEAD_GAPS.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = vec2(HEAD_GAP, 0.0);
                        let version = egui::RichText::new(&release.version)
                            .font(tokens::mono(ui, VERSION_EM * tokens::FS))
                            .color(c.text);
                        ui.add(egui::Label::new(version).selectable(true));
                        ui.add(egui::Label::new(words(&release.date, c.muted)).selectable(false));
                        if let Some(tag) = &release.tag {
                            Status::new().kind(tag.kind).label(&tag.label).show(ui);
                        }
                    });
                    ui.add_space(HEAD_GAPS.1);
                    for (kind, text) in &release.lines {
                        ui.add_space(LINE_PAD);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = vec2(LINE_GAP, 0.0);
                            let tag = Tag::new(kind.word());
                            match kind {
                                LineKind::Feat => tag.tone(Tone::Acc).show(ui),
                                LineKind::Fix => tag.show(ui),
                            };
                            ui.add(
                                egui::Label::new(words(text, c.text))
                                    .wrap()
                                    .selectable(false),
                            );
                        });
                        ui.add_space(LINE_PAD);
                    }
                }
                ui.add_space(tokens::GAP_M - rise);
            });
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "What\u{2019}s new";
    DEMO_NEW = "0.6.0";
    DEMO_NEW_DATE = "21 Nov";
    DEMO_NEW_TAG = "With the update";
    DEMO_UNDO = "Undo the last change";
    DEMO_RETICLE = "The reticle sits on the stock sights";
    DEMO_OLD = "0.5.0";
    DEMO_OLD_DATE = "19 Nov";
    DEMO_OLD_TAG = "Installed";
    DEMO_LOD = "LOD built in the app";
});

/// The releases of the gallery demo.
fn demo_releases() -> Vec<Release> {
    vec![
        Release::new(
            DEMO_NEW,
            DEMO_NEW_DATE,
            vec![
                (LineKind::Feat, DEMO_UNDO.to_owned()),
                (LineKind::Fix, DEMO_RETICLE.to_owned()),
            ],
        )
        .tag(DEMO_NEW_TAG, status::Kind::Info),
        Release::new(
            DEMO_OLD,
            DEMO_OLD_DATE,
            vec![(LineKind::Feat, DEMO_LOD.to_owned())],
        )
        .tag(DEMO_OLD_TAG, status::Kind::Ok),
    ]
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Changelog::new(&demo_releases()).title(DEMO_TITLE).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_line_is_a_feature_or_a_fix_and_the_fade_slows_down() {
        assert_eq!(LineKind::Feat.word(), FEATURE);
        assert_eq!(LineKind::Fix.word(), FIX);
        testing::assert_close(eased(0.0), 0.0);
        testing::assert_close(eased(0.5), 0.75);
        testing::assert_close(eased(1.0), 1.0);
        testing::assert_close(eased(4.0), 1.0);
        let plain = Release::new("1.0.0", "1 Jan", Vec::new());
        assert_eq!(plain.tag, None);
        let tagged = plain.tag("Installed", status::Kind::Ok);
        assert_eq!(tagged.tag.map(|t| t.kind), Some(status::Kind::Ok));
    }

    #[test]
    fn each_release_has_its_head_and_its_lines_under_the_title() {
        let c = tokens::Colors::of(theme::Display::default());
        let releases = demo_releases();
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.label("Above");
            Changelog::new(&releases).title("What is new").show(ui);
        });
        h.run_steps(3);
        let above = h.get_by_label("Above").rect();
        let title = h.get_by_label("What is new").rect();
        testing::assert_close(title.left(), above.left() + f32::from(PAD.2));
        testing::assert_close(title.top(), above.bottom() + PAD.0 + TITLE_GAP);
        assert_eq!(testing::text_colour(&h, "What is new"), Some(c.muted));
        let version = h.get_by_label(DEMO_NEW).rect();
        testing::assert_close(version.left(), title.left());
        assert!(version.top() >= title.bottom() + TITLE_GAP + HEAD_GAPS.0 - 0.1);
        let date = h.get_by_label(DEMO_NEW_DATE).rect();
        testing::assert_close(date.left(), version.right() + HEAD_GAP);
        assert_eq!(testing::text_colour(&h, DEMO_NEW_DATE), Some(c.muted));
        let status = h.get_by_label(DEMO_NEW_TAG).rect();
        testing::assert_close(status.left(), date.right() + HEAD_GAP);
        let tags = h
            .get_all_by_role_and_label(egui::Role::Label, FEATURE)
            .count();
        assert_eq!(tags, 2);
        let fix = testing::node(&h, egui::Role::Label, FIX).rect();
        let text = h.get_by_label(DEMO_RETICLE).rect();
        testing::assert_close(text.left(), fix.right() + LINE_GAP);
        testing::assert_close(text.center().y, fix.center().y);
        assert_eq!(testing::text_colour(&h, DEMO_RETICLE), Some(c.text));
        // The older release follows the lines of the newer one.
        let old = h.get_by_label(DEMO_OLD).rect();
        assert!(old.top() >= fix.bottom() + LINE_PAD + HEAD_GAPS.0 - 0.1);
        assert!(h.query_by_label(DEMO_OLD_TAG).is_some());
    }

    #[test]
    fn the_notes_end_in_place_and_stand_still_with_reduced_motion() {
        let releases = demo_releases();
        let add = |ui: &mut egui::Ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.label("Above");
            Changelog::new(&releases).show(ui);
        };
        let offset = |h: &egui_kittest::Harness<'_>| {
            h.get_by_label(DEMO_NEW).rect().top() - h.get_by_label("Above").rect().bottom()
        };
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let still = testing::harness_in(reduced, add);
        let at_rest = offset(&still);
        assert!(at_rest >= PAD.0 + HEAD_GAPS.0 - 0.1, "{at_rest}");
        let mut moving = testing::harness(add);
        moving.run_steps(4);
        testing::assert_close(offset(&moving), at_rest);
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(testing::text_colour(&moving, DEMO_UNDO), Some(c.text));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(h.query_by_label(DEMO_TITLE).is_some());
        assert!(h.query_by_label(DEMO_LOD).is_some());
    }
}
