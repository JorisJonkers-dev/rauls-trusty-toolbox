// SPDX-License-Identifier: GPL-3.0-only
//! What the Benchmarks page shows, as plain data: built from the page's state once a frame, drawn by `ui.rs`, which
//! answers with [`Act`]s. Nothing here draws, so what a tab lists, in which order, with which words and tones is
//! tested without a window (`BenchPage.vue`).

use super::{
    BENCHMARK_PLACES_NOTE, BENCHMARK_RUNNING_NOTE, CAPPED_NOTE, HINT_FULL_SCREEN, HINT_HEADLESS,
    HINT_MINIMIZED, HINT_SETTINGS_CUSTOM, HINT_SETTINGS_SAME, LABEL_SETTINGS, LABEL_WINDOW,
    LAST_RUN_SETTINGS, ROUTE_NO_PATH, RUN_BENCHMARK_TITLE, RUN_MODS, RUN_MODS_NONE, RUN_PROFILE,
    SETTINGS_CUSTOM, SETTINGS_SAME, TILE_AGAINST, TILE_AVERAGE, TILE_FIRST, TILE_FRAME, TILE_LOW,
    WINDOW_FULL_SCREEN, WINDOW_HEADLESS, WINDOW_MINIMIZED, run_text,
};
use crate::ui::chart::{ChartMark, ChartRun, MarkKind};
use crate::ui::route_maps::RouteMap;
use crate::ui::time_bar::eta_text;
use crate::ui::types::{IconName, ListState, MenuItem, SortDir, StatTile, TimeBar, Tone};
use raul_cli::scene::BenchRoute;
use raul_core::game_settings::{Look, Values, Window};
use raul_core::update::BenchWindow;
use raul_ui_model::pages::game_settings as model;
use raul_ui_model::pages::mods_test::short_date;
use raul_ui_model::progress::clock;
use raul_ui_service::benchmark::{
    BenchmarkRecord, BenchmarkRun, SettingsChange, SetupChange, describe_settings, place_name,
};

/// The key of the sort by the date of a run.
pub const SORT_DATE: &str = "t";
/// The key of the sort by the name of a run.
pub const SORT_NAME: &str = "name";
/// The key of the sort by the average of a run.
pub const SORT_AVG: &str = "avg";

/// The runs the chart draws: the last eight, as the demo does. The older ones stay in the history.
pub const CHART_RUNS: usize = 8;

/// The list as the page opens it: newest first.
pub fn fresh_list() -> ListState {
    ListState {
        s: SORT_DATE.to_owned(),
        d: SortDir::Desc,
        ..ListState::default()
    }
}

/// The tabs of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// The speed of the last run (or the run going on), its tiles and the history chart.
    #[default]
    Overview,
    /// The runs of the profile.
    History,
    /// What the benchmark runs with: the game settings, or its own.
    Settings,
    /// The routes the last run walked.
    Routes,
}

impl Tab {
    /// Every tab, in the order the bar lists them.
    pub const ALL: [Tab; 4] = [Tab::Overview, Tab::History, Tab::Settings, Tab::Routes];

    /// The id of the tab.
    pub fn id(self) -> &'static str {
        match self {
            Tab::Overview => "o",
            Tab::History => "h",
            Tab::Settings => "s",
            Tab::Routes => "r",
        }
    }

    /// The words of the tab.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Overview => super::TAB_OVERVIEW,
            Tab::History => super::TAB_HISTORY,
            Tab::Settings => super::TAB_SETTINGS,
            Tab::Routes => super::TAB_ROUTES,
        }
    }

    /// The tab with this id.
    pub fn of(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// What a pick of the run menu chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// How the game's window is while the benchmark runs.
    Window(BenchWindow),
    /// Whether the run takes its own settings (`true`) or the game settings.
    Custom(bool),
}

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// A tab was chosen.
    Tab(Tab),
    /// Run was pressed.
    Run,
    /// Cancel was pressed.
    Cancel,
    /// A choice of the run menu.
    Pick(Pick),
    /// The history was sorted another way.
    Sort(ListState),
    /// The history shows another page, or pages of another size.
    Page(usize, usize),
    /// Open the Game settings page.
    OpenGameSettings,
    /// A control of the settings tab changed the benchmark's own settings.
    Edit(Values),
}

/// The Run button of the bar with the menu of its run.
#[derive(Debug, Clone, PartialEq)]
pub struct RunView {
    /// Run cannot be pressed now.
    pub dis: bool,
    /// What Run says on hover: why it cannot start, or what it does.
    pub title: String,
    /// The lines of the menu: the window of the game and the settings of the run.
    pub items: Vec<MenuItem>,
    /// What each line of the menu chooses, line for line; a heading or a separator chooses nothing.
    pub picks: Vec<Option<Pick>>,
}

/// The bar of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct BarView {
    /// The tab shown.
    pub tab: Tab,
    /// A run goes on: the bar has Cancel in place of Run.
    pub running: bool,
    /// The Run button and its menu.
    pub run: RunView,
}

/// The run going on, on the job card.
#[derive(Debug, Clone, PartialEq)]
pub struct RunningView {
    /// The bar under the title: the places measured, and the seconds the run has taken.
    pub bar: TimeBar,
    /// The place the game is at and its frame rate, as the run last told them.
    pub live: Option<String>,
}

/// The last result: its tiles, the chart of the runs and the lines under it.
#[derive(Debug, Clone, PartialEq)]
pub struct ResultView {
    /// The four numbers of the latest run.
    pub tiles: Vec<StatTile>,
    /// The last runs of the history.
    pub runs: Vec<ChartRun>,
    /// What changed between them.
    pub marks: Vec<ChartMark>,
    /// The settings the latest run ran with.
    pub settings: Option<String>,
    /// The places left out of the numbers because they ran at a frame cap.
    pub capped: Option<String>,
}

