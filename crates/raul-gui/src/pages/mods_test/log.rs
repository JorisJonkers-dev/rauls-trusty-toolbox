// SPDX-License-Identifier: GPL-3.0-only
//! The log card of the Stability tests page: the last warnings and errors with their times, and the full log under a fold with the
//! filter All, Warnings and Errors and a search.
//!
//! The full log is drawn a screenful at a time and what the filter and the search let through is worked out again only
//! when the filter, the search or the log changed, so a log of thousands of lines scrolls as fast as one of ten.

use super::{
    ERROR, FULL_LOG, LOG, LOG_CLEAN, LOG_NONE, LOG_SCROLL, NOTHING_MATCHES, SEARCH_LOG, WARNING,
    card_header, count,
};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, Tone, segmented, tag};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::mods_test::{Level, LogFilter, LogLine, State};
use std::ops::Range;
use std::sync::Arc;

/// The height of one line of the full log.
const ROW_H: f32 = 40.0;
/// The height of the box the full log scrolls in.
const BOX_H: f32 = 360.0;

/// What the full log worked out and keeps until the log, the filter or the search changes.
#[derive(Debug, Default)]
pub struct Shown {
    key: Option<(LogFilter, String, u64, usize)>,
    /// The lines that show, by index in the log.
    pub lines: Vec<usize>,
}

impl Shown {
    /// The lines of `state` that show, worked out again only when something they depend on changed.
    pub fn of(&mut self, state: &State) -> &[usize] {
        let key = (
            state.filter,
            state.query.clone(),
            state.revision,
            state.log.len(),
        );
        if self.key.as_ref() != Some(&key) {
            self.lines = state.shown();
            self.key = Some(key);
        }
        &self.lines
    }
}

/// The rows of `count` that a window `from..to` (in points from the top of the list) touches, when row `open` is `extra`
/// points taller than the others.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
pub fn visible(count: usize, open: Option<(usize, f32)>, from: f32, to: f32) -> Range<usize> {
    let top = |i: usize| -> f32 {
        i as f32 * ROW_H
            + open
                .filter(|(at, _)| *at < i)
                .map_or(0.0, |(_, extra)| extra)
    };
    let mut first = ((from.max(0.0) / ROW_H) as usize).min(count);
    while first > 0 && top(first) > from {
        first -= 1;
    }
    let mut end = first;
    while end < count && top(end) < to {
        end += 1;
    }
    first..end
}

/// The log card.
pub fn card(ui: &mut egui::Ui, t: &Tokens, state: &mut State, shown: &mut Shown) {
    let (warnings, errors) = (state.warnings(), state.errors());
    widgets::card(ui, |ui| {
        card_header(ui, LOG, None, |ui| {
            if errors > 0 {
                tag(ui, Tone::Err, &count(errors, "error"));
            }
            if warnings > 0 {
                tag(ui, Tone::Warn, &count(warnings, "warning"));
            }
            if warnings + errors == 0 {
                tag(ui, Tone::Ok, LOG_CLEAN);
            }
        });
        ui.add_space(crate::layout::SECTION_HEADER_GAP);
        let preview: Vec<LogLine> = state.preview().into_iter().cloned().collect();
        if preview.is_empty() {
            widgets::card_text(ui, RichText::new(LOG_NONE).color(t.muted.color()));
        }
        for line in &preview {
            line_row(ui, t, line, false, false);
        }
        let title = format!("{FULL_LOG} · {} lines", state.log.len());
        let open = state.full_log_open;
        let response = widgets::fold_row(
            ui,
            &title,
            open,
            |ui| super::fold_title(ui, t, &title, open),
            |ui| full_log(ui, t, state, shown),
        );
        if response.clicked() {
            state.full_log_open = !open;
        }
    });
}

