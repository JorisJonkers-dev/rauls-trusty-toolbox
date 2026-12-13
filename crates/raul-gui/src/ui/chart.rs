// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiChart.vue` and `chart.ts`: the history chart. The average line, the 1 % low dashed, and markers
//! between runs (the version changed, the settings changed), each with its tooltip; the legend under it when there are
//! markers. Clicking a point picks its run.
//!
//! The demo draws on a 680 by 200 grid that is scaled to the width it gets; so does this, text included.
//!
//! Not ported: `menu.act`, `menu.arg`, `menu.k` (hooks of the demo's legacy script). A run that opens a menu says so
//! with [`ChartRun::menu`], and the page anchors its menu to [`ChartOutput::anchor`].

use super::empty::Empty;
use super::tokens::{self, Colors};
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    ONE_RUN = "Run the benchmark twice to see a history.";
    NO_RUNS = "Run a benchmark to fill this in.";
    LEGEND = "Legend";
    LEGEND_RUN = "Run: average fps";
    LEGEND_LOW = "1 % low";
    LEGEND_EV = "Version changed";
    LEGEND_CH = "Settings changed";
});

/// The width of the grid the chart is drawn on.
pub const W: f32 = 680.0;
/// The height of the grid the chart is drawn on.
pub const H: f32 = 200.0;
/// The room left of the plot, for the values of the axis.
pub const L: f32 = 34.0;
/// The room right of the plot.
pub const R: f32 = 24.0;
/// The room over the plot, for the heads of the markers.
pub const T: f32 = 18.0;
/// The room under the plot, for the labels of the runs.
pub const B: f32 = 42.0;
/// The text size on the grid.
pub const TEXT: f32 = 11.0;
/// The radius of a point, of the current run's point, and of a point that is looked at.
pub const POINT: (f32, f32, f32) = (4.5, 6.0, 7.0);
/// The radius of the area around a point that takes the click.
pub const POINT_HIT: f32 = 12.0;
/// The radius of a marker's head, and of one that is looked at.
pub const MARK: (f32, f32) = (4.0, 6.0);
/// The width of the line of a marker that is looked at.
pub const MARK_LOOKED: f32 = 3.5;
/// The width of the average line and of the 1 % low line.
pub const LINES: (f32, f32) = (2.4, 1.6);
/// The gap between the entries of the legend.
pub const LEGEND_GAP: f32 = 16.0;
/// The room over the legend.
pub const LEGEND_TOP: f32 = 6.0;
/// The width of the line before an entry of the legend.
pub const SWATCH: f32 = 14.0;
/// The most grid lines the axis gets.
const TICKS: usize = 6;
/// The width one letter of a label is reckoned at.
const LETTER: f32 = 6.5;

/// The grid lines of an axis that holds `lo..hi` (`niceTicks` in `chart.ts`): at most `max` (2 or more) round values
/// (1, 2 or 5 times a power of ten), the first at or below `lo` and the last at or above `hi`; a flat series gets room
/// around it.
pub fn nice_ticks(mut lo: f64, mut hi: f64, max: usize) -> Vec<f64> {
    if hi - lo < 1e-9 {
        let pad = (lo.abs() * 0.1).max(1.0);
        lo = (lo - pad).max(0.0);
        hi += pad;
    }
    let max = max.max(2);
    let raw = (hi - lo) / (max - 1) as f64;
    let pw = 10_f64.powf(raw.log10().floor());
    let mut step = [1.0, 2.0, 5.0, 10.0]
        .map(|m| m * pw)
        .into_iter()
        .find(|v| *v >= raw * (1.0 - 1e-9))
        .unwrap_or(10.0 * pw);
    for _ in 0..40 {
        let first = (lo / step + 1e-9).floor();
        let last = (hi / step - 1e-9).ceil();
        let count = (last - first + 1.0) as usize;
        if count <= max {
            return (0..count)
                .map(|n| precise((first + n as f64) * step))
                .collect();
        }
        // From 1 to 2, from 2 to 5 and from 5 to 10 times the power of ten.
        let lead = (step / 10_f64.powf(step.log10().floor())).round();
        step *= if (2.0..5.0).contains(&lead) { 2.5 } else { 2.0 };
    }
    vec![lo, hi]
}