/// What the overview shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// A run goes on.
    Running(RunningView),
    /// A run is kept.
    Result(ResultView),
    /// No run yet.
    Empty,
}

/// The overview: why the last run could not run, and the speed.
#[derive(Debug, Clone, PartialEq)]
pub struct OverviewView {
    /// Why the last run could not run, when it could not.
    pub error: Option<String>,
    /// The run going on, the last result or nothing.
    pub content: Content,
}

/// One run of the history.
#[derive(Debug, Clone, PartialEq)]
pub struct RunRow {
    /// The date, at the start of the row.
    pub date: String,
    /// The profile the run measured.
    pub name: String,
    /// The settings the run ran with, when they are known.
    pub sub: Option<String>,
    /// The latest run is tagged.
    pub latest: bool,
    /// The average, as the column shows it.
    pub avg: String,
    /// The 1 % low, as the column shows it.
    pub low: String,
    /// When it ran, in Unix seconds, for the sort.
    pub at: u64,
    /// The average, for the sort.
    pub avg_fps: f64,
}

/// The history tab: one page of the sorted runs.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryView {
    /// The rows of the page.
    pub rows: Vec<RunRow>,
    /// How many runs there are.
    pub total: usize,
    /// How the list is sorted.
    pub list: ListState,
    /// The page shown, from 0.
    pub page: usize,
    /// The rows a page holds.
    pub size: usize,
}

/// The settings tab.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsView {
    /// The run takes its own settings.
    pub custom: bool,
    /// What the line under the choice says.
    pub help: String,
    /// The settings the rows show: the benchmark's own, or the game's.
    pub values: Values,
}

/// What the body shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// The speed.
    Overview(OverviewView),
    /// The runs.
    History(HistoryView),
    /// The settings of the run.
    Settings(SettingsView),
    /// The routes the last run walked; none before a run.
    Routes(Vec<RouteMap>),
}

/// Everything a frame draws.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The page bar.
    pub bar: BarView,
    /// The tab's body.
    pub body: Body,
}

/// What the snapshot is built from: the page's own state and what it reads of the shell.
#[derive(Debug, Clone)]
pub struct Inputs<'a> {
    /// The tab shown.
    pub tab: Tab,
    /// The active profile's name.
    pub profile: &'a str,
    /// Every run kept for the profile, and the settings choice.
    pub record: &'a BenchmarkRecord,
    /// A run goes on and Cancel has not been pressed.
    pub running: bool,
    /// The seconds the run has taken.
    pub elapsed: u64,
    /// The places measured and the places of the route.
    pub places: Option<(u64, u64)>,
    /// The place the game is at and its frame rate.
    pub live: Option<&'a str>,
    /// Why the last run could not run.
    pub error: Option<&'a str>,
    /// How the game's window is while a run goes.
    pub window: BenchWindow,
    /// Why Run cannot start now.
    pub refuse: Option<&'a str>,
    /// The game settings, once the page that has them has read them.
    pub game: Option<&'a Values>,
    /// How the history is sorted.
    pub list: &'a ListState,
    /// The page of the history shown.
    pub page: usize,
    /// The rows a page of the history holds.
    pub size: usize,
}

/// The words of what the game's window does in `window`.
pub fn window_hint(window: BenchWindow) -> &'static str {
    match window {
        BenchWindow::Headless => HINT_HEADLESS,
        BenchWindow::Minimized => HINT_MINIMIZED,
        BenchWindow::FullScreen => HINT_FULL_SCREEN,
    }
}

/// The name of the choice of window `window`.
pub fn window_name(window: BenchWindow) -> &'static str {
    match window {
        BenchWindow::Headless => WINDOW_HEADLESS,
        BenchWindow::Minimized => WINDOW_MINIMIZED,
        BenchWindow::FullScreen => WINDOW_FULL_SCREEN,
    }
}

/// The custom settings: the ones kept with the profile, else the game settings as they are now.
pub fn custom_values(record: &BenchmarkRecord, game: Option<&Values>) -> Values {
    record
        .choice
        .values
        .clone()
        .or_else(|| game.cloned())
        .unwrap_or_default()
}

/// The menu of the Run button: the window of the game, then the settings of the run, the chosen line of each marked.
pub fn run_menu(window: BenchWindow, custom: bool) -> (Vec<MenuItem>, Vec<Option<Pick>>) {
    let mut items = vec![MenuItem::head(LABEL_WINDOW)];
    let mut picks = vec![None];
    for w in BenchWindow::ALL {
        let mut item = MenuItem::item(window_name(w))
            .icon(if w == window {
                IconName::Check
            } else {
                IconName::Off
            })
            .cur(w == window);
        item.sub = Some(window_hint(w).to_owned());
        items.push(item);
        picks.push(Some(Pick::Window(w)));
    }
    items.push(MenuItem {
        sep: true,
        ..MenuItem::default()
    });
    picks.push(None);
    items.push(MenuItem::head(LABEL_SETTINGS));
    picks.push(None);
    for (own, label) in [(false, SETTINGS_SAME), (true, SETTINGS_CUSTOM)] {
        items.push(
            MenuItem::item(label)
                .icon(if own == custom {
                    IconName::Check
                } else {
                    IconName::Off
                })
                .cur(own == custom),
        );
        picks.push(Some(Pick::Custom(own)));
    }
    (items, picks)
}

