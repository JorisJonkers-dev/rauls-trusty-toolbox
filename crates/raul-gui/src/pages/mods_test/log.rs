// SPDX-License-Identifier: GPL-3.0-only
//! The log card of the Stability tests page: the last warnings and errors with their times, and the full log under a fold with the
//! filter All, Warnings and Errors, a search and Export log.
//!
//! The full log is text, not rows: one read-only text field over every line that shows, so it is selected like text in any
//! app (drag over lines, Ctrl+A or Cmd+A for all of it while it has focus, Ctrl+C or Cmd+C to copy). What the filter and
//! the search let through, and the text laid out from it, are worked out again only when the filter, the search, the
//! log or the theme changed.

use super::{
    ERROR, EXPAND_LOG, EXPORT_LOG, LOG, LOG_CLEAN, LOG_NONE, LOG_RESIZE, LOG_RUN, LOG_SCROLL,
    NOTHING_MATCHES, SEARCH_LOG, SHRINK_LOG, WARNING, card_header, count,
};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone, segmented, tag};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::mods_test::{Level, LogFilter, State};

/// The height the box of the log starts with: about sixteen lines of the text.
pub const BOX_H: f32 = 320.0;
/// The least the box can be dragged to.
pub const BOX_MIN: f32 = 120.0;
/// The most, as a part of the window's height.
const BOX_MAX_PART: f32 = 0.8;
/// The side of the grip at the bottom-right corner that drags the height.
const GRIP: f32 = 18.0;

/// What the full log worked out and keeps until the log, the filter, the search or the theme changes.
#[derive(Debug, Default)]
pub struct Shown {
    key: Option<(LogFilter, String, u64, usize)>,
    /// The lines that show, by index in the log.
    pub lines: Vec<usize>,
    /// The text of those lines, as it is laid out and as it is copied, and how each part of it looks.
    text: Option<(egui::Color32, egui::text::LayoutJob)>,
    /// The height the person dragged the box to; `None`: [`BOX_H`]. The page keeps it with the other saved state.
    pub height: Option<f32>,
}

impl Shown {
    /// The lines of `state` that show, worked out again only when something they depend on changed.
    pub fn of(&mut self, state: &State) -> &[usize] {
        let key = (
            state.filter,
            state.query.clone(),
            state.revision,
            state.lines().len(),
        );
        if self.key.as_ref() != Some(&key) {
            self.lines = state.shown();
            self.key = Some(key);
            self.text = None;
        }
        &self.lines
    }

    /// The laid out text of the lines that show, in the colours of `t`.
    fn job(&mut self, t: &Tokens, state: &State) -> &egui::text::LayoutJob {
        let colour = t.text.color();
        if self.text.as_ref().is_none_or(|(c, _)| *c != colour) {
            let lines: Vec<usize> = self.of(state).to_vec();
            self.text = Some((colour, text_of(t, state, &lines)));
        }
        self.text.as_ref().map(|(_, job)| job).expect("just made")
    }
}

/// The text of the lines `shown` of `state`: for each the time, the level and the line, and its detail indented under it.
/// The one place the format is made, so what is painted is what is copied.
pub fn text_of(t: &Tokens, state: &State, shown: &[usize]) -> egui::text::LayoutJob {
    use egui::text::{LayoutJob, TextFormat};
    let format = |font: egui::FontId, color: egui::Color32| TextFormat {
        font_id: font,
        color,
        line_height: Some(22.0),
        ..TextFormat::default()
    };
    let mono = egui::FontId::monospace(13.0);
    let mut job = LayoutJob::default();
    for i in shown {
        let line = &state.lines()[*i];
        let tone = match line.level {
            Level::Info => t.muted.color(),
            Level::Warning => t.warn.color(),
            Level::Error => t.err.color(),
        };
        job.append(&line.time, 0.0, format(mono.clone(), t.muted.color()));
        job.append(
            &format!("  {:<7}  ", level_word(line.level)),
            0.0,
            format(mono.clone(), tone),
        );
        job.append(
            &line.text.replace('\n', " "),
            0.0,
            format(egui::FontId::proportional(14.5), t.text.color()),
        );
        job.append("\n", 0.0, format(mono.clone(), t.text.color()));
        for detail in line.detail.lines() {
            job.append(
                &format!("    {detail}\n"),
                0.0,
                format(egui::FontId::proportional(13.8), t.muted.color()),
            );
        }
    }
    job
}

