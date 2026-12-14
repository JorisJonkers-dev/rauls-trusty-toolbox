// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiLog.vue`: a log. Lines with their time, level, text and a detail under them, as plain text that is
//! selected and copied like any text. The caller filters the lines. `search` shows the search field and the
//! "Warnings only" switch above the box, `title` adds a head line and `closable` a close button in it. The box has a
//! fixed height and scrolls inside; `tall` makes it high, and `short` caps it low so it does not push the page.
//!
//! The demo's `search` prop and its two models (`v-model:q`, `v-model:only`) are one call here: [`Log::search`].

use super::button::{Button, Kind};
use super::search::Search;
use super::switch::Switch;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32, vec2};

crate::texts!(TEXTS {
    NOTHING = "Nothing matches.";
    CLOSE = "Close the log";
    SEARCH = "Search the log";
    WARNINGS_ONLY = "Warnings only";
    WARNING = "warning";
    ERROR = "error";
});

/// The height of the box.
pub const BOX_H: f32 = 320.0;
/// The most height of a short box.
pub const SHORT_H: f32 = 150.0;
/// The share of the window a tall box takes.
pub const TALL: f32 = 0.8;
/// The padding of the box: at the sides, and over and under the lines.
pub const BOX_PAD: (i8, i8) = (4, 6);
/// The padding of a line: at the sides, and over and under it.
pub const LINE_PAD: (i8, f32) = (10, 3.0);
/// The room after the time and after the level.
pub const AFTER: f32 = 10.0;
/// The least width of the level, in characters.
pub const LEVEL_CH: usize = 7;
/// How far a detail is indented.
pub const DETAIL_INDENT: f32 = 20.0;
/// The room over and under the line that says nothing matches.
pub const NONE_PAD: f32 = 6.0;
/// The text size in rem.
pub const TEXT_REM: f32 = 0.86;

/// The level of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LogLevel {
    /// Information. The default.
    #[default]
    Info,
    /// A warning.
    Warn,
    /// An error.
    Err,
}

impl LogLevel {
    /// The word a line shows for its level: nothing for information.
    pub fn word(self) -> &'static str {
        match self {
            LogLevel::Info => "",
            LogLevel::Warn => WARNING,
            LogLevel::Err => ERROR,
        }
    }

    /// The colour of that word.
    pub fn color(self, c: &Colors) -> Color32 {
        match self {
            LogLevel::Info => c.muted,
            LogLevel::Warn => c.warn,
            LogLevel::Err => c.err,
        }
    }
}

/// One line of a log (`LogLine`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogLine {
    /// The time of day it was written.
    pub tm: String,
    /// Its level.
    pub level: LogLevel,
    /// What it says.
    pub text: String,
    /// More about it, under the line.
    pub detail: Option<String>,
}

impl LogLine {
    /// A line written at `tm`, of `level`, that says `text`.
    pub fn new(tm: impl Into<String>, level: LogLevel, text: impl Into<String>) -> Self {
        Self {
            tm: tm.into(),
            level,
            text: text.into(),
            detail: None,
        }
    }

    /// `detail`: more about the line, under it.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// The line as one run of text: the time and the level in monospace, each with room after it, then the text.
    fn job(&self, ui: &egui::Ui, c: &Colors, width: f32) -> egui::text::LayoutJob {
        let size = tokens::rem(TEXT_REM);
        let mono = tokens::mono(ui, size);
        let format = |font: &egui::FontId, colour| egui::TextFormat::simple(font.clone(), colour);
        let mut job = egui::text::LayoutJob::default();
        job.wrap.max_width = width;
        job.append(&self.tm, 0.0, format(&mono, c.muted));
        let level = format!("{:<LEVEL_CH$}", self.level.word());
        job.append(&level, AFTER, format(&mono, self.level.color(c)));
        job.append(
            &self.text,
            AFTER,
            format(&tokens::regular(ui, size), c.text),
        );
        job
    }
}

/// What a [`Log`] reports.
#[derive(Debug, Clone)]
pub struct LogOutput {
    /// The response of the whole log.
    pub response: egui::Response,
    /// `@close`: the close button in the head was clicked.
    pub close: bool,
}

