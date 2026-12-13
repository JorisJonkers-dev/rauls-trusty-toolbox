// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiBar.vue`: the progress bar, the one bar everything draws: plain (`p` from 0 to 1 with a tone) or
//! segments (`segs` in a `total`, for a group header or a job).
//!
//! The bar is as wide as the room it is given, so in a group header it takes what is left in the middle. The
//! stripes of the track are drawn square into the rounded track: at the two ends they are cut by the track's
//! straight edge, not by its 4 px corner.

use super::tokens::{self, Colors};
use super::types::{BarSeg, SegKind};
use eframe::egui::{self, Color32, Stroke};

/// The height of the bar.
pub const HEIGHT: f32 = 8.0;
/// The height of a thick bar (the bar of a time bar).
pub const HEIGHT_THICK: f32 = 10.0;
/// The least share of the track a segment takes, in percent.
pub const MIN_SHARE: f32 = 0.6;
/// The least value a plain bar shows, of 100.
pub const MIN_PLAIN: f32 = 2.0;
/// The share of the track the running block of an indeterminate bar takes.
pub const IND_SHARE: f32 = 0.3;
/// The width of one stripe of the track, and of a track with parts that are not counted.
const STRIPE: (f32, f32) = (6.0, 5.0);

/// `tone`: what a plain bar says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    /// A warning: amber.
    Warn,
    /// An error: red.
    Err,
    /// Not knowing how long: a block runs along the track.
    Ind,
}

/// `done`: the colour of the done part when it is not the ok green (a job that failed or is paused).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Done {
    /// Red.
    Err,
    /// Muted.
    Muted,
}

/// The progress bar (`UiBar`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Bar {
    p: f32,
    tone: Option<Tone>,
    segs: Option<Vec<BarSeg>>,
    total: Option<f32>,
    incomplete: bool,
    done: Option<Done>,
    thick: bool,
}

/// What the bar shows: its total, its segments and its value.
#[derive(Debug, Clone, PartialEq)]
struct Model {
    total: f32,
    segs: Vec<BarSeg>,
    now: f32,
}

/// A number as the demo writes it: without a fraction when it has none.
fn number(value: f32) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

impl Bar {
    /// An empty plain bar.
    pub fn new() -> Self {
        Self::default()
    }

    /// `p`: the share done of a plain bar, from 0 to 1.
    pub fn p(mut self, p: f32) -> Self {
        self.p = p;
        self
    }

    /// `tone`: what a plain bar says; without one it is in the accent.
    pub fn tone(mut self, tone: impl Into<Option<Tone>>) -> Self {
        self.tone = tone.into();
        self
    }

    /// `segs`: the segments of the bar, side by side.
    pub fn segs(mut self, segs: impl Into<Vec<BarSeg>>) -> Self {
        self.segs = Some(segs.into());
        self
    }

    /// `total`: what the segments are a share of; 100 without one.
    pub fn total(mut self, total: f32) -> Self {
        self.total = Some(total);
        self
    }

    /// `incomplete`: some parts are not counted: the track is warm.
    pub fn incomplete(mut self, incomplete: bool) -> Self {
        self.incomplete = incomplete;
        self
    }

    /// `done`: the colour of the done part when it is not the ok green.
    pub fn done(mut self, done: impl Into<Option<Done>>) -> Self {
        self.done = done.into();
        self
    }

    /// `thick`: 10 px high in place of 8 px.
    pub fn thick(mut self, thick: bool) -> Self {
        self.thick = thick;
        self
    }

    /// The total, the segments and the value of the bar.
    fn model(&self) -> Model {
        if let Some(segs) = &self.segs {
            return Model {
                total: self.total.unwrap_or(100.0).max(1.0),
                segs: segs.clone(),
                now: segs
                    .iter()
                    .filter(|s| s.kind != SegKind::Miss)
                    .map(|s| s.size)
                    .sum(),
            };
        }
        let kind = match self.tone {
            Some(Tone::Err) => SegKind::Fail,
            Some(Tone::Warn) => SegKind::Skip,
            _ => SegKind::Ready,
        };
        let value = (self.p * 100.0).round().max(MIN_PLAIN);
        Model {
            total: 100.0,
            segs: vec![BarSeg::new(kind, value)],
            now: value,
        }
    }

    /// The colour of a segment of `kind`.
    fn colour(&self, kind: SegKind, c: &Colors) -> Color32 {
        match kind {
            SegKind::Ok | SegKind::Done => match self.done {
                Some(Done::Err) => c.err,
                Some(Done::Muted) => c.muted,
                None => c.ok,
            },
            SegKind::Hand | SegKind::Hitch | SegKind::Skip => c.warn,
            SegKind::Fail => c.err,
            SegKind::There => c.info,
            SegKind::Got => c.muted,
            SegKind::Ready | SegKind::Miss => c.accent,
        }
    }

