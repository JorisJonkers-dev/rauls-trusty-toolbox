// SPDX-License-Identifier: GPL-3.0-only
//! The Benchmarks page of the Play group (demo: "Benchmarks", US-TESTS-06): the benchmark card with Run and Cancel, the
//! last result with its four numbers, and the history chart of every run kept for the profile.
//!
//! Run starts `raul bench game` as a job in this process ([`raul_ui_service::benchmark`]). Every run is kept per profile
//! with the mod setup it measured, and the chart draws them over time; hovering a point says which profile and mods the
//! run used. The page follows its run whichever page is open ([`Page::background`]), so a run that ends elsewhere is
//! recorded then. Under the last result, a small map of each place shows the route the run walked there, planned with
//! the game's own pathing (`route_map`).

mod chart;
mod route_map;

use super::game_settings::GameSettings;
use super::mods_test::{
    CANCEL_RUN, Click, REASON_UNKNOWN, card_header, count, refused_reason, run_panel,
};
use super::{Page, PageCx, Task};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_core::game_settings::Values;
use raul_core::stability::Setup;
use raul_core::update::{BenchWindow, Settings};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::benchmarks::State;
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::benchmark::{
    BenchmarkRecord, BenchmarkRequest, BenchmarkResult, RunSettings, describe_settings, live_text,
    parse_result,
};
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    BENCHMARK = "Benchmark";
    RUN_BENCHMARK = "Run benchmark";
    NO_BENCHMARK = "No benchmark yet.";
    BENCHMARK_HOVER = "There is no Instance to test.";
    BENCHMARK_BUSY_HOVER = "Another test is running.";
    BENCHMARK_RUNNING = "Running the benchmark route";
    BENCHMARK_RUNNING_NOTE = "The game starts and walks a few places";
    BENCHMARK_PLACES_NOTE = "{n} of {m} places measured";
    BENCHMARK_LIVE_NOTE = "{live} · {note}";
    LABEL_WINDOW = "Game window";
    WINDOW_HEADLESS = "Headless";
    WINDOW_MINIMIZED = "Minimized";
    WINDOW_FULL_SCREEN = "Full screen";
    HINT_HEADLESS = "No window: nothing to watch, and the benchmark starts fastest.";
    HINT_MINIMIZED = "The game starts minimized and silent. Open its window to watch; it ignores keys and clicks until the benchmark ends.";
    HINT_FULL_SCREEN = "The game fills the screen with a frame rate counter, silent. It ignores keys and clicks; close its window to cancel.";
    LABEL_SETTINGS = "Settings";
    SETTINGS_SAME = "Same as game";
    SETTINGS_CUSTOM = "Custom";
    HINT_SETTINGS_SAME = "The run uses what the Game settings page has. Your game settings never change.";
    HINT_SETTINGS_CUSTOM = "Custom, for the benchmark alone: {settings}";
    EDIT_SETTINGS = "Edit settings";
    CLOSE_SETTINGS = "Close";
    EDITOR_NOTE = "These settings are saved with the profile and hold for the benchmark only.";
    EDITOR_REGION = "Custom benchmark settings";
    LAST_RUN_SETTINGS = "Last run: {settings}";
    RUN_SAME_SETTINGS = "Same as the game settings";
    RUN_CUSTOM_SETTINGS = "Custom";
    RUN_SETTINGS = "{kind} · {settings}";
    CAPPED_NOTE = "Left out of the numbers, measured at a frame cap: {places}";
    BENCH_DONE = "Benchmark done: {fps} fps average";
    COULD_NOT_BENCH = "The benchmark could not run";
    STOPPING_BENCH = "Stopping the benchmark";
    RUN_PROFILE = "Profile · {name}";
    RUN_MODS = "Mods of this run · {n}";
    RUN_MODS_NONE = "The mods of this run were not kept.";
    RUN_MODS_MORE = "and {n} more";
    TILE_AVERAGE = "Average";
    TILE_LOW = "1 % low";
    TILE_P99 = "p99 {ms} ms";
    TILE_FRAME = "Frame time";
    TILE_AGAINST = "Against";
    TILE_FIRST = "First run";
    CHART_EMPTY_NOW = "Run a benchmark to fill this in.";
    CHART_EMPTY = "Run the benchmark twice to see a history.";
    CHART_LEGEND_AVERAGE = "Average fps";
    CHART_LEGEND_LOW = "1 % low, dashed";
    CHART_LEGEND_CHANGES = "Changes to the setup";
    CHART_LEGEND_SETTINGS = "Different settings";
    DETAILS = "Details";
    ROUTES_WALKED = "Routes walked";
    ROUTE_LABEL = "{place} · {units} units";
    ROUTE_NAME = "{place}: route of {n} points";
    ROUTE_NO_PATH = "No path, skipped";
    ROUTE_NO_PATH_NAME = "{place}: no path, skipped";
});

