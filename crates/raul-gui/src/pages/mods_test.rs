// SPDX-License-Identifier: GPL-3.0-only
//! The "Test your setup" tab of the Mods page (F-TEST-01, F-TEST-03, F-TEST-04, F-TEST-06): the benchmark with its
//! history, the stability test with the setups known stable, the location pictures and the log.
//!
//! The stability test runs: Run starts `raul scene sweep` over the Mojave places (and the Capital Wasteland ones with
//! Tale of Two Wastelands) as a job in this process ([`raul_ui_service::stability`]), the card follows the place it is
//! at, and Cancel ends it. A pass is handed to the shell, which gives it to the page that owns the Known stable record
//! (Home); this tab keeps no record of its own, it lists the one it is shown. The benchmark runs `raul bench game` as a
//! job in this process ([`raul_ui_service::benchmark`]); every run is kept per profile with the mod setup it measured,
//! and the chart draws them over time. The pictures are taken by `raul scene run` and read from where the engine stored
//! them ([`raul_ui_service::pictures`]). The log keeps the warnings and errors of the runs, saved with the profile.
//! The tab follows its jobs on every page ([`TestTab::background`]), so a run that ends elsewhere is recorded then.

mod chart;
mod log;
mod pictures;
mod search;

use super::home::{BANNER_HIDDEN_TOAST, BannerAction, revert_to_stable, untested_banner};
use super::{PageCx, StabilityPass, Untested};
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Row, Tone, section_header_icon, tag};
use eframe::egui::{self, RichText};
use raul_core::stability::{Setup, Stability, signature};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::{
    Chip, Level, LogFilter, LogLine, State, Tab, clock, place_count, short_date,
};
use raul_ui_service::benchmark::{BenchmarkRecord, BenchmarkRequest, BenchmarkResult};
use raul_ui_service::stability::{StabilityRequest, StabilityResult, parse_result};
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    BENCHMARK = "Benchmark";
    RUN_BENCHMARK = "Run benchmark";
    NO_BENCHMARK = "No benchmark yet.";
    BENCHMARK_HOVER = "There is no Instance to test.";
    BENCHMARK_BUSY_HOVER = "Another test is running.";
    BENCHMARK_RUNNING = "Running the benchmark";
    BENCHMARK_RUNNING_NOTE = "The game starts and walks a few places · {s} s";
    BENCH_STARTED = "Benchmark started";
    BENCH_DONE = "Benchmark done: {fps} fps average";
    COULD_NOT_BENCH = "The benchmark could not run";
    STOPPING_BENCH = "Stopping the benchmark";
    TILE_AVERAGE = "Average";
    TILE_LOW = "1 % low";
    TILE_LOW_NOTE = "lowest place";
    TILE_FRAME = "Frame time";
    TILE_AGAINST = "Against";
    TILE_FIRST = "First run";
    CHART_EMPTY = "Run the benchmark twice to see a history.";
    CHART_LEGEND_AVERAGE = "Average fps";
    CHART_LEGEND_LOW = "1 % low, dashed";
    CHART_LEGEND_CHANGES = "Changes to the setup";
    STABILITY = "Stability test";
    RUN_STABILITY = "Run stability test";
    CANCEL_RUN = "Cancel";
    STABLE_NOW = "This exact mod set and order passed a stability test.";
    NOT_STABLE = "This exact mod set and order has no passed test yet.";
    STABILITY_HOVER = "Switch on at least one mod to test.";
    NO_INSTANCE_HOVER = "There is no Instance to test.";
    STABILITY_BUSY_HOVER = "Another test is running.";
    KNOWN_STABLE = "Known stable setups";
    KNOWN_NONE = "None yet. A passed test adds the setup here.";
    KNOWN_PASSED = "Passed {date}";
    MATCHES_NOW = "Matches now";
    FORGET = "Forget";
    FORGET_TITLE = "Forget this setup?";
    FORGET_COST = "It is no longer listed as known stable, and the banner offers a stability test again when it is the setup now. Your mods stay as they are.";
    FORGET_ACTION = "Forget";
    FORGOT = "Setup forgotten";
    STARTED = "Stability test started";
    FINISHED = "Stability test finished";
    FINISHED_PASSED = "Passed";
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
    TAKE_PICTURES_HOVER = "Another test is running.";
    TAKE_PICTURES_NO_INSTANCE = "There is no Instance to take pictures of.";
    NO_DATA_FOLDER = "Raul has no data folder here, so it has nowhere to keep pictures.";
    PICS_STARTED = "Taking pictures started";
    PICS_RUNNING = "Taking pictures";
    PICS_RUNNING_NOTE = "The game starts and visits each place · {s} s";
    PIC_NEW = "New pictures taken";
    COULD_NOT_PICS = "The pictures could not be taken";
    STOPPING_PICS = "Stopping the pictures";
    SEARCH_PLACES = "Search places";
    NO_PLACE_MATCH = "No place matches.";
    ALL_PLACES = "All {n}";
    FEWER_PLACES = "Fewer";
    PIC_SETS = "{n} sets";
    PIC_ZOOM_HINT = "Wheel zooms, drag pans, double-click resets";
    PIC_LOADING = "Loading the picture";
    PIC_MISSING = "This set has no picture of {place}.";
    PIC_BROKEN = "This picture cannot be shown: {why}";
    PIC_PICK_A = "Picture A";
    PIC_PICK_B = "Picture B";
    PIC_SINGLE_NAME = "Picture";
    LOG = "Log";
    LOG_CLEAN = "Clean";
    LOG_SCROLL = "Full log";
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
    /// Every benchmark of the active profile, with the setup each measured.
    pub bench: BenchmarkRecord,
    /// The job that runs the benchmark, while one does.
    bench_job: Option<JobId>,
    /// When the benchmark started.
    bench_started: Option<Instant>,
    /// The setup the benchmark measures: the one at its start.
    bench_setup: Option<Setup>,
    /// Cancel was pressed on the benchmark; the job has not ended yet.
    bench_stopping: bool,
    /// The palette asked for a benchmark: it starts when the tab is drawn with an Instance.
    pub autostart_bench: bool,
    /// What the benchmark chart remembers between frames.
    chart: chart::ChartState,
    /// The lines of the full log that show.
    shown: log::Shown,
    /// The location pictures card.
    pub pictures: pictures::PicturesTab,
    /// Whether the list of known stable setups is open.
    pub stable_open: bool,
    /// Forget was pressed on this setup's row: the question opens with the next frame.
    want_forget: Option<String>,
    /// The setup the open question is about.
    forgetting: Option<String>,
    /// The setup the last frame drew, so a job that ends on another page still knows what it ran over.
    last_setup: Option<Setup>,
}

