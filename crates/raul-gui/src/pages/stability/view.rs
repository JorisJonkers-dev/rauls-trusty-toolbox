// SPDX-License-Identifier: GPL-3.0-only
//! What the Stability page shows, as plain data: built from the page's state once a frame, drawn by `slots.rs`, which
//! answers with [`Act`]s. Nothing here draws, so what a tab lists, in which order, with which words and tones is
//! tested without a window (`StabPage.vue`).

use crate::pages::mods_test::{
    CRASHED, HERO_NOTHING, LOG_NONE, NO_VALUE, NOTE_EXTENDED, NOTE_RAPID, NOTHING_MATCHES, PASSED,
    RUN_TITLE, RUNNING_TITLE, RUNNING_WORD, TAB_HISTORY, TAB_LOG, TAB_OVERVIEW, TEST_WORD,
    THIS_RUN, TILE_AVERAGE, TILE_CRASHES, TILE_HITCHES, TILE_LOADED, count,
};
use crate::ui::log::{LogLevel, LogLine};
use crate::ui::time_bar::eta_text;
use crate::ui::types::{
    IconName, ListState, MenuItem, Sev, SortDir, StatTile, TimeBar, TimeCount, Tone,
};
use raul_ui_model::pages::mods_test::{
    Chip, Finished, Level, Outcome, RunMeta, State, Suite, duration_label, stamp_at,
};
use raul_ui_model::progress::clock;
use raul_ui_service::stability::Estimate;

/// The key of the Date column's sort.
pub const SORT_DATE: &str = "t";
/// The key of the Test column's sort.
pub const SORT_TEST: &str = "name";
/// How many rows a page of the history holds to start with.
pub const DEFAULT_SIZE: usize = 10;

/// The tabs of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// The state of the last run, or the test that runs.
    #[default]
    Overview,
    /// The log of the run.
    Log,
    /// The runs of this profile.
    History,
}

impl Tab {
    /// Every tab, in the order the bar shows them.
    pub const ALL: [Tab; 3] = [Tab::Overview, Tab::Log, Tab::History];

    /// The id of the tab for the tab strip.
    pub fn id(self) -> &'static str {
        match self {
            Tab::Overview => "o",
            Tab::Log => "l",
            Tab::History => "h",
        }
    }

    /// Its words.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Overview => TAB_OVERVIEW,
            Tab::Log => TAB_LOG,
            Tab::History => TAB_HISTORY,
        }
    }

    /// The tab with `id`.
    pub fn of(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// What the person did in the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// A tab was picked.
    Tab(Tab),
    /// Run: the test of the suite, or of the one the page holds.
    Run(Option<Suite>),
    /// Cancel the test that runs.
    Cancel,
    /// Export the log of the run the Log tab shows.
    Export,
    /// "Show in log" on a crash: the Log tab, on what went wrong.
    ShowCrash,
    /// The search of the log changed.
    Search(String),
    /// "Warnings only" was switched.
    Only(bool),
    /// A run of the log's picker was chosen (`None`: the current run).
    ViewRun(Option<usize>),
    /// The history's sort changed.
    Sort(ListState),
    /// The history's page or its size changed.
    Page(usize, usize),
}

/// The page, as it is drawn this frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The page bar.
    pub bar: BarView,
    /// Why the last start did not run, over the body.
    pub refused: Option<String>,
    /// The tab shown.
    pub body: Body,
}

/// The page bar: the tabs and the run.
#[derive(Debug, Clone, PartialEq)]
pub struct BarView {
    /// The tab shown.
    pub tab: Tab,
    /// How many runs the History tab counts.
    pub runs: usize,
    /// The attention dot of the Log tab, and why it is there.
    pub log_dot: Option<(Sev, String)>,
    /// A test runs: the bar offers Cancel.
    pub running: bool,
    /// The Run button and its menu.
    pub run: RunView,
    /// Whether there is a log to export.
    pub can_export: bool,
}

/// The Run button and its menu of the two tests.
#[derive(Debug, Clone, PartialEq)]
pub struct RunView {
    /// Run cannot be pressed now.
    pub dis: bool,
    /// What it says on hover: why it cannot be pressed, or what it runs.
    pub title: String,
    /// The two tests.
    pub items: Vec<MenuItem>,
    /// The suite each item runs.
    pub picks: Vec<Suite>,
}

