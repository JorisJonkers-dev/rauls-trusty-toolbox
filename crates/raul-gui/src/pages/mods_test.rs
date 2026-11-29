// SPDX-License-Identifier: GPL-3.0-only
//! The "Test your setup" tab of the Mods page (F-TEST-01, F-TEST-03, F-TEST-04, F-TEST-06): the stability test
//! card with its states, the benchmark and location pictures cards, and the log.
//!
//! The stability test runs: Run starts `raul scene sweep` over the Mojave places (and the Capital Wasteland ones with
//! Tale of Two Wastelands) as a job in this process ([`raul_ui_service::stability`]), the card follows the place it is
//! at, and Cancel ends it. A pass is handed to the shell, which gives it to the page that owns the Known stable record
//! (Home); this tab keeps no record of its own. The benchmark runs `raul bench game` as a job in this process
//! ([`raul_ui_service::benchmark`]); the tab keeps the last result and the one before it per profile, and shows the
//! four numbers and the frame rate of each place of the run against the previous run. The pictures have no job yet,
//! so their button is disabled and nothing is faked there. A run that is handed to the state (a fixture) shows as it
//! will.

use super::home::{BANNER_HIDDEN_TOAST, BannerAction, revert_to_stable, untested_banner};
use super::mods::magnifier;
use super::{PageCx, StabilityPass, Untested};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Row, Tone, section_header, segmented, tag};
use eframe::egui::{self, RichText};
use raul_core::stability::{Setup, Stability, signature};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::{Chip, Level, LogFilter, LogLine, State, Tab, place_count};
use raul_ui_service::benchmark::{BenchmarkRecord, BenchmarkRequest, BenchmarkResult};
use raul_ui_service::stability::{StabilityRequest, StabilityResult, parse_result};
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    BENCHMARK = "Benchmark";
    RUN_BENCHMARK = "Run benchmark";
    NO_BENCHMARK = "No benchmark yet.";
    BENCHMARK_HOVER = "There is no Instance to test.";
    BENCHMARK_RUNNING = "Running the benchmark";
    BENCHMARK_RUNNING_NOTE = "The game starts and walks a few places · {s} s";
    BENCH_STARTED = "Benchmark started";
    BENCH_DONE = "Benchmark done: {fps} fps average";
    COULD_NOT_BENCH = "The benchmark could not run";
    STOPPING_BENCH = "Stopping the benchmark";
    TILE_AVERAGE = "Average";
    TILE_LOW = "1 % low";
    TILE_FRAME = "Frame time";
    TILE_AGAINST = "Against";
    CHART_NOTE = "Frames per second at each place of the run; dashed: the run before";
    CHART_NOTE_ALONE = "Frames per second at each place of the run";
    STABILITY = "Stability test";
    RUN_STABILITY = "Run stability test";
    CANCEL_RUN = "Cancel";
    STABLE_NOW = "This exact mod set and order passed a stability test.";
    NOT_STABLE = "This exact mod set and order has no passed test yet.";
    STABILITY_HOVER = "Switch on at least one mod to test.";
    NO_INSTANCE_HOVER = "There is no Instance to test.";
    STARTED = "Stability test started";
    STOPPING_TEST = "Stopping the test";
    STOPPED_IN = "The game stopped in {place}";
    COULD_NOT_RUN = "The stability test could not run";
    PASSED = "Passed";
    CRASHED = "Crashed";
    SHOW_IN_LOG = "Show in log";
    PICTURES = "Location pictures";
    TAKE_PICTURES = "Take pictures";
    NO_PICTURES = "No pictures yet.";
    PICTURES_NOTE = "Same spot, same time of day, side by side";
    PICTURES_HOVER = "The Toolbox cannot take pictures yet.";
    LOG = "Log";
    LOG_CLEAN = "Clean";
    WARNING = "Warning";
    ERROR = "Error";
    LOG_NONE = "No warnings or errors from the last runs.";
    FULL_LOG = "Full log";
    SEARCH_LOG = "Search the log";
    NOTHING_MATCHES = "Nothing matches.";
    TAB_STRIP = "Mods page tabs";
});