/// The log card.
pub fn card(ui: &mut egui::Ui, t: &Tokens, state: &mut State, shown: &mut Shown) -> Asked {
    let mut asked = Asked::default();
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
        if state.lines().is_empty() && state.runs.is_empty() {
            widgets::card_text(ui, RichText::new(LOG_NONE).color(t.muted.color()));
        } else {
            asked = full_log(ui, t, state, shown);
        }
    });
    asked
}

/// What the full log asked for in this frame.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    /// Export log was clicked.
    pub export: bool,
}

/// "Run": the run the log shows, and the others to open, newest first; the current run is the first.
fn run_picker(ui: &mut egui::Ui, state: &mut State) {
    if state.runs.is_empty() {
        return;
    }
    let offset = crate::local_time::offset_secs();
    let shown = state
        .shown_run()
        .map_or_else(|| LOG_RUN.to_owned(), |m| m.label(offset));
    let mut pick: Option<Option<usize>> = None;
    ui.horizontal(|ui| {
        let combo = egui::ComboBox::from_id_salt("test-log-run")
            .width(300.0)
            .selected_text(shown)
            .show_ui(ui, |ui| {
                if let Some(run) = &state.run {
                    let on = state.viewing.is_none();
                    if ui
                        .selectable_label(on, format!("{} (this run)", run.label(offset)))
                        .clicked()
                    {
                        pick = Some(None);
                    }
                }
                for (i, r) in state.runs.iter().enumerate().rev() {
                    let on = state.viewing == Some(i);
                    if ui.selectable_label(on, r.meta.label(offset)).clicked() {
                        pick = Some(Some(i));
                    }
                }
            });
        combo
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, LOG_RUN));
    });
    ui.add_space(crate::layout::SECTION_HEADER_GAP);
    if let Some(index) = pick {
        state.view(index);
    }
}

fn full_log(ui: &mut egui::Ui, t: &Tokens, state: &mut State, shown: &mut Shown) -> Asked {
    let labels: Vec<String> = LogFilter::ALL
        .iter()
        .map(|f| f.label().to_owned())
        .collect();
    let at = LogFilter::ALL
        .iter()
        .position(|f| *f == state.filter)
        .unwrap_or(0);
    let mut asked = Asked::default();
    run_picker(ui, state);
    let clicked = super::search::bar(ui, t, &mut state.query, SEARCH_LOG, 200.0, |ui| {
        let picked = segmented(ui, &labels, at);
        // Expand log jumps to the tallest the box can be; at that height the same button puts it back.
        let most = box_max(ui);
        let at_most = shown.height.is_some_and(|h| h >= most - 1.0);
        let (icon, label) = if at_most {
            (Icon::Down, SHRINK_LOG)
        } else {
            (Icon::Up, EXPAND_LOG)
        };
        if widgets::button_icon(ui, ButtonKind::Secondary, Some(icon), label).clicked() {
            shown.height = if at_most { None } else { Some(most) };
        }
        asked.export =
            widgets::button_icon(ui, ButtonKind::Secondary, Some(Icon::Dl), EXPORT_LOG).clicked();
        picked
    });
    if let Some(i) = clicked {
        state.filter = LogFilter::ALL[i];
    }
    if shown.of(state).is_empty() {
        ui.label(RichText::new(NOTHING_MATCHES).color(t.muted.color()));
        return asked;
    }
    let job = shown.job(t, state).clone();
    let mut layouter = |ui: &egui::Ui, _: &dyn egui::TextBuffer, wrap_width: f32| {
        let mut job = job.clone();
        job.wrap.max_width = wrap_width;
        ui.painter().layout_job(job)
    };
    let mut read_only: &str = &job.text;
    let height = shown.height.unwrap_or(BOX_H).clamp(BOX_MIN, box_max(ui));
    let boxed = egui::Frame::new()
        .fill(t.sunk.color())
        .corner_radius(widgets::sizes::ROW_RADIUS)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::ScrollArea::vertical()
                .id_salt("test-full-log")
                .min_scrolled_height(height - 12.0)
                .max_height(height - 12.0)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let out = egui::TextEdit::multiline(&mut read_only)
                        .id_salt("test-full-log-text")
                        .frame(egui::Frame::NONE)
                        .desired_width(f32::INFINITY)
                        .desired_rows(1)
                        .layouter(&mut layouter)
                        .show(ui);
                    // Named "Full log", and holding all of its text for assistive technology.
                    out.response.widget_info(|| {
                        let mut info = egui::WidgetInfo::text_edit(true, "", &job.text, "");
                        info.label = Some(LOG_SCROLL.to_owned());
                        info
                    });
                });
        });
    // The grip at the bottom-right corner: the box is resized in height only.
    let rect = boxed.response.rect;
    let grip = egui::Rect::from_min_size(
        rect.right_bottom() - egui::vec2(GRIP, GRIP),
        egui::vec2(GRIP, GRIP),
    );
    let handle = ui.interact(
        grip,
        ui.scope_id().with("test-log-grip"),
        egui::Sense::drag(),
    );
    handle.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, LOG_RESIZE));
    if handle.hovered() || handle.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if handle.dragged() {
        shown.height = Some((height + handle.drag_delta().y).clamp(BOX_MIN, box_max(ui)));
    }
    let mark = t.muted.color();
    for k in [4.0, 9.0, 14.0] {
        ui.painter().line_segment(
            [
                egui::pos2(rect.right() - 3.0, rect.bottom() - k),
                egui::pos2(rect.right() - k, rect.bottom() - 3.0),
            ],
            egui::Stroke::new(1.5, mark),
        );
    }
    asked
}