/// The Run button and its menu.
fn run_view(inp: &Inputs<'_>) -> RunView {
    let (items, picks) = run_menu(inp.window, inp.record.choice.custom);
    RunView {
        dis: inp.refuse.is_some(),
        title: inp
            .refuse
            .map_or_else(|| RUN_BENCHMARK_TITLE.to_owned(), str::to_owned),
        items,
        picks,
    }
}

/// "14:05" (UTC) of Unix seconds.
fn hour_minute(secs: u64) -> String {
    format!("{:02}:{:02}", secs % 86_400 / 3600, secs % 3600 / 60)
}

/// The labels under the points: the day, and the time too where a neighbour is on the same day.
pub fn labels_of(times: &[u64]) -> Vec<String> {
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

/// What a run's point says: when, for which profile, its numbers, the settings and the mods it measured.
pub fn run_tip(profile: &str, run: &BenchmarkRun) -> String {
    let mut parts = vec![
        format!("Run {}", short_date(run.result.at_secs)),
        RUN_PROFILE.replace("{name}", profile),
        format!(
            "{:.0} fps average, {:.0} fps 1 % low",
            run.result.avg_fps, run.result.low1_fps
        ),
    ];
    if let Some(settings) = &run.settings {
        parts.push(run_text(settings));
    }
    parts.push(if run.signature.is_empty() {
        RUN_MODS_NONE.to_owned()
    } else {
        RUN_MODS.replace("{n}", &run.mods.len().to_string())
    });
    parts.join(" \u{b7} ")
}

/// The markers between the runs the chart draws (the history from `first`): the setup changes and the settings
/// changes, each after the run before it.
pub fn marks_of(
    setup: &[SetupChange],
    settings: &[SettingsChange],
    first: usize,
    shown: usize,
) -> Vec<ChartMark> {
    let after = |at: usize| at.checked_sub(first + 1).filter(|after| after + 1 < shown);
    let setup = setup.iter().filter_map(|c| {
        after(c.at).map(|a| {
            ChartMark::new(
                a,
                MarkKind::Ev,
                format!("{}: {}", super::SETUP_CHANGED, c.text()),
            )
        })
    });
    let settings = settings
        .iter()
        .filter_map(|c| after(c.at).map(|a| ChartMark::new(a, MarkKind::Ch, c.text())));
    setup.chain(settings).collect()
}

/// The four numbers of the latest run.
pub fn tiles_of(record: &BenchmarkRecord) -> Vec<StatTile> {
    let Some(last) = record.last() else {
        return Vec::new();
    };
    let against = record.against_percent();
    let tile = |label: String, value: String, tone, icon| StatTile {
        label,
        value,
        tone: Some(tone),
        icon: Some(icon),
    };
    let last_tile = match (against, record.previous()) {
        (Some(p), Some(previous)) => tile(
            format!("{TILE_AGAINST} {}", short_date(previous.at_secs)),
            format!("{p:+.0} %"),
            if p >= 0.0 { Tone::Ok } else { Tone::Warn },
            if p >= 0.0 {
                IconName::Up
            } else {
                IconName::Down
            },
        ),
        _ => tile(
            TILE_FIRST.to_owned(),
            "\u{2013}".to_owned(),
            Tone::Muted,
            IconName::Flag,
        ),
    };
    vec![
        tile(
            TILE_AVERAGE.to_owned(),
            format!("{:.0} fps", last.avg_fps),
            if against.is_some_and(|p| p < 0.0) {
                Tone::Warn
            } else {
                Tone::Ok
            },
            IconName::Bolt,
        ),
        tile(
            TILE_LOW.to_owned(),
            format!("{:.0} fps", last.low1_fps),
            Tone::Muted,
            IconName::Down,
        ),
        tile(
            TILE_FRAME.replace("{ms}", &format!("{:.1}", last.p99_ms)),
            format!("{:.1} ms", last.frame_ms),
            Tone::Muted,
            IconName::Clock,
        ),
        last_tile,
    ]
}

/// The last result: the tiles, the chart of the last runs and the lines under it.
pub fn result_view(profile: &str, record: &BenchmarkRecord) -> Option<ResultView> {
    let last = record.runs.last()?;
    let first = record.runs.len().saturating_sub(CHART_RUNS);
    let shown = &record.runs[first..];
    let labels = labels_of(&shown.iter().map(|r| r.result.at_secs).collect::<Vec<_>>());
    let runs = shown
        .iter()
        .zip(labels)
        .map(|(run, label)| {
            ChartRun::new(
                run.result.avg_fps,
                run.result.low1_fps,
                run_tip(profile, run),
                label,
            )
        })
        .collect();
    Some(ResultView {
        tiles: tiles_of(record),
        runs,
        marks: marks_of(
            &record.setup_changes(),
            &record.settings_changes(),
            first,
            shown.len(),
        ),
        settings: last
            .settings
            .as_ref()
            .map(|s| LAST_RUN_SETTINGS.replace("{settings}", &run_text(s))),
        capped: (!last.result.capped.is_empty())
            .then(|| CAPPED_NOTE.replace("{places}", &last.result.capped.join(", "))),
    })
}

/// The seconds the run still needs, once it has measured a place: the time each place took so far, for the places left.
#[allow(clippy::cast_precision_loss)]
fn eta_of(elapsed: u64, places: Option<(u64, u64)>) -> Option<f64> {
    let (done, of) = places?;
    (done > 0 && elapsed > 0).then(|| elapsed as f64 / done as f64 * of.saturating_sub(done) as f64)
}

/// The bar of the run going on: the places measured, and the seconds it has taken.
pub fn running_view(elapsed: u64, places: Option<(u64, u64)>, live: Option<&str>) -> RunningView {
    let (label, pct) = match places {
        Some((n, m)) => (
            BENCHMARK_PLACES_NOTE
                .replace("{n}", &n.to_string())
                .replace("{m}", &m.to_string()),
            #[allow(clippy::cast_precision_loss)]
            Some((n as f32 / m.max(1) as f32 * 100.0).clamp(0.0, 100.0)),
        ),
        None => (BENCHMARK_RUNNING_NOTE.to_owned(), None),
    };
    RunningView {
        bar: TimeBar {
            label: Some(label),
            pct: Some(pct.unwrap_or(0.0)),
            total: Some(100.0),
            left: Some(clock(elapsed)),
            right: Some(eta_text(eta_of(elapsed, places))),
            ind: pct.is_none(),
            ..TimeBar::default()
        },
        live: live.map(str::to_owned),
    }
}

/// Sorts `rows` by the column of `list`.
pub fn sorted(mut rows: Vec<RunRow>, list: &ListState) -> Vec<RunRow> {
    match list.s.as_str() {
        SORT_NAME => rows.sort_by(|a, b| a.name.cmp(&b.name).then(a.at.cmp(&b.at))),
        SORT_AVG => rows.sort_by(|a, b| a.avg_fps.total_cmp(&b.avg_fps).then(a.at.cmp(&b.at))),
        _ => rows.sort_by_key(|r| r.at),
    }
    if list.d == SortDir::Desc {
        rows.reverse();
    }
    rows
}

/// The rows a page of `size` holds, for the wanted `page` (from 0), which ends at the last page when it is past it.
pub fn page_of<T>(rows: &[T], page: usize, size: usize) -> &[T] {
    let size = size.max(1);
    let pages = rows.len().div_ceil(size).max(1);
    let from = page.min(pages - 1) * size;
    &rows[from..rows.len().min(from + size)]
}

/// The history: one page of the sorted runs.
pub fn history_view(
    profile: &str,
    record: &BenchmarkRecord,
    list: &ListState,
    page: usize,
    size: usize,
) -> HistoryView {
    let newest = record.runs.len().checked_sub(1);
    let rows: Vec<RunRow> = record
        .runs
        .iter()
        .enumerate()
        .map(|(i, run)| RunRow {
            date: short_date(run.result.at_secs),
            name: profile.to_owned(),
            sub: run.settings.as_ref().map(run_text),
            latest: Some(i) == newest,
            avg: format!("{:.0}", run.result.avg_fps),
            low: format!("{:.0}", run.result.low1_fps),
            at: run.result.at_secs,
            avg_fps: run.result.avg_fps,
        })
        .collect();
    let total = rows.len();
    let rows = sorted(rows, list);
    HistoryView {
        rows: page_of(&rows, page, size).to_vec(),
        total,
        list: list.clone(),
        page,
        size,
    }
}

/// The settings tab: the game settings as they are, or the benchmark's own.
pub fn settings_view(record: &BenchmarkRecord, game: Option<&Values>) -> SettingsView {
    let custom = record.choice.custom;
    if custom {
        let values = custom_values(record, game);
        SettingsView {
            custom,
            help: HINT_SETTINGS_CUSTOM.replace("{settings}", &describe_settings(&values)),
            values,
        }
    } else {
        SettingsView {
            custom,
            help: HINT_SETTINGS_SAME.to_owned(),
            values: game.cloned().unwrap_or_default(),
        }
    }
}

/// The map of each place the last run walked, or why a place has none.
pub fn routes_of(routes: &[BenchRoute]) -> Vec<RouteMap> {
    routes
        .iter()
        .map(|route| {
            let name = place_name(&route.place);
            if route.no_path.is_none() && route.points.len() >= 2 {
                #[allow(clippy::cast_possible_truncation)]
                let points = route
                    .points
                    .iter()
                    .map(|p| (p[0] as f32, p[1] as f32))
                    .collect();
                RouteMap::new(name, points)
            } else {
                RouteMap::none(name, ROUTE_NO_PATH)
            }
        })
        .collect()
}

/// What this frame draws.
pub fn snapshot(inp: &Inputs<'_>) -> Snapshot {
    let bar = BarView {
        tab: inp.tab,
        running: inp.running,
        run: run_view(inp),
    };
    let body = match inp.tab {
        Tab::Overview => Body::Overview(OverviewView {
            error: inp.error.map(str::to_owned),
            content: if inp.running {
                Content::Running(running_view(inp.elapsed, inp.places, inp.live))
            } else {
                result_view(inp.profile, inp.record).map_or(Content::Empty, Content::Result)
            },
        }),
        Tab::History => Body::History(history_view(
            inp.profile,
            inp.record,
            inp.list,
            inp.page,
            inp.size,
        )),
        Tab::Settings => Body::Settings(settings_view(inp.record, inp.game)),
        Tab::Routes => Body::Routes(
            inp.record
                .last()
                .map_or_else(Vec::new, |r| routes_of(&r.routes)),
        ),
    };
    Snapshot { bar, body }
}

// ---------------------------------------------------------------------------------------------------------------
// The settings rows

/// The cards of the settings tab, as the Game settings page groups its options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    /// The display and the window.
    Display,
    /// The picture.
    Graphics,
    /// The game's own options.
    Gameplay,
    /// The sound.
    Audio,
    /// The mouse.
    Controls,
}