impl TestTab {
    /// A tab in `state`, as a fixture shows it.
    pub fn with(state: State) -> TestTab {
        TestTab {
            state,
            ..TestTab::default()
        }
    }

    /// Whether a stability test, a benchmark or a run of pictures goes on: its result or its log line belongs to the
    /// profile it started in.
    pub fn running(&self) -> bool {
        self.game_busy()
    }

    /// Takes what the profile saved: its benchmark history and its log.
    pub fn restore(&mut self, saved: &crate::store::AppState) {
        self.stability = saved.stability();
        self.bench = saved.benchmark();
        self.state.log = saved.test_log();
        self.state.revision += 1;
        self.state.opened = None;
    }

    /// Gives what the profile keeps: the benchmark history and the log.
    pub fn capture(&self, saved: &mut crate::store::AppState) {
        saved.set_benchmark(self.bench.clone());
        saved.set_test_log(self.state.log.clone());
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

    /// The width under which the tab strip wraps its tabs as buttons.
    const NARROW_STRIP: f32 = 560.0;

    /// Draws the tab strip; returns the tab clicked.
    pub fn strip(&self, ui: &mut egui::Ui) -> Option<Tab> {
        let labels: Vec<String> = Tab::ALL.iter().map(|t| t.label().to_owned()).collect();
        let at = Tab::ALL
            .iter()
            .position(|t| *t == self.state.tab)
            .unwrap_or(0);
        // The four tabs as one control need about 560 points; a narrower window wraps them as buttons.
        if ui.available_width() >= Self::NARROW_STRIP {
            return crate::blocks::tab_strip(ui, &labels, at).map(|i| Tab::ALL[i]);
        }
        let mut picked = None;
        ui.horizontal_wrapped(|ui| {
            for (i, label) in labels.iter().enumerate() {
                let kind = if i == at {
                    crate::widgets::ButtonKind::Primary
                } else {
                    crate::widgets::ButtonKind::Ghost
                };
                if crate::widgets::small_button(ui, kind, label).clicked() {
                    picked = Some(Tab::ALL[i]);
                }
            }
        });
        ui.add_space((crate::layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0));
        picked
    }

    /// Whether a run that needs the game is going.
    fn game_busy(&self) -> bool {
        self.job.is_some() || self.bench_job.is_some() || self.pictures.busy()
    }

    /// Follows the runs whichever page is open: a pass, a crash, a benchmark or new pictures are taken in when they end,
    /// not when the tab is next looked at.
    pub fn background(&mut self, cx: &mut PageCx<'_>) {
        if let Some(answer) = cx.dialogs.take_answer(FORGET_DIALOG)
            && let Some(sig) = self.forgetting.take()
            && answer == Answer::Confirmed
        {
            self.stability.forget(&sig);
            cx.shell.stability_forgets.push(sig);
            cx.shell.toast(FORGOT);
        }
        let ctx = cx.repaint.clone();
        self.follow_run(ctx.as_ref(), cx);
        self.follow_bench(ctx.as_ref(), cx);
        self.pictures.follow(ctx.as_ref(), cx, &mut self.state);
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
        self.last_setup = Some(setup.clone());
        self.banner(ui, cx);
        self.background(cx);
        let bench_request = instance.map(|i| BenchmarkRequest {
            instance: Some(i.into()),
            profile: profile.map(str::to_owned),
        });
        let mut bench = self.benchmark(ui, &t, bench_request.is_some());
        if std::mem::take(&mut self.autostart_bench) && bench_request.is_some() {
            bench = Click::Run;
        }
        match (bench, bench_request) {
            (Click::Run, Some(request)) => self.start_bench(ui, cx, setup, &request),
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
        if let Some(sig) = self.want_forget.take() {
            cx.dialogs.open(Dialog::confirm(
                FORGET_DIALOG,
                FORGET_TITLE,
                FORGET_COST,
                FORGET_ACTION,
            ));
            self.forgetting = Some(sig);
        }
        let others = self.job.is_some() || self.bench_job.is_some();
        self.pictures
            .ui(ui, cx, &t, profile, instance, others, &mut self.state);
        log::card(ui, &t, &mut self.state, &mut self.shown);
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
    fn start_bench(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        request: &BenchmarkRequest,
    ) {
        if self.game_busy() {
            return;
        }
        match cx.jobs.start_benchmark(request) {
            Ok(id) => {
                self.bench_job = Some(id);
                self.bench_started = Some(Instant::now());
                self.bench_setup = Some(setup.clone());
                self.bench_stopping = false;
                self.state
                    .push_log(LogLine::new(Level::Info, "00:00", BENCH_STARTED, ""));
                ui.ctx().request_repaint();
            }
            Err(e) => self.state.push_log(LogLine::new(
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
    fn follow_bench(&mut self, ctx: Option<&egui::Context>, cx: &mut PageCx<'_>) {
        let Some(id) = self.bench_job else {
            return;
        };
        if !cx.jobs.is_over(id) {
            if let Some(ctx) = ctx {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            return;
        }
        self.bench_job = None;
        let elapsed = self
            .bench_started
            .take()
            .map_or(0, |at| at.elapsed().as_secs());
        let setup = self.bench_setup.take();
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
            let (sig, mods) = setup.as_ref().map_or_else(
                || (String::new(), Vec::new()),
                |s| {
                    (
                        signature(s),
                        s.mods
                            .iter()
                            .filter(|(_, on)| *on)
                            .map(|(name, _)| name.clone())
                            .collect(),
                    )
                },
            );
            self.bench.push(r, &sig, &mods);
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
        self.state.push_log(LogLine::new(
            Level::Error,
            &clock(elapsed),
            COULD_NOT_BENCH,
            &why,
        ));
    }

    /// Starts the stability test of `setup` as a job.
    fn start_run(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        request: StabilityRequest,
    ) {
        if self.game_busy() || !self.state.start(place_count(request.ttw)) {
            return;
        }
        match cx.jobs.start_stability(request) {
            Ok(id) => {
                self.job = Some(id);
                self.started = Some(Instant::now());
                self.run_setup = Some(setup.clone());
                self.stopping = false;
                self.state.push_log(LogLine::new(
                    Level::Info,
                    "00:00",
                    STARTED,
                    &format!("{} mods", setup.mods.iter().filter(|(_, on)| *on).count()),
                ));
                ui.ctx().request_repaint();
            }
            Err(e) => {
                self.state.cancel();
                self.state.push_log(LogLine::new(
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
    fn follow_run(&mut self, ctx: Option<&egui::Context>, cx: &mut PageCx<'_>) {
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
            if let Some(ctx) = ctx {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            return;
        }
        self.job = None;
        self.started = None;
        let setup = self.run_setup.take();
        if std::mem::take(&mut self.stopping) {
            return;
        }
        let at = now_secs();
        let result = cx
            .jobs
            .output(id)
            .filter(|o| o.code.is_some_and(|c| c <= 1))
            .and_then(|o| parse_result(&o.stdout));
        match (result, setup) {
            (Some(r), Some(setup)) if r.passed => {
                self.log_engine(&r);
                self.passed(cx, &setup, &r, at);
            }
            (Some(r), _) => {
                self.log_engine(&r);
                self.crashed(&r, at, &clock(elapsed));
            }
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
                self.state.push_log(LogLine::new(
                    Level::Error,
                    &clock(elapsed),
                    COULD_NOT_RUN,
                    &why,
                ));
            }
        }
    }

    /// The warnings and errors the engine logged during the run go to the log with the time they were logged at.
    fn log_engine(&mut self, r: &StabilityResult) {
        for entry in &r.engine_log {
            self.state.push_log(LogLine::new(
                if entry.error {
                    Level::Error
                } else {
                    Level::Warning
                },
                &clock(entry.at_secs),
                &entry.text,
                "",
            ));
        }
    }

    /// The run passed: the card says so and the pass goes to the owner of the Known stable record.
    fn passed(&mut self, cx: &mut PageCx<'_>, setup: &Setup, r: &StabilityResult, at: u64) {
        let Some(label) = self.state.finish_passed(at, r.minutes, r.hitches) else {
            return;
        };
        self.state.push_log(LogLine::new(
            Level::Info,
            &clock(u64::from(r.minutes) * 60),
            FINISHED,
            FINISHED_PASSED,
        ));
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
        self.state.push_log(LogLine::new(
            Level::Error,
            clock,
            &STOPPED_IN.replace("{place}", &place),
            &detail,
        ));
    }

    /// The benchmark card: Run (or Cancel), the progress while it runs, and the last result with its history.
    fn benchmark(&mut self, ui: &mut egui::Ui, t: &Tokens, has_instance: bool) -> Click {
        let mut click = Click::None;
        let running = self.bench_job.is_some();
        let idle = !self.game_busy();
        widgets::card(ui, |ui| {
            card_header(ui, BENCHMARK, Some(Icon::Bolt), |ui| {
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
                let hover = if has_instance {
                    BENCHMARK_BUSY_HOVER
                } else {
                    BENCHMARK_HOVER
                };
                button.response.on_disabled_hover_text(hover);
                if can && clicked {
                    click = Click::Run;
                }
            });
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
            if running {
                let secs = self.bench_started.map_or(0, |at| at.elapsed().as_secs());
                run_panel(
                    ui,
                    t,
                    BENCHMARK_RUNNING,
                    &BENCHMARK_RUNNING_NOTE.replace("{s}", &secs.to_string()),
                    None,
                );
                ui.add_space(crate::layout::SECTION_HEADER_GAP);
            }
            if self.bench.last().is_some() {
                chart::result_view(ui, t, &self.bench, &mut self.chart);
            } else if !running {
                ui.label(RichText::new(NO_BENCHMARK).color(t.muted.color()));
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
        let idle = !self.game_busy();
        let ttw = self.ttw || setup.ttw;
        widgets::card(ui, |ui| {
            card_header(ui, STABILITY, Some(Icon::Shield), |ui| {
                match chip {
                    Some(Chip::TestedStable) => tag(ui, Tone::Ok, Chip::TestedStable.label()),
                    Some(Chip::NotTested) => tag(ui, Tone::Warn, Chip::NotTested.label()),
                    None => return,
                };
            });
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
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
                    let passed = last.passed();
                    let line = last.line();
                    widgets::row_frame(ui, false, |ui| {
                        ui.horizontal(|ui| {
                            let (tone, word) = if passed {
                                (Tone::Ok, PASSED)
                            } else {
                                (Tone::Err, CRASHED)
                            };
                            widgets::status_text(ui, tone, word);
                            ui.label(RichText::new(&line).color(t.muted.color()));
                            if !passed {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if widgets::small_button(ui, ButtonKind::Ghost, SHOW_IN_LOG)
                                            .clicked()
                                        {
                                            show_in_log = true;
                                        }
                                    },
                                );
                            }
                        });
                    });
                }
            }
            self.known_stable(ui, t, setup);
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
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
                        let hover = if !has_instance {
                            NO_INSTANCE_HOVER
                        } else if !idle {
                            STABILITY_BUSY_HOVER
                        } else {
                            STABILITY_HOVER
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

    /// "Known stable setups · N": the setups that passed a test, newest first, the one that is the setup now marked.
    fn known_stable(&mut self, ui: &mut egui::Ui, t: &Tokens, setup: &Setup) {
        let now = signature(setup);
        let mut known: Vec<_> = self.stability.known().to_vec();
        known.sort_by_key(|k| std::cmp::Reverse(k.at_secs));
        let title = format!("{KNOWN_STABLE} · {}", known.len());
        let open = self.stable_open;
        let mut forget = None;
        let response = widgets::fold_row(
            ui,
            &title,
            open,
            |ui| fold_title(ui, t, &title, open),
            |ui| {
                if known.is_empty() {
                    ui.label(RichText::new(KNOWN_NONE).color(t.muted.color()));
                }
                for k in &known {
                    let sub = KNOWN_PASSED.replace("{date}", &short_date(k.at_secs));
                    Row {
                        title: &k.label,
                        sub: Some(&sub),
                        selected: false,
                    }
                    .show(ui, |ui| {
                        if widgets::small_button(ui, ButtonKind::Ghost, FORGET).clicked() {
                            forget = Some(k.signature.clone());
                        }
                        if k.signature == now {
                            tag(ui, Tone::Ok, MATCHES_NOW);
                        }
                    });
                    ui.add_space(widgets::sizes::ROWS_GAP);
                }
            },
        );
        if response.clicked() {
            self.stable_open = !open;
        }
        if forget.is_some() {
            self.want_forget = forget;
        }
    }
}

/// The title of a fold row, painted rather than made a node of its own (the row carries the name for assistive
/// technology), and the demo's round fold button at its right end: the chevron points right, and down when `open`.
fn fold_title(ui: &mut egui::Ui, t: &Tokens, text: &str, open: bool) {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(crate::theme::base(ui.ctx())),
        t.muted.color(),
    );
    let row = ui.max_rect();
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    ui.painter().galley(rect.min, galley, t.muted.color());
    let centre = egui::pos2(row.right() - FOLD_BUTTON / 2.0, row.center().y);
    ui.painter()
        .circle_filled(centre, FOLD_BUTTON / 2.0, t.raise.color());
    let angle = if open {
        std::f32::consts::FRAC_PI_2
    } else {
        0.0
    };
    crate::icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(centre, egui::vec2(16.0, 16.0)),
        Icon::Chev,
        t.muted.color(),
        angle,
    );
}

/// The diameter of the round fold button (the demo's `.fold`).
const FOLD_BUTTON: f32 = 32.0;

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

/// A card's header: the section bar with its icon and title, and `trailing` at its right end.
fn card_header(
    ui: &mut egui::Ui,
    title: &str,
    icon: Option<Icon>,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    let response = section_header_icon(ui, title, None, icon);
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

/// The Instance the fixtures test.
/// The id of the question asked before a setup is forgotten.
const FORGET_DIALOG: &str = "test-forget-stable";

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
    // Synthetic numbers, only for the snapshots: three runs over a few days, the setup changing before the last.
    let day = 86_400;
    let mods: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    benchmark
        .bench
        .push(result(1_732_320_000, 70.0, &[]), "a", &mods[..2]);
    benchmark
        .bench
        .push(result(1_732_320_000 + 2 * day, 66.0, &[]), "a", &mods[..2]);
    benchmark
        .bench
        .push(result(1_732_320_000 + 5 * day, 73.0, &[]), "b", &mods);

    // Two setups that passed, the open list shows them with Forget.
    let mut listed = TestTab::with(open());
    listed.stable_open = true;
    listed
        .stability
        .record_pass("an earlier setup".into(), "5 mods".into(), 1_732_320_000);
    listed
        .stability
        .record_pass(signature(&setup), "3 mods".into(), 1_732_752_000);

    // The Instance is the shell's too, so the page keeps it and the Run button is available, as it is for a person.
    let with_instance = |name, page| {
        let mut f = super::Fixture::new(name, page);
        f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
        f
    };
    vec![
        with_instance("test-benchmark", page(benchmark)),
        with_instance("test-never-run", page(never)),
        with_instance("test-known-stable", page(listed)),
        with_instance("test-running", page(running)),
        with_instance("test-passed", page(passed)),
        with_instance("test-crashed", page(crashed)),
        with_instance("test-log", page(full_log)),
    ]
}