/// The Benchmarks page: the run, its last result and the history of the profile.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct BenchmarksPage {
    /// Its toolkit-free state: whether a run goes on and why the last one could not.
    pub state: State,
    /// Every benchmark of the active profile, with the setup each measured.
    pub bench: BenchmarkRecord,
    /// The job that runs the benchmark, while one does.
    job: Option<JobId>,
    /// When the run started.
    started: Option<Instant>,
    /// The setup the run measures: the one at its start.
    run_setup: Option<Setup>,
    /// The game settings the run takes, as they were at its start.
    run_settings: Option<RunSettings>,
    /// The custom settings are open for editing.
    editing: bool,
    /// The Game settings controls over the custom settings, while they are open.
    editor: Option<GameSettings>,
    /// Cancel was pressed; the job has not ended yet.
    stopping: bool,
    /// The places measured and the places of the route, once the run tells them (A62).
    places: Option<(u64, u64)>,
    /// The place the game is at and its frame rate, as the run last told them (`Docs house · 62 fps`).
    live: Option<String>,
    /// How the game's window is while a run goes: the person's setting, read when the page first draws.
    window: Option<BenchWindow>,
    /// The window control changed the setting since it was last kept.
    window_changed: bool,
    /// The palette asked for a run: it starts when the page is drawn with an Instance.
    pub autostart: bool,
    /// What the chart remembers between frames: the point the pointer or the keyboard last chose.
    chart: chart::ChartState,
}

impl BenchmarksPage {
    /// A page in `state` with the history `bench`, as a fixture shows it.
    pub fn with(state: State, bench: BenchmarkRecord) -> BenchmarksPage {
        BenchmarksPage {
            state,
            bench,
            ..BenchmarksPage::default()
        }
    }

    /// Whether a benchmark goes on.
    pub fn running(&self) -> bool {
        self.job.is_some()
    }