/// `v` to twelve significant digits (`toPrecision(12)`): a sum of steps without its rounding noise.
fn precise(v: f64) -> f64 {
    format!("{v:.11e}").parse().unwrap_or(v)
}

/// One run of the history (`ChartRun`).
#[derive(Debug, Clone, PartialEq)]
pub struct ChartRun {
    /// The average frame rate.
    pub avg: f64,
    /// The 1 % low.
    pub low: f64,
    /// The tooltip and the name of its point.
    pub tip: String,
    /// The label under its point.
    pub label: String,
    /// The run that is shown now.
    pub cur: bool,
    /// A click on its point opens a menu.
    pub menu: bool,
}

impl ChartRun {
    /// A run with its average, its 1 % low, its tooltip and the label under its point.
    pub fn new(avg: f64, low: f64, tip: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            avg,
            low,
            tip: tip.into(),
            label: label.into(),
            cur: false,
            menu: false,
        }
    }

    /// The run that is shown now or not.
    #[must_use]
    pub fn cur(mut self, cur: bool) -> Self {
        self.cur = cur;
        self
    }

    /// A click on its point opens a menu or not.
    #[must_use]
    pub fn menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }
}

/// What changed between two runs (`kind` of a `ChartMark`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarkKind {
    /// `ev`: the version changed.
    Ev,
    /// `ch`: the settings changed.
    Ch,
}

impl MarkKind {
    /// The colour of the marker.
    fn color(self, c: &Colors) -> Color32 {
        match self {
            MarkKind::Ev => c.info,
            MarkKind::Ch => c.warn,
        }
    }
}

/// A marker between two runs (`ChartMark`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartMark {
    /// The index of the run it comes after.
    pub after: usize,
    /// What changed.
    pub kind: MarkKind,
    /// Its tooltip and its name.
    pub tip: String,
}

impl ChartMark {
    /// A marker of `kind` after the run at `after`.
    pub fn new(after: usize, kind: MarkKind, tip: impl Into<String>) -> Self {
        Self {
            after,
            kind,
            tip: tip.into(),
        }
    }
}

/// What a [`Chart`] reports.
#[derive(Debug, Clone)]
pub struct ChartOutput {
    /// The response of the chart (of the empty line when there is one run).
    pub response: egui::Response,
    /// `@pick`: the index of the run whose point was clicked, or chosen with Enter.
    pub pick: Option<usize>,
    /// Where the picked point is, for the menu it opens.
    pub anchor: Option<egui::Rect>,
}

/// The history chart (`UiChart`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Chart<'a> {
    runs: &'a [ChartRun],
    marks: &'a [ChartMark],
    label: String,
    empty: Option<String>,
}

/// Where the runs sit on the grid.
#[derive(Debug, Clone, PartialEq)]
struct Plot {
    ticks: Vec<(f64, f32)>,
    low: Vec<egui::Pos2>,
    avg: Vec<egui::Pos2>,
}

/// The two lines of a label: every word but the last, and the last.
fn label_lines(label: &str) -> (String, String) {
    match label.rsplit_once(' ') {
        Some((head, last)) => (head.to_owned(), last.to_owned()),
        None => (String::new(), label.to_owned()),
    }
}

/// How an entry of the legend draws its line.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Swatch {
    Solid,
    Dashed,
    Dotted,
}

impl<'a> Chart<'a> {
    /// The chart of `runs`, which assistive technology calls `label`.
    pub fn new(runs: &'a [ChartRun], label: impl Into<String>) -> Self {
        Self {
            runs,
            marks: &[],
            label: label.into(),
            empty: None,
        }
    }

