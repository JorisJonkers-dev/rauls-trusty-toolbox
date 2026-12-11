// SPDX-License-Identifier: GPL-3.0-only
//! The benchmark card's result: the four numbers of the latest run, the map of each route it walked, and the history
//! chart of every run kept for the profile (average frame rate, the 1 % low dashed, a marker where the mod setup changed), drawn with the painter.
//!
//! Each run is a point that can be hovered, reached with Tab and the arrow keys, and read: the line under the chart says
//! what the point under the pointer or the key says, and the hover names the profile and the mods the run used. Nothing
//! here makes up a run: no run, no chart.

use super::{
    CHART_EMPTY, CHART_EMPTY_NOW, CHART_LEGEND_AVERAGE, CHART_LEGEND_CHANGES, CHART_LEGEND_LOW,
    CHART_LEGEND_SETTINGS, RUN_MODS, RUN_MODS_MORE, RUN_MODS_NONE, RUN_PROFILE, TILE_AGAINST,
    TILE_AVERAGE, TILE_FIRST, TILE_FRAME, TILE_LOW, TILE_P99, run_text,
};
use crate::theme::Tokens;
use crate::widgets::{self, Tone, tag};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::mods_test::chart::{
    CHART_RUNS, MAX_TICKS, Scale, point_text, step_focus,
};
use raul_ui_model::pages::mods_test::short_date;
use raul_ui_service::benchmark::{
    BenchmarkRecord, BenchmarkResult, BenchmarkRun, SettingsChange, SetupChange,
};

/// The mods a hover lists before it says how many more there are.
const MODS_SHOWN: usize = 8;

/// What the chart remembers between frames: the point the pointer or the keyboard last chose.
#[derive(Debug, Default, Clone, Copy)]
pub struct ChartState {
    /// The point last activated or focused, by index in the history.
    pub chosen: Option<usize>,
}

/// "14:05" (UTC) of Unix seconds.
fn hour_minute(secs: u64) -> String {
    format!("{:02}:{:02}", secs % 86_400 / 3600, secs % 3600 / 60)
}

/// The labels under the points: the day, and the time too where a neighbour is on the same day.
fn labels_of(times: &[u64]) -> Vec<String> {
    times
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let day = short_date(*at);
            let shares = |j: usize| times.get(j).is_some_and(|o| short_date(*o) == day);
            if shares(i.wrapping_sub(1)) || shares(i + 1) {
                format!("{day} {}", hour_minute(*at))
            } else {
                day
            }
        })
        .collect()
}

/// The four numbers of the latest run and the history chart under them.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn result_view(
    ui: &mut egui::Ui,
    t: &Tokens,
    record: &BenchmarkRecord,
    state: &mut ChartState,
    profile: &str,
) {
    let Some(last) = record.last() else {
        return;
    };
    tiles(ui, t, last, record);
    if !last.routes.is_empty() {
        ui.add_space(crate::layout::CARD_GAP);
        // The routes are a detail, not a result: closed until the player opens them.
        egui::CollapsingHeader::new(egui::RichText::new(super::DETAILS).color(t.muted.color()))
            .id_salt("benchmark-details")
            .default_open(false)
            .show(ui, |ui| {
                ui.add_space(crate::layout::SECTION_HEADER_GAP);
                super::route_map::maps(ui, t, &last.routes);
            });
    }
    ui.add_space(crate::layout::CARD_GAP);
    history(ui, t, record, state, profile);
}

/// The card before any run: the four tiles without numbers and the history chart drawn empty, so the page already
/// shows what a run fills in.
pub fn empty_view(ui: &mut egui::Ui, t: &Tokens) {
    let dash = || "\u{2014}".to_owned();
    let tiles = [
        (TILE_AVERAGE, dash(), None, None),
        (TILE_LOW, dash(), None, None),
        (
            TILE_FRAME,
            dash(),
            None,
            Some(TILE_P99.replace("{ms}", "\u{2014}")),
        ),
        (TILE_FIRST, dash(), None, None),
    ];
    tile_rows(ui, t, &tiles);
    ui.add_space(crate::layout::CARD_GAP);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 214.0),
        egui::Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, CHART_EMPTY_NOW));
    let area = egui::Rect::from_min_max(
        rect.min + egui::vec2(44.0, 20.0),
        rect.max - egui::vec2(24.0, 44.0),
    );
    let painter = ui.painter_at(rect);
    for i in 0..4_u8 {
        let at = area.top() + area.height() * f32::from(i) / 3.0;
        painter.hline(area.x_range(), at, egui::Stroke::new(1.0, t.line.color()));
    }
    painter.text(
        area.center(),
        egui::Align2::CENTER_CENTER,
        CHART_EMPTY_NOW,
        egui::FontId::proportional(13.0),
        t.muted.color(),
    );
    legend(ui, false, false);
}

