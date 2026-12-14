// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTimeBar.vue`: the time bar: a label over the bar, then one line with the left text, the percent
//! in the middle and the right text; a legend when some were skipped or failed, and counts under it. The texts
//! come from the caller ([`fmt_t`], [`clock_t`] and [`eta_text`] are the demo's `time.ts`).
//!
//! The props are those of [`types::TimeBar`]: build the bar prop by prop, or from one with [`TimeBar::of`] (the
//! demo's `v-bind`).

use super::bar::{Bar, Done, Tone as BarTone};
use super::icon::Icon;
use super::row;
use super::tokens;
use super::types::{self, BarSeg, SegKind, TimeCount};
use eframe::egui::{self, Color32};
use std::sync::Arc;

crate::texts!(TEXTS {
    SKIPPED = "skipped";
    FAILED = "failed";
    ESTIMATING = "estimating";
    ALMOST_DONE = "almost done";
    LEFT = "left";
});

/// The gap between the lines of the time bar.
pub const GAP: f32 = 4.0;
/// The gap between two entries of the legend.
pub const LEGEND_GAP: f32 = 14.0;
/// The gap between two counts.
pub const COUNTS_GAP: f32 = 16.0;
/// The side of a dot of the legend.
pub const DOT: f32 = 8.0;
/// The side of a count's icon.
pub const COUNT_ICON: f32 = 14.0;
/// The text sizes in rem: the label, the texts under the bar, the legend and the counts.
const LABEL_REM: f32 = 0.9;
const SIDE_REM: f32 = 0.82;
const LEGEND_REM: f32 = 0.78;
const COUNTS_REM: f32 = 0.85;
/// The gap between a dot and its text, and between an icon and its count.
const LEAD_GAP: (f32, f32) = (5.0, 4.0);

/// A duration in words: `45s`, `4m 05s`, `1h 04m` (`fmtT`).
pub fn fmt_t(sec: f64) -> String {
    let s = sec.round().max(0.0) as u64;
    if s >= 3600 {
        format!("{}h {:02}m", s / 3600, s % 3600 / 60)
    } else if s >= 60 {
        format!("{}m {:02}s", s / 60, s % 60)
    } else {
        format!("{s}s")
    }
}

/// A duration as a clock: `4:05`, `1:04:05` (`clockT`).
pub fn clock_t(sec: f64) -> String {
    let s = sec.floor().max(0.0) as u64;
    let (h, m) = (s / 3600, s % 3600 / 60);
    if h > 0 {
        format!("{h}:{m:02}:{:02}", s % 60)
    } else {
        format!("{m}:{:02}", s % 60)
    }
}

/// The time left, `None` while it is not known yet (`etaText`).
pub fn eta_text(eta: Option<f64>) -> String {
    match eta {
        None => ESTIMATING.to_owned(),
        Some(eta) if eta <= 1.0 => ALMOST_DONE.to_owned(),
        Some(eta) => format!("{} {LEFT}", fmt_t(eta)),
    }
}

/// A number as the demo writes it: without a fraction when it has none.
fn number(value: f32) -> String {
    // An empty sum is a negative zero.
    let value = value + 0.0;
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

/// What stands before the text of a legend entry or a count.
#[derive(Debug, Clone, Copy)]
enum Lead {
    Dot(Color32),
    Icon(types::IconName, Color32),
}

/// One entry of a centred line: what stands before it, its text, and what a screen reader reads.
struct Entry {
    lead: Lead,
    galley: Arc<egui::Galley>,
    text: String,
}

/// The time bar (`UiTimeBar`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct TimeBar {
    bar: types::TimeBar,
    done: Option<Done>,
}

impl TimeBar {
    /// An empty time bar.
    pub fn new() -> Self {
        Self::default()
    }

    /// A time bar with every prop of `bar` (the demo's `v-bind="bar"`).
    pub fn of(bar: types::TimeBar) -> Self {
        Self { bar, done: None }
    }

