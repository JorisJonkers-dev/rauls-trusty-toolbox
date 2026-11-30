// SPDX-License-Identifier: GPL-3.0-only
//! The "Test your setup" tab of the Mods page: the benchmark with its history, the location pictures and the log of
//! their runs. The stability test has its own page ([`super::stability`]).
//!
//! The benchmark runs `raul bench game` as a job in this process ([`raul_ui_service::benchmark`]); every run is kept per
//! profile with the mod setup it measured, and the chart draws them over time. The pictures are taken by `raul scene
//! run` and read from where the engine stored them ([`raul_ui_service::pictures`]). The log keeps the warnings and errors
//! of these runs. The tab follows its jobs on every page ([`TestTab::background`]), so a run that ends elsewhere is
//! recorded then.

mod chart;
pub(super) mod log;
mod pictures;
mod search;

use super::PageCx;
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, section_header_icon};
use eframe::egui::{self, RichText};
use raul_core::stability::{Setup, Stability, signature};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::{Level, LogLine, State, Tab, clock};
use raul_ui_service::benchmark::{BenchmarkRecord, BenchmarkRequest, BenchmarkResult};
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
    STABLE_NOW = "This version passed a stability test.";
    NOT_STABLE = "This version has no passed test yet.";
    STABILITY_HOVER = "Switch on at least one mod to test.";
    NO_INSTANCE_HOVER = "There is no Instance to test.";
    STABILITY_BUSY_HOVER = "Another test is running.";
    KNOWN_STABLE = "Known stable versions";
    KNOWN_NONE = "None yet. A passed test adds the setup here.";
    FORGET = "Forget";
    KNOWN_PASSED = "Passed {date}";
    MATCHES_NOW = "Matches now";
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
    /// Its toolkit-free state: the tab and the log of the benchmark and the pictures.
    pub state: State,
    /// The Known stable setups of the active profile, as the shell shares them.
    pub stability: Stability,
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
    /// The lines of the log that show.
    shown: log::Shown,
    /// The location pictures card.
    pub pictures: pictures::PicturesTab,
}

impl TestTab {
    /// A tab in `state`, as a fixture shows it.
    pub fn with(state: State) -> TestTab {
        TestTab {
            state,
            ..TestTab::default()
        }
    }

    /// Whether a benchmark or a run of pictures goes on: its result or its log line belongs to the profile it started in.
    pub fn running(&self) -> bool {
        self.game_busy()
    }

    /// Takes what the profile saved: the Known stable record and the benchmark history.
    pub fn restore(&mut self, saved: &crate::store::AppState) {
        self.stability = saved.stability();
        self.bench = saved.benchmark();
        self.state.revision += 1;
        self.state.opened = None;
    }

    /// Gives what the profile keeps: the benchmark history.
    pub fn capture(&self, saved: &mut crate::store::AppState) {
        saved.set_benchmark(self.bench.clone());
    }

    /// Whether a run that needs the game goes on in this tab.
    fn game_busy(&self) -> bool {
        self.bench_job.is_some() || self.pictures.busy()
    }

    /// Follows the runs whichever page is open: a benchmark or new pictures are taken in when they end, not when the tab
    /// is next looked at.
    pub fn background(&mut self, cx: &mut PageCx<'_>) {
        let ctx = cx.repaint.clone();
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
        self.background(cx);
        let bench_request = instance.map(|i| BenchmarkRequest {
            instance: Some(i.into()),
            profile: profile.map(str::to_owned),
        });
        let idle = cx.jobs.in_flight() == 0;
        let mut bench = self.benchmark(ui, &t, bench_request.is_some(), idle);
        if std::mem::take(&mut self.autostart_bench) && bench_request.is_some() {
            bench = Click::Run;
        }
        match (bench, bench_request) {
            (Click::Run, Some(request)) => self.start_bench(ui, cx, setup, &request),
            (Click::Cancel, _) => self.stop_bench(cx),
            _ => {}
        }
        let others = cx.jobs.in_flight() > 0;
        self.pictures
            .ui(ui, cx, &t, profile, instance, others, &mut self.state);
        log::card(ui, &t, &mut self.state, &mut self.shown);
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

    /// Starts the benchmark as a job.
    fn start_bench(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        request: &BenchmarkRequest,
    ) {
        if self.game_busy() || cx.jobs.in_flight() > 0 {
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

    /// The benchmark card: Run (or Cancel), the progress while it runs, and the last result with its history.
    fn benchmark(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        has_instance: bool,
        free: bool,
    ) -> Click {
        let mut click = Click::None;
        let running = self.bench_job.is_some();
        let idle = free && !self.game_busy();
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
}

/// The title of a fold row, painted rather than made a node of its own (the row carries the name for assistive
/// technology), and the demo's round fold button at its right end: the chevron points right, and down when `open`.
pub(super) fn fold_title(ui: &mut egui::Ui, t: &Tokens, text: &str, open: bool) {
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
pub(super) const FOLD_BUTTON: f32 = 32.0;

/// What the stability card was asked.
pub(super) enum Click {
    None,
    Run,
    Cancel,
}

/// Seconds since the Unix epoch.
pub(super) fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// "3 warnings", "1 error".
pub(super) fn count(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// A card's header: the section bar with its icon and title, and `trailing` at its right end.
pub(super) fn card_header(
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
pub(super) fn run_panel(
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
const FIXTURE_INSTANCE: &str = "/users/player/raul-storage/instance";

/// The states the tab's tests run (UI-RULES S1): the benchmark with its history.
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
    let mut benchmark = TestTab::with(State {
        tab: Tab::TestSetup,
        ..State::default()
    });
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

    // The Instance is the shell's too, so the page keeps it and the Run button is available, as it is for a person.
    let mut f = super::Fixture::new("test-benchmark", page(benchmark));
    f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
    vec![f]
}