    /// The parts that are drawn: the share of the track, the colour and the tooltip of each segment above zero.
    fn parts(&self, c: &Colors) -> Vec<(f32, Color32, Option<String>)> {
        let model = self.model();
        model
            .segs
            .iter()
            .filter(|s| s.size > 0.0)
            .map(|s| {
                let share = (s.size / model.total * 100.0).max(MIN_SHARE) / 100.0;
                let title = s
                    .label
                    .as_ref()
                    .map(|label| format!("{label}: {}", number(s.size)));
                (share, self.colour(s.kind, c), title)
            })
            .collect()
    }

    /// Where the running block of an indeterminate bar starts, as a share of the track.
    fn ind_left(ui: &egui::Ui) -> f32 {
        let motion = tokens::motion(ui);
        if let Some(park) = motion.indeterminate_park {
            return park;
        }
        ui.ctx().request_repaint();
        let period = f64::from(motion.slide_period);
        let phase = (ui.input(|i| i.time) / period).fract() as f32;
        // Ease-in-out, as the demo's keyframes.
        let eased = phase * phase * (3.0 - 2.0 * phase);
        -IND_SHARE + (1.0 + IND_SHARE) * eased
    }

    /// The stripes of the track at 135 degrees, inside `inner`.
    fn paint_track(&self, ui: &egui::Ui, inner: egui::Rect, c: &Colors) {
        let (stripe, first, second) = if self.incomplete {
            (
                STRIPE.1,
                tokens::alpha(c.warn, 55.0),
                tokens::alpha(c.warn, 18.0),
            )
        } else {
            (STRIPE.0, c.sel, c.raise2)
        };
        let painter = ui.painter().with_clip_rect(inner);
        painter.rect_filled(inner, 0.0, second);
        // A stripe is `stripe` wide across, so along the track it is wider by the square root of two.
        let along = stripe * std::f32::consts::SQRT_2;
        let lean = inner.height();
        let mut x = inner.left() - lean;
        while x < inner.right() {
            let points = vec![
                egui::pos2(x + lean, inner.top()),
                egui::pos2(x + lean + along, inner.top()),
                egui::pos2(x + along, inner.bottom()),
                egui::pos2(x, inner.bottom()),
            ];
            painter.add(egui::Shape::convex_polygon(points, first, Stroke::NONE));
            x += 2.0 * along;
        }
    }