/// The body of the tab shown.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// The Overview tab.
    Overview(OverviewView),
    /// The Log tab.
    Log(LogView),
    /// The History tab.
    History(HistoryView),
}

/// The Overview tab.
#[derive(Debug, Clone, PartialEq)]
pub struct OverviewView {
    /// The test that runs, or the state of the setup.
    pub content: Content,
    /// The four tiles of the last run.
    pub tiles: Vec<StatTile>,
}

/// What stands at the top of the Overview.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// A test runs.
    Running(RunningView),
    /// The state of the setup.
    Hero(HeroView),
}

/// The job card of the test that runs.
#[derive(Debug, Clone, PartialEq)]
pub struct RunningView {
    /// "Extended stability test".
    pub title: String,
    /// The time bar.
    pub bar: TimeBar,
}

/// The state of the setup, and of its last test.
#[derive(Debug, Clone, PartialEq)]
pub struct HeroView {
    /// The icon.
    pub icon: IconName,
    /// Its tone.
    pub tone: crate::ui::state_hero::HeroTone,
    /// "Tested stable", "Not tested yet" or "Crashed".
    pub title: String,
    /// What the last test found, or what the next one covers.
    pub sub: String,
    /// "Show in log" is offered: the last test crashed.
    pub show_in_log: bool,
}

/// The Log tab.
#[derive(Debug, Clone, PartialEq)]
pub struct LogView {
    /// The lines that show.
    pub lines: Vec<LogLine>,
    /// What the log says without lines.
    pub empty: &'static str,
    /// The search.
    pub q: String,
    /// "Warnings only".
    pub only: bool,
    /// The runs to pick from, when there are older ones.
    pub runs: Option<RunPick>,
}

/// The picker of the run the log shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunPick {
    /// The words of each choice, the current run first.
    pub labels: Vec<String>,
    /// The run each choice shows: `None` is the current run, `Some(i)` the older run `i`.
    pub views: Vec<Option<usize>>,
    /// The choice that shows.
    pub chosen: usize,
}

/// One run of the History tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunRow {
    /// "Extended test".
    pub name: String,
    /// When it began.
    pub date: String,
    /// How long it took, empty while it runs.
    pub time: String,
    /// How it ended.
    pub result: String,
    /// The mark in front: ok, a failure, or neither.
    pub mark: Mark,
    /// Unix seconds it began, to sort by.
    pub at: u64,
}

/// The mark in front of a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// It passed.
    Ok,
    /// The game stopped, or it could not run.
    Err,
    /// It was stopped, or it goes on.
    Off,
}

/// The History tab.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryView {
    /// The rows of the page shown, sorted.
    pub rows: Vec<RunRow>,
    /// The sort.
    pub list: ListState,
    /// The page shown, from 0.
    pub page: usize,
    /// How many rows a page holds.
    pub size: usize,
    /// How many runs there are.
    pub total: usize,
}

/// A fresh sort of the history: the newest run first.
pub fn fresh_list() -> ListState {
    ListState {
        s: SORT_DATE.to_owned(),
        d: SortDir::Desc,
        ..ListState::default()
    }
}

/// What the snapshot is built from.
pub struct Inputs<'a> {
    /// The tab shown.
    pub tab: Tab,
    /// The state of the runs and of the log.
    pub state: &'a State,
    /// The chip of the setup; `None` when no mod is on.
    pub chip: Option<Chip>,
    /// Whether Tale of Two Wastelands is in the setup.
    pub ttw: bool,
    /// Why Run cannot be pressed now.
    pub refuse: Option<&'static str>,
    /// Why the last start did not run.
    pub refused: Option<&'static str>,
    /// A test runs and Cancel was not pressed yet.
    pub running: bool,
    /// What the service reckons of the run's time.
    pub estimate: Option<Estimate>,
    /// Now, in Unix milliseconds, for the time spent and left.
    pub now_ms: u64,
    /// The search of the log.
    pub query: &'a str,
    /// "Warnings only".
    pub only: bool,
    /// The sort of the history.
    pub list: &'a ListState,
    /// The page of the history shown and how many rows it holds.
    pub page: usize,
    /// See `page`.
    pub size: usize,
    /// Seconds east of UTC the local zone is.
    pub offset: i32,
}