impl Card {
    /// Every card, in the order the page lists them.
    pub const ALL: [Card; 5] = [
        Card::Display,
        Card::Graphics,
        Card::Gameplay,
        Card::Audio,
        Card::Controls,
    ];

    /// The title of the card.
    pub fn title(self) -> &'static str {
        match self {
            Card::Display => super::CARD_DISPLAY,
            Card::Graphics => super::CARD_GRAPHICS,
            Card::Gameplay => super::CARD_GAMEPLAY,
            Card::Audio => super::CARD_AUDIO,
            Card::Controls => super::CARD_CONTROLS,
        }
    }

    /// The options of the card.
    pub fn fields(self) -> &'static [Field] {
        match self {
            Card::Display => &[
                Field::Display,
                Field::Resolution,
                Field::Window,
                Field::FrameCap,
                Field::Vsync,
            ],
            Card::Graphics => &[
                Field::Upscaling,
                Field::Look,
                Field::Shadow,
                Field::Anisotropy,
            ],
            Card::Gameplay => &[Field::Fov, Field::Subtitles],
            Card::Audio => &[Field::Volume, Field::Music],
            Card::Controls => &[
                Field::Sensitivity,
                Field::Accel,
                Field::Vertical,
                Field::Invert,
            ],
        }
    }
}