/// The tab's state, and the Known stable record it reads.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct TestTab {
    /// Its toolkit-free state.
    pub state: State,
    /// The Known stable setups of the active profile.
    pub stability: Stability,
    /// Whether Tale of Two Wastelands is in, so the run covers the Capital Wasteland places too.
    pub ttw: bool,
    /// The job that runs the stability test, while one does.
    job: Option<JobId>,
    /// When the run started.
    started: Option<Instant>,
    /// The setup the run tests: the one at its start, whatever the lists become while it runs.
    run_setup: Option<Setup>,
    /// Cancel was pressed; the job has not ended yet.
    stopping: bool,
    /// The palette or the Home banner asked for a run: it starts when the tab is drawn with an Instance.
    pub autostart: bool,
    /// The last benchmark and the one before it, for the active profile.
    pub bench: BenchmarkRecord,
    /// The job that runs the benchmark, while one does.
    bench_job: Option<JobId>,
    /// When the benchmark started.
    bench_started: Option<Instant>,
    /// Cancel was pressed on the benchmark; the job has not ended yet.
    bench_stopping: bool,
    /// The palette asked for a benchmark: it starts when the tab is drawn with an Instance.
    pub autostart_bench: bool,
}

impl TestTab {
    /// A tab in `state`, as a fixture shows it.
    pub fn with(state: State) -> TestTab {
        TestTab {
            state,
            ..TestTab::default()
        }
    }

    /// Whether a stability test or a benchmark runs.
    pub fn running(&self) -> bool {
        self.job.is_some() || self.bench_job.is_some()
    }

    /// Ends the running test as passed: records the pass for `setup` at `now`. Returns whether one was running.
    pub fn record_passed(&mut self, setup: &Setup, now: u64, minutes: u32, hitches: u32) -> bool {
        let Some(label) = self.state.finish_passed(now, minutes, hitches) else {
            return false;
        };
        self.stability.record_pass(signature(setup), label, now);
        true
    }

    /// The chip of the card header for `setup`.
    pub fn chip(&self, setup: &Setup) -> Option<Chip> {
        Chip::of(
            setup.mods.iter().any(|(_, on)| *on),
            self.stability.is_known_stable(&signature(setup)),
        )
    }

    /// Draws the tab strip; returns the tab clicked.
    pub fn strip(&self, ui: &mut egui::Ui) -> Option<Tab> {
        let labels: Vec<String> = Tab::ALL.iter().map(|t| t.label().to_owned()).collect();
        let at = Tab::ALL
            .iter()
            .position(|t| *t == self.state.tab)
            .unwrap_or(0);
        segmented(ui, &labels, at).map(|i| Tab::ALL[i])
    }