/// The snapshot of the page.
pub fn snapshot(inp: &Inputs<'_>) -> Snapshot {
    let state = inp.state;
    Snapshot {
        bar: bar(inp),
        refused: inp.refused.map(str::to_owned),
        body: match inp.tab {
            Tab::Overview => Body::Overview(overview(inp)),
            Tab::Log => Body::Log(log(inp)),
            Tab::History => Body::History(history(inp, state)),
        },
    }
}

/// The Run button and its menu: Rapid and Extended, each with its time, and what each one runs.
pub fn run_view(state: &State, ttw: bool, refuse: Option<&str>) -> RunView {
    let mut items = Vec::new();
    let mut picks = Vec::new();
    for suite in Suite::ALL {
        let (icon, note) = match suite {
            Suite::Rapid => (IconName::Bolt, NOTE_RAPID),
            Suite::Extended => (IconName::Shield, NOTE_EXTENDED),
        };
        let mut item = MenuItem::item(suite.choice_label(ttw))
            .icon(icon)
            .dis(refuse.is_some());
        item.sub = Some(note.to_owned());
        items.push(item);
        picks.push(suite);
    }
    RunView {
        dis: refuse.is_some(),
        title: refuse.map_or_else(
            || RUN_TITLE.replace("{suite}", state.suite.label()),
            str::to_owned,
        ),
        items,
        picks,
    }
}

/// The attention dot of the Log tab: red with an error in the log, amber with a warning.
fn log_dot(state: &State) -> Option<(Sev, String)> {
    let (warnings, errors) = (state.warnings(), state.errors());
    if errors > 0 {
        Some((Sev::Err, count(errors, "error")))
    } else if warnings > 0 {
        Some((Sev::Warn, count(warnings, "warning")))
    } else {
        None
    }
}