    /// `marks`: the markers between the runs.
    pub fn marks(mut self, marks: &'a [ChartMark]) -> Self {
        self.marks = marks;
        self
    }

    /// `empty`: what the chart says when there is no run.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = Some(empty.into());
        self
    }

    /// The x of the run at `i` on the grid.
    fn x(&self, i: usize) -> f32 {
        L + i as f32 * (W - L - R) / self.runs.len().saturating_sub(1).max(1) as f32
    }

    fn plot(&self) -> Plot {
        let values = self.runs.iter().flat_map(|r| [r.avg, r.low]);
        let (lo, hi) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v), hi.max(v))
        });
        let ticks = if self.runs.is_empty() {
            vec![0.0, 1.0]
        } else {
            nice_ticks(lo, hi, TICKS)
        };
        let lo = ticks.first().copied().unwrap_or(0.0);
        let hi = ticks.last().copied().unwrap_or(1.0);
        let span = if hi - lo == 0.0 { 1.0 } else { hi - lo };
        let y = |v: f64| T + ((hi - v) / span) as f32 * (H - T - B);
        let line = |pick: fn(&ChartRun) -> f64| -> Vec<egui::Pos2> {
            self.runs
                .iter()
                .enumerate()
                .map(|(i, r)| egui::pos2(self.x(i), y(pick(r))))
                .collect()
        };
        Plot {
            ticks: ticks.iter().map(|v| (*v, y(*v))).collect(),
            low: line(|r| r.low),
            avg: line(|r| r.avg),
        }
    }

    /// The label under the run at `i`, cut to its own slot with an ellipsis so two never run into each other.
    fn fit(&self, text: &str, i: usize) -> String {
        let n = self.runs.len();
        let slot = ((W - L - R) / n.saturating_sub(1).max(1) as f32 / LETTER).floor();
        // The last label is drawn leftwards from the edge, so it and its neighbour share less room.
        let room = if i + 2 >= n && n > 2 {
            (slot * 0.66).floor()
        } else {
            slot
        };
        let max = room.max(4.0) as usize;
        if text.chars().count() > max {
            let cut: String = text.chars().take(max - 1).collect();
            format!("{cut}\u{2026}")
        } else {
            text.to_owned()
        }
    }

    /// The entries of the legend: the run and the 1 % low always, a kind of marker when there is one.
    fn legend(&self, c: &Colors) -> Vec<(&'static str, Swatch, f32, Color32)> {
        let has = |kind| self.marks.iter().any(|m| m.kind == kind);
        let mut all = vec![
            (LEGEND_RUN, Swatch::Solid, 3.0, c.accent),
            (LEGEND_LOW, Swatch::Dashed, 2.0, c.muted),
        ];
        if has(MarkKind::Ev) {
            all.push((LEGEND_EV, Swatch::Dotted, 3.0, c.info));
        }
        if has(MarkKind::Ch) {
            all.push((LEGEND_CH, Swatch::Dotted, 3.0, c.warn));
        }
        all
    }

    /// Draws the chart and returns what was picked.
    pub fn show(self, ui: &mut egui::Ui) -> ChartOutput {
        if self.runs.len() == 1 {
            return ChartOutput {
                response: Empty::new(ONE_RUN).show(ui),
                pick: None,
                anchor: None,
            };
        }
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let out = self.draw(ui);
            if !self.marks.is_empty() {
                ui.add_space(LEGEND_TOP);
                self.draw_legend(ui);
            }
            out
        })
        .inner
    }

    fn draw(&self, ui: &mut egui::Ui) -> ChartOutput {
        let c = tokens::colors(ui);
        let scale = ui.available_width() / W;
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(W * scale, H * scale), egui::Sense::hover());
        let label = self.label.clone();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &label));
        let id = response.id;
        let at = |gx: f32, gy: f32| rect.min + egui::vec2(gx, gy) * scale;
        let font = tokens::regular(ui, TEXT * scale);
        let mut out = ChartOutput {
            response,
            pick: None,
            anchor: None,
        };
        if self.runs.is_empty() {
            for i in 0..4 {
                let y = T + i as f32 * (H - T - B) / 3.0;
                ui.painter()
                    .line_segment([at(L, y), at(W - R, y)], Stroke::new(scale, c.line));
            }
            ui.painter().text(
                at(W / 2.0, f32::midpoint(T, H - B)),
                egui::Align2::CENTER_CENTER,
                self.empty.as_deref().unwrap_or(NO_RUNS),
                font,
                c.muted,
            );
            return out;
        }
        let plot = self.plot();
        for (value, y) in &plot.ticks {
            ui.painter()
                .line_segment([at(L, *y), at(W - R, *y)], Stroke::new(scale, c.line));
            ui.painter().text(
                at(L - 8.0, *y),
                egui::Align2::RIGHT_CENTER,
                format!("{value}"),
                font.clone(),
                c.muted,
            );
        }
        for (i, mark) in self.marks.iter().enumerate() {
            let x = f32::midpoint(self.x(mark.after), self.x(mark.after + 1));
            let hit = egui::Rect::from_min_max(at(x - 7.0, T - 10.0), at(x + 7.0, H - B));
            let response = ui
                .interact(
                    hit,
                    id.with(("mark", i)),
                    egui::Sense::focusable_noninteractive(),
                )
                .on_hover_text(mark.tip.clone());
            let tip = mark.tip.clone();
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &tip));
            let looked = response.hovered() || response.has_focus();
            let colour = mark.kind.color(&c);
            let ends = [at(x, T - 6.0), at(x, H - B)];
            if looked {
                ui.painter()
                    .line_segment(ends, Stroke::new(MARK_LOOKED * scale, colour));
            } else {
                ui.painter().extend(egui::Shape::dashed_line(
                    &ends,
                    Stroke::new(scale, colour),
                    3.0 * scale,
                    4.0 * scale,
                ));
            }
            let radius = if looked { MARK.1 } else { MARK.0 };
            ui.painter().circle_filled(ends[0], radius * scale, colour);
        }
        let on_grid = |points: &[egui::Pos2]| -> Vec<egui::Pos2> {
            points.iter().map(|p| at(p.x, p.y)).collect()
        };
        ui.painter().extend(egui::Shape::dashed_line(
            &on_grid(&plot.low),
            Stroke::new(LINES.1 * scale, c.muted),
            5.0 * scale,
            5.0 * scale,
        ));
        ui.painter()
            .line(on_grid(&plot.avg), Stroke::new(LINES.0 * scale, c.accent));
        for (i, (run, point)) in self.runs.iter().zip(&plot.avg).enumerate() {
            let centre = at(point.x, point.y);
            let hit =
                egui::Rect::from_center_size(centre, egui::Vec2::splat(2.0 * POINT_HIT * scale));
            let response = ui
                .interact(hit, id.with(("point", i)), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(run.tip.clone());
            let tip = run.tip.clone();
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &tip));
            if run.menu {
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_has_popup(egui::accesskit::HasPopup::Menu);
                });
            }
            let looked = response.hovered() || response.has_focus();
            if response.has_focus() {
                ui.painter()
                    .circle_stroke(centre, POINT_HIT * scale, Stroke::new(1.0, c.accent));
            }
            let radius = if looked {
                POINT.2
            } else if run.cur {
                POINT.1
            } else {
                POINT.0
            };
            let ring = if run.cur {
                Stroke::new(2.0 * scale, c.text)
            } else {
                Stroke::NONE
            };
            ui.painter().circle(centre, radius * scale, c.accent, ring);
            if response.clicked() {
                out.pick = Some(i);
                out.anchor = Some(hit);
            }
            let (head, last) = label_lines(&run.label);
            // The last label ends at the right edge of the chart, so it is not cut off there.
            let (x, anchor) = if i + 1 == self.runs.len() {
                (W - 2.0, egui::Align2::RIGHT_BOTTOM)
            } else {
                (point.x, egui::Align2::CENTER_BOTTOM)
            };
            let first = ui.painter().text(
                at(x, H - 17.0),
                anchor,
                self.fit(&head, i),
                font.clone(),
                c.muted,
            );
            let second = ui.painter().text(
                at(x, H - 3.0),
                anchor,
                self.fit(&last, i),
                font.clone(),
                c.muted,
            );
            // A cut label shows its whole text under the pointer.
            ui.interact(
                first.union(second),
                id.with(("label", i)),
                egui::Sense::hover(),
            )
            .on_hover_text(run.label.clone());
        }
        out
    }

    fn draw_legend(&self, ui: &mut egui::Ui) {
        let c = tokens::colors(ui);
        let font = tokens::regular(ui, tokens::rem(0.8));
        let entries: Vec<_> = self
            .legend(&c)
            .into_iter()
            .map(|(text, swatch, width, colour)| {
                let galley = ui
                    .painter()
                    .layout_no_wrap(text.to_owned(), font.clone(), c.muted);
                (text, swatch, width, colour, galley)
            })
            .collect();
        let room = ui.available_width();
        let widths: Vec<f32> = entries
            .iter()
            .map(|e| SWATCH + tokens::BTN_IG + e.4.size().x)
            .collect();
        // The entries wrap as words do, and every row is centred.
        let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
        let mut used = 0.0;
        for (i, width) in widths.iter().enumerate() {
            let last = rows.len() - 1;
            if !rows[last].is_empty() && used + LEGEND_GAP + width > room {
                rows.push(Vec::new());
                used = 0.0;
            }
            let last = rows.len() - 1;
            if !rows[last].is_empty() {
                used += LEGEND_GAP;
            }
            used += width;
            rows[last].push(i);
        }
        let row_height = entries.iter().map(|e| e.4.size().y).fold(0.0, f32::max);
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Group)
            .accessibility_label(LEGEND);
        let legend = ui.scope_builder(builder, |ui| {
            ui.spacing_mut().item_spacing.y = LEGEND_GAP;
            for row in rows {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(room, row_height), egui::Sense::hover());
                let total: f32 = row.iter().map(|i| widths[*i]).sum::<f32>()
                    + LEGEND_GAP * row.len().saturating_sub(1) as f32;
                let mut x = rect.center().x - total / 2.0;
                let mid = rect.center().y;
                for i in row {
                    let (text, swatch, width, colour, galley) = &entries[i];
                    let item = egui::Rect::from_min_size(
                        egui::pos2(x, rect.top()),
                        egui::vec2(widths[i], row_height),
                    );
                    ui.interact(item, response.id.with(i), egui::Sense::hover())
                        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, *text));
                    let ends = [egui::pos2(x, mid), egui::pos2(x + SWATCH, mid)];
                    let stroke = Stroke::new(*width, *colour);
                    match swatch {
                        Swatch::Solid => {
                            ui.painter().line_segment(ends, stroke);
                        }
                        Swatch::Dashed => {
                            ui.painter()
                                .extend(egui::Shape::dashed_line(&ends, stroke, 4.0, 2.0));
                        }
                        Swatch::Dotted => {
                            ui.painter().extend(egui::Shape::dotted_line(
                                &ends,
                                *colour,
                                2.0 * width,
                                width / 2.0,
                            ));
                        }
                    }
                    ui.painter().galley(
                        egui::pos2(x + SWATCH + tokens::BTN_IG, mid - galley.size().y / 2.0),
                        galley.clone(),
                        c.muted,
                    );
                    x += widths[i] + LEGEND_GAP;
                }
            }
        });
        // The node of the legend gets its place on the screen.
        legend
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, true, LEGEND));
    }
}