    /// Draws the tab's content for `setup`, which is the setup of the Instance `instance` and its Profile `profile`.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        instance: Option<&str>,
        profile: Option<&str>,
    ) {
        let t = *cx.tokens;
        // The record has one owner; this is its latest state, for the chip.
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        self.banner(ui, cx);
        self.follow_run(ui, cx);
        self.follow_bench(ui, cx);
        let bench_request = instance.map(|i| BenchmarkRequest {
            instance: Some(i.into()),
            profile: profile.map(str::to_owned),
        });
        let mut bench = self.benchmark(ui, &t, bench_request.is_some());
        if std::mem::take(&mut self.autostart_bench) && bench_request.is_some() {
            bench = Click::Run;
        }
        match (bench, bench_request) {
            (Click::Run, Some(request)) => self.start_bench(ui, cx, &request),
            (Click::Cancel, _) => self.stop_bench(cx),
            _ => {}
        }
        let request = instance.map(|i| StabilityRequest {
            instance: Some(i.into()),
            profile: profile.map(str::to_owned),
            ttw: setup.ttw,
        });
        let mut run = self.stability_card(ui, &t, setup, request.is_some());
        if std::mem::take(&mut self.autostart) && request.is_some() {
            run = Click::Run;
        }
        match run {
            Click::Run => {
                if let Some(request) = request {
                    self.start_run(ui, cx, setup, request);
                }
            }
            Click::Cancel => self.stop_run(cx),
            Click::None => {}
        }
        Self::pictures(ui, &t);
        self.log(ui, &t);
    }

    /// The untested-setup banner, the same as on Home and Load order: "Run stability test" starts the run here.
    fn banner(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if cx.shell.untested != Untested::Shown {
            return;
        }
        match untested_banner(ui, cx.tokens, cx.shell.can_revert_stable) {
            Some(BannerAction::Run) => self.autostart = true,
            Some(BannerAction::Revert) => revert_to_stable(cx),
            Some(BannerAction::NotNow) => {
                cx.shell.untested = Untested::Dismissed;
                cx.shell.toast(BANNER_HIDDEN_TOAST);
            }
            None => {}
        }
    }

    /// Starts the benchmark as a job.
    fn start_bench(&mut self, ui: &egui::Ui, cx: &mut PageCx<'_>, request: &BenchmarkRequest) {
        if self.bench_job.is_some() || self.job.is_some() {
            return;
        }
        match cx.jobs.start_benchmark(request) {
            Ok(id) => {
                self.bench_job = Some(id);
                self.bench_started = Some(Instant::now());
                self.bench_stopping = false;
                self.state
                    .log
                    .push(LogLine::new(Level::Info, "00:00", BENCH_STARTED, ""));
                ui.ctx().request_repaint();
            }
            Err(e) => self.state.log.push(LogLine::new(
                Level::Error,
                "00:00",
                COULD_NOT_BENCH,
                &format!("{e:?}"),
            )),
        }
    }

    /// Cancel: the card goes back to its last result at once; the job ends at its next safe point.
    fn stop_bench(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.bench_job {
            let _ = cx.jobs.cancel(id);
            self.bench_stopping = true;
            cx.shell.status = Some(STOPPING_BENCH.to_owned());
        }
    }

    /// Follows the benchmark job: keeps its result when it ends well, says why when it does not.
    fn follow_bench(&mut self, ui: &egui::Ui, cx: &mut PageCx<'_>) {
        let Some(id) = self.bench_job else {
            return;
        };
        if !cx.jobs.is_over(id) {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
            return;
        }
        self.bench_job = None;
        let elapsed = self
            .bench_started
            .take()
            .map_or(0, |at| at.elapsed().as_secs());
        if std::mem::take(&mut self.bench_stopping) {
            return;
        }
        let result = cx
            .jobs
            .output(id)
            .filter(|o| o.code == Some(0))
            .and_then(|o| raul_ui_service::benchmark::parse_result(&o.stdout));
        if let Some(r) = result {
            cx.shell
                .toast(BENCH_DONE.replace("{fps}", &format!("{:.0}", r.avg_fps)));
            self.bench.push(r);
            return;
        }
        let why = cx.jobs.output(id).map_or_else(
            || {
                cx.jobs
                    .failure(id)
                    .map_or_else(String::new, |f| f.what.clone())
            },
            super::settings::failure_of,
        );
        let clock = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
        self.state
            .log
            .push(LogLine::new(Level::Error, &clock, COULD_NOT_BENCH, &why));
    }

    /// Starts the stability test of `setup` as a job.
    fn start_run(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        request: StabilityRequest,
    ) {
        if self.job.is_some()
            || self.bench_job.is_some()
            || !self.state.start(place_count(request.ttw))
        {
            return;
        }
        match cx.jobs.start_stability(request) {
            Ok(id) => {
                self.job = Some(id);
                self.started = Some(Instant::now());
                self.run_setup = Some(setup.clone());
                self.stopping = false;
                self.state.log.push(LogLine::new(
                    Level::Info,
                    "00:00",
                    STARTED,
                    &format!("{} mods", setup.mods.iter().filter(|(_, on)| *on).count()),
                ));
                ui.ctx().request_repaint();
            }
            Err(e) => {
                self.state.cancel();
                self.state.log.push(LogLine::new(
                    Level::Error,
                    "00:00",
                    COULD_NOT_RUN,
                    &format!("{e:?}"),
                ));
            }
        }
    }

    /// Cancel: the card goes back to its last result at once; the job ends at its next safe point.
    fn stop_run(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.job {
            let _ = cx.jobs.cancel(id);
            self.stopping = true;
            self.state.cancel();
            cx.shell.status = Some(STOPPING_TEST.to_owned());
        }
    }

    /// Follows the job: the place it is at while it runs, its end when it has one.
    fn follow_run(&mut self, ui: &egui::Ui, cx: &mut PageCx<'_>) {
        let Some(id) = self.job else {
            return;
        };
        let elapsed = self.started.map_or(0, |at| at.elapsed().as_secs());
        let minutes = u32::try_from(elapsed / 60).unwrap_or(u32::MAX);
        if let Some(job) = cx.jobs.table().get(id) {
            let place = u32::try_from(job.done)
                .unwrap_or(u32::MAX)
                .saturating_add(1);
            self.state.advance(place, minutes, 0);
        }
        if !cx.jobs.is_over(id) {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
            return;
        }
        self.job = None;
        self.started = None;
        let setup = self.run_setup.take();
        if std::mem::take(&mut self.stopping) {
            return;
        }
        let at = now_secs();
        let clock = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
        let result = cx
            .jobs
            .output(id)
            .filter(|o| o.code.is_some_and(|c| c <= 1))
            .and_then(|o| parse_result(&o.stdout));
        match (result, setup) {
            (Some(r), Some(setup)) if r.passed => {
                self.passed(cx, &setup, &r, at);
            }
            (Some(r), _) => self.crashed(&r, at, &clock),
            (None, _) => {
                let why = cx.jobs.output(id).map_or_else(
                    || {
                        cx.jobs
                            .failure(id)
                            .map_or_else(String::new, |f| f.what.clone())
                    },
                    super::settings::failure_of,
                );
                self.state.cancel();
                self.state
                    .log
                    .push(LogLine::new(Level::Error, &clock, COULD_NOT_RUN, &why));
            }
        }
    }

    /// The run passed: the card says so and the pass goes to the owner of the Known stable record.
    fn passed(&mut self, cx: &mut PageCx<'_>, setup: &Setup, r: &StabilityResult, at: u64) {
        let Some(label) = self.state.finish_passed(at, r.minutes, r.hitches) else {
            return;
        };
        cx.shell.stability_passes.push(StabilityPass {
            signature: signature(setup),
            label,
            at_secs: at,
        });
        // The journal position of this setup is what "Revert to last stable" goes back to.
        if let Some(instance) = &cx.shell.instance
            && raul_core::stable_point::record_default(std::path::Path::new(instance), at).is_ok()
        {
            cx.shell.can_revert_stable = true;
        }
    }

    /// The game stopped in a place: the card says where, the log has what the engine said.
    fn crashed(&mut self, r: &StabilityResult, at: u64, clock: &str) {
        let place = r.crashed_at.clone().unwrap_or_default();
        self.state.finish_crashed(at, &place, r.minutes);
        let detail = r.lines.join("\n");
        self.state.log.push(LogLine::new(
            Level::Error,
            clock,
            &STOPPED_IN.replace("{place}", &place),
            &detail,
        ));
    }

    /// The benchmark card: Run (or Cancel), the progress while it runs, and the last result with its chart.
    fn benchmark(&self, ui: &mut egui::Ui, t: &Tokens, has_instance: bool) -> Click {
        let mut click = Click::None;
        let running = self.bench_job.is_some();
        let idle = !running && self.job.is_none();
        widgets::card(ui, |ui| {
            card_header(ui, BENCHMARK, |ui| {
                if running {
                    if widgets::small_button(ui, ButtonKind::Ghost, CANCEL_RUN).clicked() {
                        click = Click::Cancel;
                    }
                    return;
                }
                let can = idle && has_instance;
                let button = ui.add_enabled_ui(can, |ui| {
                    widgets::small_button_icon(
                        ui,
                        ButtonKind::Primary,
                        Some(Icon::Play),
                        RUN_BENCHMARK,
                    )
                });
                let clicked = button.inner.clicked();
                button.response.on_disabled_hover_text(BENCHMARK_HOVER);
                if can && clicked {
                    click = Click::Run;
                }
            });
            ui.add_space(8.0);
            if running {
                let secs = self.bench_started.map_or(0, |at| at.elapsed().as_secs());
                run_panel(
                    ui,
                    t,
                    BENCHMARK_RUNNING,
                    &BENCHMARK_RUNNING_NOTE.replace("{s}", &secs.to_string()),
                    None,
                );
                ui.add_space(8.0);
            }
            match &self.bench.last {
                Some(last) => result_view(ui, t, last, &self.bench),
                None if !running => {
                    ui.label(RichText::new(NO_BENCHMARK).color(t.muted.color()));
                }
                None => {}
            }
        });
        click
    }

    fn stability_card(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        setup: &Setup,
        has_instance: bool,
    ) -> Click {
        let chip = self.chip(setup);
        let mut show_in_log = false;
        let mut click = Click::None;
        let any_on = setup.mods.iter().any(|(_, on)| *on);
        let idle = self.job.is_none();
        let ttw = self.ttw || setup.ttw;
        widgets::card(ui, |ui| {
            card_header(ui, STABILITY, |ui| {
                match chip {
                    Some(Chip::TestedStable) => tag(ui, Tone::Ok, Chip::TestedStable.label()),
                    Some(Chip::NotTested) => tag(ui, Tone::Warn, Chip::NotTested.label()),
                    None => return,
                };
            });
            ui.add_space(8.0);
            if let Some(p) = self.state.running {
                run_panel(ui, t, &p.stage_line(), &p.facts_line(), Some(p.fraction()));
            } else {
                let line = if chip == Some(Chip::TestedStable) {
                    STABLE_NOW
                } else {
                    NOT_STABLE
                };
                Row {
                    title: line,
                    sub: None,
                    selected: false,
                }
                .show(ui, |_| {});
                if let Some(last) = &self.state.last {
                    let (title, line) = (if last.passed() { PASSED } else { CRASHED }, last.line());
                    let response = Row {
                        title,
                        sub: Some(&line),
                        selected: false,
                    }
                    .show(ui, |ui| {
                        if !last.passed()
                            && widgets::small_button(ui, ButtonKind::Ghost, SHOW_IN_LOG).clicked()
                        {
                            show_in_log = true;
                        }
                    });
                    let _ = response;
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.state.note(ttw)).color(t.muted.color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.state.running.is_some() {
                        if widgets::button(ui, ButtonKind::Ghost, CANCEL_RUN).clicked() {
                            click = Click::Cancel;
                        }
                    } else {
                        let kind = if chip == Some(Chip::TestedStable) {
                            ButtonKind::Ghost
                        } else {
                            ButtonKind::Primary
                        };
                        let can = idle && any_on && has_instance;
                        let hover = if has_instance {
                            STABILITY_HOVER
                        } else {
                            NO_INSTANCE_HOVER
                        };
                        let button = ui.add_enabled_ui(can, |ui| {
                            widgets::button_icon(ui, kind, Some(Icon::Play), RUN_STABILITY)
                        });
                        let clicked = button.inner.clicked();
                        button.response.on_disabled_hover_text(hover);
                        if can && clicked {
                            click = Click::Run;
                        }
                    }
                });
            });
        });
        if show_in_log {
            self.state.show_crash_in_log();
        }
        click
    }

    fn pictures(ui: &mut egui::Ui, t: &Tokens) {
        widgets::card(ui, |ui| {
            card_header(ui, PICTURES, |_| {});
            ui.add_space(8.0);
            ui.label(RichText::new(NO_PICTURES).color(t.muted.color()));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(PICTURES_NOTE).color(t.muted.color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        widgets::button_icon(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Camera),
                            TAKE_PICTURES,
                        )
                    })
                    .response
                    .on_disabled_hover_text(PICTURES_HOVER);
                });
            });
        });
    }

    fn log(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let (warnings, errors) = (self.state.warnings(), self.state.errors());
        widgets::card(ui, |ui| {
            card_header(ui, LOG, |ui| {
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
            ui.add_space(8.0);
            let preview = self.state.preview();
            if preview.is_empty() {
                ui.label(RichText::new(LOG_NONE).color(t.muted.color()));
            }
            for line in preview {
                log_line(ui, line, false);
            }
            let title = format!("{FULL_LOG} · {} lines", self.state.log.len());
            let open = self.state.full_log_open;
            let response = widgets::fold_row(
                ui,
                &title,
                open,
                |ui| {
                    ui.label(RichText::new(&title).color(t.muted.color()));
                },
                |ui| self.full_log(ui, t),
            );
            if response.clicked() {
                self.state.full_log_open = !open;
            }
        });
    }

    fn full_log(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        {
            let labels: Vec<String> = LogFilter::ALL
                .iter()
                .map(|f| f.label().to_owned())
                .collect();
            let at = LogFilter::ALL
                .iter()
                .position(|f| *f == self.state.filter)
                .unwrap_or(0);
            if let Some(i) = segmented(ui, &labels, at) {
                self.state.filter = LogFilter::ALL[i];
            }
            ui.add_space(8.0);
            egui::Frame::new()
                .fill(t.raise2.color())
                .corner_radius(widgets::sizes::BUTTON_HEIGHT / 2.0)
                .inner_margin(egui::Margin::symmetric(16, 0))
                .show(ui, |ui| {
                    ui.set_height(widgets::sizes::BUTTON_HEIGHT);
                    ui.set_width(ui.available_width().min(260.0));
                    ui.horizontal_centered(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        magnifier(ui, rect.center(), t);
                        let width = ui.available_width();
                        ui.add_sized(
                            [width, 24.0],
                            egui::TextEdit::singleline(&mut self.state.query)
                                .hint_text(SEARCH_LOG)
                                .frame(egui::Frame::NONE)
                                .align(egui::Align2::LEFT_CENTER),
                        );
                    });
                });
        }
        ui.add_space(8.0);
        let shown = self.state.shown();
        if shown.is_empty() {
            ui.label(RichText::new(NOTHING_MATCHES).color(t.muted.color()));
        }
        for i in shown {
            let line = self.state.log[i].clone();
            if log_line(ui, &line, self.state.opened == Some(i)).clicked() {
                self.state.toggle_line(i);
            }
        }
    }
}