#[allow(clippy::cast_precision_loss)]
fn full_log(ui: &mut egui::Ui, t: &Tokens, state: &mut State, shown: &mut Shown) {
    let labels: Vec<String> = LogFilter::ALL
        .iter()
        .map(|f| f.label().to_owned())
        .collect();
    let at = LogFilter::ALL
        .iter()
        .position(|f| *f == state.filter)
        .unwrap_or(0);
    let clicked = super::search::bar(ui, t, &mut state.query, SEARCH_LOG, 200.0, |ui| {
        segmented(ui, &labels, at)
    });
    if let Some(i) = clicked {
        state.filter = LogFilter::ALL[i];
    }
    let lines: Vec<usize> = shown.of(state).to_vec();
    if lines.is_empty() {
        ui.label(RichText::new(NOTHING_MATCHES).color(t.muted.color()));
        return;
    }
    let open_at = state
        .opened
        .and_then(|o| lines.iter().position(|l| *l == o));
    egui::Frame::new()
        .fill(t.sunk.color())
        .corner_radius(widgets::sizes::ROW_RADIUS)
        .show(ui, |ui| {
            let scroll = egui::ScrollArea::vertical()
                .id_salt("test-full-log")
                .max_height(BOX_H)
                .auto_shrink([false, true]);
            let out = scroll.show_viewport(ui, |ui, viewport| {
                // The open line's detail is laid out once: its height makes room for exactly what is painted.
                let width = ui.available_width();
                let opened = open_at.map(|p| &state.log[lines[p]]);
                let detail = opened.and_then(|line| detail_galley(ui, t, line, width));
                let extra = detail.as_ref().map_or(0.0, |g| g.size().y + 12.0);
                ui.set_height(lines.len() as f32 * ROW_H + extra);
                let range = visible(
                    lines.len(),
                    open_at.map(|p| (p, extra)),
                    viewport.min.y,
                    viewport.max.y,
                );
                let origin = ui.min_rect().min;
                let mut clicked = None;
                for pos in range {
                    let line = &state.log[lines[pos]];
                    let shift = open_at.filter(|p| *p < pos).map_or(0.0, |_| extra);
                    let open = open_at == Some(pos);
                    let height = ROW_H + if open { extra } else { 0.0 };
                    let rect = egui::Rect::from_min_size(
                        origin + egui::vec2(0.0, pos as f32 * ROW_H + shift),
                        egui::vec2(ui.available_width(), height),
                    );
                    let detail = detail.as_ref().filter(|_| open);
                    let index = lines[pos];
                    let response = draw_line(ui, t, rect, (index, line), open, detail);
                    if response.clicked() {
                        clicked = Some(index);
                    }
                }
                clicked
            });
            if let Some(i) = out.inner {
                state.toggle_line(i);
            }
        })
        .response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::List, true, LOG_SCROLL));
}

/// The detail of an opened line, wrapped to a list `width` wide; `None` for a line that has none.
fn detail_galley(
    ui: &egui::Ui,
    t: &Tokens,
    line: &LogLine,
    width: f32,
) -> Option<Arc<egui::Galley>> {
    (!line.detail.is_empty()).then(|| {
        ui.painter().layout(
            line.detail.clone(),
            egui::FontId::proportional(13.8),
            t.muted.color(),
            (width - 56.0).max(40.0),
        )
    })
}

/// One line in a list that is laid out by hand: the icon of its level, its time, its text, and its detail when open.
/// `index` is the line's place in the log: its widget keeps that id wherever the list is scrolled to.
fn draw_line(
    ui: &mut egui::Ui,
    t: &Tokens,
    rect: egui::Rect,
    (index, line): (usize, &LogLine),
    open: bool,
    detail: Option<&Arc<egui::Galley>>,
) -> egui::Response {
    let id = ui.scope_id().with(("log-line", index));
    let response = ui.interact(
        egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), ROW_H)),
        id,
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    let label = format!("{} {} {}", level_word(line.level), line.time, line.text);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &label));
    paint_line(ui, t, rect, line, open, response.hovered());
    if let Some(galley) = detail {
        // The detail is painted, not a widget of its own.
        ui.painter().galley(
            egui::pos2(rect.left() + 40.0, rect.top() + ROW_H),
            Arc::clone(galley),
            t.muted.color(),
        );
    }
    response
}

