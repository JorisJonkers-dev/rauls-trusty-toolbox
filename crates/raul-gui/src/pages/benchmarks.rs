// SPDX-License-Identifier: GPL-3.0-only
//! The Benchmarks page of the Play group (demo: "Benchmarks", US-TESTS-06, `BenchPage.vue`): four tabs. The overview has
//! the speed of the last run (or the run going on) with its four numbers and the history chart; the history lists every
//! run kept for the profile; the settings say what the benchmark runs with, the game settings or its own; the routes
//! show the route each place of the last run walked.
//!
//! Run starts `raul bench game` as a job in this process ([`raul_ui_service::benchmark`]). Every run is kept per profile
//! with the mod setup it measured, and the chart draws them over time; hovering a point says which profile and mods the
//! run used. The page follows its run whichever page is open ([`Page::background`]), so a run that ends elsewhere is
//! recorded then. The routes are planned with the game's own pathing.
//!
//! The page draws in the frame's slots: `view.rs` is the plain data and the pure functions that build it, `ui.rs` draws
//! it with the `ui` components and answers with [`view::Act`]s, `page.rs` takes in what happened, builds the snapshot
//! and applies the acts.

mod page;
mod ui;
pub mod view;

use super::mods_test::{REASON_UNKNOWN, count, refused_reason};
use super::{Page, PageCx, Task};
use eframe::egui;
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
    RUN_BENCHMARK = "Run";
    RUN_BENCHMARK_TITLE = "Run the benchmark";
    TAB_OVERVIEW = "Overview";
    TAB_HISTORY = "History";
    TAB_SETTINGS = "Settings";
    TAB_ROUTES = "Routes";
    MENU_TITLE = "Window and settings of the run";
    NO_BENCHMARK = "No run yet. Press Run.";
    NO_ROUTES = "No runs yet.";
    NO_RUNS = "No runs of this profile.";
    CHART_LABEL = "Average fps per run";
    SECTION_AVERAGE = "Average fps";
    SECTION_ROUTES = "Routes walked";
    BENCHMARK_HOVER = "There is no Instance to test.";
    BENCHMARK_BUSY_HOVER = "Another test is running.";
    BENCHMARK_RUNNING = "Running the benchmark route";
    BENCHMARK_RUNNING_NOTE = "The game starts and walks a few places";
    BENCHMARK_PLACES_NOTE = "{n} of {m} places measured";
    LABEL_WINDOW = "Game window";
    WINDOW_HEADLESS = "Headless";
    WINDOW_MINIMIZED = "Minimized";
    WINDOW_FULL_SCREEN = "Full screen";
    HINT_HEADLESS = "No window: nothing to watch, and the benchmark starts fastest.";
    HINT_MINIMIZED = "The game starts minimized and silent. Open its window to watch; it ignores keys and clicks until the benchmark ends.";
    HINT_FULL_SCREEN = "The game fills the screen with a frame rate counter, silent. It ignores keys and clicks; close its window to cancel.";
    LABEL_SETTINGS = "Settings";
    SETTINGS_SECTION = "Benchmark settings";
    SETTINGS_SAME = "Same as game";
    SETTINGS_CUSTOM = "Custom";
    OPEN_GAME_SETTINGS = "Open Game settings →";
    HINT_SETTINGS_SAME = "The run uses what the Game settings page has. Your game settings never change.";
    HINT_SETTINGS_CUSTOM = "Custom, for the benchmark alone: {settings}";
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
    SETUP_CHANGED = "Setup changed";
    TILE_AVERAGE = "Average";
    TILE_LOW = "1 % low";
    TILE_FRAME = "Frame · p99 {ms} ms";
    TILE_AGAINST = "Against";
    TILE_FIRST = "First run";
    TILE_LATEST = "Latest";
    COL_DATE = "Date";
    COL_PROFILE = "Profile";
    COL_FPS = "Average fps";
    COL_LOW = "1 % low";
    ROUTE_NO_PATH = "No path, skipped";
    CARD_DISPLAY = "Display";
    CARD_GRAPHICS = "Graphics";
    CARD_GAMEPLAY = "Gameplay";
    CARD_AUDIO = "Audio";
    CARD_CONTROLS = "Controls";
    LABEL_DISPLAY = "Display";
    LABEL_RESOLUTION = "Resolution";
    LABEL_WINDOW_MODE = "Window mode";
    LABEL_FRAME_CAP = "Frame rate limit";
    LABEL_VSYNC = "V-sync";
    LABEL_UPSCALING = "Upscaling";
    LABEL_LOOK = "Look";
    LABEL_SHADOW = "Shadow distance";
    LABEL_ANISOTROPY = "Texture filtering";
    LABEL_FOV = "Field of view";
    LABEL_SUBTITLES = "Subtitles";
    LABEL_VOLUME = "Master volume";
    LABEL_MUSIC = "Music";
    LABEL_SENSITIVITY = "Mouse sensitivity";
    LABEL_ACCEL = "Mouse acceleration";
    LABEL_VERTICAL = "Vertical = horizontal";
    LABEL_INVERT = "Invert mouse Y";
    HELP_UNVERIFIED = "Not verified for New Vegas yet";
    HELP_UPSCALING = "Smaller render, sharper, more FPS";
    HELP_LOOK = "Original is the game’s own light";
    HELP_ANISOTROPY = "Sharper at steep angles";
    HELP_VERTICAL = "Same speed up and down";
    WINDOW_MODE_FULLSCREEN = "Fullscreen";
    WINDOW_MODE_BORDERLESS = "Borderless";
    WINDOW_MODE_WINDOWED = "Windowed";
    CAP_OFF = "Off";
    UPSCALING_OFF = "Off";
    UPSCALING_FSR = "FSR";
    LOOK_ORIGINAL = "Original";
    LOOK_MODERN = "Modern";
});