/// What the stability card was asked.
enum Click {
    None,
    Run,
    Cancel,
}

/// Seconds since the Unix epoch.
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// "3 warnings", "1 error".
fn count(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// A card's header: the section bar with its title, and `trailing` at its right end.
fn card_header(ui: &mut egui::Ui, title: &str, trailing: impl FnOnce(&mut egui::Ui)) {
    let response = section_header(ui, title);
    let inner = response.rect.shrink2(egui::vec2(12.0, 0.0));
    let mut right = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    trailing(&mut right);
}

/// The running panel: the stage, the facts and the progress bar.
fn run_panel(
    ui: &mut egui::Ui,
    t: &Tokens,
    stage: &str,
    facts: &str,
    fraction: impl Into<Option<f32>>,
) {
    egui::Frame::new()
        .fill(t.sunk.color())
        .corner_radius(widgets::sizes::ROW_RADIUS)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(stage).family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
            );
            ui.label(RichText::new(facts).color(t.muted.color()));
            ui.add_space(6.0);
            widgets::progress(ui, fraction.into());
        });
}

/// One line of the log: its time and its text, a tag for a warning or an error; opened, its detail under it.
fn log_line(ui: &mut egui::Ui, line: &LogLine, open: bool) -> egui::Response {
    let sub = open
        .then_some(line.detail.as_str())
        .filter(|d| !d.is_empty());
    let title = format!("{}  {}", line.time, line.text);
    Row {
        title: &title,
        sub,
        selected: open,
    }
    .show(ui, |ui| match line.level {
        Level::Info => {}
        Level::Warning => {
            tag(ui, Tone::Warn, WARNING);
        }
        Level::Error => {
            tag(ui, Tone::Err, ERROR);
        }
    })
}