    /// Why Run cannot start now, in words; `None` when it can. The card and an autostart both ask this, so a palette
    /// run never starts what the button would not, and an empty setup nobody read is never measured.
    fn cannot_start(
        setup: Option<&Setup>,
        read: super::ModRead,
        has_instance: bool,
        busy: Option<&'static str>,
    ) -> Option<&'static str> {
        if !has_instance {
            Some(BENCHMARK_HOVER)
        } else if let Some(why) = super::mods_test::setup_refusal(setup, read) {
            Some(why)
        } else {
            busy
        }
    }

    /// Starts the benchmark as a job, for `setup` of the profile the request names.
    fn start(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: Setup,
        settings: Option<RunSettings>,
        request: &BenchmarkRequest,
    ) {
        if self.running() {
            self.state.error = Some(BENCHMARK_BUSY_HOVER.to_owned());
            return;
        }
        if let Some(why) = super::mods_test::game_busy(cx.jobs, cx.shell) {
            self.state.error = Some(why.to_owned());
            return;
        }
        match cx.jobs.start_benchmark(request) {
            Ok(id) => {
                self.job = Some(id);
                self.started = Some(Instant::now());
                self.run_setup = Some(setup);
                self.run_settings = settings;
                self.stopping = false;
                self.state.running = true;
                self.state.error = None;
                ui.ctx().request_repaint();
            }
            Err(e) => self.state.error = Some(refused_reason(&e).to_owned()),
        }
    }

    /// Cancel: the card goes back to its last result at once; the job ends at its next safe point.
    fn stop(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.job {
            let _ = cx.jobs.cancel(id);
            self.stopping = true;
            // The card stops counting the seconds and offers Run again, as the Stability tests card does.
            self.state.running = false;
            cx.shell.status = Some(STOPPING_BENCH.to_owned());
        }
    }

    /// Follows the job: keeps its result when it ends well, says why when it does not.
    fn follow(&mut self, ctx: Option<&egui::Context>, cx: &mut PageCx<'_>) {
        let Some(id) = self.job else {
            return;
        };
        // The run's first line says it started and counts nothing (0 of 1); the places come after it.
        self.places = cx
            .jobs
            .table()
            .get(id)
            .and_then(|j| j.total.filter(|of| *of > 1).map(|of| (j.done.min(of), of)));
        self.live = cx
            .jobs
            .table()
            .get(id)
            .and_then(|j| live_text(&j.log_tail))
            .map(str::to_owned);
        if !cx.jobs.is_over(id) {
            if let Some(ctx) = ctx {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            return;
        }
        self.job = None;
        self.state.running = false;
        self.started = None;
        self.places = None;
        self.live = None;
        let setup = self.run_setup.take();
        let settings = self.run_settings.take();
        if std::mem::take(&mut self.stopping) {
            return;
        }
        let result = cx
            .jobs
            .output(id)
            .filter(|o| o.code == Some(0))
            .and_then(|o| parse_result(&o.stdout));
        if let Some(r) = result {
            self.kept(cx, r, setup.as_ref(), settings);
            return;
        }
        let why = cx.jobs.output(id).map_or_else(
            || {
                cx.jobs
                    .failure(id)
                    .map_or_else(|| REASON_UNKNOWN.to_owned(), |f| f.what.clone())
            },
            super::settings::failure_of,
        );
        self.state.error = Some(why);
    }

    /// A run that ended well: the toast says its average, and the run joins the history with the setup it measured.
    fn kept(
        &mut self,
        cx: &mut PageCx<'_>,
        r: BenchmarkResult,
        setup: Option<&Setup>,
        settings: Option<RunSettings>,
    ) {
        cx.shell
            .toast(BENCH_DONE.replace("{fps}", &format!("{:.0}", r.avg_fps)));
        let (sig, mods) = setup.map_or_else(
            || (String::new(), Vec::new()),
            |s| {
                (
                    raul_core::stability::signature(s),
                    s.mods
                        .iter()
                        .filter(|(_, on)| *on)
                        .map(|(name, _)| name.clone())
                        .collect(),
                )
            },
        );
        self.state.error = None;
        self.bench.push_with(r, &sig, &mods, settings);
    }

    /// The Game window row: how the game's window is while a benchmark runs. A choice is kept at once.
    fn window_row(&mut self, ui: &mut egui::Ui) {
        let window = self.window.unwrap_or_default();
        let hint = match window {
            BenchWindow::Headless => HINT_HEADLESS,
            BenchWindow::Minimized => HINT_MINIMIZED,
            BenchWindow::FullScreen => HINT_FULL_SCREEN,
        };
        let mut chosen = None;
        widgets::Row {
            title: LABEL_WINDOW,
            sub: Some(hint),
            selected: false,
        }
        .show_named_sub(ui, |ui| {
            let labels = [
                WINDOW_HEADLESS.to_owned(),
                WINDOW_MINIMIZED.to_owned(),
                WINDOW_FULL_SCREEN.to_owned(),
            ];
            let at = BenchWindow::ALL.iter().position(|w| *w == window);
            chosen = widgets::segmented(ui, &labels, at.unwrap_or(1))
                .and_then(|i| BenchWindow::ALL.get(i).copied());
        });
        if let Some(w) = chosen.filter(|w| *w != window) {
            self.window = Some(w);
            self.window_changed = true;
        }
    }

    /// The Settings row: whether the run takes the game settings or settings of its own, and the way to edit them. A
    /// choice is kept with the profile at once.
    fn settings_row(&mut self, ui: &mut egui::Ui, game: Option<&Values>) {
        let custom = self.bench.choice.custom;
        let hint = if custom {
            let shown = self.custom_values(game);
            HINT_SETTINGS_CUSTOM.replace("{settings}", &describe_settings(&shown))
        } else {
            HINT_SETTINGS_SAME.to_owned()
        };
        let mut chosen = None;
        let mut toggle = false;
        widgets::Row {
            title: LABEL_SETTINGS,
            sub: Some(&hint),
            selected: false,
        }
        .show_named_sub(ui, |ui| {
            let labels = [SETTINGS_SAME.to_owned(), SETTINGS_CUSTOM.to_owned()];
            chosen = widgets::segmented(ui, &labels, usize::from(custom));
            if custom {
                let label = if self.editing {
                    CLOSE_SETTINGS
                } else {
                    EDIT_SETTINGS
                };
                toggle = widgets::small_button(ui, ButtonKind::Ghost, label).clicked();
            }
        });
        if let Some(i) = chosen.filter(|i| (*i == 1) != custom) {
            self.bench.choice.custom = i == 1;
            if i == 1 {
                // Custom starts from what the game settings are now.
                let start = self.custom_values(game);
                self.bench.choice.values = Some(start);
            } else {
                self.editing = false;
                self.editor = None;
            }
        }
        if toggle {
            self.editing = !self.editing;
            if !self.editing {
                self.editor = None;
            }
        }
    }

    /// The custom settings: the ones kept with the profile, else the game settings as they are now.
    fn custom_values(&self, game: Option<&Values>) -> Values {
        self.bench
            .choice
            .values
            .clone()
            .or_else(|| game.cloned())
            .unwrap_or_default()
    }

    /// The Game settings controls over the custom settings; every edit is kept with the profile at once.
    fn editor_view(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let start = self.custom_values(cx.shell.game_settings.as_ref());
        let editor = self
            .editor
            .get_or_insert_with(|| GameSettings::editor(start));
        ui.label(RichText::new(EDITOR_NOTE).color(t.muted.color()));
        ui.add_space(crate::layout::SECTION_HEADER_GAP);
        let now = editor.edit_cards(ui, cx);
        if self.bench.choice.values.as_ref() != Some(&now) {
            self.bench.choice.values = Some(now);
        }
    }

    /// The person's setting, read once; written when the control changed it.
    fn sync_window(&mut self, cx: &PageCx<'_>) -> BenchWindow {
        let file = cx.jobs.context().settings_file();
        if self.window.is_none() {
            self.window = Some(
                file.as_deref()
                    .map_or_else(BenchWindow::default, |f| Settings::load(f).benchmark_window),
            );
        }
        let window = self.window.unwrap_or_default();
        if std::mem::take(&mut self.window_changed)
            && let Some(file) = file
        {
            let mut settings = Settings::load(&file);
            settings.benchmark_window = window;
            // A setting that cannot be written still holds for this visit.
            let _ = settings.save(&file);
        }
        window
    }

    /// The benchmark card: Run (or Cancel), the progress while it runs, the last failure, the last result and its history.
    fn card(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        profile: &str,
        refuse: Option<&'static str>,
    ) -> Click {
        let mut click = Click::None;
        let running = self.state.running;
        widgets::card(ui, |ui| {
            card_header(ui, BENCHMARK, Some(Icon::Bolt), |ui| {
                if running {
                    if widgets::small_button(ui, ButtonKind::Ghost, CANCEL_RUN).clicked() {
                        click = Click::Cancel;
                    }
                    return;
                }
                let button = ui.add_enabled_ui(refuse.is_none(), |ui| {
                    widgets::small_button_icon(
                        ui,
                        ButtonKind::Primary,
                        Some(Icon::Play),
                        RUN_BENCHMARK,
                    )
                });
                let clicked = button.inner.clicked();
                button
                    .response
                    .on_disabled_hover_text(refuse.unwrap_or(BENCHMARK_BUSY_HOVER));
                if refuse.is_none() && clicked {
                    click = Click::Run;
                }
            });
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
            if running {
                let secs = self.started.map_or(0, |at| at.elapsed().as_secs());
                // The bar fills with the places measured once the run tells them, and moves until then (A62).
                let (note, fraction) = match self.places {
                    Some((n, m)) => (
                        BENCHMARK_PLACES_NOTE
                            .replace("{n}", &n.to_string())
                            .replace("{m}", &m.to_string())
                            .replace("{s}", &secs.to_string()),
                        #[allow(clippy::cast_precision_loss)]
                        Some(n as f32 / m as f32),
                    ),
                    None => (
                        BENCHMARK_RUNNING_NOTE.replace("{s}", &secs.to_string()),
                        None,
                    ),
                };
                let note = match &self.live {
                    Some(live) => BENCHMARK_LIVE_NOTE
                        .replace("{live}", live)
                        .replace("{note}", &note),
                    None => note,
                };
                run_panel(ui, t, BENCHMARK_RUNNING, &note, fraction);
                ui.add_space(crate::layout::SECTION_HEADER_GAP);
            } else {
                self.window_row(ui);
                let game = cx.shell.game_settings.clone();
                self.settings_row(ui, game.as_ref());
                if self.bench.choice.custom && self.editing {
                    ui.add_space(crate::layout::SECTION_HEADER_GAP);
                    ui.scope(|ui| {
                        ui.set_width(ui.available_width());
                        self.editor_view(ui, cx, t);
                    });
                    ui.add_space(crate::layout::SECTION_HEADER_GAP);
                }
            }
            if let Some(why) = &self.state.error {
                widgets::row_frame(ui, false, |ui| {
                    widgets::status_text(ui, Tone::Err, COULD_NOT_BENCH);
                    ui.add(egui::Label::new(RichText::new(why).color(t.muted.color())).wrap());
                });
                ui.add_space(crate::layout::SECTION_HEADER_GAP);
            }
            if self.bench.last().is_some() {
                chart::result_view(ui, t, &self.bench, &mut self.chart, profile);
                if let Some(run) = self.bench.runs.last().and_then(|r| r.settings.as_ref()) {
                    ui.add_space(crate::layout::SECTION_HEADER_GAP);
                    ui.add(
                        egui::Label::new(
                            RichText::new(LAST_RUN_SETTINGS.replace("{settings}", &run_text(run)))
                                .color(t.muted.color()),
                        )
                        .wrap(),
                    );
                }
                if let Some(last) = self.bench.last().filter(|r| !r.capped.is_empty()) {
                    ui.add_space(crate::layout::SECTION_HEADER_GAP);
                    ui.add(
                        egui::Label::new(
                            RichText::new(CAPPED_NOTE.replace("{places}", &last.capped.join(", ")))
                                .color(t.muted.color()),
                        )
                        .wrap(),
                    );
                }
            } else if !running {
                ui.label(RichText::new(NO_BENCHMARK).color(t.muted.color()));
                ui.add_space(crate::layout::SECTION_HEADER_GAP);
                chart::empty_view(ui, t);
            }
        });
        click
    }
}