/// One option of the game settings the benchmark can run with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The display the game opens on.
    Display,
    /// The size of the window.
    Resolution,
    /// The window mode.
    Window,
    /// The frame rate limit.
    FrameCap,
    /// Whether the picture waits for the display.
    Vsync,
    /// The upscaler.
    Upscaling,
    /// The look preset.
    Look,
    /// The shadow distance.
    Shadow,
    /// The texture filtering.
    Anisotropy,
    /// The field of view.
    Fov,
    /// Subtitles.
    Subtitles,
    /// The master volume.
    Volume,
    /// The music.
    Music,
    /// The mouse sensitivity.
    Sensitivity,
    /// Mouse acceleration.
    Accel,
    /// Whether the vertical speed matches the horizontal one.
    Vertical,
    /// Whether the mouse Y axis is inverted.
    Invert,
}

impl Field {
    /// The label of the row.
    pub fn label(self) -> &'static str {
        use super::{
            LABEL_ACCEL, LABEL_ANISOTROPY, LABEL_DISPLAY, LABEL_FOV, LABEL_FRAME_CAP, LABEL_INVERT,
            LABEL_LOOK, LABEL_MUSIC, LABEL_RESOLUTION, LABEL_SENSITIVITY, LABEL_SHADOW,
            LABEL_SUBTITLES, LABEL_UPSCALING, LABEL_VERTICAL, LABEL_VOLUME, LABEL_VSYNC,
            LABEL_WINDOW_MODE,
        };
        match self {
            Field::Display => LABEL_DISPLAY,
            Field::Resolution => LABEL_RESOLUTION,
            Field::Window => LABEL_WINDOW_MODE,
            Field::FrameCap => LABEL_FRAME_CAP,
            Field::Vsync => LABEL_VSYNC,
            Field::Upscaling => LABEL_UPSCALING,
            Field::Look => LABEL_LOOK,
            Field::Shadow => LABEL_SHADOW,
            Field::Anisotropy => LABEL_ANISOTROPY,
            Field::Fov => LABEL_FOV,
            Field::Subtitles => LABEL_SUBTITLES,
            Field::Volume => LABEL_VOLUME,
            Field::Music => LABEL_MUSIC,
            Field::Sensitivity => LABEL_SENSITIVITY,
            Field::Accel => LABEL_ACCEL,
            Field::Vertical => LABEL_VERTICAL,
            Field::Invert => LABEL_INVERT,
        }
    }

    /// The line under the label, for the options that have one.
    pub fn help(self) -> Option<&'static str> {
        use super::{HELP_ANISOTROPY, HELP_LOOK, HELP_UNVERIFIED, HELP_UPSCALING, HELP_VERTICAL};
        match self {
            Field::Display => Some(HELP_UNVERIFIED),
            Field::Upscaling => Some(HELP_UPSCALING),
            Field::Look => Some(HELP_LOOK),
            Field::Anisotropy => Some(HELP_ANISOTROPY),
            Field::Vertical => Some(HELP_VERTICAL),
            _ => None,
        }
    }
}

/// The words of the window mode `window` (the Game settings page's own).
pub fn window_mode_name(window: Window) -> &'static str {
    match window {
        Window::Fullscreen => super::WINDOW_MODE_FULLSCREEN,
        Window::Borderless => super::WINDOW_MODE_BORDERLESS,
        Window::Windowed => super::WINDOW_MODE_WINDOWED,
    }
}

/// The words of the look preset `look`.
pub fn look_name(look: Look) -> &'static str {
    match look {
        Look::Original => super::LOOK_ORIGINAL,
        Look::Modern => super::LOOK_MODERN,
    }
}

/// The sizes the list of resolutions offers, with the current one first when it is none of them.
pub fn size_options(values: &Values) -> Vec<String> {
    let mut sizes = model::sizes_for(model::PRIMARY);
    if !sizes.contains(&(values.width, values.height)) {
        sizes.insert(0, (values.width, values.height));
    }
    sizes
        .into_iter()
        .map(|(w, h)| model::size_text(w, h))
        .collect()
}

/// The sizes the list of frame rate limits offers, with the current one when it is none of them.
pub fn cap_options(values: &Values) -> Vec<(u32, String)> {
    let mut caps: Vec<u32> = model::FRAME_CAPS.to_vec();
    caps.push(0);
    if !caps.contains(&values.frame_cap) {
        caps.insert(0, values.frame_cap);
    }
    caps.into_iter().map(|c| (c, model::cap_text(c))).collect()
}