/// The four numbers of `last` and the chart of its frame rates, against the run before it.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn result_view(ui: &mut egui::Ui, t: &Tokens, last: &BenchmarkResult, record: &BenchmarkRecord) {
    let against = record.against_percent();
    let when = record.previous.as_ref().map(|p| day_month(p.at_secs));
    let gap = 8.0;
    // Four tiles in a row, two by two in a narrow window.
    let columns: f32 = if ui.available_width() >= 560.0 {
        4.0
    } else {
        2.0
    };
    let width = ((ui.available_width() - (columns - 1.0) * gap) / columns).floor();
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
    let title = when.as_ref().map_or_else(
        || TILE_AGAINST.to_owned(),
        |d| format!("{TILE_AGAINST} {d}"),
    );
    let average = format!("{:.0} fps", last.avg_fps);
    let low = format!("{:.0} fps", last.low1_fps);
    let frame = format!("{:.1} ms", last.frame_ms);
    let p99 = format!("p99 {:.1} ms", last.p99_ms);
    let tiles = [
        (TILE_AVERAGE, average, Some(t.ok.color()), None),
        (TILE_LOW, low, None, None),
        (TILE_FRAME, frame, None, Some(p99)),
        (title.as_str(), value, color, None),
    ];
    for row in tiles.chunks(columns as usize) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, value, color, sub) in row {
                tile(ui, t, width, label, value, *color, sub.as_deref());
            }
        });
        ui.add_space(gap);
    }
    ui.add_space(12.0);
    let previous = record.previous.as_ref().map(|p| p.samples.as_slice());
    chart(ui, t, &last.samples, previous);
    ui.add_space(4.0);
    let note = if previous.is_some_and(|p| !p.is_empty()) {
        CHART_NOTE
    } else {
        CHART_NOTE_ALONE
    };
    ui.add(egui::Label::new(RichText::new(note).color(t.muted.color())).wrap());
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
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 92.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, widgets::sizes::ROW_RADIUS, t.raise2.color());
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink(14.0))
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
        inner.label(RichText::new(sub).color(t.muted.color()));
    }
}