impl Page for BenchmarksPage {
    fn view(&self) -> View {
        View::Page(PageId::Benchmarks)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_BENCHMARKS
    }

    fn state_line(&self) -> String {
        count(self.bench.runs.len(), "run")
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let profile = cx.shell.active_profile.clone();
        let window = self.sync_window(cx);
        // What the run takes: the custom settings, or none, which is the same as the game settings.
        let game = cx.shell.game_settings.clone();
        let choice = self.bench.choice.clone();
        let for_run = choice.for_run(&game.clone().unwrap_or_default());
        // What the result records: known for custom settings, and for the game settings once the page that has them has
        // read them; a run never says what it did not know.
        let recorded = (choice.custom || game.is_some())
            .then(|| choice.recorded(&game.clone().unwrap_or_default()));
        let request = cx.shell.instance.as_deref().map(|i| BenchmarkRequest {
            instance: Some(i.into()),
            profile: Some(profile.clone()).filter(|p| !p.is_empty()),
            window: Some(window),
            settings: for_run,
        });
        // Until the Mods page has read its list there is no setup to measure, and the refusal says which (A59).
        let setup = cx.shell.mod_setup.clone();
        let busy = super::mods_test::game_busy(cx.jobs, cx.shell);
        let refuse = Self::cannot_start(setup.as_ref(), cx.shell.mod_read, request.is_some(), busy);
        let mut click = self.card(ui, cx, &t, &profile, refuse);
        if std::mem::take(&mut self.autostart) {
            click = Click::Run;
        }
        match (click, request) {
            (Click::Run, Some(request)) => {
                if let Some(why) = refuse {
                    self.state.error = Some(why.to_owned());
                } else if let Some(setup) = setup {
                    self.start(ui, cx, setup, recorded, &request);
                }
            }
            (Click::Run, None) => self.state.error = Some(BENCHMARK_HOVER.to_owned()),
            (Click::Cancel, _) => self.stop(cx),
            _ => {}
        }
    }