/// A log (`UiLog`).
#[derive(Debug)]
#[must_use]
pub struct Log<'a> {
    lines: &'a [LogLine],
    label: String,
    title: Option<String>,
    closable: bool,
    search: Option<(&'a mut String, &'a mut bool)>,
    short: bool,
    tall: bool,
    empty: String,
}

impl<'a> Log<'a> {
    /// The log of `lines`, which assistive technology calls `label`.
    pub fn new(lines: &'a [LogLine], label: impl Into<String>) -> Self {
        Self {
            lines,
            label: label.into(),
            title: None,
            closable: false,
            search: None,
            short: false,
            tall: false,
            empty: NOTHING.to_owned(),
        }
    }

    /// `title`: a head line over the log.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `closable`: a close button in the head; it shows only with a title.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// `search`: the search field over `q` and the "Warnings only" switch over `only`, above the box.
    pub fn search(mut self, q: &'a mut String, only: &'a mut bool) -> Self {
        self.search = Some((q, only));
        self
    }

    /// `short`: the box is as high as its lines, to 150 px.
    pub fn short(mut self, short: bool) -> Self {
        self.short = short;
        self
    }

    /// `tall`: the box takes four fifths of the height of the window.
    pub fn tall(mut self, tall: bool) -> Self {
        self.tall = tall;
        self
    }

    /// `empty`: what the box says without lines; "Nothing matches." without one.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    /// The height of the box, and whether it is only as high as its lines.
    fn height(&self, window: f32) -> (f32, bool) {
        if self.tall {
            // Both together: the cap of a short box holds, as in the demo's style sheet.
            let cap = if self.short { SHORT_H } else { f32::INFINITY };
            ((TALL * window).min(cap), false)
        } else if self.short {
            (SHORT_H, true)
        } else {
            (BOX_H, false)
        }
    }