/// The line chart of `samples` (frames per second at each place of the run) with the run before it dashed, drawn with
/// the painter: the grid in steps of ten, the line and a dot at each place.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
fn chart(ui: &mut egui::Ui, t: &Tokens, samples: &[f64], previous: Option<&[f64]>) {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 180.0),
        egui::Sense::hover(),
    );
    let all = samples.iter().chain(previous.unwrap_or(&[]));
    let (lo, hi) = all.fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
    if samples.is_empty() || lo > hi {
        return;
    }
    let (floor, ceil) = (
        (lo / 10.0).floor() * 10.0,
        ((hi / 10.0).ceil() * 10.0).max(lo + 10.0),
    );
    let plot = egui::Rect::from_min_max(
        rect.min + egui::vec2(40.0, 8.0),
        rect.max - egui::vec2(12.0, 8.0),
    );
    let painter = ui.painter_at(rect);
    let y = |v: f64| plot.bottom() - ((v - floor) / (ceil - floor)) as f32 * plot.height();
    let x = |i: usize, n: usize| {
        if n < 2 {
            plot.center().x
        } else {
            plot.left() + plot.width() * i as f32 / (n - 1) as f32
        }
    };
    let font = egui::FontId::proportional(12.0);
    let mut line = floor;
    while line <= ceil {
        let at = y(line);
        painter.hline(plot.x_range(), at, egui::Stroke::new(1.0, t.line.color()));
        painter.text(
            egui::pos2(plot.left() - 8.0, at),
            egui::Align2::RIGHT_CENTER,
            format!("{line:.0}"),
            font.clone(),
            t.muted.color(),
        );
        line += 10.0;
    }
    let points = |values: &[f64]| -> Vec<egui::Pos2> {
        values
            .iter()
            .enumerate()
            .map(|(i, v)| egui::pos2(x(i, values.len()), y(*v)))
            .collect()
    };
    if let Some(previous) = previous.filter(|p| p.len() > 1) {
        painter.extend(egui::Shape::dashed_line(
            &points(previous),
            egui::Stroke::new(2.0, t.muted.color()),
            6.0,
            5.0,
        ));
    }
    let now = points(samples);
    painter.add(egui::Shape::line(
        now.clone(),
        egui::Stroke::new(3.0, t.accent.color()),
    ));
    for p in now {
        painter.circle_filled(p, 4.5, t.accent.color());
    }
    response.on_hover_text(CHART_NOTE);
}