    fn restore(&mut self, saved: &crate::store::AppState) {
        self.bench = saved.benchmark();
    }

    fn capture(&self, saved: &mut crate::store::AppState) {
        saved.set_benchmark(self.bench.clone());
    }

    fn holds_profile(&self) -> bool {
        self.running()
    }

    fn running_jobs(&self) -> Vec<super::RunningJob> {
        self.job
            .filter(|_| !self.stopping)
            .map(|id| super::RunningJob {
                id,
                label: BENCHMARK,
            })
            .into_iter()
            .collect()
    }

    fn cancel_running(&mut self, id: JobId, cx: &mut PageCx<'_>) {
        if self.job == Some(id) {
            self.stop(cx);
        }
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        let ctx = cx.repaint.clone();
        self.follow(ctx.as_ref(), cx);
    }

    fn palette_task(&mut self, task: &Task, _cx: &mut PageCx<'_>) -> bool {
        if *task == Task::RunBenchmark {
            self.autostart = true;
            return true;
        }
        false
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }
}

/// A run's settings in words: `Custom · 1280×720 · Windowed · ...`.
pub(crate) fn run_text(run: &RunSettings) -> String {
    RUN_SETTINGS
        .replace(
            "{kind}",
            if run.custom {
                RUN_CUSTOM_SETTINGS
            } else {
                RUN_SAME_SETTINGS
            },
        )
        .replace("{settings}", &describe_settings(&run.values))
}