    /// Draws the log and says whether it was closed.
    pub fn show(mut self, ui: &mut egui::Ui) -> LogOutput {
        let c = tokens::colors(ui);
        let mut close = false;
        let search = self.search.take();
        let response = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing = vec2(tokens::GAP_M, tokens::GAP_M);
                if let Some(title) = &self.title {
                    ui.horizontal(|ui| {
                        let text = egui::RichText::new(title)
                            .font(tokens::semibold(ui, tokens::FS))
                            .color(c.muted);
                        ui.add(egui::Label::new(text).truncate().selectable(false));
                        if self.closable {
                            let right = egui::Layout::right_to_left(egui::Align::Center);
                            ui.with_layout(right, |ui| {
                                let button = Button::new()
                                    .kind(Kind::Ghost)
                                    .sm(true)
                                    .icon(IconName::X)
                                    .title(CLOSE);
                                close = button.show(ui).clicked();
                            });
                        }
                    });
                }
                if let Some((q, only)) = search {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = tokens::GAP_L;
                        Search::new(q, SEARCH).ph(SEARCH).show(ui);
                        let right = egui::Layout::right_to_left(egui::Align::Center);
                        ui.with_layout(right, |ui| {
                            ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                            let text = egui::RichText::new(WARNINGS_ONLY)
                                .font(tokens::regular(ui, tokens::FS))
                                .color(c.text);
                            ui.add(egui::Label::new(text).selectable(false));
                            Switch::new(only, WARNINGS_ONLY).show(ui);
                        });
                    });
                }
                self.draw_box(ui, &c);
            })
            .response;
        LogOutput { response, close }
    }

    fn draw_box(&self, ui: &mut egui::Ui, c: &Colors) {
        let (height, shrink) = self.height(ui.ctx().content_rect().height());
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Log)
            .accessibility_label(self.label.clone());
        let scroll = ui.next_auto_id();
        let scope = ui.scope_builder(builder, |ui| {
            egui::Frame::new()
                .fill(c.sunk)
                .corner_radius(tokens::R_CARD)
                .inner_margin(egui::Margin::symmetric(BOX_PAD.0, BOX_PAD.1))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let inner = height - 2.0 * f32::from(BOX_PAD.1);
                    egui::ScrollArea::vertical()
                        .id_salt(scroll)
                        .max_height(inner)
                        .min_scrolled_height(inner)
                        .auto_shrink([false, shrink])
                        .show_viewport(ui, |ui, view| self.draw_lines(ui, c, view));
                });
        });
        // The node of the box gets its place on the screen.
        scope
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Log, true, &self.label));
    }

    /// The lines in view, and a stand-in of the height of each of the others: laying out thousands of lines each
    /// frame is what a long log cannot afford. A stand-in has no picture and is not selectable, but it says the same
    /// words to an assistive technology, so the whole log is read from the box.
    fn draw_lines(&self, ui: &mut egui::Ui, c: &Colors, view: egui::Rect) {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        let font = tokens::regular(ui, tokens::rem(TEXT_REM));
        let muted = |text: &str| egui::RichText::new(text).font(font.clone()).color(c.muted);
        let row = ui.fonts_mut(|f| f.row_height(&font));
        let heights = Heights::of(ui, self.lines, ui.available_width() - 2.0 * f32::from(LINE_PAD.0));
        let mut known = heights.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // A screen above and below what shows, so a scroll does not show a stand-in.
        let (from, to) = (view.min.y - view.height(), view.max.y + view.height());
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(LINE_PAD.0, 0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let mut y = 0.0_f32;
                for (at, line) in self.lines.iter().enumerate() {
                    let guess = 2.0 * LINE_PAD.1 + row * if line.detail.is_some() { 2.0 } else { 1.0 };
                    let height = known.of[at].unwrap_or(guess);
                    if y + height < from || y > to {
                        let (rect, response) = ui.allocate_exact_size(
                            vec2(ui.available_width(), height),
                            egui::Sense::hover(),
                        );
                        let _ = rect;
                        ui.ctx().accesskit_node_builder(response.id, |node| {
                            node.set_role(egui::accesskit::Role::Label);
                            let mut words = format!(
                                "{}{:<LEVEL_CH$}{}",
                                line.tm,
                                line.level.word(),
                                line.text
                            );
                            if let Some(detail) = &line.detail {
                                words.push('\n');
                                words.push_str(detail);
                            }
                            node.set_value(words);
                        });
                        y += height;
                        continue;
                    }
                    let top = ui.cursor().top();
                    ui.add_space(LINE_PAD.1);
                    let job = line.job(ui, c, ui.available_width());
                    ui.add(egui::Label::new(job).selectable(true));
                    if let Some(detail) = &line.detail {
                        ui.horizontal(|ui| {
                            ui.add_space(DETAIL_INDENT);
                            ui.add(egui::Label::new(muted(detail)).wrap().selectable(true));
                        });
                    }
                    ui.add_space(LINE_PAD.1);
                    let drawn = ui.cursor().top() - top;
                    known.of[at] = Some(drawn);
                    y += drawn;
                }
                if self.lines.is_empty() {
                    ui.add_space(NONE_PAD);
                    ui.add(egui::Label::new(muted(&self.empty)).wrap().selectable(true));
                    ui.add_space(NONE_PAD);
                }
            });
    }
}

/// What a log has measured of its lines: the height of each one that was drawn, kept while the lines and the width
/// are the same.
#[derive(Default)]
struct Measured {
    key: u64,
    of: Vec<Option<f32>>,
}

type Heights = std::sync::Arc<std::sync::Mutex<Measured>>;

trait HeightsOf {
    fn of(ui: &egui::Ui, lines: &[LogLine], width: f32) -> Heights;
}

impl HeightsOf for Heights {
    fn of(ui: &egui::Ui, lines: &[LogLine], width: f32) -> Heights {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        width.round().to_bits().hash(&mut hasher);
        lines.len().hash(&mut hasher);
        for line in lines {
            line.tm.hash(&mut hasher);
            line.level.hash(&mut hasher);
            line.text.hash(&mut hasher);
            line.detail.hash(&mut hasher);
        }
        let key = hasher.finish();
        let id = ui.scope_id().with("measured");
        let shared: Heights = ui.data_mut(|d| d.get_temp_mut_or_default::<Heights>(id).clone());
        {
            let mut m = shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if m.key != key || m.of.len() != lines.len() {
                m.key = key;
                m.of = vec![None; lines.len()];
            }
        }
        shared
    }
}

crate::texts!(DEMO {
    DEMO_PLACE_LABEL = "Log of the place";
    DEMO_PLACE_TITLE = "Goodsprings \u{b7} 2.7 s \u{b7} 1 hitch";
    DEMO_FULL_LABEL = "Full log";
    DEMO_LOADED = "Loaded Goodsprings in 1.8 s (1 of 80)";
    DEMO_MISSING = "Primm: Missing texture in WFO.esp";
    DEMO_MISSING_DETAIL = "A shrub near Primm uses a texture the mod does not ship.";
    DEMO_CRASH = "Crash in Freeside";
    DEMO_CRASH_DETAIL = "Last place: Freeside. Crash log: crash/run.log.";
});