fn level_word(level: Level) -> &'static str {
    match level {
        Level::Info => "",
        Level::Warning => WARNING,
        Level::Error => ERROR,
    }
}

fn level_tone(level: Level) -> Tone {
    match level {
        Level::Info => Tone::Neutral,
        Level::Warning => Tone::Warn,
        Level::Error => Tone::Err,
    }
}

fn paint_line(
    ui: &egui::Ui,
    t: &Tokens,
    rect: egui::Rect,
    line: &LogLine,
    open: bool,
    hovered: bool,
) {
    let painter = ui.painter();
    if open || hovered {
        painter.rect_filled(
            rect,
            widgets::sizes::ROW_RADIUS,
            if open { t.sel.color() } else { t.hover.color() },
        );
    }
    let mid = rect.top() + ROW_H / 2.0;
    let tone = level_tone(line.level);
    let icon_rect =
        egui::Rect::from_center_size(egui::pos2(rect.left() + 22.0, mid), egui::vec2(16.0, 16.0));
    if line.level == Level::Info {
        crate::icons::paint(painter, icon_rect, Icon::Info, t.muted.color());
    } else {
        widgets::paint_tone_icon(ui, icon_rect, tone);
    }
    let mono = egui::FontId::monospace(13.0);
    painter.text(
        egui::pos2(rect.left() + 40.0, mid),
        egui::Align2::LEFT_CENTER,
        &line.time,
        mono,
        t.muted.color(),
    );
    let text_x = rect.left() + 40.0 + 64.0;
    let galley = painter.layout(
        line.text.clone(),
        egui::FontId::proportional(14.5),
        t.text.color(),
        (rect.right() - text_x - 12.0).max(40.0),
    );
    let clipped = painter.with_clip_rect(egui::Rect::from_min_max(
        egui::pos2(text_x, rect.top()),
        egui::pos2(rect.right() - 8.0, rect.top() + ROW_H),
    ));
    clipped.galley(
        egui::pos2(text_x, mid - galley.size().y.min(ROW_H) / 2.0),
        galley,
        t.text.color(),
    );
}