    /// `label`: the line over the bar.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.bar.label = Some(label.into());
        self
    }

    /// `segs`: the segments of the bar.
    pub fn segs(mut self, segs: impl Into<Vec<BarSeg>>) -> Self {
        self.bar.segs = Some(segs.into());
        self
    }

    /// `total`: the bar's total; 100 without one.
    pub fn total(mut self, total: f32) -> Self {
        self.bar.total = Some(total);
        self
    }

    /// `pct`: the share done, 0 to 100, when there are no segments.
    pub fn pct(mut self, pct: f32) -> Self {
        self.bar.pct = Some(pct);
        self
    }

    /// `left`: the text under the left end.
    pub fn left(mut self, left: impl Into<String>) -> Self {
        self.bar.left = Some(left.into());
        self
    }

    /// `centre`: the text under the middle, in place of the percent.
    pub fn centre(mut self, centre: impl Into<String>) -> Self {
        self.bar.centre = Some(centre.into());
        self
    }

    /// `right`: the text under the right end.
    pub fn right(mut self, right: impl Into<String>) -> Self {
        self.bar.right = Some(right.into());
        self
    }

    /// `counts`: the counts under the bar.
    pub fn counts(mut self, counts: impl Into<Vec<TimeCount>>) -> Self {
        self.bar.counts = counts.into();
        self
    }

    /// `incomplete`: some parts are not counted.
    pub fn incomplete(mut self, incomplete: bool) -> Self {
        self.bar.incomplete = incomplete;
        self
    }

    /// `ind`: not knowing how long.
    pub fn ind(mut self, ind: bool) -> Self {
        self.bar.ind = ind;
        self
    }

    /// `skipLabel`: what the warn segment counts in the legend (skipped); empty leaves it out.
    pub fn skip_label(mut self, skip_label: impl Into<String>) -> Self {
        self.bar.skip_label = Some(skip_label.into());
        self
    }

    /// `done`: the colour of the done part when it is not the ok green (a job that failed or is paused).
    pub fn done(mut self, done: impl Into<Option<Done>>) -> Self {
        self.done = done.into();
        self
    }

    /// The bar's total: at least 1, 100 without one.
    fn full(&self) -> f32 {
        self.bar.total.unwrap_or(100.0).max(1.0)
    }

    fn segments(&self) -> &[BarSeg] {
        self.bar.segs.as_deref().unwrap_or(&[])
    }

    /// The text under the middle: the given one, the given percent, or the share of the segments that count.
    fn middle(&self) -> String {
        if let Some(centre) = &self.bar.centre {
            return centre.clone();
        }
        let pct = self.bar.pct.unwrap_or_else(|| {
            let got: f32 = self
                .segments()
                .iter()
                .filter(|s| s.kind != SegKind::Miss)
                .map(|s| s.size)
                .sum();
            (got / self.full() * 100.0).round()
        });
        format!("{} %", number(pct))
    }

    /// The size of the first segment that was skipped, and of the first that failed.
    fn skipped_and_failed(&self) -> (f32, f32) {
        let first = |kinds: &[SegKind]| {
            self.segments()
                .iter()
                .find(|s| kinds.contains(&s.kind))
                .map_or(0.0, |s| s.size)
        };
        (
            first(&[SegKind::Skip, SegKind::Hitch]),
            first(&[SegKind::Fail]),
        )
    }

    /// The legend: what was skipped, unless its label is empty, and what failed.
    fn legend(&self) -> Vec<(bool, String)> {
        let (skipped, failed) = self.skipped_and_failed();
        let mut entries = Vec::new();
        let label = self.bar.skip_label.as_deref().unwrap_or(SKIPPED);
        if skipped > 0.0 && !label.is_empty() {
            entries.push((false, format!("{label} {}", number(skipped))));
        }
        if failed > 0.0 {
            entries.push((true, format!("{FAILED} {}", number(failed))));
        }
        entries
    }

    /// Paints `entries` side by side, centred in a line of their own; entries that do not fit the width go on
    /// the lines under it.
    fn centred(ui: &mut egui::Ui, entries: Vec<Entry>, gap: f32) {
        let width_of = |entry: &Entry| {
            let lead = match entry.lead {
                Lead::Dot(_) => DOT + LEAD_GAP.0,
                Lead::Icon(..) => COUNT_ICON + LEAD_GAP.1,
            };
            lead + entry.galley.size().x
        };
        let room = ui.available_width();
        let mut lines: Vec<Vec<Entry>> = Vec::new();
        let mut used = 0.0_f32;
        for entry in entries {
            let width = width_of(&entry);
            match lines.last_mut() {
                Some(line) if used + gap + width <= room => {
                    used += gap + width;
                    line.push(entry);
                }
                _ => {
                    used = width;
                    lines.push(vec![entry]);
                }
            }
        }
        let mut n = 0;
        for line_entries in lines {
            let total: f32 = line_entries.iter().map(width_of).sum::<f32>()
                + gap * line_entries.len().saturating_sub(1) as f32;
            let height = line_entries
                .iter()
                .map(|entry| entry.galley.size().y)
                .fold(0.0, f32::max);
            let (line, response) =
                ui.allocate_exact_size(egui::vec2(room, height), egui::Sense::hover());
            let mid = line.center().y;
            let mut x = line.center().x - total / 2.0;
            for entry in line_entries {
                let width = width_of(&entry);
                let text_x = match entry.lead {
                    Lead::Dot(colour) => {
                        ui.painter()
                            .circle_filled(egui::pos2(x + DOT / 2.0, mid), DOT / 2.0, colour);
                        x + DOT + LEAD_GAP.0
                    }
                    Lead::Icon(name, colour) => {
                        let square = egui::Rect::from_min_size(
                            egui::pos2(x, mid - COUNT_ICON / 2.0),
                            egui::Vec2::splat(COUNT_ICON),
                        );
                        Icon::new(name).color(colour).paint(ui, square);
                        x + COUNT_ICON + LEAD_GAP.1
                    }
                };
                let size = entry.galley.size();
                ui.painter().galley(
                    egui::pos2(text_x, mid - size.y / 2.0),
                    entry.galley,
                    Color32::PLACEHOLDER,
                );
                let whole = egui::Rect::from_min_max(
                    egui::pos2(x, line.top()),
                    egui::pos2(x + width, line.bottom()),
                );
                row::text_node(ui, whole, response.id.with(n), &entry.text);
                x += width + gap;
                n += 1;
            }
        }
    }

    /// Draws the time bar and returns the response of the bar itself.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            let width = ui.available_width();
            if let Some(label) = self.bar.label.as_ref().filter(|l| !l.is_empty()) {
                let galley = row::wrapped(
                    ui,
                    label,
                    tokens::regular(ui, tokens::rem(LABEL_REM)),
                    c.muted,
                    width,
                );
                let size = galley.size();
                let (line, response) =
                    ui.allocate_exact_size(egui::vec2(width, size.y), egui::Sense::hover());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, label));
                let at = egui::pos2(line.center().x - size.x / 2.0, line.top());
                ui.painter().galley(at, galley, c.muted);
            }
            let mut bar = Bar::new()
                .segs(self.segments().to_vec())
                .total(self.full())
                .incomplete(self.bar.incomplete)
                .done(self.done)
                .thick(true);
            if self.bar.ind {
                bar = bar.tone(BarTone::Ind);
            }
            let response = bar.show(ui);

            // The line under the bar: the left text, the middle, the right text.
            let middle = self.middle();
            let centre = ui.painter().layout_no_wrap(
                middle.clone(),
                tokens::semibold(ui, tokens::FS),
                c.text,
            );
            let side_font = tokens::regular(ui, tokens::rem(SIDE_REM));
            let least = ui
                .painter()
                .layout_no_wrap("000".to_owned(), tokens::semibold(ui, tokens::FS), c.text)
                .size()
                .x;
            let centre_w = centre.size().x.max(least);
            let side_w = ((width - centre_w - 2.0 * tokens::GAP_L) / 2.0).max(0.0);
            let side = |text: &Option<String>| {
                text.as_ref().filter(|t| !t.is_empty()).map(|t| {
                    let format = row::text_format(side_font.clone(), c.muted);
                    (
                        row::one_line(ui, &[(t.as_str(), format)], side_w),
                        t.clone(),
                    )
                })
            };
            let (left, right) = (side(&self.bar.left), side(&self.bar.right));
            let height = [&left, &right]
                .into_iter()
                .flatten()
                .map(|(galley, _)| galley.size().y)
                .fold(centre.size().y, f32::max);
            let (line, under) =
                ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
            let mid = line.center().y;
            let centre_at = egui::pos2(
                line.center().x - centre.size().x / 2.0,
                mid - centre.size().y / 2.0,
            );
            row::text_node(
                ui,
                egui::Rect::from_min_size(centre_at, centre.size()),
                under.id.with("centre"),
                &middle,
            );
            ui.painter().galley(centre_at, centre, c.text);
            if let Some((galley, text)) = left {
                let at = egui::pos2(line.left(), mid - galley.size().y / 2.0);
                row::text_node(
                    ui,
                    egui::Rect::from_min_size(at, galley.size()),
                    under.id.with("left"),
                    &text,
                );
                ui.painter().galley(at, galley, c.muted);
            }
            if let Some((galley, text)) = right {
                let at = egui::pos2(line.right() - galley.size().x, mid - galley.size().y / 2.0);
                row::text_node(
                    ui,
                    egui::Rect::from_min_size(at, galley.size()),
                    under.id.with("right"),
                    &text,
                );
                ui.painter().galley(at, galley, c.muted);
            }

            // The legend and the counts.
            let legend = self.legend();
            if !legend.is_empty() {
                let font = tokens::regular(ui, tokens::rem(LEGEND_REM));
                let entries = legend
                    .into_iter()
                    .map(|(failed, text)| Entry {
                        lead: Lead::Dot(if failed { c.err } else { c.warn }),
                        galley: row::one_line(
                            ui,
                            &[(text.as_str(), row::text_format(font.clone(), c.muted))],
                            f32::INFINITY,
                        ),
                        text,
                    })
                    .collect();
                Self::centred(ui, entries, LEGEND_GAP);
            }
            if !self.bar.counts.is_empty() {
                let px = tokens::rem(COUNTS_REM);
                let entries = self
                    .bar
                    .counts
                    .iter()
                    .map(|count| {
                        let colour = count.tone.map_or(c.muted, |tone| tone.color(&c));
                        let number = count.count.to_string();
                        let label = format!(" {}", count.label);
                        Entry {
                            lead: Lead::Icon(count.icon, colour),
                            galley: row::one_line(
                                ui,
                                &[
                                    (
                                        number.as_str(),
                                        row::text_format(tokens::semibold(ui, px), colour),
                                    ),
                                    (
                                        label.as_str(),
                                        row::text_format(tokens::regular(ui, px), colour),
                                    ),
                                ],
                                f32::INFINITY,
                            ),
                            text: format!("{number}{label}"),
                        }
                    })
                    .collect();
                Self::centred(ui, entries, COUNTS_GAP);
            }
            response
        })
        .inner
    }
}