/// The legend under the chart; the marker for a change to the setup only where the chart has one.
fn legend(ui: &mut egui::Ui, changes: bool, settings: bool) {
    ui.horizontal_wrapped(|ui| {
        tag(ui, Tone::Accent, CHART_LEGEND_AVERAGE);
        tag(ui, Tone::Neutral, CHART_LEGEND_LOW);
        if changes {
            tag(ui, Tone::Info, CHART_LEGEND_CHANGES);
        }
        if settings {
            tag(ui, Tone::Warn, CHART_LEGEND_SETTINGS);
        }
    });
}

/// What a point says on hover: the profile the run used, its numbers, and the mods that were on for it.
fn run_details(ui: &mut egui::Ui, t: &Tokens, profile: &str, run: &BenchmarkRun) {
    ui.label(
        RichText::new(RUN_PROFILE.replace("{name}", profile))
            .family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
    );
    ui.label(RichText::new(format!(
        "{} · {:.0} fps average, {:.0} fps 1 % low",
        short_date(run.result.at_secs),
        run.result.avg_fps,
        run.result.low1_fps
    )));
    if let Some(settings) = &run.settings {
        ui.label(RichText::new(run_text(settings)).color(t.muted.color()));
    }
    if run.signature.is_empty() {
        ui.label(RichText::new(RUN_MODS_NONE).color(t.muted.color()));
        return;
    }
    ui.label(
        RichText::new(RUN_MODS.replace("{n}", &run.mods.len().to_string())).color(t.muted.color()),
    );
    for name in run.mods.iter().take(MODS_SHOWN) {
        crate::widgets::copyable(ui, RichText::new(name).color(t.muted.color()));
    }
    if run.mods.len() > MODS_SHOWN {
        let more = run.mods.len() - MODS_SHOWN;
        ui.label(
            RichText::new(RUN_MODS_MORE.replace("{n}", &more.to_string())).color(t.muted.color()),
        );
    }
}

/// What changed before the run at `i` of the chart (the history from `first`): the setup, and the game settings.
fn before(
    setup: &[SetupChange],
    settings: &[SettingsChange],
    first: usize,
    i: usize,
) -> Option<String> {
    let parts: Vec<String> = setup
        .iter()
        .filter(|c| c.at - first == i)
        .map(SetupChange::text)
        .chain(
            settings
                .iter()
                .filter(|c| c.at - first == i)
                .map(SettingsChange::text),
        )
        .collect();
    (!parts.is_empty()).then(|| parts.join(". "))
}

/// The four stat tiles.
fn tiles(ui: &mut egui::Ui, t: &Tokens, last: &BenchmarkResult, record: &BenchmarkRecord) {
    let against = record.against_percent();
    let when = record.previous().map(|p| short_date(p.at_secs));
    let (value, color) = match against {
        Some(p) => (
            format!("{p:+.0} %"),
            Some(if p >= 0.0 {
                t.ok.color()
            } else {
                t.warn.color()
            }),
        ),
        None => ("\u{2014}".to_owned(), None),
    };
    let title = when
        .as_ref()
        .map_or_else(|| TILE_FIRST.to_owned(), |d| format!("{TILE_AGAINST} {d}"));
    let average = format!("{:.0} fps", last.avg_fps);
    let low = format!("{:.0} fps", last.low1_fps);
    let frame = format!("{:.1} ms", last.frame_ms);
    let p99 = TILE_P99.replace("{ms}", &format!("{:.1}", last.p99_ms));
    let tiles = [
        (TILE_AVERAGE, average, Some(t.ok.color()), None),
        (TILE_LOW, low, None, None),
        (TILE_FRAME, frame, None, Some(p99)),
        (title.as_str(), value, color, None),
    ];
    tile_rows(ui, t, &tiles);
}

/// What a tile shows: its label, its value, the colour of the value and a small line under it.
type TileSpec<'a> = (&'a str, String, Option<egui::Color32>, Option<String>);