/// A line of the preview, a little taller than the full log's and not folding.
fn line_row(ui: &mut egui::Ui, t: &Tokens, line: &LogLine, open: bool, hovered: bool) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), ROW_H),
        egui::Sense::hover(),
    );
    let label = format!("{} {} {}", level_word(line.level), line.time, line.text);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
    paint_line(ui, t, rect, line, open, hovered);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_ui_model::pages::mods_test::LogLine;

    /// The log card of `state` alone in a window.
    fn harness(state: State) -> Harness<'static, (State, Shown)> {
        let mut h = Harness::builder().with_size([700.0, 900.0]).build_ui_state(
            |ui, (state, shown): &mut (State, Shown)| {
                if crate::is_set_up(ui.ctx()) {
                    card(ui, &crate::theme::DARK, state, shown);
                } else {
                    crate::set_up(ui.ctx());
                    ui.ctx().request_repaint();
                }
            },
            (state, Shown::default()),
        );
        h.run_steps(6);
        h
    }

    /// Where the text `text` was painted in the last frame, if it was.
    fn painted_text(h: &Harness<'static, (State, Shown)>, text: &str) -> Option<egui::Rect> {
        fn find(shape: &egui::Shape, text: &str) -> Option<egui::Rect> {
            match shape {
                egui::Shape::Text(shape) if shape.galley.job.text == text => {
                    Some(shape.galley.rect.translate(shape.pos.to_vec2()))
                }
                egui::Shape::Vec(all) => all.iter().find_map(|s| find(s, text)),
                _ => None,
            }
        }
        h.output().shapes.iter().find_map(|c| find(&c.shape, text))
    }

    #[test]
    fn a_long_detail_wraps_inside_the_card() {
        let detail = "a made-up detail that goes on "
            .repeat(12)
            .trim()
            .to_owned();
        let mut state = State::default();
        state.push_log(LogLine::new(Level::Info, "00:00", "one line", &detail));
        state.full_log_open = true;
        state.toggle_line(0);
        let h = harness(state);
        let list = h.get_by_label(LOG_SCROLL).rect();
        assert!(
            h.query_by_label(&detail).is_none(),
            "the detail is drawn, not a node"
        );
        let said = painted_text(&h, &detail).expect("the detail is painted");
        assert!(said.height() > 30.0, "{said:?} takes several lines");
        assert!(
            said.left() >= list.left() && said.right() <= list.right(),
            "{said:?} stays inside {list:?}"
        );
        assert!(said.bottom() <= list.bottom(), "{said:?} in {list:?}");
    }

    #[test]
    fn a_row_keeps_its_id_while_the_log_scrolls() {
        let mut state = State::default();
        for i in 0..60 {
            state.push_log(LogLine::new(
                Level::Info,
                "00:00",
                &format!("line {i:02}"),
                "",
            ));
        }
        state.full_log_open = true;
        let mut h = harness(state);
        let row = h.get_by_label_contains("line 05");
        let (id, top) = (row.accesskit_node().id(), row.rect().top());
        row.hover();
        h.run_steps(2);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -60.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Wheel,
        });
        h.run_steps(30);
        let row = h.get_by_label_contains("line 05");
        assert!(row.rect().top() < top, "the list scrolled");
        assert_eq!(row.accesskit_node().id(), id);
    }

    #[test]
    fn only_the_rows_in_the_window_are_drawn() {
        assert_eq!(visible(0, None, 0.0, 360.0), 0..0);
        assert_eq!(visible(5, None, 0.0, 360.0), 0..5);
        assert_eq!(visible(1000, None, 0.0, 360.0), 0..9);
        assert_eq!(visible(1000, None, 4000.0, 4360.0), 100..109);
        assert_eq!(visible(1000, None, 39_990.0, 40_350.0), 999..1000);
        assert_eq!(visible(1000, None, 99_999.0, 100_300.0), 1000..1000);
    }

    #[test]
    fn an_open_row_pushes_the_rows_after_it_down() {
        // Row 2 is 100 points taller: row 3 starts at 220, so a window at 200 still touches row 2 (its tail) and row 3.
        assert_eq!(visible(10, Some((2, 100.0)), 200.0, 260.0), 2..4);
        assert_eq!(visible(10, Some((2, 100.0)), 0.0, 40.0), 0..1);
        // Rows after the open one are further down than they would be.
        assert_eq!(visible(100, Some((0, 400.0)), 400.0, 440.0), 0..1);
        assert_eq!(visible(100, Some((0, 400.0)), 440.0, 480.0), 1..2);
    }

    #[test]
    fn what_shows_is_worked_out_again_only_when_the_log_the_filter_or_the_search_change() {
        let mut state = State::default();
        for i in 0..50 {
            state.push_log(LogLine::new(
                if i % 10 == 0 {
                    Level::Error
                } else {
                    Level::Info
                },
                "00:00",
                &format!("line {i}"),
                "",
            ));
        }
        let mut shown = Shown::default();
        assert_eq!(shown.of(&state).len(), 50);
        state.filter = LogFilter::Errors;
        assert_eq!(shown.of(&state), [0, 10, 20, 30, 40]);
        // The cached answer is kept while nothing changed: poke it and see it is not worked out again.
        shown.lines.push(99);
        assert_eq!(shown.of(&state).len(), 6);
        state.query = "line 2".into();
        assert_eq!(shown.of(&state), [20]);
        state.push_log(LogLine::new(Level::Error, "00:01", "line 2 again", ""));
        assert_eq!(shown.of(&state), [20, 50]);
    }
}