/// The lines of the gallery demo.
fn demo_lines() -> Vec<LogLine> {
    vec![
        LogLine::new("14:02:10", LogLevel::Info, DEMO_LOADED),
        LogLine::new("14:03:12", LogLevel::Warn, DEMO_MISSING).detail(DEMO_MISSING_DETAIL),
        LogLine::new("14:06:20", LogLevel::Err, DEMO_CRASH).detail(DEMO_CRASH_DETAIL),
    ]
}

/// The lines of `lines` that the search `q` and the "Warnings only" switch leave, as the demo's page filters them.
fn filtered(lines: &[LogLine], q: &str, only: bool) -> Vec<LogLine> {
    let q = q.to_lowercase();
    lines
        .iter()
        .filter(|l| (!only || l.level != LogLevel::Info) && l.text.to_lowercase().contains(&q))
        .cloned()
        .collect()
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("log-demo");
    let lines = demo_lines();
    super::state::with(
        ui,
        id,
        || (true, String::new(), false),
        |ui, (open, q, only)| {
            ui.spacing_mut().item_spacing.y = tokens::GAP;
            if *open {
                let out = Log::new(&lines[..2], DEMO_PLACE_LABEL)
                    .short(true)
                    .closable(true)
                    .title(DEMO_PLACE_TITLE)
                    .show(ui);
                if out.close {
                    *open = false;
                }
            }
            let shown = filtered(&lines, q, *only);
            Log::new(&shown, DEMO_FULL_LABEL).search(q, only).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::NodeT as _;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn a_level_has_its_word_and_its_colour() {
        let c = colours();
        assert_eq!(LogLevel::Info.word(), "");
        assert_eq!(LogLevel::Warn.word(), WARNING);
        assert_eq!(LogLevel::Err.word(), ERROR);
        assert_eq!(LogLevel::Info.color(&c), c.muted);
        assert_eq!(LogLevel::Warn.color(&c), c.warn);
        assert_eq!(LogLevel::Err.color(&c), c.err);
        assert_eq!(LogLevel::default(), LogLevel::Info);
    }

    #[test]
    fn a_line_is_its_time_its_level_and_its_text_in_one_run() {
        let c = colours();
        let line = LogLine::new("14:03:12", LogLevel::Warn, "Missing texture");
        let job = testing::probe(|ui| line.job(ui, &c, 400.0));
        assert_eq!(job.text, "14:03:12warningMissing texture");
        assert_eq!(job.sections.len(), 3);
        let colours: Vec<Color32> = job.sections.iter().map(|s| s.format.color).collect();
        assert_eq!(colours, [c.muted, c.warn, c.text]);
        let spaces: Vec<f32> = job.sections.iter().map(|s| s.leading_space).collect();
        assert_eq!(spaces, [0.0, AFTER, AFTER]);
        assert_eq!(
            job.sections[0].format.font_id,
            job.sections[1].format.font_id
        );
        assert_ne!(
            job.sections[1].format.font_id,
            job.sections[2].format.font_id
        );
        testing::assert_close(job.wrap.max_width, 400.0);
        // A line of information keeps the room of the level, so the texts line up.
        let plain = LogLine::new("14:02:10", LogLevel::Info, "Loaded");
        let job = testing::probe(|ui| plain.job(ui, &c, 400.0));
        assert_eq!(job.text, "14:02:10       Loaded");
        assert_eq!(job.sections[1].format.color, c.muted);
        // A longer word takes the room it needs.
        assert_eq!(format!("{:<LEVEL_CH$}", "error"), "error  ");
    }

    #[test]
    fn the_box_is_a_log_of_a_fixed_height_on_the_sunk_colour() {
        let c = colours();
        let lines = demo_lines();
        let h = testing::harness(|ui| {
            Log::new(&lines, "Full log").show(ui);
        });
        let log = testing::node(&h, egui::Role::Log, "Full log").rect();
        testing::assert_close(log.height(), BOX_H);
        let frame = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.sunk)
            .expect("the box");
        assert_eq!(
            frame.corner_radius,
            egui::CornerRadius::from(tokens::R_CARD)
        );
        let first = h.get_by_label_contains(DEMO_LOADED).rect();
        testing::assert_close(
            first.left(),
            log.left() + f32::from(BOX_PAD.0) + f32::from(LINE_PAD.0),
        );
        testing::assert_close(first.top(), log.top() + f32::from(BOX_PAD.1) + LINE_PAD.1);
        let warning = h.get_by_label_contains(DEMO_MISSING).rect();
        testing::assert_close(warning.top(), first.bottom() + 2.0 * LINE_PAD.1);
        let detail = h.get_by_label(DEMO_MISSING_DETAIL).rect();
        testing::assert_close(detail.left(), warning.left() + DETAIL_INDENT);
        assert!(detail.top() >= warning.bottom() - 0.1);
        assert_eq!(testing::text_colour(&h, DEMO_MISSING_DETAIL), Some(c.muted));
        // No head and no search without their props.
        assert!(
            h.query_by_role_and_label(egui::Role::Button, CLOSE)
                .is_none()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Switch, WARNINGS_ONLY)
                .is_none()
        );
    }

    #[test]
    fn short_caps_the_box_low_and_tall_makes_it_high() {
        let lines = demo_lines();
        let h = testing::harness(|ui| {
            Log::new(&lines[..1], "Short").short(true).show(ui);
            Log::new(&lines, "Capped").short(true).show(ui);
        });
        let short = testing::node(&h, egui::Role::Log, "Short").rect();
        assert!(short.height() < 60.0, "{}", short.height());
        let capped = testing::node(&h, egui::Role::Log, "Capped").rect();
        assert!(capped.height() <= SHORT_H + 0.1);
        assert!(capped.height() > short.height());
        let h = testing::harness(|ui| {
            Log::new(&lines, "Tall").tall(true).show(ui);
        });
        let tall = testing::node(&h, egui::Role::Log, "Tall").rect();
        testing::assert_close(tall.height(), TALL * testing::SIZE[1]);
        let none: [LogLine; 0] = [];
        let both = Log::new(&none, "A").tall(true).short(true);
        assert_eq!(both.height(1000.0), (SHORT_H, false));
        assert_eq!(Log::new(&none, "A").height(1000.0), (BOX_H, false));
        assert_eq!(
            Log::new(&none, "A").short(true).height(1000.0),
            (SHORT_H, true)
        );
        assert_eq!(
            Log::new(&none, "A").tall(true).height(1000.0),
            (800.0, false)
        );
    }

    #[test]
    fn a_log_without_lines_says_so() {
        let c = colours();
        let none: [LogLine; 0] = [];
        let h = testing::harness(|ui| {
            Log::new(&none, "Empty").short(true).show(ui);
            Log::new(&none, "Own words")
                .short(true)
                .empty("No lines yet.")
                .show(ui);
        });
        assert_eq!(testing::text_colour(&h, NOTHING), Some(c.muted));
        let log = testing::node(&h, egui::Role::Log, "Empty").rect();
        let words = h.get_by_label(NOTHING).rect();
        testing::assert_close(words.top(), log.top() + f32::from(BOX_PAD.1) + NONE_PAD);
        testing::assert_close(
            words.left(),
            log.left() + f32::from(BOX_PAD.0) + f32::from(LINE_PAD.0),
        );
        assert!(h.query_by_label("No lines yet.").is_some());
    }

    #[test]
    fn the_head_shows_the_title_and_the_close_button_reports_a_close() {
        let c = colours();
        let lines = demo_lines();
        let mut h = testing::harness_state(0_u32, |ui, closes| {
            let out = Log::new(&lines, "Place")
                .title("Goodsprings")
                .closable(true)
                .short(true)
                .show(ui);
            if out.close {
                *closes += 1;
            }
        });
        assert_eq!(testing::text_colour(&h, "Goodsprings"), Some(c.muted));
        let title = h.get_by_label("Goodsprings").rect();
        let button = testing::node(&h, egui::Role::Button, CLOSE);
        let log = testing::node(&h, egui::Role::Log, "Place").rect();
        testing::assert_close(button.rect().right(), log.right());
        testing::assert_close(button.rect().center().y, title.center().y);
        testing::assert_close(
            log.top(),
            button.rect().bottom().max(title.bottom()) + tokens::GAP_M,
        );
        button.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
        // The button needs the head: no title, no button.
        let h = testing::harness(|ui| {
            Log::new(&lines, "Place").closable(true).show(ui);
        });
        assert!(
            h.query_by_role_and_label(egui::Role::Button, CLOSE)
                .is_none()
        );
        let h = testing::harness(|ui| {
            Log::new(&lines, "Place").title("Only a title").show(ui);
        });
        assert!(
            h.query_by_role_and_label(egui::Role::Button, CLOSE)
                .is_none()
        );
        assert!(h.query_by_label("Only a title").is_some());
    }

    #[test]
    fn the_search_and_the_switch_write_the_models_of_the_page() {
        let lines = demo_lines();
        let mut h = testing::harness_state((String::new(), false), |ui, (q, only)| {
            Log::new(&lines, "Full log").search(q, only).show(ui);
        });
        let field = testing::node(&h, egui::Role::SearchInput, SEARCH).rect();
        let switch = testing::node(&h, egui::Role::Switch, WARNINGS_ONLY).rect();
        let words = h
            .get_by_role_and_label(egui::Role::Label, WARNINGS_ONLY)
            .rect();
        let log = testing::node(&h, egui::Role::Log, "Full log").rect();
        // The input sits in its pill, after the rim and the search icon.
        let lead = tokens::PAD_CARD + 1.0 + crate::ui::search::ICON_SIZE + tokens::GAP_M;
        testing::assert_close(field.left(), log.left() + lead);
        testing::assert_close(words.right(), log.right());
        testing::assert_close(words.left(), switch.right() + tokens::GAP_M);
        // The pill of the field is the highest thing in the bar, and the input is in its middle.
        testing::assert_close(
            log.top(),
            field.center().y + tokens::H / 2.0 + tokens::GAP_M,
        );
        testing::assert_close(switch.center().y, field.center().y);
        testing::node(&h, egui::Role::SearchInput, SEARCH).focus();
        h.run_steps(2);
        testing::node(&h, egui::Role::SearchInput, SEARCH).type_text("crash");
        h.run_steps(2);
        assert_eq!(h.state().0, "crash");
        testing::node(&h, egui::Role::Switch, WARNINGS_ONLY).click();
        h.run_steps(2);
        assert!(h.state().1);
    }

    #[test]
    fn the_demo_filters_its_lines_and_closes_the_log_of_the_place() {
        let lines = demo_lines();
        assert_eq!(filtered(&lines, "", false).len(), 3);
        assert_eq!(filtered(&lines, "", true).len(), 2);
        assert_eq!(filtered(&lines, "CRASH", false), [lines[2].clone()]);
        assert!(filtered(&lines, "goodsprings", true).is_empty());
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Log, DEMO_PLACE_LABEL)
                .is_some()
        );
        testing::node(&h, egui::Role::Switch, WARNINGS_ONLY).click();
        h.run_steps(3);
        assert!(h.query_by_label_contains(DEMO_CRASH).is_some());
        testing::node(&h, egui::Role::Button, CLOSE).click();
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Log, DEMO_PLACE_LABEL)
                .is_none()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Log, DEMO_FULL_LABEL)
                .is_some()
        );
    }

    /// The words of every leaf under `node`.
    fn leaves(node: &egui_kittest::Node<'_>, out: &mut Vec<String>) {
        let mut leaf = true;
        for child in node.children() {
            leaf = false;
            leaves(&child, out);
        }
        if leaf && let Some(text) = node.accesskit_node().value() {
            out.push(String::clone(&text));
        }
    }

    #[test]
    fn a_long_log_draws_the_lines_in_view_and_still_says_all_of_them() {
        let lines: Vec<LogLine> = (0..3000)
            .map(|i| LogLine::new("14:00:00", LogLevel::Info, format!("line {i}")))
            .collect();
        let mut h = testing::harness(|ui| {
            Log::new(&lines, "Long").show(ui);
        });
        h.run_steps(3);
        // Every line is in the box for an assistive technology, drawn or not.
        let mut said = Vec::new();
        leaves(&testing::node(&h, egui::Role::Log, "Long"), &mut said);
        let said = said.len();
        assert!(said >= 3000, "{said} lines said");
    }
}