crate::texts!(DEMO {
    DEMO_HISTORY = "Benchmark history";
    DEMO_HISTORY_EMPTY = "Benchmark history: empty";
    DEMO_HISTORY_ONE = "Benchmark history: one run";
    DEMO_RUN = "Run";
    DEMO_FPS = "fps";
    DEMO_VERSION = "Version";
    DEMO_EV = "Version changed: added Ojo Bueno";
    DEMO_CH = "Settings changed: shadows high";
});

/// The runs of the gallery demo.
fn demo_runs(current: usize) -> Vec<ChartRun> {
    [68.0, 71.0, 70.0, 64.0, 66.0, 74.0, 73.0, 75.0]
        .into_iter()
        .enumerate()
        .map(|(i, avg): (usize, f64)| {
            let n = i + 1;
            ChartRun::new(
                avg,
                avg - 20.0 - (i % 3) as f64 * 3.0,
                format!("{DEMO_RUN} {n}: {avg} {DEMO_FPS}"),
                format!("{DEMO_VERSION} {}", 17 + i),
            )
            .cur(i == current)
        })
        .collect()
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("chart-demo");
    super::state::with(
        ui,
        id,
        || 7_usize,
        |ui, current| {
            let runs = demo_runs(*current);
            let marks = [
                ChartMark::new(2, MarkKind::Ev, DEMO_EV),
                ChartMark::new(4, MarkKind::Ch, DEMO_CH),
            ];
            let out = Chart::new(&runs, DEMO_HISTORY).marks(&marks).show(ui);
            if let Some(picked) = out.pick {
                *current = picked;
            }
            ui.add_space(tokens::GAP);
            Chart::new(&[], DEMO_HISTORY_EMPTY).show(ui);
            ui.add_space(tokens::GAP);
            Chart::new(&runs[..1], DEMO_HISTORY_ONE).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn the_ticks_are_round_and_hold_the_values() {
        assert_eq!(nice_ticks(41.0, 75.0, 6), [40.0, 50.0, 60.0, 70.0, 80.0]);
        // A flat series gets room around it.
        assert_eq!(nice_ticks(60.0, 60.0, 6), [50.0, 55.0, 60.0, 65.0, 70.0]);
        assert_eq!(nice_ticks(0.0, 0.0, 6).first(), Some(&0.0));
        assert_eq!(nice_ticks(1.0, 99.0, 3), [0.0, 50.0, 100.0]);
        // Too many lines: the step grows from 1 to 2, from 2 to 5 and from 5 to 10 times a power of ten.
        assert_eq!(nice_ticks(45.0, 105.0, 2), [0.0, 200.0]);
        assert_eq!(nice_ticks(19.0, 39.0, 2), [0.0, 50.0]);
        assert_eq!(nice_ticks(30.0, 75.0, 2), [0.0, 100.0]);
        assert_eq!(nice_ticks(45.0, 55.0, 2), [40.0, 60.0]);
        // Fewer than two lines are two.
        assert_eq!(nice_ticks(0.0, 10.0, 0), [0.0, 10.0]);
        assert_eq!(nice_ticks(0.1, 0.3, 3), [0.1, 0.2, 0.3]);
        assert!((precise(0.1 + 0.2) - 0.3).abs() < f64::EPSILON);
    }

    #[test]
    fn the_runs_are_spread_over_the_plot_and_the_axis_holds_them() {
        let runs = demo_runs(7);
        let chart = Chart::new(&runs, "History");
        testing::assert_close(chart.x(0), L);
        testing::assert_close(chart.x(7), W - R);
        let plot = chart.plot();
        let values: Vec<f64> = plot.ticks.iter().map(|t| t.0).collect();
        assert_eq!(values, [40.0, 50.0, 60.0, 70.0, 80.0]);
        testing::assert_close(plot.ticks[0].1, H - B);
        testing::assert_close(plot.ticks[4].1, T);
        assert_eq!((plot.avg.len(), plot.low.len()), (8, 8));
        assert!(plot.avg.iter().zip(&plot.low).all(|(a, l)| a.y < l.y));
        // One run alone sits at the left edge; no run gives the axis 0 to 1.
        let none = Chart::new(&[], "History");
        testing::assert_close(none.x(0), L);
        assert_eq!(none.plot().ticks.len(), 2);
    }

    #[test]
    fn a_label_is_cut_to_its_slot() {
        let runs = demo_runs(0);
        let chart = Chart::new(&runs, "History");
        assert_eq!(chart.fit("Version", 0), "Version");
        assert_eq!(
            chart.fit("A very long version name", 0),
            "A very long \u{2026}"
        );
        // The last two share less room.
        assert_eq!(chart.fit("A very long version name", 7), "A very \u{2026}");
        assert_eq!(chart.fit("A very long version name", 6), "A very \u{2026}");
        assert_eq!(
            label_lines("Version 17"),
            ("Version".to_owned(), "17".to_owned())
        );
        assert_eq!(
            label_lines("First version 17"),
            ("First version".to_owned(), "17".to_owned())
        );
        assert_eq!(label_lines("Now"), (String::new(), "Now".to_owned()));
    }

    #[test]
    fn the_legend_lists_the_kinds_of_marker_there_are() {
        let c = colours();
        let runs = demo_runs(0);
        let ev = [ChartMark::new(1, MarkKind::Ev, "v")];
        let both = [
            ChartMark::new(1, MarkKind::Ev, "v"),
            ChartMark::new(2, MarkKind::Ch, "s"),
        ];
        let names = |marks: &[ChartMark]| -> Vec<&str> {
            Chart::new(&runs, "History")
                .marks(marks)
                .legend(&c)
                .iter()
                .map(|e| e.0)
                .collect()
        };
        assert_eq!(names(&ev), [LEGEND_RUN, LEGEND_LOW, LEGEND_EV]);
        assert_eq!(names(&both), [LEGEND_RUN, LEGEND_LOW, LEGEND_EV, LEGEND_CH]);
        assert_eq!(MarkKind::Ev.color(&c), c.info);
        assert_eq!(MarkKind::Ch.color(&c), c.warn);
    }

    #[test]
    fn the_chart_is_an_image_of_the_demos_shape_with_a_button_per_run() {
        let runs = demo_runs(7);
        let marks = [ChartMark::new(2, MarkKind::Ev, "Version changed: more")];
        let h = testing::harness(|ui| {
            Chart::new(&runs, "Benchmark history")
                .marks(&marks)
                .show(ui);
        });
        let image = testing::node(&h, egui::Role::Image, "Benchmark history").rect();
        testing::assert_close(image.height(), image.width() * H / W);
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 8);
        let point = testing::node(&h, egui::Role::Button, "Run 3: 70 fps").rect();
        testing::assert_close(point.width(), 2.0 * POINT_HIT * image.width() / W);
        assert!(image.contains_rect(point));
        let mark = testing::node(&h, egui::Role::Image, "Version changed: more").rect();
        assert!(mark.center().x > point.center().x);
        // The legend: the two lines and the one kind of marker there is.
        let legend = testing::node(&h, egui::Role::Group, LEGEND).rect();
        assert!(legend.center().y > image.bottom(), "{legend:?}");
        for entry in [LEGEND_RUN, LEGEND_LOW, LEGEND_EV] {
            assert!(testing::text_colour(&h, entry).is_some(), "{entry}");
        }
        assert!(testing::text_colour(&h, LEGEND_CH).is_none());
        assert!(testing::text_colour(&h, "17").is_some());
        assert!(testing::text_colour(&h, "80").is_some());
    }

    #[test]
    fn a_click_or_enter_on_a_point_picks_its_run() {
        let runs = vec![
            ChartRun::new(60.0, 40.0, "First run", "Version 1"),
            ChartRun::new(70.0, 50.0, "Second run", "Version 2").menu(true),
        ];
        let mut h = testing::harness_state(Vec::<usize>::new(), move |ui, picked| {
            let out = Chart::new(&runs, "History").show(ui);
            if let Some(i) = out.pick {
                assert!(out.anchor.is_some());
                picked.push(i);
            }
        });
        let second = testing::node(&h, egui::Role::Button, "Second run");
        assert_eq!(
            second.accesskit_node().data().has_popup(),
            Some(egui::accesskit::HasPopup::Menu)
        );
        second.click();
        h.run_steps(2);
        assert_eq!(*h.state(), [1]);
        let first = testing::node(&h, egui::Role::Button, "First run");
        assert_eq!(first.accesskit_node().data().has_popup(), None);
        first.focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(*h.state(), [1, 0]);
        // No markers, no legend.
        assert!(
            h.query_by_role_and_label(egui::Role::Group, LEGEND)
                .is_none()
        );
    }

    #[test]
    fn a_marker_and_a_point_grow_when_they_are_looked_at() {
        let c = colours();
        let runs = demo_runs(0);
        let marks = [ChartMark::new(2, MarkKind::Ch, "Settings changed")];
        let mut h = testing::harness(|ui| {
            Chart::new(&runs, "History").marks(&marks).show(ui);
        });
        // The radii of the circles filled with a colour, without the dots of the legend.
        let circles = |h: &egui_kittest::Harness<'_>, fill: Color32| -> Vec<f32> {
            let mut radii = Vec::new();
            for clipped in &h.output().shapes {
                if let egui::Shape::Circle(circle) = &clipped.shape
                    && circle.fill == fill
                    && circle.radius > 2.0
                {
                    radii.push(circle.radius);
                }
            }
            radii
        };
        let k = testing::node(&h, egui::Role::Image, "History")
            .rect()
            .width()
            / W;
        let head = circles(&h, c.warn);
        assert_eq!(head.len(), 1);
        testing::assert_close(head[0], MARK.0 * k);
        let points = circles(&h, c.accent);
        assert_eq!(points.len(), 8);
        testing::assert_close(points[0], POINT.1 * k);
        testing::assert_close(points[1], POINT.0 * k);
        testing::node(&h, egui::Role::Image, "Settings changed").hover();
        h.run_steps(2);
        testing::assert_close(circles(&h, c.warn)[0], MARK.1 * k);
        testing::node(&h, egui::Role::Button, "Run 2: 71 fps").hover();
        h.run_steps(2);
        testing::assert_close(circles(&h, c.accent)[1], POINT.2 * k);
        testing::assert_close(circles(&h, c.warn)[0], MARK.0 * k);
        testing::node(&h, egui::Role::Button, "Run 2: 71 fps").focus();
        h.run_steps(2);
        assert!(
            h.output().shapes.iter().any(|clipped| matches!(
                &clipped.shape,
                egui::Shape::Circle(circle) if circle.stroke.color == c.accent
            )),
            "the focus ring"
        );
    }

    #[test]
    fn no_run_says_so_and_one_run_asks_for_a_second() {
        let h = testing::harness(|ui| {
            Chart::new(&[], "Empty history").show(ui);
            Chart::new(&[], "Waiting").empty("Nothing yet").show(ui);
        });
        assert!(testing::text_colour(&h, NO_RUNS).is_some());
        assert!(testing::text_colour(&h, "Nothing yet").is_some());
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 0);
        let runs = demo_runs(0);
        let h = testing::harness(|ui| {
            let out = Chart::new(&runs[..1], "One").show(ui);
            assert!(out.pick.is_none());
        });
        assert!(
            h.query_by_role_and_label(egui::Role::Label, ONE_RUN)
                .is_some()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Image, "One")
                .is_none()
        );
    }

    #[test]
    fn the_demo_draws_and_a_pick_moves_the_current_run() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        testing::node(&h, egui::Role::Button, "Run 2: 71 fps").click();
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Image, DEMO_HISTORY)
                .is_some()
        );
    }
}