fn bar(inp: &Inputs<'_>) -> BarView {
    BarView {
        tab: inp.tab,
        runs: runs_of(inp.state).len(),
        log_dot: log_dot(inp.state),
        running: inp.running,
        run: run_view(inp.state, inp.ttw, inp.refuse),
        can_export: !inp.state.lines().is_empty(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The Overview

fn overview(inp: &Inputs<'_>) -> OverviewView {
    let state = inp.state;
    let content = match state.running.filter(|_| inp.running) {
        Some(p) => Content::Running(RunningView {
            title: RUNNING_TITLE.replace("{suite}", state.run_suite().label()),
            bar: running_bar(p, inp.estimate, inp.now_ms),
        }),
        None => Content::Hero(hero(state, inp.chip, inp.ttw)),
    };
    OverviewView {
        content,
        tiles: tiles(state.last.as_ref()),
    }
}

/// The time bar of the test that runs: the place it is at, the time spent and left, and what it counted.
fn running_bar(
    p: raul_ui_model::pages::mods_test::Progress,
    estimate: Option<Estimate>,
    now_ms: u64,
) -> TimeBar {
    let (spent, left) = match estimate.map(|e| e.at(now_ms)) {
        Some((spent, left)) => (Some(spent), left),
        None => (None, None),
    };
    let mut counts = Vec::new();
    if let Some(h) = p.hitches {
        counts.push(TimeCount {
            icon: IconName::Warn,
            count: u64::from(h),
            label: TILE_HITCHES.to_lowercase(),
            tone: Some(Tone::Warn),
        });
    }
    counts.push(TimeCount {
        icon: IconName::Err,
        count: 0,
        label: TILE_CRASHES.to_lowercase(),
        tone: Some(Tone::Err),
    });
    #[allow(clippy::cast_precision_loss)]
    TimeBar {
        label: Some(p.stage_line()),
        pct: Some(f32::from(p.percent())),
        total: Some(100.0),
        left: Some(clock(spent.unwrap_or(0))),
        right: Some(eta_text(left.map(|s| s as f64))),
        counts,
        ..TimeBar::default()
    }
}

/// The state of the setup and of the test before it.
pub fn hero(state: &State, chip: Option<Chip>, ttw: bool) -> HeroView {
    use crate::ui::state_hero::HeroTone;
    let last = state.last.as_ref();
    let crashed = last.is_some_and(|l| !l.passed());
    let (icon, tone, title) = if crashed {
        (IconName::Err, HeroTone::Err, CRASHED.to_owned())
    } else {
        match chip {
            Some(Chip::TestedStable) => (
                IconName::Ok,
                HeroTone::Ok,
                Chip::TestedStable.label().to_owned(),
            ),
            Some(Chip::NotTested) => (
                IconName::Warn,
                HeroTone::Warn,
                Chip::NotTested.label().to_owned(),
            ),
            None => (IconName::Off, HeroTone::Off, HERO_NOTHING.to_owned()),
        }
    };
    let sub = match last {
        Some(l) => format!(
            "{} · {}",
            if l.passed() { PASSED } else { CRASHED },
            l.line()
        ),
        None => state.note(ttw),
    };
    HeroView {
        icon,
        tone,
        title,
        sub,
        show_in_log: crashed,
    }
}

/// The four tiles of the last test: the places it loaded, its hitches, its crashes and its average load.
pub fn tiles(last: Option<&Finished>) -> Vec<StatTile> {
    let tile = |label: &str, value: String, tone: Option<Tone>, icon: IconName| StatTile {
        label: label.to_owned(),
        value,
        tone,
        icon: Some(icon),
    };
    let none = || NO_VALUE.to_owned();
    match last.map(|l| &l.outcome) {
        Some(Outcome::Passed {
            places,
            minutes,
            hitches,
        }) => {
            let average = if *places == 0 {
                none()
            } else {
                format!("{:.1} s", f64::from(*minutes) * 60.0 / f64::from(*places))
            };
            vec![
                tile(
                    TILE_LOADED,
                    format!("{places} / {places}"),
                    Some(Tone::Ok),
                    IconName::Ok,
                ),
                tile(
                    TILE_HITCHES,
                    hitches.to_string(),
                    Some(if *hitches > 0 { Tone::Warn } else { Tone::Ok }),
                    IconName::Warn,
                ),
                tile(TILE_CRASHES, "0".to_owned(), Some(Tone::Ok), IconName::Err),
                tile(TILE_AVERAGE, average, Some(Tone::Muted), IconName::Clock),
            ]
        }
        Some(Outcome::Crashed { .. }) => vec![
            tile(TILE_LOADED, none(), Some(Tone::Muted), IconName::Ok),
            tile(TILE_HITCHES, none(), Some(Tone::Muted), IconName::Warn),
            tile(TILE_CRASHES, "1".to_owned(), Some(Tone::Err), IconName::Err),
            tile(TILE_AVERAGE, none(), Some(Tone::Muted), IconName::Clock),
        ],
        None => vec![
            tile(TILE_LOADED, none(), Some(Tone::Muted), IconName::Ok),
            tile(TILE_HITCHES, none(), Some(Tone::Muted), IconName::Warn),
            tile(TILE_CRASHES, none(), Some(Tone::Muted), IconName::Err),
            tile(TILE_AVERAGE, none(), Some(Tone::Muted), IconName::Clock),
        ],
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The Log

fn level_of(level: Level) -> LogLevel {
    match level {
        Level::Info => LogLevel::Info,
        Level::Warning => LogLevel::Warn,
        Level::Error => LogLevel::Err,
    }
}

/// The lines of the log of the run shown that the search and "Warnings only" leave, as the components' log takes them.
pub fn log_lines(state: &State, query: &str, only: bool) -> Vec<LogLine> {
    let q = query.trim().to_lowercase();
    state
        .lines()
        .iter()
        .filter(|l| {
            (!only || l.level != Level::Info)
                && (q.is_empty()
                    || l.text.to_lowercase().contains(&q)
                    || l.detail.to_lowercase().contains(&q))
        })
        .map(|l| {
            let line = LogLine::new(l.time.clone(), level_of(l.level), l.text.clone());
            if l.detail.is_empty() {
                line
            } else {
                line.detail(l.detail.clone())
            }
        })
        .collect()
}

/// The picker of the run the log shows: the current run first, then the older ones newest first. `None` without older
/// runs, where there is nothing to pick.
pub fn run_pick(state: &State, offset: i32) -> Option<RunPick> {
    if state.runs.is_empty() {
        return None;
    }
    let mut labels = Vec::new();
    let mut views = Vec::new();
    if let Some(run) = &state.run {
        labels.push(format!("{} ({THIS_RUN})", run.label(offset)));
        views.push(None);
    }
    for (i, r) in state.runs.iter().enumerate().rev() {
        labels.push(r.meta.label(offset));
        views.push(Some(i));
    }
    // Two runs that began in the same minute and ended the same way read alike: a number tells them apart.
    for at in 0..labels.len() {
        let same = labels[..at].iter().filter(|l| **l == labels[at]).count();
        if same > 0 {
            labels[at] = format!("{} · {}", labels[at], same + 1);
        }
    }
    let chosen = views.iter().position(|v| *v == state.viewing).unwrap_or(0);
    Some(RunPick {
        labels,
        views,
        chosen,
    })
}

fn log(inp: &Inputs<'_>) -> LogView {
    let state = inp.state;
    LogView {
        lines: log_lines(state, inp.query, inp.only),
        empty: if state.lines().is_empty() {
            LOG_NONE
        } else {
            NOTHING_MATCHES
        },
        q: inp.query.to_owned(),
        only: inp.only,
        runs: run_pick(state, inp.offset),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The History

/// Every run of the profile, the current one last.
fn runs_of(state: &State) -> Vec<&RunMeta> {
    state
        .runs
        .iter()
        .map(|r| &r.meta)
        .chain(state.run.iter())
        .collect()
}

/// The row of a run.
pub fn run_row(run: &RunMeta, offset: i32) -> RunRow {
    use raul_ui_model::pages::mods_test::RunResult;
    let mark = match run.result {
        Some(RunResult::Passed) => Mark::Ok,
        Some(RunResult::Crashed | RunResult::CouldNotRun) => Mark::Err,
        _ => Mark::Off,
    };
    RunRow {
        name: format!("{} {}", run.suite.label(), TEST_WORD),
        date: stamp_at(run.started, offset),
        time: if run.result.is_some() && run.secs > 0 {
            duration_label(run.secs)
        } else {
            String::new()
        },
        result: run.result.map_or(RUNNING_WORD, RunResult::label).to_owned(),
        mark,
        at: run.started,
    }
}

/// The runs sorted by the column of `list`.
pub fn sorted(mut rows: Vec<RunRow>, list: &ListState) -> Vec<RunRow> {
    match list.s.as_str() {
        SORT_TEST => rows.sort_by(|a, b| a.name.cmp(&b.name).then(a.at.cmp(&b.at))),
        _ => rows.sort_by_key(|r| r.at),
    }
    if list.d == SortDir::Desc {
        rows.reverse();
    }
    rows
}

fn history(inp: &Inputs<'_>, state: &State) -> HistoryView {
    let rows: Vec<RunRow> = runs_of(state)
        .into_iter()
        .map(|r| run_row(r, inp.offset))
        .collect();
    let total = rows.len();
    let size = inp.size.max(1);
    let pages = total.div_ceil(size).max(1);
    let page = inp.page.min(pages - 1);
    let rows = sorted(rows, inp.list)
        .into_iter()
        .skip(page * size)
        .take(size)
        .collect();
    HistoryView {
        rows,
        list: inp.list.clone(),
        page,
        size,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::pages::mods_test::{LogLine as ModelLine, RunLog, RunResult};

    fn finished(outcome: Outcome) -> Finished {
        Finished {
            at_secs: 1_732_752_000,
            outcome,
            suite: Suite::Extended,
        }
    }

    fn inputs<'a>(state: &'a State, list: &'a ListState) -> Inputs<'a> {
        Inputs {
            tab: Tab::Overview,
            state,
            chip: Some(Chip::NotTested),
            ttw: false,
            refuse: None,
            refused: None,
            running: false,
            estimate: None,
            now_ms: 0,
            query: "",
            only: false,
            list,
            page: 0,
            size: DEFAULT_SIZE,
            offset: 0,
        }
    }

    fn run(started: u64, result: Option<RunResult>) -> RunMeta {
        RunMeta {
            started,
            secs: if result.is_some() { 125 } else { 0 },
            result,
            ..RunMeta::default()
        }
    }

    #[test]
    fn the_tabs_have_their_ids_and_words_and_are_found_by_id() {
        for tab in Tab::ALL {
            assert_eq!(Tab::of(tab.id()), Some(tab));
            assert_ne!(tab.label(), "");
        }
        assert_eq!(Tab::of("x"), None);
        assert_eq!(Tab::default(), Tab::Overview);
    }

    #[test]
    fn the_menu_of_run_offers_both_tests_with_their_time_and_runs_the_suite_picked() {
        let state = State::default();
        let view = run_view(&state, false, None);
        assert_eq!(view.picks, [Suite::Rapid, Suite::Extended]);
        assert_eq!(view.items.len(), 2);
        assert_eq!(
            view.items[0].label.as_deref(),
            Some("Rapid \u{b7} about 2 min")
        );
        assert!(view.items.iter().all(|i| !i.dis));
        assert!(!view.dis);
        assert_eq!(view.title, "Run the Extended test");
    }

    #[test]
    fn a_run_that_cannot_start_says_why_on_the_button_and_in_the_menu() {
        let view = run_view(&State::default(), false, Some("No mod is on."));
        assert!(view.dis);
        assert_eq!(view.title, "No mod is on.");
        assert!(view.items.iter().all(|i| i.dis));
    }

    #[test]
    fn the_hero_follows_the_chip_and_a_crash_wins_over_it() {
        use crate::ui::state_hero::HeroTone;
        let mut state = State::default();
        let tested = hero(&state, Some(Chip::TestedStable), false);
        assert_eq!(
            (tested.tone, tested.title.as_str()),
            (HeroTone::Ok, "Tested stable")
        );
        let untested = hero(&state, Some(Chip::NotTested), false);
        assert_eq!(untested.tone, HeroTone::Warn);
        assert!(untested.sub.starts_with("Loads 80 places"));
        let nothing = hero(&state, None, false);
        assert_eq!(nothing.tone, HeroTone::Off);
        state.last = Some(finished(Outcome::Crashed {
            place: "Freeside".to_owned(),
            minutes: 11,
        }));
        let crashed = hero(&state, Some(Chip::TestedStable), false);
        assert_eq!(
            (crashed.tone, crashed.title.as_str(), crashed.show_in_log),
            (HeroTone::Err, "Crashed", true)
        );
        assert!(
            crashed.sub.contains("in Freeside after 11 min"),
            "{}",
            crashed.sub
        );
        state.last = Some(finished(Outcome::Passed {
            places: 80,
            minutes: 40,
            hitches: 1,
        }));
        let passed = hero(&state, Some(Chip::TestedStable), false);
        assert!(!passed.show_in_log);
        assert!(
            passed.sub.starts_with("Passed \u{b7} Extended"),
            "{}",
            passed.sub
        );
    }

    #[test]
    fn the_tiles_show_what_the_last_test_found_and_a_dash_for_what_it_did_not() {
        let value = |tiles: &[StatTile], at: usize| tiles[at].value.clone();
        let none = tiles(None);
        assert_eq!(none.len(), 4);
        assert!(none.iter().all(|t| t.value == "\u{2013}"));
        let passed = tiles(Some(&finished(Outcome::Passed {
            places: 80,
            minutes: 40,
            hitches: 2,
        })));
        assert_eq!(value(&passed, 0), "80 / 80");
        assert_eq!(value(&passed, 1), "2");
        assert_eq!(passed[1].tone, Some(Tone::Warn));
        assert_eq!(value(&passed, 2), "0");
        assert_eq!(value(&passed, 3), "30.0 s");
        let clean = tiles(Some(&finished(Outcome::Passed {
            places: 0,
            minutes: 0,
            hitches: 0,
        })));
        assert_eq!(clean[1].tone, Some(Tone::Ok));
        assert_eq!(value(&clean, 3), "\u{2013}", "no places, no average");
        let crashed = tiles(Some(&finished(Outcome::Crashed {
            place: "Freeside".to_owned(),
            minutes: 3,
        })));
        assert_eq!(value(&crashed, 2), "1");
        assert_eq!(crashed[2].tone, Some(Tone::Err));
        assert_eq!(value(&crashed, 0), "\u{2013}");
    }

    #[test]
    fn a_running_test_is_a_job_card_with_its_time_spent_and_left() {
        let mut state = State::default();
        state.start(80);
        state.advance(23, 12, 2);
        let list = fresh_list();
        let mut inp = inputs(&state, &list);
        inp.running = true;
        inp.estimate = Some(Estimate {
            started_ms: 0,
            finish_ms: 600_000,
        });
        inp.now_ms = 125_000;
        let Body::Overview(view) = snapshot(&inp).body else {
            panic!("the overview");
        };
        let Content::Running(run) = view.content else {
            panic!("a run goes on");
        };
        assert_eq!(run.title, "Extended stability test");
        assert_eq!(
            run.bar.label.as_deref(),
            Some("Loading cells \u{b7} 23 of 80")
        );
        assert_eq!(run.bar.left.as_deref(), Some("2:05"));
        assert_eq!(run.bar.right.as_deref(), Some("7m 55s left"));
        assert_eq!(run.bar.counts.len(), 2, "the hitches and the crashes");
        assert_eq!(run.bar.counts[0].count, 2);
        // Without an estimate the bar says it is estimating; a run that has no hitches counted leaves them out.
        let mut state = State::default();
        state.start(80);
        state.advance_place(1, 0);
        let list = fresh_list();
        let mut inp = inputs(&state, &list);
        inp.running = true;
        let Body::Overview(view) = snapshot(&inp).body else {
            panic!("the overview");
        };
        let Content::Running(run) = view.content else {
            panic!("a run goes on");
        };
        assert_eq!(run.bar.right.as_deref(), Some("estimating"));
        assert_eq!(run.bar.counts.len(), 1);
    }

    #[test]
    fn a_run_that_was_cancelled_shows_the_hero_not_the_job_card() {
        let mut state = State::default();
        state.start(80);
        let list = fresh_list();
        let inp = inputs(&state, &list);
        let Body::Overview(view) = snapshot(&inp).body else {
            panic!("the overview");
        };
        assert!(
            matches!(view.content, Content::Hero(_)),
            "Cancel was pressed"
        );
    }

    fn log_state() -> State {
        State {
            log: vec![
                ModelLine::new(Level::Info, "00:00", "Stability test started", "3 mods"),
                ModelLine::new(
                    Level::Warning,
                    "03:12",
                    "Missing texture",
                    "A shrub near Primm.",
                ),
                ModelLine::new(Level::Error, "11:02", "The game stopped in Freeside", ""),
            ],
            ..State::default()
        }
    }

    #[test]
    fn the_log_takes_the_levels_details_search_and_warnings_only() {
        let state = log_state();
        let all = log_lines(&state, "", false);
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].detail.as_deref(), Some("3 mods"));
        assert_eq!(all[2].detail, None, "a line without detail has none");
        assert_eq!(all[1].level, LogLevel::Warn);
        assert_eq!(all[2].level, LogLevel::Err);
        assert_eq!(log_lines(&state, "", true).len(), 2);
        assert_eq!(log_lines(&state, "FREESIDE", false).len(), 1);
        assert_eq!(
            log_lines(&state, " shrub ", false).len(),
            1,
            "the detail is searched"
        );
        assert_eq!(log_lines(&state, "zzzz", false).len(), 0);
    }

    #[test]
    fn the_log_tab_says_what_an_empty_log_and_a_search_without_a_match_are() {
        let list = fresh_list();
        let empty = State::default();
        let mut inp = inputs(&empty, &list);
        inp.tab = Tab::Log;
        let Body::Log(view) = snapshot(&inp).body else {
            panic!("the log");
        };
        assert_eq!(view.empty, LOG_NONE);
        assert!(view.runs.is_none());
        let state = log_state();
        let mut inp = inputs(&state, &list);
        inp.tab = Tab::Log;
        inp.query = "zzzz";
        inp.only = true;
        let Body::Log(view) = snapshot(&inp).body else {
            panic!("the log");
        };
        assert_eq!(view.empty, NOTHING_MATCHES);
        assert_eq!((view.q.as_str(), view.only), ("zzzz", true));
    }

    #[test]
    fn the_log_tab_has_a_dot_for_a_warning_and_a_redder_one_for_an_error() {
        assert_eq!(log_dot(&State::default()), None);
        let mut state = log_state();
        assert_eq!(log_dot(&state), Some((Sev::Err, "1 error".to_owned())));
        state.log.pop();
        assert_eq!(log_dot(&state), Some((Sev::Warn, "1 warning".to_owned())));
    }

    fn two_runs() -> State {
        let mut state = log_state();
        state.runs = vec![
            RunLog {
                meta: run(1_732_700_000, Some(RunResult::Passed)),
                lines: vec![ModelLine::new(Level::Info, "00:00", "Old", "")],
            },
            RunLog {
                meta: run(1_732_700_000, Some(RunResult::Passed)),
                lines: Vec::new(),
            },
        ];
        state.run = Some(run(1_732_752_000, None));
        state
    }

    #[test]
    fn the_picker_lists_this_run_then_the_older_ones_newest_first_with_unique_words() {
        let state = two_runs();
        let pick = run_pick(&state, 0).expect("there are older runs");
        assert_eq!(pick.views, [None, Some(1), Some(0)]);
        assert!(pick.labels[0].ends_with("(this run)"), "{:?}", pick.labels);
        assert_ne!(pick.labels[1], pick.labels[2], "{:?}", pick.labels);
        assert!(pick.labels[2].ends_with("\u{b7} 2"), "{:?}", pick.labels);
        assert_eq!(pick.chosen, 0);
        let mut viewing = state.clone();
        viewing.view(Some(0));
        assert_eq!(run_pick(&viewing, 0).unwrap().chosen, 2);
        assert!(run_pick(&log_state(), 0).is_none());
    }

    #[test]
    fn the_history_lists_every_run_sorted_and_cut_to_a_page() {
        let state = two_runs();
        let list = fresh_list();
        let mut inp = inputs(&state, &list);
        inp.tab = Tab::History;
        let Body::History(view) = snapshot(&inp).body else {
            panic!("the history");
        };
        assert_eq!(view.total, 3);
        assert_eq!(view.rows[0].at, 1_732_752_000, "the newest first");
        assert_eq!(view.rows[0].result, "Running");
        assert_eq!(view.rows[0].time, "");
        assert_eq!(view.rows[0].mark, Mark::Off);
        assert_eq!(view.rows[1].result, "Passed");
        assert_eq!(view.rows[1].time, "2 min");
        assert_eq!(view.rows[1].mark, Mark::Ok);
        assert_eq!(view.rows[1].name, "Extended test");
        // A page past the end is the last page; a page holds `size` rows.
        let mut inp = inputs(&state, &list);
        inp.tab = Tab::History;
        inp.size = 2;
        inp.page = 9;
        let Body::History(view) = snapshot(&inp).body else {
            panic!("the history");
        };
        assert_eq!((view.page, view.rows.len()), (1, 1));
        // The oldest first, and by the name of the test.
        let by_date = ListState {
            s: SORT_DATE.to_owned(),
            d: SortDir::Asc,
            ..ListState::default()
        };
        assert_eq!(sorted(history_rows(&state), &by_date)[0].at, 1_732_700_000);
        let by_test = ListState {
            s: SORT_TEST.to_owned(),
            d: SortDir::Desc,
            ..ListState::default()
        };
        assert_eq!(sorted(history_rows(&state), &by_test).len(), 3);
    }

    fn history_rows(state: &State) -> Vec<RunRow> {
        runs_of(state).into_iter().map(|r| run_row(r, 0)).collect()
    }

    #[test]
    fn a_run_that_stopped_the_game_or_could_not_run_is_marked_red() {
        for result in [RunResult::Crashed, RunResult::CouldNotRun] {
            assert_eq!(run_row(&run(1, Some(result)), 0).mark, Mark::Err);
        }
        for result in [RunResult::Cancelled, RunResult::Interrupted] {
            assert_eq!(run_row(&run(1, Some(result)), 0).mark, Mark::Off);
        }
    }

    #[test]
    fn the_bar_counts_the_runs_and_offers_the_export_only_with_a_log() {
        let list = fresh_list();
        let empty = State::default();
        let view = snapshot(&inputs(&empty, &list)).bar;
        assert_eq!((view.runs, view.can_export), (0, false));
        let state = two_runs();
        let view = snapshot(&inputs(&state, &list)).bar;
        assert_eq!((view.runs, view.can_export), (3, true));
        let mut inp = inputs(&state, &list);
        inp.refused = Some("A job is running.");
        assert_eq!(snapshot(&inp).refused.as_deref(), Some("A job is running."));
    }
}