/// "23 Nov": the day of `secs` (Unix seconds, UTC).
fn day_month(secs: u64) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = i64::try_from(secs / 86_400).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let _ = era;
    format!(
        "{day} {}",
        MONTHS[usize::try_from(month - 1).unwrap_or(0).min(11)]
    )
}
/// The Instance the fixtures test.
const FIXTURE_INSTANCE: &str = "/users/player/raul-storage/instance";

/// The states the tests run (UI-RULES S1).
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<super::Fixture> {
    use raul_ui_model::pages::mods::{ModEntry, State as ModsState};
    let mut mods = ModsState {
        instance: Some(FIXTURE_INSTANCE.to_owned()),
        ..ModsState::default()
    };
    let names = ["Sample Texture Pack", "Sample Weapons", "Sample Quest"];
    mods.listed(
        "Default".to_owned(),
        names
            .iter()
            .enumerate()
            .map(|(i, n)| ModEntry::named(*n, i + 1))
            .collect(),
    );
    let page = |tab: TestTab| {
        let mut p = super::mods::Mods::with(mods.clone());
        p.test = tab;
        p
    };
    let open = || State {
        tab: Tab::TestSetup,
        ..State::default()
    };
    let setup = page(TestTab::default()).setup();
    let log = vec![
        LogLine::new(
            Level::Info,
            "00:00",
            "Stability test started",
            "3 mods, 4 plugins",
        ),
        LogLine::new(
            Level::Warning,
            "03:12",
            "Missing texture in Sample Texture Pack",
            "A shrub near Primm uses a texture the mod does not ship. It draws grey; nothing breaks.",
        ),
        LogLine::new(
            Level::Warning,
            "06:40",
            "Slow place load: Freeside (2.1 s)",
            "",
        ),
        LogLine::new(
            Level::Warning,
            "09:05",
            "Face tint mismatch for two characters",
            "",
        ),
        LogLine::new(
            Level::Error,
            "11:02",
            "The game stopped in Freeside",
            "Access violation.",
        ),
    ];

    let never = TestTab::with(open());

    let mut running = TestTab::with(open());
    running.state.start(place_count(false));
    running.state.advance(23, 12, 1);

    let mut passed = TestTab::with(open());
    passed.state.start(place_count(false));
    passed.state.advance(80, 40, 1);
    passed.record_passed(&setup, 1_732_752_000, 40, 1);

    let mut crashed = TestTab::with(State {
        log: log.clone(),
        ..open()
    });
    crashed.state.start(place_count(false));
    crashed.state.finish_crashed(1_732_752_000, "Freeside", 11);
    crashed.state.show_crash_in_log();

    let mut full_log = TestTab::with(State {
        log,
        full_log_open: true,
        opened: Some(1),
        filter: LogFilter::Warnings,
        ..open()
    });
    full_log.ttw = true;

    let mut benchmark = TestTab::with(open());
    let result = |at_secs: u64, avg: f64, samples: &[f64]| BenchmarkResult {
        at_secs,
        avg_fps: avg,
        low1_fps: avg * 0.64,
        frame_ms: 1000.0 / avg,
        p99_ms: 1000.0 / (avg * 0.58),
        samples: samples.to_vec(),
    };
    // Synthetic numbers: the run before (23 Nov 2024), then the latest.
    benchmark.bench.push(result(
        1_732_320_000,
        70.0,
        &[64.0, 68.0, 61.0, 70.0, 74.0, 72.0],
    ));
    benchmark.bench.push(result(
        1_732_752_000,
        73.0,
        &[68.0, 70.0, 66.0, 71.0, 74.0, 73.0],
    ));

    // The Instance is the shell's too, so the page keeps it and the Run button is available, as it is for a person.
    let with_instance = |name, page| {
        let mut f = super::Fixture::new(name, page);
        f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
        f
    };
    vec![
        with_instance("test-benchmark", page(benchmark)),
        with_instance("test-never-run", page(never)),
        with_instance("test-running", page(running)),
        with_instance("test-passed", page(passed)),
        with_instance("test-crashed", page(crashed)),
        with_instance("test-log", page(full_log)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_as_day_and_month() {
        assert_eq!(day_month(0), "1 Jan");
        assert_eq!(day_month(1_732_320_000), "23 Nov");
        assert_eq!(day_month(1_709_164_800), "29 Feb");
    }
}