/// The Benchmarks page: the run, its last result and the history of the profile.
#[derive(Debug)]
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
    /// The tab shown.
    tab: view::Tab,
    /// How the history is sorted.
    list: crate::ui::types::ListState,
    /// The page of the history shown, from 0.
    history_page: usize,
    /// The rows a page of the history holds.
    history_size: usize,
    /// What this frame draws, built once a frame.
    frame: Option<view::Snapshot>,
}

impl Default for BenchmarksPage {
    fn default() -> Self {
        BenchmarksPage::with(State::default(), BenchmarkRecord::default())
    }
}

impl BenchmarksPage {
    /// A page in `state` with the history `bench`, as a fixture shows it.
    pub fn with(state: State, bench: BenchmarkRecord) -> BenchmarksPage {
        BenchmarksPage {
            state,
            bench,
            job: None,
            started: None,
            run_setup: None,
            run_settings: None,
            stopping: false,
            places: None,
            live: None,
            window: None,
            window_changed: false,
            autostart: false,
            tab: view::Tab::default(),
            list: view::fresh_list(),
            history_page: 0,
            history_size: crate::ui::pager::PAGE_SIZES[0],
            frame: None,
        }
    }

    /// The same page with `tab` open.
    #[must_use]
    pub fn on(mut self, tab: view::Tab) -> BenchmarksPage {
        self.tab = tab;
        self
    }

    /// Whether a benchmark goes on.
    pub fn running(&self) -> bool {
        self.job.is_some()
    }