/// `values` with the size called `text` chosen (the size the list names), or unchanged when none is.
pub fn with_size(values: &Values, text: &str) -> Values {
    let mut next = values.clone();
    if let Some((w, h)) = std::iter::once((values.width, values.height))
        .chain(model::sizes_for(model::PRIMARY))
        .find(|(w, h)| model::size_text(*w, *h) == text)
    {
        next.width = w;
        next.height = h;
    }
    next
}

/// `values` with the frame rate limit called `text` chosen, or unchanged when none is.
pub fn with_cap(values: &Values, text: &str) -> Values {
    let mut next = values.clone();
    if let Some((cap, _)) = cap_options(values).into_iter().find(|(_, t)| t == text) {
        next.frame_cap = cap;
    }
    next
}

/// A value of a slider, as a whole number of the unsigned kind the options keep.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn whole(v: f64) -> u32 {
    v.round().max(0.0) as u32
}

/// The anisotropy choices as the page words them.
pub fn anisotropy_name(level: u32) -> String {
    if level <= 1 {
        super::CAP_OFF.to_owned()
    } else {
        format!("{level}x")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::benchmarks::BENCHMARK_RUNNING;
    use raul_ui_service::benchmark::{BenchmarkResult, RunSettings};

    fn result(at_secs: u64, avg: f64) -> BenchmarkResult {
        BenchmarkResult {
            routes: Vec::new(),
            at_secs,
            avg_fps: avg,
            low1_fps: avg * 0.5,
            frame_ms: 1000.0 / avg,
            p99_ms: 40.0,
            samples: Vec::new(),
            capped: Vec::new(),
        }
    }

    fn record(avgs: &[f64]) -> BenchmarkRecord {
        let mut record = BenchmarkRecord::default();
        for (i, avg) in avgs.iter().enumerate() {
            record.push(result(1_732_320_000 + i as u64 * 86_400, *avg), "a", &[]);
        }
        record
    }

    fn inputs<'a>(record: &'a BenchmarkRecord, list: &'a ListState) -> Inputs<'a> {
        Inputs {
            tab: Tab::Overview,
            profile: "Hardcore",
            record,
            running: false,
            elapsed: 0,
            places: None,
            live: None,
            error: None,
            window: BenchWindow::Minimized,
            refuse: None,
            game: None,
            list,
            page: 0,
            size: 10,
        }
    }

    #[test]
    fn the_tabs_have_ids_that_come_back() {
        for tab in Tab::ALL {
            assert_eq!(Tab::of(tab.id()), Some(tab));
            assert_ne!(tab.label(), "");
        }
        assert_eq!(Tab::of("x"), None);
        assert_eq!(Tab::default(), Tab::Overview);
    }

    #[test]
    fn the_run_menu_marks_the_window_and_the_settings_chosen() {
        let (items, picks) = run_menu(BenchWindow::FullScreen, true);
        assert_eq!(items.len(), picks.len());
        let chosen: Vec<Pick> = items
            .iter()
            .zip(&picks)
            .filter(|(item, _)| item.cur == Some(true))
            .filter_map(|(_, pick)| *pick)
            .collect();
        assert_eq!(
            chosen,
            [Pick::Window(BenchWindow::FullScreen), Pick::Custom(true)]
        );
        assert!(picks.iter().filter(|p| p.is_none()).count() >= 3);
        let hints: Vec<_> = items.iter().filter_map(|i| i.sub.as_deref()).collect();
        assert_eq!(hints.len(), 3, "each window says what it does");
    }

    #[test]
    fn the_run_button_says_why_it_cannot_start() {
        let record = record(&[]);
        let list = fresh_list();
        let mut inp = inputs(&record, &list);
        let snap = snapshot(&inp);
        assert!(!snap.bar.run.dis);
        assert_eq!(snap.bar.run.title, RUN_BENCHMARK_TITLE);
        inp.refuse = Some("There is no Instance to test.");
        let snap = snapshot(&inp);
        assert!(snap.bar.run.dis);
        assert_eq!(snap.bar.run.title, "There is no Instance to test.");
    }

    #[test]
    fn the_overview_is_empty_then_a_result_then_a_run_going_on() {
        let none = record(&[]);
        let list = fresh_list();
        let Body::Overview(o) = snapshot(&inputs(&none, &list)).body else {
            panic!("the overview");
        };
        assert_eq!(o.content, Content::Empty);
        let two = record(&[50.0, 55.0]);
        let Body::Overview(o) = snapshot(&inputs(&two, &list)).body else {
            panic!("the overview");
        };
        let Content::Result(result) = o.content else {
            panic!("a result");
        };
        assert_eq!(result.runs.len(), 2);
        assert!(result.settings.is_none() && result.capped.is_none());
        let mut inp = inputs(&two, &list);
        inp.running = true;
        inp.elapsed = 65;
        inp.places = Some((1, 4));
        inp.live = Some("Docs house \u{b7} 62 fps");
        let Body::Overview(o) = snapshot(&inp).body else {
            panic!("the overview");
        };
        let Content::Running(run) = o.content else {
            panic!("a run");
        };
        assert_eq!(run.bar.pct, Some(25.0));
        assert_eq!(run.bar.left.as_deref(), Some("1:05"));
        assert_eq!(run.bar.right.as_deref(), Some("3m 15s left"));
        assert!(!run.bar.ind);
        assert_eq!(run.live.as_deref(), Some("Docs house \u{b7} 62 fps"));
        assert_eq!(
            run.bar.label.as_deref(),
            Some("1 of 4 places measured"),
            "the bar names the places"
        );
        let run = running_view(3, None, None);
        assert!(run.bar.ind, "no places yet: the bar only moves");
        assert_eq!(run.bar.right.as_deref(), Some("estimating"));
        assert_eq!(run.bar.label.as_deref(), Some(BENCHMARK_RUNNING_NOTE));
        assert_eq!(BENCHMARK_RUNNING, "Running the benchmark route");
    }

    #[test]
    fn the_tiles_compare_the_last_run_with_the_one_before() {
        let tiles = tiles_of(&record(&[50.0, 55.0]));
        let value = |label: &str| tiles.iter().find(|t| t.label.starts_with(label)).unwrap();
        assert_eq!(value("Average").value, "55 fps");
        assert_eq!(value("Average").tone, Some(Tone::Ok));
        assert_eq!(value("1 % low").value, "28 fps");
        assert_eq!(value("Frame").value, "18.2 ms");
        assert!(value("Frame").label.contains("p99 40.0 ms"));
        assert_eq!(value("Against").value, "+10 %");
        assert_eq!(value("Against").icon, Some(IconName::Up));
        let tiles = tiles_of(&record(&[60.0, 50.0]));
        let average = &tiles[0];
        assert_eq!(average.tone, Some(Tone::Warn), "slower than the run before");
        assert_eq!(tiles[3].value, "-17 %");
        assert_eq!(tiles[3].tone, Some(Tone::Warn));
        let first = tiles_of(&record(&[50.0]));
        assert_eq!(first[3].label, TILE_FIRST);
        assert_eq!(first[3].value, "\u{2013}");
        assert_eq!(tiles_of(&record(&[])).len(), 0);
    }

    #[test]
    fn the_chart_draws_the_last_eight_runs_and_marks_what_changed_between_them() {
        let mut record = BenchmarkRecord::default();
        let alpha = vec!["Alpha".to_owned()];
        for i in 0..10_u64 {
            let (sig, mods): (&str, &[String]) = if i < 6 { ("a", &alpha) } else { ("b", &[]) };
            record.push(
                result(
                    1_732_320_000 + i * 86_400,
                    50.0 + f64::from(u32::try_from(i).unwrap_or(0)),
                ),
                sig,
                mods,
            );
        }
        let result = result_view("Hardcore", &record).unwrap();
        assert_eq!(result.runs.len(), CHART_RUNS);
        assert_eq!(result.runs[0].avg, 52.0, "the oldest two are left out");
        // The setup changed before run 6 of 10: after the fourth point of the eight.
        assert_eq!(result.marks.len(), 1);
        assert_eq!(result.marks[0].after, 3);
        assert_eq!(result.marks[0].kind, MarkKind::Ev);
        assert_eq!(result.marks[0].tip, "Setup changed: Removed Alpha");
        assert!(
            result.runs[0]
                .tip
                .contains("52 fps average, 26 fps 1 % low")
        );
        assert!(result.runs[0].tip.contains("Profile \u{b7} Hardcore"));
        assert!(result.runs[0].tip.contains("Mods of this run \u{b7} 1"));
        assert!(result.runs[7].tip.contains("Mods of this run \u{b7} 0"));
        let mut old = record.runs[0].clone();
        old.signature.clear();
        assert!(run_tip("Hardcore", &old).ends_with(RUN_MODS_NONE));
    }

    #[test]
    fn a_change_before_the_chart_or_at_its_first_run_has_no_mark() {
        let setup = [SetupChange {
            at: 2,
            added: vec!["A".to_owned()],
            removed: Vec::new(),
        }];
        assert!(
            marks_of(&setup, &[], 2, 8).is_empty(),
            "before the first run drawn"
        );
        assert_eq!(marks_of(&setup, &[], 1, 8).len(), 1);
        assert!(
            marks_of(&setup, &[], 0, 2).is_empty(),
            "past the last run drawn"
        );
    }

    #[test]
    fn the_settings_of_the_run_and_the_capped_places_are_said_under_the_chart() {
        let mut record = BenchmarkRecord::default();
        let mut capped = result(1_732_320_000, 60.0);
        capped.capped = vec!["cutscene".to_owned(), "intro".to_owned()];
        record.push_with(
            capped,
            "a",
            &[],
            Some(RunSettings {
                custom: true,
                ..RunSettings::default()
            }),
        );
        let result = result_view("Hardcore", &record).unwrap();
        assert!(
            result
                .settings
                .unwrap()
                .starts_with("Last run: Custom \u{b7} 1920\u{d7}1080")
        );
        assert_eq!(
            result.capped.unwrap(),
            "Left out of the numbers, measured at a frame cap: cutscene, intro"
        );
    }

    #[test]
    fn the_labels_under_the_points_carry_the_time_only_where_a_day_repeats() {
        let day = 1_732_320_000;
        let labels = labels_of(&[day + 3600, day + 7200, day + 2 * 86_400]);
        assert!(labels[0].contains(':') && labels[1].contains(':'));
        assert!(!labels[2].contains(':'));
    }

    #[test]
    fn the_history_is_sorted_and_paged() {
        let record = record(&[50.0, 70.0, 60.0]);
        let mut list = fresh_list();
        let view = history_view("Hardcore", &record, &list, 0, 10);
        assert_eq!(view.total, 3);
        assert_eq!(
            view.rows.iter().map(|r| r.avg.as_str()).collect::<Vec<_>>(),
            ["60", "70", "50"],
            "newest first"
        );
        assert!(view.rows[0].latest && !view.rows[1].latest);
        list.s = SORT_AVG.to_owned();
        list.d = SortDir::Asc;
        let view = history_view("Hardcore", &record, &list, 0, 10);
        assert_eq!(view.rows[0].avg, "50");
        list.s = SORT_NAME.to_owned();
        let view = history_view("Hardcore", &record, &list, 0, 10);
        assert_eq!(view.rows[0].avg, "50", "the same name: oldest first");
        let view = history_view("Hardcore", &record, &fresh_list(), 5, 2);
        assert_eq!(view.rows.len(), 1, "a page past the end is the last page");
        assert_eq!(page_of::<u8>(&[], 3, 0), &[] as &[u8]);
    }

    #[test]
    fn the_settings_tab_shows_the_game_settings_until_the_run_has_its_own() {
        let mut record = record(&[]);
        let game = Values {
            width: 1280,
            height: 720,
            ..Values::default()
        };
        let same = settings_view(&record, Some(&game));
        assert!(!same.custom);
        assert_eq!(same.values, game);
        assert_eq!(same.help, HINT_SETTINGS_SAME);
        record.choice.custom = true;
        let own = settings_view(&record, Some(&game));
        assert!(own.custom);
        assert_eq!(own.values, game, "custom starts from the game settings");
        assert!(
            own.help
                .starts_with("Custom, for the benchmark alone: 1280")
        );
        record.choice.values = Some(Values {
            width: 800,
            height: 600,
            ..Values::default()
        });
        assert_eq!(settings_view(&record, Some(&game)).values.width, 800);
        assert_eq!(settings_view(&record, None).values.width, 800);
        record.choice.custom = false;
        assert_eq!(settings_view(&record, None).values, Values::default());
    }

    #[test]
    fn every_option_of_the_game_settings_has_one_row_with_words() {
        let fields: Vec<Field> = Card::ALL
            .iter()
            .flat_map(|c| c.fields().iter().copied())
            .collect();
        assert_eq!(fields.len(), 17);
        for field in &fields {
            assert_ne!(field.label(), "");
        }
        for card in Card::ALL {
            assert_ne!(card.title(), "");
        }
        assert!(Field::Display.help().is_some() && Field::Fov.help().is_none());
    }

    #[test]
    fn a_size_and_a_frame_cap_are_chosen_by_their_words() {
        let values = Values {
            width: 1000,
            height: 700,
            frame_cap: 75,
            ..Values::default()
        };
        let sizes = size_options(&values);
        assert_eq!(
            sizes[0],
            model::size_text(1000, 700),
            "the current size stays in the list"
        );
        let next = with_size(&values, &model::size_text(1920, 1080));
        assert_eq!((next.width, next.height), (1920, 1080));
        assert_eq!(with_size(&values, "nothing"), values);
        let caps = cap_options(&values);
        assert_eq!(caps[0].0, 75);
        assert!(caps.iter().any(|(c, _)| *c == 0), "no limit is a choice");
        let next = with_cap(&values, &model::cap_text(120));
        assert_eq!(next.frame_cap, 120);
        assert_eq!(with_cap(&values, "nothing"), values);
        assert_eq!(whole(-3.0), 0);
        assert_eq!(whole(74.6), 75);
        assert_eq!(anisotropy_name(1), super::super::CAP_OFF);
        assert_eq!(anisotropy_name(8), "8x");
        assert_eq!(look_name(Look::Modern), super::super::LOOK_MODERN);
        assert_eq!(
            window_mode_name(Window::Windowed),
            super::super::WINDOW_MODE_WINDOWED
        );
    }

    #[test]
    fn a_route_with_points_is_a_map_and_one_without_says_why() {
        let routes = vec![
            BenchRoute {
                place: "freeside".to_owned(),
                points: vec![[0.0, 0.0], [300.0, 400.0]],
                no_path: None,
            },
            BenchRoute {
                place: "big_mt".to_owned(),
                points: Vec::new(),
                no_path: Some("no navmesh".to_owned()),
            },
            BenchRoute {
                place: "lonely".to_owned(),
                points: vec![[1.0, 1.0]],
                no_path: None,
            },
        ];
        let maps = routes_of(&routes);
        assert_eq!(maps.len(), 3);
        assert!(maps[0].points.is_some() && maps[0].why.is_none());
        assert_eq!(maps[1].why.as_deref(), Some(ROUTE_NO_PATH));
        assert!(maps[2].points.is_none(), "a single point is no route");
    }

    #[test]
    fn the_routes_tab_has_maps_only_after_a_run() {
        let list = fresh_list();
        let none = record(&[]);
        let Body::Routes(maps) = snapshot(&Inputs {
            tab: Tab::Routes,
            ..inputs(&none, &list)
        })
        .body
        else {
            panic!("the routes");
        };
        assert_eq!(maps.len(), 0);
    }

    #[test]
    fn the_other_tabs_build_their_own_bodies() {
        let list = fresh_list();
        let two = record(&[50.0, 55.0]);
        for (tab, ok) in [
            (Tab::History, true),
            (Tab::Settings, true),
            (Tab::Overview, true),
        ] {
            let body = snapshot(&Inputs {
                tab,
                ..inputs(&two, &list)
            })
            .body;
            assert_eq!(
                ok,
                match (tab, body) {
                    (Tab::History, Body::History(h)) => h.total == 2,
                    (Tab::Settings, Body::Settings(_)) | (Tab::Overview, Body::Overview(_)) => true,
                    _ => false,
                }
            );
        }
        let error = snapshot(&Inputs {
            error: Some("It stopped."),
            ..inputs(&two, &list)
        });
        let Body::Overview(o) = error.body else {
            panic!("the overview");
        };
        assert_eq!(o.error.as_deref(), Some("It stopped."));
    }
}