/// The tallest the box can be: most of the window's height.
fn box_max(ui: &egui::Ui) -> f32 {
    (ui.ctx().content_rect().height() * BOX_MAX_PART).max(BOX_MIN)
}

fn level_word(level: Level) -> &'static str {
    match level {
        Level::Info => "",
        Level::Warning => WARNING,
        Level::Error => ERROR,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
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

    fn lines(n: usize) -> State {
        let mut state = State::default();
        for i in 0..n {
            state.push_log(LogLine::new(
                if i == 1 { Level::Warning } else { Level::Info },
                &format!("14:02:{i:02}"),
                &format!("line {i:02}"),
                if i == 1 { "its detail" } else { "" },
            ));
        }
        state.full_log_open = true;
        state
    }

    #[test]
    fn the_text_of_the_log_is_what_is_painted_and_what_is_copied() {
        let state = lines(3);
        let job = text_of(&crate::theme::DARK, &state, &[0, 1, 2]);
        assert_eq!(
            job.text,
            "14:02:00           line 00\n14:02:01  Warning  line 01\n    its detail\n14:02:02           line 02\n"
        );
        assert!(text_of(&crate::theme::DARK, &state, &[]).is_empty());
    }

    #[test]
    fn the_full_log_is_one_text_the_whole_of_which_can_be_selected_and_copied() {
        let mut h = harness(lines(40));
        let log = h.get_by_label(LOG_SCROLL);
        let r = log.rect();
        let at = egui::pos2(r.left() + 40.0, r.top() + 10.0);
        h.event(egui::Event::PointerMoved(at));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
        }
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
        h.run_steps(3);
        h.event(egui::Event::Copy);
        h.step();
        let copied: Vec<String> = h
            .output()
            .platform_output
            .commands
            .iter()
            .filter_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        let text = copied.last().expect("Cmd+C copies");
        assert!(text.starts_with("14:02:00  "), "{text}");
        assert!(
            text.contains("Warning  line 01\n    its detail\n"),
            "{text}"
        );
        assert!(
            text.trim_end().ends_with("line 39"),
            "all of it, not what is on screen: {text}"
        );
        assert_eq!(text.lines().count(), 41);
    }

    #[test]
    fn dragging_over_lines_selects_them_and_the_log_cannot_be_typed_into() {
        let mut h = harness(lines(6));
        let r = h.get_by_label(LOG_SCROLL).rect();
        let (from, to) = (
            egui::pos2(r.left() + 12.0, r.top() + 5.0),
            egui::pos2(r.left() + 200.0, r.top() + 5.0 + 22.0 * 2.0),
        );
        h.event(egui::Event::PointerMoved(from));
        h.event(egui::Event::PointerButton {
            pos: from,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        h.event(egui::Event::PointerMoved(to));
        h.run_steps(2);
        h.event(egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        h.event(egui::Event::Copy);
        h.step();
        let copied = h
            .output()
            .platform_output
            .commands
            .iter()
            .rev()
            .find_map(|c| match c {
                egui::OutputCommand::CopyText(t) => Some(t.clone()),
                _ => None,
            })
            .expect("a drag selected something");
        assert!(copied.contains(":02:00"), "{copied}");
        assert!(
            copied.contains("14:02:01") && !copied.contains("14:02:05"),
            "{copied}"
        );
        h.event(egui::Event::Text("typed".to_owned()));
        h.run_steps(2);
        assert!(h.query_by_label_contains("typed").is_none());
        assert_eq!(h.state().0.log.len(), 6);
    }

    /// The height of the box the log scrolls in: the sunk fill behind the text.
    fn box_height(h: &Harness<'static, (State, Shown)>) -> f32 {
        fn find(shape: &egui::Shape, fill: egui::Color32) -> Option<f32> {
            match shape {
                egui::Shape::Rect(r) if r.fill == fill => Some(r.rect.height()),
                egui::Shape::Vec(all) => all.iter().find_map(|s| find(s, fill)),
                _ => None,
            }
        }
        let fill = crate::theme::DARK.sunk.color();
        h.output()
            .shapes
            .iter()
            .find_map(|c| find(&c.shape, fill))
            .expect("the box is painted")
    }

    #[test]
    fn the_log_is_always_shown_with_a_box_of_about_sixteen_lines() {
        let h = harness(lines(60));
        assert!(
            h.query_by_label(LOG_SCROLL).is_some(),
            "no fold to open first"
        );
        assert!(box_height(&h) >= 300.0, "{}", box_height(&h));
        assert!((box_height(&h) - BOX_H).abs() < 2.0);
    }

    #[test]
    fn expand_log_jumps_to_the_tallest_box_and_back() {
        let mut h = harness(lines(60));
        let small = box_height(&h);
        h.get_by_label(EXPAND_LOG).click();
        h.run_steps(4);
        let most = box_height(&h);
        assert!(most > small + 100.0, "{small} then {most}");
        assert!(
            most <= 900.0 * 0.8 + 1.0,
            "no more than 80 % of the window: {most}"
        );
        h.get_by_label(SHRINK_LOG).click();
        h.run_steps(4);
        assert!((box_height(&h) - small).abs() < 1.0);
    }

    #[test]
    fn dragging_the_corner_changes_the_height_and_not_the_width_within_its_limits() {
        let mut h = harness(lines(60));
        let width =
            |h: &Harness<'static, (State, Shown)>| h.get_by_label(LOG_SCROLL).rect().width();
        let (w0, h0) = (width(&h), box_height(&h));
        let grip = h.get_by_label(LOG_RESIZE).rect().center();
        let drag = |h: &mut Harness<'static, (State, Shown)>, from: egui::Pos2, to: egui::Pos2| {
            h.event(egui::Event::PointerMoved(from));
            h.event(egui::Event::PointerButton {
                pos: from,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
            h.event(egui::Event::PointerMoved(to));
            h.run_steps(2);
            h.event(egui::Event::PointerButton {
                pos: to,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(3);
        };
        drag(&mut h, grip, grip + egui::vec2(-60.0, 100.0));
        let h1 = box_height(&h);
        assert!((h1 - (h0 + 100.0)).abs() < 3.0, "{h0} then {h1}");
        assert!((width(&h) - w0).abs() < 1.0, "the width stays");
        assert_eq!(
            h.state().1.height.map(f32::round),
            Some(h1.round()),
            "kept for the page to save"
        );
        let grip = h.get_by_label(LOG_RESIZE).rect().center();
        drag(&mut h, grip, grip + egui::vec2(0.0, -2000.0));
        assert!(
            (box_height(&h) - BOX_MIN).abs() < 2.0,
            "not below the least: {}",
            box_height(&h)
        );
        let grip = h.get_by_label(LOG_RESIZE).rect().center();
        drag(&mut h, grip, grip + egui::vec2(0.0, 5000.0));
        assert!(
            box_height(&h) <= 900.0 * 0.8 + 1.0,
            "not above 80 %: {}",
            box_height(&h)
        );
    }

    #[test]
    fn export_log_is_asked_for_by_its_button() {
        let mut h = harness(lines(2));
        assert!(h.query_by_label(EXPORT_LOG).is_some());
        let mut asked = Vec::new();
        let mut h2 = Harness::builder().with_size([700.0, 900.0]).build_ui_state(
            |ui, (state, shown, asked): &mut (State, Shown, Vec<Asked>)| {
                if crate::is_set_up(ui.ctx()) {
                    asked.push(card(ui, &crate::theme::DARK, state, shown));
                } else {
                    crate::set_up(ui.ctx());
                    ui.ctx().request_repaint();
                }
            },
            (lines(2), Shown::default(), std::mem::take(&mut asked)),
        );
        h2.run_steps(6);
        h2.get_by_label(EXPORT_LOG).click();
        h2.run_steps(4);
        assert!(h2.state().2.iter().any(|a| a.export));
        h.run_steps(1);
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