/// The Instance the fixtures test.
const FIXTURE_INSTANCE: &str = "/users/player/raul-storage/instance";

/// One run of the fixtures: synthetic numbers, a frame time and a 1 % low that follow the average.
fn result(at_secs: u64, avg: f64) -> BenchmarkResult {
    BenchmarkResult {
        routes: Vec::new(),
        at_secs,
        avg_fps: avg,
        low1_fps: avg * 0.64,
        frame_ms: 1000.0 / avg,
        p99_ms: 1000.0 / avg * 1.7,
        samples: Vec::new(),
        capped: Vec::new(),
    }
}

/// The history the fixtures show: three runs over a few days, the setup changing before the last.
fn history() -> BenchmarkRecord {
    let names = ["Sample Texture Pack", "Sample Weapons", "Sample Quest"];
    let mods: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    // Synthetic numbers, only for the snapshots.
    let day = 86_400;
    let start = 1_732_320_000;
    let mut bench = BenchmarkRecord::default();
    bench.push(result(start, 58.0), "a", &mods[..2]);
    bench.push(result(start + 2 * day, 57.0), "a", &mods[..2]);
    bench.push(result(start + 5 * day, 59.0), "b", &mods);
    bench
}

/// The history with the settings each run ran with: two on the game settings, then two on custom ones.
fn history_with_settings() -> BenchmarkRecord {
    let mods = ["Sample Texture Pack".to_owned()];
    let same = RunSettings::default();
    let small = RunSettings {
        custom: true,
        values: Values {
            width: 1280,
            height: 720,
            ..Values::default()
        },
    };
    let day = 86_400;
    let start = 1_732_320_000;
    let mut bench = BenchmarkRecord::default();
    for (i, (avg, settings)) in [(58.0, &same), (57.0, &same), (81.0, &small), (80.0, &small)]
        .into_iter()
        .enumerate()
    {
        bench.push_with(
            result(start + i as u64 * day, avg),
            "a",
            &mods,
            Some(settings.clone()),
        );
    }
    bench.choice.custom = true;
    bench.choice.values = Some(small.values);
    bench
}

/// The states the page's tests run (UI-RULES S1): the history, a run going on, a run that just ended and one that
/// could not run.
pub fn fixtures() -> Vec<super::Fixture> {
    let with_shell = |name, page| {
        let mut f = super::Fixture::new(name, page);
        f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
        "Hardcore".clone_into(&mut f.shell.active_profile);
        f
    };
    let running = BenchmarksPage::with(
        State {
            running: true,
            ..State::default()
        },
        history(),
    );
    let mut done_history = history();
    done_history.push(
        result(1_732_320_000 + 7 * 86_400, 59.0),
        "b",
        &["Sample Texture Pack".to_owned()],
    );
    let mut done = with_shell("done", BenchmarksPage::with(State::default(), done_history));
    done.shell.toast("Benchmark done: 59 fps average");
    let failed = BenchmarksPage::with(
        State {
            error: Some("The engine stopped with code 1 before the route began.".to_owned()),
            ..State::default()
        },
        BenchmarkRecord::default(),
    );
    vec![
        with_shell("history", BenchmarksPage::with(State::default(), history())),
        with_shell("running", running),
        done,
        with_shell("failed", failed),
        with_shell("empty", BenchmarksPage::default()),
        with_shell(
            "settings",
            BenchmarksPage::with(State::default(), history_with_settings()),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_says_whether_its_settings_were_the_games_or_its_own() {
        let mut run = RunSettings::default();
        assert!(run_text(&run).starts_with("Same as the game settings \u{b7} 1920\u{d7}1080"));
        run.custom = true;
        assert!(run_text(&run).starts_with("Custom \u{b7} 1920\u{d7}1080"));
    }

    #[test]
    fn the_fixture_with_settings_has_runs_that_differ_and_a_custom_choice() {
        let record = history_with_settings();
        assert!(record.choice.custom);
        assert_eq!(record.settings_changes().len(), 1);
    }
}