/// The tiles in rows: four in a row, two by two in a narrow window.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn tile_rows(ui: &mut egui::Ui, t: &Tokens, tiles: &[TileSpec<'_>]) {
    let gap = crate::layout::BAR_GAP;
    let columns: f32 = if ui.available_width() >= 560.0 {
        4.0
    } else {
        2.0
    };
    let width = ((ui.available_width() - (columns - 1.0) * gap) / columns).floor();
    for row in tiles.chunks(columns as usize) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, value, color, sub) in row {
                tile(ui, t, width, label, value, *color, sub.as_deref());
            }
        });
        ui.add_space(gap);
    }
}

/// One stat tile: its label, its big value (in `color` when given) and a small line under it.
fn tile(
    ui: &mut egui::Ui,
    t: &Tokens,
    width: f32,
    label: &str,
    value: &str,
    color: Option<egui::Color32>,
    sub: Option<&str>,
) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 92.0), egui::Sense::hover());
    let name = sub.map_or_else(
        || format!("{label}: {value}"),
        |sub| format!("{label}: {value}, {sub}"),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &name));
    ui.painter()
        .rect_filled(rect, widgets::sizes::ROW_RADIUS, t.raise2.color());
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(crate::layout::ROW_PADDING_X))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
    );
    inner.add(egui::Label::new(RichText::new(label).color(t.muted.color())).truncate());
    inner.label(
        RichText::new(value)
            .size(22.0)
            .color(color.unwrap_or_else(|| t.text.color()))
            .family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
    );
    if let Some(sub) = sub {
        inner.add(egui::Label::new(RichText::new(sub).color(t.muted.color())).truncate());
    }
}

/// The geometry of the plot for `n` points in `rect`.
struct Plot {
    area: egui::Rect,
    n: usize,
    scale: Scale,
}

impl Plot {
    fn x(&self, i: usize) -> f32 {
        if self.n < 2 {
            self.area.center().x
        } else {
            #[allow(clippy::cast_precision_loss)]
            let at = i as f32 / (self.n - 1) as f32;
            self.area.left() + self.area.width() * at
        }
    }

    fn y(&self, value: f64) -> f32 {
        self.area.bottom() - self.scale.fraction(value) * self.area.height()
    }
}

/// How many grid lines a plot `height` tall holds when each label is `label_height` tall and needs as much air again.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub(super) fn ticks_that_fit(height: f32, label_height: f32) -> usize {
    let pitch = (label_height * 2.0).max(1.0);
    (((height / pitch).floor().max(0.0) as usize) + 1).clamp(2, MAX_TICKS)
}

/// The grid lines and their labels down the left of the plot; the box of every label, lowest value first.
fn axis(painter: &egui::Painter, plot: &Plot, t: &Tokens, font: &egui::FontId) -> Vec<egui::Rect> {
    plot.scale
        .ticks()
        .iter()
        .map(|tick| {
            let at = plot.y(*tick);
            painter.hline(
                plot.area.x_range(),
                at,
                egui::Stroke::new(1.0, t.line.color()),
            );
            painter.text(
                egui::pos2(plot.area.left() - 8.0, at),
                egui::Align2::RIGHT_CENTER,
                format!("{tick:.0}"),
                font.clone(),
                t.muted.color(),
            )
        })
        .collect()
}