crate::texts!(DEMO {
    DEMO_FILE = "File 17 of 40";
    DEMO_SPEED = "3.8 of 9.6 GB";
    DEMO_INSTALLING = "Installing mods";
    DEMO_MOD = "Mod 18 of 60";
    DEMO_BUILDING = "Building LOD";
    DEMO_OBJECTS = "Objects";
    DEMO_COUNT = "30 of 100";
    DEMO_INSTALLED = "installed";
    DEMO_STOPPED = "Stopped";
    DEMO_STOPPED_AT = "83 of 100";
    DEMO_NOT_COUNTED = "left out";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::types::{IconName, Tone};
    ui.spacing_mut().item_spacing.y = tokens::GAP_L;
    TimeBar::new()
        .segs([BarSeg::new(SegKind::Ok, 16.0)])
        .total(40.0)
        .left(DEMO_FILE)
        .right(format!("{DEMO_SPEED} \u{b7} {}", eta_text(Some(140.0))))
        .show(ui);
    TimeBar::new()
        .label(DEMO_INSTALLING)
        .segs([BarSeg::new(SegKind::Ok, 17.0)])
        .total(60.0)
        .left(DEMO_MOD)
        .right(eta_text(Some(80.0)))
        .show(ui);
    TimeBar::new()
        .label(DEMO_BUILDING)
        .ind(true)
        .left(DEMO_OBJECTS)
        .right(eta_text(None))
        .show(ui);
    TimeBar::new()
        .pct(30.0)
        .segs([BarSeg::new(SegKind::Ok, 30.0)])
        .centre(DEMO_COUNT)
        .right(clock_t(245.0))
        .show(ui);
    TimeBar::new()
        .segs([
            BarSeg::new(SegKind::Ok, 54.0),
            BarSeg::new(SegKind::Hitch, 6.0),
        ])
        .counts([
            TimeCount {
                icon: IconName::Ok,
                count: 54,
                label: DEMO_INSTALLED.to_owned(),
                tone: None,
            },
            TimeCount {
                icon: IconName::Warn,
                count: 6,
                label: SKIPPED.to_owned(),
                tone: Some(Tone::Warn),
            },
        ])
        .show(ui);
    TimeBar::new()
        .segs([
            BarSeg::new(SegKind::Ok, 80.0),
            BarSeg::new(SegKind::Fail, 3.0),
            BarSeg::new(SegKind::Skip, 2.0),
        ])
        .incomplete(true)
        .skip_label(DEMO_NOT_COUNTED)
        .done(Done::Err)
        .left(DEMO_STOPPED)
        .right(DEMO_STOPPED_AT)
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::types::{IconName, Tone};
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_time_texts_follow_the_demo() {
        assert_eq!(fmt_t(45.0), "45s");
        assert_eq!(fmt_t(245.0), "4m 05s");
        assert_eq!(fmt_t(3840.0), "1h 04m");
        assert_eq!(fmt_t(-3.0), "0s");
        assert_eq!(clock_t(245.9), "4:05");
        assert_eq!(clock_t(3845.0), "1:04:05");
        assert_eq!(clock_t(-1.0), "0:00");
        assert_eq!(eta_text(None), "estimating");
        assert_eq!(eta_text(Some(1.0)), "almost done");
        assert_eq!(eta_text(Some(245.0)), "4m 05s left");
        assert_eq!(number(6.0), "6");
        assert_eq!(number(2.5), "2.5");
    }

    #[test]
    fn the_middle_is_the_given_text_the_given_percent_or_the_share_that_counts() {
        let segs = [
            BarSeg::new(SegKind::Ok, 15.0),
            BarSeg::new(SegKind::Miss, 20.0),
            BarSeg::new(SegKind::Fail, 5.0),
        ];
        assert_eq!(TimeBar::new().middle(), "0 %");
        assert_eq!(
            TimeBar::new().segs(segs.clone()).total(40.0).middle(),
            "50 %"
        );
        assert_eq!(TimeBar::new().segs(segs.clone()).middle(), "20 %");
        assert_eq!(TimeBar::new().segs(segs.clone()).pct(42.0).middle(), "42 %");
        assert_eq!(
            TimeBar::new().pct(42.0).centre("30 of 100").middle(),
            "30 of 100"
        );
        assert_eq!(TimeBar::new().total(0.0).full(), 1.0);
    }

    #[test]
    fn the_legend_names_what_was_skipped_and_what_failed() {
        let bar = |segs: Vec<BarSeg>| TimeBar::new().segs(segs);
        assert!(bar(vec![BarSeg::new(SegKind::Ok, 5.0)]).legend().is_empty());
        let both = bar(vec![
            BarSeg::new(SegKind::Hitch, 6.0),
            BarSeg::new(SegKind::Skip, 9.0),
            BarSeg::new(SegKind::Fail, 3.0),
        ]);
        assert_eq!(
            both.legend(),
            [
                (false, "skipped 6".to_owned()),
                (true, "failed 3".to_owned())
            ]
        );
        assert_eq!(
            both.clone().skip_label("left out").legend()[0].1,
            "left out 6"
        );
        assert_eq!(
            both.skip_label("").legend(),
            [(true, "failed 3".to_owned())]
        );
    }

    #[test]
    fn the_bar_is_thick_and_reports_its_value_and_the_texts_stand_under_its_ends() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            TimeBar::new()
                .label("Installing mods")
                .segs([BarSeg::new(SegKind::Ok, 17.0)])
                .total(60.0)
                .left("Mod 18 of 60")
                .right("1m 20s left")
                .show(ui);
        });
        h.run_steps(2);
        let bar = h.get_by_role(egui::Role::ProgressIndicator);
        testing::assert_close(bar.rect().height(), crate::ui::bar::HEIGHT_THICK);
        assert_eq!(bar.accesskit_node().numeric_value(), Some(17.0));
        assert_eq!(bar.accesskit_node().max_numeric_value(), Some(60.0));
        let bar = bar.rect();
        let rect = |text: &str| h.get_by_role_and_label(egui::Role::Label, text).rect();
        let label = rect("Installing mods");
        testing::assert_close(bar.top() - label.bottom(), GAP);
        let (left, centre, right) = (rect("Mod 18 of 60"), rect("28 %"), rect("1m 20s left"));
        testing::assert_close(left.left(), bar.left());
        testing::assert_close(right.right(), bar.right());
        testing::assert_close(centre.center().x, bar.center().x);
        assert!(left.top() >= bar.bottom() + GAP - 0.1);
        assert_eq!(testing::text_colour(&h, "Installing mods"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "Mod 18 of 60"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "28 %"), Some(c.text));
    }

    #[test]
    fn the_legend_and_the_counts_are_centred_under_the_bar_in_their_tones() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            let bar = types::TimeBar {
                segs: Some(vec![
                    BarSeg::new(SegKind::Ok, 54.0),
                    BarSeg::new(SegKind::Hitch, 6.0),
                    BarSeg::new(SegKind::Fail, 2.0),
                ]),
                counts: vec![
                    TimeCount {
                        icon: IconName::Ok,
                        count: 54,
                        label: "installed".to_owned(),
                        tone: Some(Tone::Ok),
                    },
                    TimeCount {
                        icon: IconName::Warn,
                        count: 6,
                        label: "by hand".to_owned(),
                        tone: None,
                    },
                ],
                ind: true,
                ..types::TimeBar::default()
            };
            TimeBar::of(bar).done(Done::Muted).show(ui);
        });
        h.run_steps(2);
        let rect = |text: &str| h.get_by_role_and_label(egui::Role::Label, text).rect();
        let (skipped, failed) = (rect("skipped 6"), rect("failed 2"));
        testing::assert_close(failed.left() - skipped.right(), LEGEND_GAP);
        let middle = testing::SIZE[0] / 2.0;
        testing::assert_close(f32::midpoint(skipped.left(), failed.right()), middle);
        let (installed, by_hand) = (rect("54 installed"), rect("6 by hand"));
        testing::assert_close(by_hand.left() - installed.right(), COUNTS_GAP);
        testing::assert_close(f32::midpoint(installed.left(), by_hand.right()), middle);
        assert!(installed.top() >= skipped.bottom());
        assert_eq!(testing::text_colour(&h, "54 installed"), Some(c.ok));
        assert_eq!(testing::text_colour(&h, "6 by hand"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "skipped 6"), Some(c.muted));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