    /// Why Run cannot start now, in words; `None` when it can. The bar and an autostart both ask this, so a palette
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
        ctx: &egui::Context,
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
                ctx.request_repaint();
            }
            Err(e) => self.state.error = Some(refused_reason(&e).to_owned()),
        }
    }

    /// Cancel: the page goes back to its last result at once; the job ends at its next safe point.
    fn stop(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.job {
            let _ = cx.jobs.cancel(id);
            self.stopping = true;
            // The page stops counting the seconds and offers Run again, as the Stability tests card does.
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

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        Some(self.draw(ui, shell, cx))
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

/// The history with the routes the last run walked: two places with a route and one the pathing found none for.
fn history_with_routes() -> BenchmarkRecord {
    let mut bench = history();
    if let Some(run) = bench.runs.last_mut() {
        run.result.routes = vec![
            raul_cli::scene::BenchRoute {
                place: "freeside".to_owned(),
                points: vec![[0.0, 0.0], [600.0, 150.0], [1_300.0, 700.0]],
                no_path: None,
            },
            raul_cli::scene::BenchRoute {
                place: "goodsprings".to_owned(),
                points: vec![[0.0, 0.0], [300.0, 900.0], [500.0, 1_100.0]],
                no_path: None,
            },
            raul_cli::scene::BenchRoute {
                place: "big_mt".to_owned(),
                points: Vec::new(),
                no_path: Some("no navmesh".to_owned()),
            },
        ];
    }
    bench
}

/// Fourteen runs over as many days: more than a page of the history holds.
fn long_history() -> BenchmarkRecord {
    let mods = ["Sample Texture Pack".to_owned()];
    let mut bench = BenchmarkRecord::default();
    for i in 0..14_u64 {
        bench.push(
            result(
                1_732_320_000 + i * 86_400,
                50.0 + f64::from(u32::try_from(i).unwrap_or(0)),
            ),
            "a",
            &mods,
        );
    }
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
        with_shell(
            "runs",
            BenchmarksPage::with(State::default(), history()).on(view::Tab::History),
        ),
        with_shell(
            "settings-tab",
            BenchmarksPage::with(State::default(), history_with_settings()).on(view::Tab::Settings),
        ),
        with_shell(
            "long",
            BenchmarksPage::with(State::default(), long_history()).on(view::Tab::History),
        ),
        with_shell(
            "routes",
            BenchmarksPage::with(State::default(), history_with_routes()).on(view::Tab::Routes),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::view::{Act, Pick, Tab};
    use super::*;
    use crate::jobs::Jobs;
    use crate::pages::ShellState;
    use crate::shell::App;
    use crate::ui::types::SortDir;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_ui_service::{Exec, Output};
    use std::sync::Arc;

    /// Every command succeeds and prints nothing that matters.
    struct Quiet;

    impl Exec for Quiet {
        fn run(&self, _args: &[String]) -> Result<Output, String> {
            Ok(Output {
                code: Some(0),
                stdout: "{}".into(),
                stderr: String::new(),
            })
        }
    }

    /// A window of `size` with the page's fixture `name`.
    fn app_of(name: &str, size: [f32; 2]) -> Harness<'static, App> {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == name)
            .expect("the fixture");
        let mut h = Harness::builder()
            .with_size(size)
            .with_accessibility_check(false)
            .build_eframe(move |cc| {
                crate::set_up(&cc.egui_ctx);
                App::fixture(fixture, Jobs::new(Arc::new(Quiet)).scripted(&[]))
            });
        h.run_steps(4);
        h
    }

    /// Runs `check` on a page holding `bench` and a shell with an Instance.
    fn with_cx(
        bench: BenchmarkRecord,
        instance: bool,
        check: impl FnOnce(&mut BenchmarksPage, &mut PageCx<'_>),
    ) {
        let t = crate::theme::DARK;
        let mut shell = ShellState::default();
        if instance {
            shell.instance = Some(FIXTURE_INSTANCE.to_owned());
        }
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(Arc::new(Quiet)).scripted(&[]);
        let mut cx = PageCx {
            tokens: &t,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        let mut page = BenchmarksPage::with(State::default(), bench);
        check(&mut page, &mut cx);
    }

    #[test]
    fn the_overview_shows_the_tiles_the_chart_and_the_marks_of_the_history() {
        let h = app_of("history", [1280.0, 900.0]);
        h.get_by_label("Average");
        h.get_by_label("59 fps");
        h.get_by_label("Average fps per run");
        h.get_by_label("Setup changed: Added Sample Quest");
        assert_eq!(
            h.query_all_by_role(egui::accesskit::Role::Button)
                .filter(|n| {
                    egui_kittest::kittest::NodeT::accesskit_node(n)
                        .label()
                        .is_some_and(|l| l.contains("fps average, "))
                })
                .count(),
            3
        );
    }

    #[test]
    fn a_run_that_goes_on_shows_its_job_card_and_cancel_in_place_of_run() {
        let h = app_of("running", [1280.0, 900.0]);
        h.get_by_label(BENCHMARK_RUNNING);
        h.get_by_label("Cancel");
        assert!(h.query_by_label(RUN_BENCHMARK).is_none());
        assert!(h.query_by_label(MENU_TITLE).is_none());
        assert!(h.query_by_label("Average").is_none(), "the result waits");
    }

    #[test]
    fn a_failed_run_says_so_over_an_empty_page_and_the_empty_page_says_what_to_do() {
        let h = app_of("failed", [1280.0, 900.0]);
        h.get_by_label(COULD_NOT_BENCH);
        h.get_by_label("The engine stopped with code 1 before the route began.");
        h.get_by_label(NO_BENCHMARK);
        let h = app_of("empty", [1280.0, 900.0]);
        h.get_by_label(NO_BENCHMARK);
        assert!(h.query_by_label(COULD_NOT_BENCH).is_none());
    }

    #[test]
    fn the_tabs_switch_the_body() {
        let mut h = app_of("history", [1280.0, 900.0]);
        let tab = |h: &mut Harness<'static, App>, label: &str| {
            h.get_by_role_and_label(egui::accesskit::Role::Tab, label)
                .click();
            h.run_steps(4);
        };
        tab(&mut h, TAB_HISTORY);
        assert!(h.query_all_by_label("Date").count() >= 1);
        assert!(h.query_by_label("Average fps per run").is_none());
        tab(&mut h, TAB_SETTINGS);
        h.get_by_label(OPEN_GAME_SETTINGS);
        assert!(h.query_all_by_label("Window mode").count() >= 1);
        tab(&mut h, TAB_ROUTES);
        h.get_by_label(NO_ROUTES);
        tab(&mut h, TAB_OVERVIEW);
        h.get_by_label("Average fps per run");
    }

    #[test]
    fn the_routes_tab_draws_a_map_for_each_place_and_says_why_one_has_none() {
        let h = app_of("routes", [1280.0, 900.0]);
        h.get_by_label("Freeside: route of 3 points");
        h.get_by_label("Freeside \u{b7} 1,509 units");
        h.get_by_label_contains(": No path, skipped");
    }

    #[test]
    fn the_history_tab_lists_the_runs_in_pages_and_sorts_by_a_column() {
        let mut h = app_of("long", [1280.0, 1400.0]);
        // Newest first: the 63 fps run is on the first page, the oldest is on the second.
        h.get_by_label("63");
        assert!(h.query_by_label("50").is_none());
        h.get_by_label("Latest");
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Next")
            .click();
        h.run_steps(4);
        h.get_by_label("50");
        assert!(h.query_by_label("63").is_none());
        // A sort goes back to the first page.
        h.get_by_role_and_label(egui::accesskit::Role::Button, COL_FPS)
            .click();
        h.run_steps(4);
        h.get_by_label("50");
        assert!(h.query_by_label("63").is_none(), "lowest first");
    }

    /// Whether the button called `label` is the chosen one of its control.
    fn is_chosen(h: &Harness<'static, App>, label: &str) -> bool {
        let node = h.get_by_role_and_label(egui::accesskit::Role::Button, label);
        let node = egui_kittest::kittest::NodeT::accesskit_node(&node);
        node.is_selected() == Some(true) || node.toggled() == Some(egui::accesskit::Toggled::True)
    }

    #[test]
    fn the_settings_tab_edits_the_custom_settings_only() {
        let mut h = app_of("settings-tab", [1280.0, 1400.0]);
        assert!(is_chosen(&h, SETTINGS_CUSTOM));
        assert!(is_chosen(&h, "Fullscreen"), "the fixture's own settings");
        h.get_by_label("Windowed").click();
        h.run_steps(4);
        assert!(is_chosen(&h, "Windowed"));
        // The run takes the game settings: the controls are off and press nothing.
        let mut h = app_of("history", [1280.0, 1400.0]);
        h.get_by_role_and_label(egui::accesskit::Role::Tab, TAB_SETTINGS)
            .click();
        h.run_steps(4);
        assert!(is_chosen(&h, SETTINGS_SAME));
        h.get_by_label("Windowed").click();
        h.run_steps(4);
        assert!(is_chosen(&h, SETTINGS_SAME));
        assert!(!is_chosen(&h, "Windowed"));
        h.get_by_label(OPEN_GAME_SETTINGS).click();
        h.run_steps(4);
        assert!(
            h.query_by_label(OPEN_GAME_SETTINGS).is_none(),
            "the page left"
        );
    }

    #[test]
    fn what_the_person_did_changes_the_state_of_the_page() {
        with_cx(history(), true, |page, cx| {
            let ctx = egui::Context::default();
            page.apply(cx, &ctx, vec![Act::Tab(Tab::Routes)]);
            assert_eq!(page.tab, Tab::Routes);
            page.history_page = 3;
            let mut list = page.list.clone();
            list.d = SortDir::Asc;
            page.apply(cx, &ctx, vec![Act::Sort(list.clone())]);
            assert_eq!((page.list.clone(), page.history_page), (list, 0));
            page.apply(cx, &ctx, vec![Act::Page(2, 25)]);
            assert_eq!((page.history_page, page.history_size), (2, 25));
            page.apply(
                cx,
                &ctx,
                vec![Act::Pick(Pick::Window(BenchWindow::Headless))],
            );
            assert_eq!(page.window, Some(BenchWindow::Headless));
            assert!(page.window_changed);
            page.apply(cx, &ctx, vec![Act::OpenGameSettings]);
            assert_eq!(cx.shell.go_to, Some(View::Page(PageId::GameSettings)));
        });
    }

    #[test]
    fn custom_settings_start_from_the_game_settings_and_are_edited_only_while_chosen() {
        with_cx(BenchmarkRecord::default(), true, |page, cx| {
            let ctx = egui::Context::default();
            let game = Values {
                width: 1280,
                height: 720,
                ..Values::default()
            };
            cx.shell.game_settings = Some(game.clone());
            let other = Values {
                fov: 90,
                ..Values::default()
            };
            page.apply(cx, &ctx, vec![Act::Edit(other.clone())]);
            assert_eq!(page.bench.choice.values, None, "nothing to edit yet");
            page.apply(cx, &ctx, vec![Act::Pick(Pick::Custom(true))]);
            assert!(page.bench.choice.custom);
            assert_eq!(page.bench.choice.values, Some(game.clone()));
            page.apply(cx, &ctx, vec![Act::Edit(other.clone())]);
            assert_eq!(page.bench.choice.values, Some(other.clone()));
            page.apply(cx, &ctx, vec![Act::Pick(Pick::Custom(false))]);
            assert!(!page.bench.choice.custom);
            assert_eq!(
                page.bench.choice.values,
                Some(other.clone()),
                "kept for later"
            );
            page.apply(cx, &ctx, vec![Act::Pick(Pick::Custom(true))]);
            assert_eq!(page.bench.choice.values, Some(other));
        });
    }

    #[test]
    fn run_without_an_instance_or_a_setup_says_why_and_starts_nothing() {
        with_cx(BenchmarkRecord::default(), false, |page, cx| {
            let ctx = egui::Context::default();
            page.apply(cx, &ctx, vec![Act::Run]);
            assert_eq!(page.state.error.as_deref(), Some(BENCHMARK_HOVER));
            assert!(!page.running());
        });
        with_cx(BenchmarkRecord::default(), true, |page, cx| {
            let ctx = egui::Context::default();
            page.apply(cx, &ctx, vec![Act::Run]);
            let why = page.state.error.clone().expect("the setup was not read");
            assert_ne!(why, BENCHMARK_HOVER);
            assert!(!page.running());
        });
    }

    #[test]
    fn cancel_without_a_run_does_nothing() {
        with_cx(BenchmarkRecord::default(), true, |page, cx| {
            let ctx = egui::Context::default();
            page.apply(cx, &ctx, vec![Act::Cancel]);
            assert!(!page.stopping && cx.shell.status.is_none());
        });
    }

    #[test]
    fn the_page_says_how_many_runs_it_keeps() {
        let page = BenchmarksPage::with(State::default(), history());
        assert_eq!(page.state_line(), "3 runs");
        assert_eq!(page.title(), crate::catalogue::PAGE_BENCHMARKS);
        assert_eq!(page.view(), View::Page(PageId::Benchmarks));
        assert!(!page.holds_profile() && page.running_jobs().is_empty());
        assert_ne!(page.texts().len(), 0);
    }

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