/// The history chart: the last [`CHART_RUNS`] runs, the legend and the line that reads the point chosen.
#[allow(clippy::too_many_lines)]
fn history(
    ui: &mut egui::Ui,
    t: &Tokens,
    record: &BenchmarkRecord,
    state: &mut ChartState,
    profile: &str,
) {
    let total = record.runs.len();
    if total < 2 {
        ui.label(RichText::new(CHART_EMPTY).color(t.muted.color()));
        return;
    }
    let first = total.saturating_sub(CHART_RUNS);
    let runs = &record.runs[first..];
    let times: Vec<u64> = runs.iter().map(|r| r.result.at_secs).collect();
    let labels = labels_of(&times);
    let changes: Vec<SetupChange> = record
        .setup_changes()
        .into_iter()
        .filter(|c| c.at > first)
        .collect();
    let font = egui::FontId::proportional(12.0);
    // The lines the height has room for: a label and the same again as air, so two labels never touch, at any text size.
    let label_height = ui.fonts_mut(|f| f.row_height(&font));
    let settings_changes: Vec<SettingsChange> = record
        .settings_changes()
        .into_iter()
        .filter(|c| c.at > first)
        .collect();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 214.0),
        egui::Sense::hover(),
    );
    let plot_height = rect.height() - 64.0;
    let room = ticks_that_fit(plot_height, label_height);
    let Some(scale) = Scale::of(
        runs.iter()
            .flat_map(|r| [r.result.avg_fps, r.result.low1_fps]),
        room,
    ) else {
        return;
    };
    let plot = Plot {
        area: egui::Rect::from_min_max(
            rect.min + egui::vec2(44.0, 20.0),
            rect.max - egui::vec2(24.0, 44.0),
        ),
        n: runs.len(),
        scale,
    };
    let painter = ui.painter_at(rect);
    axis(&painter, &plot, t, &font);
    // The labels under the points: all of them when they fit, else every few.
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let every = ((plot.n as f32 * 76.0 / plot.area.width().max(1.0)).ceil() as usize).max(1);
    for (i, label) in labels.iter().enumerate() {
        if i % every == 0 || i + 1 == plot.n {
            painter.text(
                egui::pos2(plot.x(i).min(rect.right() - 36.0), rect.bottom() - 22.0),
                egui::Align2::CENTER_TOP,
                label,
                font.clone(),
                t.muted.color(),
            );
        }
    }
    // The markers where the setup or the game settings changed, between the two runs it changed.
    let mut marker_hit: Option<String> = None;
    let marks = changes
        .iter()
        .map(|c| {
            (
                c.at,
                format!("Setup changed: {}", c.text()),
                t.info.color(),
                0.0,
                "setup-change",
            )
        })
        .chain(
            settings_changes
                .iter()
                .map(|c| (c.at, c.text(), t.warn.color(), 8.0, "settings-change")),
        );
    for (at, text, color, shift, key) in marks {
        let i = at - first;
        let x = f32::midpoint(plot.x(i - 1), plot.x(i)) + shift;
        painter.add(egui::Shape::dashed_line(
            &[
                egui::pos2(x, plot.area.top() - 4.0),
                egui::pos2(x, plot.area.bottom()),
            ],
            egui::Stroke::new(1.0, color),
            3.0,
            4.0,
        ));
        let spot = egui::pos2(x, plot.area.top() - 6.0);
        painter.circle_filled(spot, 4.5, color);
        // A marker says what changed; it does nothing when pressed, so it is not announced as a button.
        let response = ui.interact(
            egui::Rect::from_center_size(spot, egui::vec2(24.0, 24.0)),
            ui.scope_id().with((key, at)),
            egui::Sense::hover(),
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
        if response.hovered() {
            marker_hit = Some(text.clone());
            painter.circle_stroke(spot, 8.0, egui::Stroke::new(1.5, t.text.color()));
        }
    }
    // The lines.
    let low: Vec<egui::Pos2> = runs
        .iter()
        .enumerate()
        .map(|(i, r)| egui::pos2(plot.x(i), plot.y(r.result.low1_fps)))
        .collect();
    let avg: Vec<egui::Pos2> = runs
        .iter()
        .enumerate()
        .map(|(i, r)| egui::pos2(plot.x(i), plot.y(r.result.avg_fps)))
        .collect();
    painter.extend(egui::Shape::dashed_line(
        &low,
        egui::Stroke::new(1.6, t.muted.color()),
        5.0,
        5.0,
    ));
    painter.add(egui::Shape::line(
        avg.clone(),
        egui::Stroke::new(2.4, t.accent.color()),
    ));
    // The points: each one is a control that can be hovered, tabbed to and read.
    let mut pointed: Option<usize> = None;
    let ids: Vec<egui::Id> = (0..runs.len())
        .map(|i| ui.scope_id().with(("run-point", first + i)))
        .collect();
    let mut move_to: Option<usize> = None;
    for (i, run) in runs.iter().enumerate() {
        let text = point_text(
            run.result.avg_fps,
            run.result.low1_fps,
            &labels[i],
            before(&changes, &settings_changes, first, i).as_deref(),
        );
        let response = ui
            .interact(
                egui::Rect::from_center_size(avg[i], egui::vec2(24.0, 24.0)),
                ids[i],
                egui::Sense::click(),
            )
            .on_hover_ui(|ui| run_details(ui, t, profile, run));
        let response = widgets::hand(response);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
        let focused = response.has_focus();
        if focused {
            // The arrows walk the points here: the toolkit must not also move the focus on its own.
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        ..egui::EventFilter::default()
                    },
                );
            });
            let keys = ui.input(|input| {
                (
                    input.key_pressed(egui::Key::ArrowRight),
                    input.key_pressed(egui::Key::ArrowLeft),
                )
            });
            if keys.0 {
                move_to = step_focus(Some(i), runs.len(), true);
            } else if keys.1 {
                move_to = step_focus(Some(i), runs.len(), false);
            }
        }
        if response.clicked() {
            state.chosen = Some(first + i);
        }
        if response.hovered() || focused {
            pointed = Some(i);
            if focused {
                state.chosen = Some(first + i);
            }
        }
        let radius = if pointed == Some(i) || state.chosen == Some(first + i) {
            6.5
        } else {
            4.5
        };
        painter.circle_filled(avg[i], radius, t.accent.color());
        if focused {
            painter.circle_stroke(avg[i], radius + 4.0, egui::Stroke::new(2.0, t.text.color()));
        }
    }
    if let Some(to) = move_to {
        ui.memory_mut(|m| m.request_focus(ids[to]));
    }
    // The legend, and the line that reads the point.
    legend(ui, !changes.is_empty(), !settings_changes.is_empty());
    ui.add_space(4.0);
    let shown = pointed
        .or_else(|| state.chosen.and_then(|c| c.checked_sub(first)))
        .filter(|i| *i < runs.len())
        .unwrap_or(runs.len() - 1);
    let reading = marker_hit.unwrap_or_else(|| {
        let run = &runs[shown];
        point_text(
            run.result.avg_fps,
            run.result.low1_fps,
            &labels[shown],
            before(&changes, &settings_changes, first, shown).as_deref(),
        )
    });
    ui.add(
        egui::Label::new(RichText::new(reading).color(t.muted.color()))
            .wrap()
            .selectable(true),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_carry_the_time_only_where_a_day_repeats() {
        let day = 1_732_752_000_u64;
        let labels = labels_of(&[day - 86_400 * 3, day, day + 3600, day + 86_400 * 2]);
        assert_eq!(labels, ["25 Nov", "28 Nov 00:00", "28 Nov 01:00", "30 Nov"]);
        assert_eq!(labels_of(&[]).len(), 0);
        assert_eq!(hour_minute(day + 14 * 3600 + 5 * 60), "14:05");
    }

    /// The boxes of the axis labels of a plot `height` tall with text `size` points high, for `values`.
    fn axis_boxes(values: [f64; 2], height: f32, size: f32) -> Vec<egui::Rect> {
        let font = egui::FontId::proportional(size);
        let boxes = std::cell::RefCell::new(Vec::new());
        let mut harness = egui_kittest::Harness::new_ui(|ui| {
            let label_height = ui.fonts_mut(|f| f.row_height(&font));
            let room = ticks_that_fit(height, label_height);
            let scale = Scale::of(values, room).expect("finite values");
            let plot = Plot {
                area: egui::Rect::from_min_size(egui::pos2(60.0, 20.0), egui::vec2(300.0, height)),
                n: 2,
                scale,
            };
            *boxes.borrow_mut() = axis(
                ui.painter(),
                &plot,
                &crate::theme::Display::default().tokens(),
                &font,
            );
        });
        harness.run();
        drop(harness);
        boxes.into_inner()
    }

    #[test]
    fn the_axis_labels_are_few_and_never_overlap_at_any_height_or_text_size() {
        for values in [[23.0, 177.0], [58.0, 62.0], [60.0, 60.0], [0.0, 1000.0]] {
            for height in [20.0, 40.0, 70.0, 100.0, 150.0, 300.0, 600.0] {
                for size in [10.0, 12.0, 16.0, 24.0, 36.0] {
                    let boxes = axis_boxes(values, height, size);
                    assert!(
                        (2..=6).contains(&boxes.len()),
                        "{values:?} {height} {size}: {} labels",
                        boxes.len()
                    );
                    for pair in boxes.windows(2) {
                        // Lowest value first, so each next label is higher on the screen.
                        assert!(
                            pair[1].bottom() <= pair[0].top() + 0.5 || height < size * 1.5, // two labels cannot fit below one line of text
                            "{values:?} {height} {size}: {:?} overlaps {:?}",
                            pair[0],
                            pair[1]
                        );
                    }
                }
            }
        }
        assert!(
            axis_boxes([23.0, 177.0], 150.0, 12.0).len() >= 4,
            "a normal chart has 4 to 6 lines"
        );
    }

    #[test]
    fn a_taller_chart_holds_more_lines_up_to_six() {
        assert_eq!(ticks_that_fit(0.0, 14.0), 2);
        assert_eq!(ticks_that_fit(56.0, 14.0), 3);
        assert_eq!(ticks_that_fit(10_000.0, 14.0), MAX_TICKS);
    }
}