    /// Draws the bar and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let height = if self.thick { HEIGHT_THICK } else { HEIGHT };
        let size = egui::vec2(ui.available_width(), height);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        let model = self.model();
        let (total, now) = (f64::from(model.total), f64::from(model.now));
        response.widget_info(|| {
            let mut info = egui::WidgetInfo::new(egui::Role::ProgressIndicator);
            info.value = Some(now);
            info
        });
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(total);
        });
        let mut title = None;
        if ui.is_rect_visible(rect) {
            // The outline is a real border, so the parts fill the inside of the track and never paint over it.
            let inner = rect.shrink(1.0);
            self.paint_track(ui, inner, &c);
            let painter = ui.painter().with_clip_rect(inner);
            if self.tone == Some(Tone::Ind) {
                let left = inner.left() + Self::ind_left(ui) * inner.width();
                let block = egui::Rect::from_min_size(
                    egui::pos2(left, inner.top()),
                    egui::vec2(IND_SHARE * inner.width(), inner.height()),
                );
                painter.rect_filled(block, 0.0, c.accent);
            } else {
                let time = tokens::motion(ui).progress_width;
                let pointer = response.hover_pos();
                let mut left = inner.left();
                for (n, (share, colour, label)) in self.parts(&c).into_iter().enumerate() {
                    let width = ui.ctx().animate_value_with_time(
                        response.id.with(("part", n)),
                        share * inner.width(),
                        time,
                    );
                    let part = egui::Rect::from_min_size(
                        egui::pos2(left, inner.top()),
                        egui::vec2(width, inner.height()),
                    );
                    painter.rect_filled(part, 0.0, colour);
                    if pointer.is_some_and(|at| part.x_range().contains(at.x)) {
                        title = label;
                    }
                    left += width;
                }
            }
            ui.painter().rect_stroke(
                rect,
                tokens::R_BAR,
                Stroke::new(1.0, c.line),
                egui::StrokeKind::Inside,
            );
        }
        match title {
            Some(title) => response.on_hover_text_at_pointer(title),
            None => response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_INSTALLED = "Installed";
    DEMO_READY = "Ready";
    DEMO_MANUAL = "Manual";
    DEMO_FAILED = "Failed";
    DEMO_THERE = "Already there";
    DEMO_GOT = "Downloaded";
    DEMO_MISSING = "Missing";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.set_max_width(420.0);
    ui.spacing_mut().item_spacing.y = tokens::GAP_M;
    Bar::new().p(0.4).show(ui);
    Bar::new().p(0.7).tone(Tone::Warn).show(ui);
    Bar::new().p(0.25).tone(Tone::Err).show(ui);
    Bar::new().tone(Tone::Ind).show(ui);
    let segs = vec![
        BarSeg::new(SegKind::Ok, 8.0).label(DEMO_INSTALLED),
        BarSeg::new(SegKind::Ready, 4.0).label(DEMO_READY),
        BarSeg::new(SegKind::Hand, 2.0).label(DEMO_MANUAL),
        BarSeg::new(SegKind::Fail, 1.0).label(DEMO_FAILED),
        BarSeg::new(SegKind::There, 2.0).label(DEMO_THERE),
        BarSeg::new(SegKind::Got, 3.0).label(DEMO_GOT),
        BarSeg::new(SegKind::Miss, 2.0).label(DEMO_MISSING),
    ];
    Bar::new().segs(segs.clone()).total(30.0).show(ui);
    Bar::new()
        .segs(segs.clone())
        .total(30.0)
        .incomplete(true)
        .thick(true)
        .show(ui);
    Bar::new()
        .segs(segs.clone())
        .total(30.0)
        .done(Done::Err)
        .show(ui);
    Bar::new().segs(segs).total(30.0).done(Done::Muted).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn dark() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn a_plain_bar_is_one_segment_of_a_hundred_in_the_kind_of_its_tone() {
        let plain = Bar::new().p(0.4).model();
        assert_eq!(plain.total, 100.0);
        assert_eq!(plain.segs, [BarSeg::new(SegKind::Ready, 40.0)]);
        assert_eq!(plain.now, 40.0);
        assert_eq!(Bar::new().model().now, MIN_PLAIN, "never less than two");
        let warn = Bar::new().p(0.704).tone(Tone::Warn).model();
        assert_eq!(warn.segs, [BarSeg::new(SegKind::Skip, 70.0)]);
        let err = Bar::new().p(1.0).tone(Tone::Err).model();
        assert_eq!(err.segs, [BarSeg::new(SegKind::Fail, 100.0)]);
        let ind = Bar::new().tone(Tone::Ind).tone(None).model();
        assert_eq!(ind.segs[0].kind, SegKind::Ready);
    }

    #[test]
    fn segments_count_towards_the_value_except_what_is_missing() {
        let segs = [
            BarSeg::new(SegKind::Ok, 8.0),
            BarSeg::new(SegKind::Miss, 2.0),
            BarSeg::new(SegKind::Fail, 1.5),
        ];
        let model = Bar::new().segs(segs.clone()).total(30.0).model();
        assert_eq!((model.total, model.now), (30.0, 9.5));
        let model = Bar::new().segs(segs.clone()).model();
        assert_eq!(model.total, 100.0);
        assert_eq!(Bar::new().segs(segs).total(0.0).model().total, 1.0);
    }

    #[test]
    fn a_part_is_as_wide_as_its_share_and_says_its_label_and_size() {
        let c = dark();
        let segs = [
            BarSeg::new(SegKind::Ok, 10.0).label("Installed"),
            BarSeg::new(SegKind::Ready, 0.0),
            BarSeg::new(SegKind::Got, 0.01),
            BarSeg::new(SegKind::Fail, 2.5).label("Failed"),
        ];
        let parts = Bar::new().segs(segs).total(40.0).parts(&c);
        assert_eq!(
            parts,
            [
                (0.25, c.ok, Some("Installed: 10".to_owned())),
                (MIN_SHARE / 100.0, c.muted, None),
                (0.0625, c.err, Some("Failed: 2.5".to_owned())),
            ]
        );
        assert_eq!(number(3.0), "3");
        assert_eq!(number(0.5), "0.5");
    }

    #[test]
    fn every_kind_has_its_colour_and_done_recolours_the_ok_part() {
        let c = dark();
        let bar = Bar::new();
        assert_eq!(bar.colour(SegKind::Ok, &c), c.ok);
        assert_eq!(bar.colour(SegKind::Done, &c), c.ok);
        assert_eq!(bar.colour(SegKind::Ready, &c), c.accent);
        assert_eq!(bar.colour(SegKind::Miss, &c), c.accent);
        for kind in [SegKind::Hand, SegKind::Hitch, SegKind::Skip] {
            assert_eq!(bar.colour(kind, &c), c.warn);
        }
        assert_eq!(bar.colour(SegKind::Fail, &c), c.err);
        assert_eq!(bar.colour(SegKind::There, &c), c.info);
        assert_eq!(bar.colour(SegKind::Got, &c), c.muted);
        let failed = Bar::new().done(Done::Err);
        assert_eq!(failed.colour(SegKind::Ok, &c), c.err);
        assert_eq!(failed.colour(SegKind::Ready, &c), c.accent);
        let paused = Bar::new().done(Done::Muted);
        assert_eq!(paused.colour(SegKind::Done, &c), c.muted);
    }

    #[test]
    fn the_bar_is_a_progress_bar_with_its_value_and_range_as_wide_as_its_room() {
        let h = testing::harness(|ui| {
            ui.set_max_width(300.0);
            let segs = [
                BarSeg::new(SegKind::Ok, 8.0),
                BarSeg::new(SegKind::Miss, 2.0),
            ];
            Bar::new().segs(segs).total(30.0).show(ui);
        });
        let node = h.get_by_role(egui::Role::ProgressIndicator);
        testing::assert_close(node.rect().width(), 300.0);
        testing::assert_close(node.rect().height(), HEIGHT);
        let data = node.accesskit_node();
        assert_eq!(data.numeric_value(), Some(8.0));
        assert_eq!(data.min_numeric_value(), Some(0.0));
        assert_eq!(data.max_numeric_value(), Some(30.0));
    }

    #[test]
    fn the_parts_are_painted_side_by_side_inside_the_border() {
        let c = dark();
        let h = testing::harness(|ui| {
            ui.set_max_width(202.0);
            let segs = [
                BarSeg::new(SegKind::Ok, 50.0),
                BarSeg::new(SegKind::Fail, 25.0),
            ];
            Bar::new().segs(segs).thick(true).show(ui);
        });
        let bar = h.get_by_role(egui::Role::ProgressIndicator).rect();
        testing::assert_close(bar.height(), HEIGHT_THICK);
        let rects = testing::rects(&h);
        let ok = rects.iter().find(|r| r.fill == c.ok).unwrap().rect;
        let fail = rects.iter().find(|r| r.fill == c.err).unwrap().rect;
        testing::assert_close(ok.left(), bar.left() + 1.0);
        testing::assert_close(ok.width(), 100.0);
        testing::assert_close(fail.left(), ok.right());
        testing::assert_close(fail.width(), 50.0);
        testing::assert_close(ok.height(), HEIGHT_THICK - 2.0);
        assert!(rects.iter().any(|r| r.stroke.color == c.line));
        assert!(testing::painted(&h, c.raise2), "the track");
    }

    #[test]
    fn a_track_with_parts_that_are_not_counted_is_warm() {
        let c = dark();
        let h = testing::harness(|ui| {
            Bar::new().p(0.5).incomplete(true).show(ui);
        });
        assert!(testing::painted(&h, tokens::alpha(c.warn, 18.0)));
        assert!(!testing::painted(&h, c.raise2));
    }

    #[test]
    fn an_indeterminate_bar_runs_and_parks_with_reduced_motion() {
        let c = dark();
        let mut lefts = Vec::new();
        let mut h = testing::harness(|ui| {
            lefts.push(Bar::ind_left(ui));
            Bar::new().tone(Tone::Ind).show(ui);
        });
        h.run_steps(4);
        assert!(testing::painted(&h, c.accent));
        drop(h);
        assert!(lefts.iter().all(|l| (-IND_SHARE..=1.0).contains(l)));
        assert!(
            lefts.windows(2).any(|w| (w[0] - w[1]).abs() > 0.01),
            "{lefts:?}"
        );
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut parked = Vec::new();
        let mut h = testing::harness_in(reduced, |ui| {
            parked.push(Bar::ind_left(ui));
            Bar::new().tone(Tone::Ind).show(ui);
        });
        h.run();
        drop(h);
        assert!(parked.iter().all(|l| *l == 0.35));
    }

    #[test]
    fn the_pointer_over_a_part_names_it() {
        let mut h = testing::harness(|ui| {
            ui.set_max_width(200.0);
            let segs = [BarSeg::new(SegKind::Ok, 100.0).label("Installed")];
            Bar::new().segs(segs).show(ui);
        });
        assert!(h.query_by_role(egui::Role::Tooltip).is_none());
        h.get_by_role(egui::Role::ProgressIndicator).hover();
        h.run_steps(4);
        // The bar itself carries the same words as its name, so the tip is looked up as a tip.
        let tip = h.get_by_role(egui::Role::Tooltip);
        assert!(tip.query_by_label("Installed: 100").is_some());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
