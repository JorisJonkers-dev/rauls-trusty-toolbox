// SPDX-License-Identifier: GPL-3.0-only
//! What the Doctor shows, as plain data (`DoctorPage.vue`): built from the page's state once a frame, drawn by
//! `slots.rs`, which answers with [`Act`]s. Nothing here draws, so the order of the checklist, the words of each
//! result and the fix each one offers are tested without a window.

use super::{
    AGO_HOURS, AGO_MINUTES, AGO_NOW, CHECKING, DAMAGED, FIX_BUILD_LOD, FIX_FIND_GAME,
    FIX_FREE_SPACE, FIX_INSTALL_TTW, FIX_OPEN_SYSTEM, FIX_REBUILD_LOD, FIX_REPAIR_ENGINE,
    FIX_RUN_TEST, FIX_SHOW_LOAD_ORDER, FIX_SORT, FOUND, Findings, INSTALLED, ITEM_ENGINE,
    ITEM_GAME, ITEM_GAME_FILES, ITEM_LOAD_ORDER, ITEM_LOD, ITEM_MASTERS, ITEM_MOD_SETUP, ITEM_MODS,
    ITEM_PLUGINS, ITEM_SCRIPT, ITEM_STORAGE, ITEM_TTW, ITEM_UPDATE, NOT_BUILT, NOT_CHECKED,
    NOT_FOUND, NOT_INSTALLED, NOT_TESTED, OUT_OF_DATE, OUT_OF_ORDER, SORTED, STATE_ALL_GOOD,
    STATE_CHECKING, STATE_PROBLEM, STATE_PROBLEMS, STATE_RAN, STATE_WARNING, STATE_WARNINGS,
    UPDATE_AVAILABLE,
};
use crate::ui::status::Kind as StatusKind;
use raul_core::checks::{self, Check, CheckId, Level, SetupState};
use raul_ui_model::pages::PageId;
use std::time::Duration;

/// What the person did in the page this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Run all checks, or Run again.
    Run,
    /// Cancel the run that is going.
    Cancel,
    /// A fix: open the page that fixes the item.
    Fix(PageId),
}

/// Where the page is in its life.
#[derive(Debug, Clone, Copy)]
pub enum Phase<'a> {
    /// Nothing has run yet.
    Fresh,
    /// A run is going: what it found so far (nothing until the job answers) and how many items show a result.
    Running {
        found: Option<&'a Findings>,
        revealed: usize,
    },
    /// A run finished `since` ago.
    Done {
        found: &'a Findings,
        since: Duration,
    },
}

/// What the snapshot is built from.
#[derive(Debug, Clone, Copy)]
pub struct Inputs<'a> {
    /// Where the page is.
    pub phase: Phase<'a>,
    /// The items whose fact nobody has read: they say "Not checked" after a run too.
    pub unknown: &'a [CheckId],
    /// The profile the note names.
    pub profile: &'a str,
}

/// Which action the bar offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Run all checks, the main action.
    Fresh,
    /// Cancel.
    Running,
    /// Run again.
    Ran,
}

/// The page bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarView {
    /// The action it offers.
    pub mode: Mode,
    /// The muted note: "Ran just now · Hardcore".
    pub note: String,
    /// The statuses after the title.
    pub status: Vec<(StatusKind, String)>,
}

/// The fix of an item that is not fine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fix {
    /// The button's words.
    pub label: &'static str,
    /// The page it opens.
    pub page: PageId,
}

/// One item of the checklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckRow {
    /// Its name.
    pub name: &'static str,
    /// The icon of its state.
    pub kind: StatusKind,
    /// Its state in words.
    pub label: String,
    /// What fixes it, when it is not fine.
    pub fix: Option<Fix>,
}

/// The body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// Before the first run: what a run checks.
    Empty {
        /// The names of the checks, joined.
        detail: String,
    },
    /// The checklist.
    Checks {
        /// Why the load order could not be read, after a run.
        note: Option<String>,
        /// The items: problems first after a run.
        rows: Vec<CheckRow>,
    },
}

/// The whole page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: Body,
}

/// The Doctor's items of `setup`: the checks its groups list, in their order.
pub fn listed(setup: &SetupState) -> Vec<Check> {
    checks::doctor_groups(&checks::checks(setup))
        .into_iter()
        .flat_map(|(_, items)| items.into_iter().cloned())
        .collect()
}

/// The name an item shows.
pub fn item_name(id: CheckId) -> &'static str {
    match id {
        CheckId::Game => ITEM_GAME,
        CheckId::GameFiles => ITEM_GAME_FILES,
        CheckId::Storage => ITEM_STORAGE,
        CheckId::Engine => ITEM_ENGINE,
        CheckId::Update => ITEM_UPDATE,
        CheckId::MissingMasters => ITEM_MASTERS,
        CheckId::LoadOrder => ITEM_LOAD_ORDER,
        CheckId::PluginCount => ITEM_PLUGINS,
        CheckId::ScriptExtenders => ITEM_SCRIPT,
        CheckId::Lod => ITEM_LOD,
        CheckId::ModSetup => ITEM_MOD_SETUP,
        CheckId::Ttw => ITEM_TTW,
        CheckId::Mods => ITEM_MODS,
    }
}

/// The icon and words of a check's result, in the words of the demo's Doctor.
pub fn outcome(check: &Check) -> (StatusKind, String) {
    let reason = check.reason.clone();
    match (check.id, check.level) {
        (CheckId::Update, _) if check.count > 0 => (StatusKind::Info, UPDATE_AVAILABLE.to_owned()),
        (CheckId::Game, Level::Ok) => (StatusKind::Ok, FOUND.to_owned()),
        (CheckId::Game, Level::Fail) => (StatusKind::Fail, NOT_FOUND.to_owned()),
        (CheckId::GameFiles, Level::Ok) if reason == checks::GAME_FILES_NEED_GAME => {
            (StatusKind::Off, reason)
        }
        (CheckId::Engine, Level::Fail) => (StatusKind::Fail, DAMAGED.to_owned()),
        (CheckId::LoadOrder, Level::Ok) => (StatusKind::Ok, SORTED.to_owned()),
        (CheckId::LoadOrder, level) => (
            kind_of_level(level),
            OUT_OF_ORDER.replace("{n}", &check.count.to_string()),
        ),
        (CheckId::Lod, Level::Warn) if reason == checks::LOD_NOT_BUILT => {
            (StatusKind::Warn, NOT_BUILT.to_owned())
        }
        (CheckId::Lod, Level::Warn) => (StatusKind::Warn, OUT_OF_DATE.to_owned()),
        (CheckId::ModSetup, Level::Warn) => (StatusKind::Warn, NOT_TESTED.to_owned()),
        (CheckId::Ttw, Level::Warn) => (StatusKind::Warn, NOT_INSTALLED.to_owned()),
        (CheckId::Ttw, Level::Ok) if reason == checks::TTW_ADDED => {
            (StatusKind::Ok, INSTALLED.to_owned())
        }
        (_, level) => (kind_of_level(level), reason),
    }
}

/// The icon of a check's level.
fn kind_of_level(level: Level) -> StatusKind {
    match level {
        Level::Ok => StatusKind::Ok,
        Level::Warn => StatusKind::Warn,
        Level::Fail => StatusKind::Fail,
    }
}

/// The fix a check offers and the page it opens, when the check is not fine. The label is the demo's.
pub fn fix_of(check: &Check) -> Option<Fix> {
    if check.level == Level::Ok && !(check.id == CheckId::Update && check.count > 0) {
        return None;
    }
    let (label, page) = match check.id {
        CheckId::Game => (FIX_FIND_GAME, PageId::Settings),
        CheckId::Storage => (FIX_FREE_SPACE, PageId::Settings),
        CheckId::Engine => (FIX_REPAIR_ENGINE, PageId::Versions),
        CheckId::Update => (FIX_OPEN_SYSTEM, PageId::Versions),
        CheckId::MissingMasters => (FIX_SHOW_LOAD_ORDER, PageId::LoadOrder),
        CheckId::LoadOrder => (FIX_SORT, PageId::LoadOrder),
        CheckId::Lod if check.reason == checks::LOD_NOT_BUILT => (FIX_BUILD_LOD, PageId::Lod),
        CheckId::Lod => (FIX_REBUILD_LOD, PageId::Lod),
        CheckId::ModSetup => (FIX_RUN_TEST, PageId::Stability),
        CheckId::Ttw => (FIX_INSTALL_TTW, PageId::Mods),
        CheckId::GameFiles | CheckId::PluginCount | CheckId::ScriptExtenders | CheckId::Mods => {
            return None;
        }
    };
    Some(Fix { label, page })
}

/// How long ago, in the words of the bar's note.
pub fn ago(since: Duration) -> String {
    let minutes = since.as_secs() / 60;
    match minutes {
        0 => AGO_NOW.to_owned(),
        1..=59 => AGO_MINUTES.replace("{n}", &minutes.to_string()),
        _ => AGO_HOURS.replace("{n}", &(minutes / 60).to_string()),
    }
}

/// How many problems and warnings `list` holds.
pub fn counts(list: &[Check]) -> (usize, usize) {
    let of = |level| list.iter().filter(|c| c.level == level).count();
    (of(Level::Fail), of(Level::Warn))
}

/// The items of `setup` whose fact somebody read: what the bar and the sidebar count.
pub fn known_items(setup: &SetupState, unknown: &[CheckId]) -> Vec<Check> {
    listed(setup)
        .into_iter()
        .filter(|c| !unknown.contains(&c.id))
        .collect()
}

/// The order of a result after a run: problems, warnings, information, good, the rest.
fn rank(kind: StatusKind) -> u8 {
    match kind {
        StatusKind::Fail | StatusKind::Err => 0,
        StatusKind::Warn => 1,
        StatusKind::Info => 2,
        StatusKind::Ok => 3,
        _ => 4,
    }
}

/// "1 problem" or "3 problems".
fn problems(n: usize) -> String {
    if n == 1 {
        STATE_PROBLEM.to_owned()
    } else {
        STATE_PROBLEMS.replace("{n}", &n.to_string())
    }
}

/// "1 warning" or "3 warnings".
fn warnings(n: usize) -> String {
    if n == 1 {
        STATE_WARNING.to_owned()
    } else {
        STATE_WARNINGS.replace("{n}", &n.to_string())
    }
}

/// The bar of a run in each phase.
fn bar(inputs: &Inputs<'_>) -> BarView {
    match inputs.phase {
        Phase::Fresh => BarView {
            mode: Mode::Fresh,
            note: String::new(),
            status: Vec::new(),
        },
        Phase::Running { found, revealed } => {
            let total = found.map_or_else(
                || listed(&SetupState::default()).len(),
                |f| listed(&f.setup).len(),
            );
            let label = STATE_CHECKING
                .replace("{n}", &(revealed + 1).min(total).to_string())
                .replace("{total}", &total.to_string());
            BarView {
                mode: Mode::Running,
                note: String::new(),
                status: vec![(StatusKind::Run, label)],
            }
        }
        Phase::Done { found, since } => {
            let (fails, warns) = counts(&known_items(&found.setup, inputs.unknown));
            let mut status = Vec::new();
            if fails > 0 {
                status.push((StatusKind::Fail, problems(fails)));
            }
            if warns > 0 {
                status.push((StatusKind::Warn, warnings(warns)));
            }
            if status.is_empty() {
                // With items nobody read, "All good" would speak for them.
                status.push(if inputs.unknown.is_empty() {
                    (StatusKind::Ok, STATE_ALL_GOOD.to_owned())
                } else {
                    (StatusKind::Off, NOT_CHECKED.to_owned())
                });
            }
            BarView {
                mode: Mode::Ran,
                note: format!(
                    "{} · {}",
                    STATE_RAN.replace("{ago}", &ago(since)),
                    inputs.profile
                ),
                status,
            }
        }
    }
}

/// A row that has no result yet or whose fact nobody read.
fn pending(check: &Check, kind: StatusKind, label: &str) -> CheckRow {
    CheckRow {
        name: item_name(check.id),
        kind,
        label: label.to_owned(),
        fix: None,
    }
}

/// The checklist of `found` while a run reveals `revealed` of its items.
fn running_rows(found: &Findings, revealed: usize, unknown: &[CheckId]) -> Vec<CheckRow> {
    listed(&found.setup)
        .iter()
        .enumerate()
        .map(|(at, check)| {
            if at < revealed && !unknown.contains(&check.id) {
                result_row(check)
            } else if at == revealed {
                pending(check, StatusKind::Run, CHECKING)
            } else {
                pending(check, StatusKind::Wait, NOT_CHECKED)
            }
        })
        .collect()
}

/// The row of a check that has its result.
fn result_row(check: &Check) -> CheckRow {
    let (kind, label) = outcome(check);
    CheckRow {
        name: item_name(check.id),
        kind,
        label,
        fix: fix_of(check),
    }
}

/// The checklist of a finished run: problems first, the order of the checks within a kind.
fn done_rows(found: &Findings, unknown: &[CheckId]) -> Vec<CheckRow> {
    let mut rows: Vec<CheckRow> = listed(&found.setup)
        .iter()
        .map(|check| {
            if unknown.contains(&check.id) {
                // The run is over but this fact was never read: a result would be a guess.
                pending(check, StatusKind::Wait, NOT_CHECKED)
            } else {
                result_row(check)
            }
        })
        .collect();
    rows.sort_by_key(|row| rank(row.kind));
    rows
}

/// The page as the person sees it now.
pub fn snapshot(inputs: &Inputs<'_>) -> Snapshot {
    let body = match inputs.phase {
        Phase::Fresh => Body::Empty {
            detail: listed(&SetupState::default())
                .iter()
                .map(|c| item_name(c.id))
                .collect::<Vec<_>>()
                .join(" · "),
        },
        Phase::Running { found, revealed } => Body::Checks {
            note: None,
            rows: running_rows(
                &found.cloned().unwrap_or_else(|| Findings {
                    setup: SetupState::default(),
                    note: None,
                }),
                revealed,
                inputs.unknown,
            ),
        },
        Phase::Done { found, .. } => Body::Checks {
            note: found.note.clone(),
            rows: done_rows(found, inputs.unknown),
        },
    };
    Snapshot {
        bar: bar(inputs),
        body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_core::checks::Area;

    fn item(id: CheckId, level: Level, count: usize, reason: &str) -> Check {
        Check {
            id,
            area: Area::Doctor,
            level,
            count,
            reason: reason.into(),
        }
    }

    fn healthy() -> Findings {
        Findings {
            setup: SetupState::default(),
            note: None,
        }
    }

    fn problems_found() -> Findings {
        Findings {
            setup: SetupState {
                storage_free_bytes: Some(11 * 1024 * 1024 * 1024),
                out_of_order: 3,
                update_available: true,
                ..SetupState::default()
            },
            note: Some("could not read".into()),
        }
    }

    fn done<'a>(found: &'a Findings, unknown: &'a [CheckId]) -> Snapshot {
        snapshot(&Inputs {
            phase: Phase::Done {
                found,
                since: Duration::ZERO,
            },
            unknown,
            profile: "Hardcore",
        })
    }

    fn rows(snap: &Snapshot) -> &[CheckRow] {
        match &snap.body {
            Body::Checks { rows, .. } => rows,
            Body::Empty { .. } => panic!("the page is empty"),
        }
    }

    #[test]
    fn before_the_first_run_the_page_says_what_a_run_checks() {
        let snap = snapshot(&Inputs {
            phase: Phase::Fresh,
            unknown: &[],
            profile: "Hardcore",
        });
        assert_eq!(snap.bar.mode, Mode::Fresh);
        assert_eq!(snap.bar.status, []);
        assert_eq!(snap.bar.note, "");
        let Body::Empty { detail } = snap.body else {
            panic!("an empty body")
        };
        assert!(detail.starts_with(ITEM_GAME));
        assert_eq!(
            detail.split(" · ").count(),
            listed(&SetupState::default()).len()
        );
    }

    #[test]
    fn a_run_reveals_items_one_by_one_in_their_own_order() {
        let found = healthy();
        let snap = snapshot(&Inputs {
            phase: Phase::Running {
                found: Some(&found),
                revealed: 2,
            },
            unknown: &[],
            profile: "",
        });
        assert_eq!(snap.bar.mode, Mode::Running);
        assert_eq!(
            snap.bar.status,
            [(StatusKind::Run, "Checking 3 of 12".to_owned())]
        );
        let rows = rows(&snap);
        assert_eq!(rows.len(), 12);
        assert_ne!(rows[0].kind, StatusKind::Wait);
        assert_eq!(rows[2].kind, StatusKind::Run);
        assert_eq!(rows[2].label, CHECKING);
        assert!(
            rows[3..]
                .iter()
                .all(|r| r.kind == StatusKind::Wait && r.label == NOT_CHECKED)
        );
        assert!(
            rows.iter()
                .all(|r| r.fix.is_none() || r.kind != StatusKind::Wait)
        );
    }

    #[test]
    fn a_run_before_the_job_answers_counts_the_default_list() {
        let snap = snapshot(&Inputs {
            phase: Phase::Running {
                found: None,
                revealed: 99,
            },
            unknown: &[],
            profile: "",
        });
        assert_eq!(snap.bar.status[0].1, "Checking 12 of 12");
        assert!(rows(&snap).iter().all(|r| r.kind != StatusKind::Run));
    }

    #[test]
    fn a_finished_run_lists_problems_first_and_counts_them_in_the_bar() {
        let found = problems_found();
        let snap = done(&found, &[]);
        assert_eq!(snap.bar.mode, Mode::Ran);
        assert_eq!(snap.bar.note, "Ran just now · Hardcore");
        assert_eq!(
            snap.bar.status,
            [(StatusKind::Warn, "2 warnings".to_owned())]
        );
        let kinds: Vec<u8> = rows(&snap).iter().map(|r| rank(r.kind)).collect();
        assert!(kinds.windows(2).all(|w| w[0] <= w[1]), "{kinds:?}");
        assert_eq!(rows(&snap)[0].kind, StatusKind::Warn);
        assert!(rows(&snap).iter().any(|r| r.fix
            == Some(Fix {
                label: FIX_SORT,
                page: PageId::LoadOrder
            })));
        let Body::Checks { note, .. } = &snap.body else {
            panic!("a checklist")
        };
        assert_eq!(note.as_deref(), Some("could not read"));
    }

    #[test]
    fn a_healthy_run_says_all_good_and_a_run_with_unread_items_does_not() {
        let found = healthy();
        assert_eq!(
            done(&found, &[]).bar.status,
            [(StatusKind::Ok, STATE_ALL_GOOD.to_owned())]
        );
        let unknown = [CheckId::Lod];
        let snap = done(&found, &unknown);
        assert_eq!(snap.bar.status, [(StatusKind::Off, NOT_CHECKED.to_owned())]);
        let last = rows(&snap).last().unwrap();
        assert_eq!((last.name, last.kind), (ITEM_LOD, StatusKind::Wait));
        assert!(last.fix.is_none());
    }

    #[test]
    fn one_problem_and_one_warning_are_said_in_the_singular() {
        assert_eq!(problems(1), "1 problem");
        assert_eq!(problems(4), "4 problems");
        assert_eq!(warnings(1), "1 warning");
        assert_eq!(warnings(2), "2 warnings");
    }

    #[test]
    fn each_result_reads_in_the_demos_words() {
        let word = |c: Check| outcome(&c);
        assert_eq!(
            word(item(CheckId::Game, Level::Ok, 0, "Found")),
            (StatusKind::Ok, FOUND.into())
        );
        assert_eq!(
            word(item(CheckId::Game, Level::Fail, 1, "x")),
            (StatusKind::Fail, NOT_FOUND.into())
        );
        assert_eq!(
            word(item(
                CheckId::GameFiles,
                Level::Ok,
                0,
                checks::GAME_FILES_NEED_GAME
            )),
            (StatusKind::Off, checks::GAME_FILES_NEED_GAME.into())
        );
        assert_eq!(
            word(item(
                CheckId::GameFiles,
                Level::Fail,
                1,
                "2 game files changed"
            )),
            (StatusKind::Fail, "2 game files changed".into())
        );
        assert_eq!(
            word(item(
                CheckId::Engine,
                Level::Fail,
                1,
                "3 engine files changed"
            )),
            (StatusKind::Fail, DAMAGED.into())
        );
        assert_eq!(
            word(item(CheckId::Engine, Level::Ok, 0, "0.24.0 · OK")),
            (StatusKind::Ok, "0.24.0 · OK".into())
        );
        assert_eq!(
            word(item(CheckId::LoadOrder, Level::Ok, 0, "OK")),
            (StatusKind::Ok, SORTED.into())
        );
        assert_eq!(
            word(item(CheckId::LoadOrder, Level::Warn, 4, "Not sorted")),
            (StatusKind::Warn, "4 out of order".into())
        );
        assert_eq!(
            word(item(CheckId::Lod, Level::Warn, 1, checks::LOD_NOT_BUILT)),
            (StatusKind::Warn, NOT_BUILT.into())
        );
        assert_eq!(
            word(item(CheckId::Lod, Level::Warn, 1, "Quality changed")),
            (StatusKind::Warn, OUT_OF_DATE.into())
        );
        assert_eq!(
            word(item(CheckId::Lod, Level::Ok, 0, "Up to date")),
            (StatusKind::Ok, "Up to date".into())
        );
        assert_eq!(
            word(item(CheckId::ModSetup, Level::Warn, 1, "x")),
            (StatusKind::Warn, NOT_TESTED.into())
        );
        assert_eq!(
            word(item(CheckId::Ttw, Level::Warn, 1, "This profile uses TTW")),
            (StatusKind::Warn, NOT_INSTALLED.into())
        );
        assert_eq!(
            word(item(CheckId::Ttw, Level::Ok, 0, checks::TTW_ADDED)),
            (StatusKind::Ok, INSTALLED.into())
        );
        assert_eq!(
            word(item(CheckId::Ttw, Level::Ok, 0, "Not used")),
            (StatusKind::Ok, "Not used".into())
        );
        assert_eq!(
            word(item(CheckId::Update, Level::Ok, 1, "Update available")),
            (StatusKind::Info, UPDATE_AVAILABLE.into())
        );
        assert_eq!(
            word(item(CheckId::Storage, Level::Warn, 1, "11 GB free")),
            (StatusKind::Warn, "11 GB free".into())
        );
        assert_eq!(
            word(item(CheckId::ScriptExtenders, Level::Fail, 1, "Not found")),
            (StatusKind::Fail, "Not found".into())
        );
    }

    #[test]
    fn each_fix_opens_the_page_the_demo_names() {
        let fix = |c: Check| fix_of(&c).map(|f| (f.label, f.page));
        let warn = |id, reason: &str| item(id, Level::Warn, 1, reason);
        assert_eq!(
            fix(item(CheckId::Game, Level::Fail, 1, "")),
            Some((FIX_FIND_GAME, PageId::Settings))
        );
        assert_eq!(
            fix(warn(CheckId::Storage, "11 GB free")),
            Some((FIX_FREE_SPACE, PageId::Settings))
        );
        assert_eq!(
            fix(item(CheckId::Engine, Level::Fail, 1, "")),
            Some((FIX_REPAIR_ENGINE, PageId::Versions))
        );
        assert_eq!(
            fix(item(CheckId::Update, Level::Ok, 1, "")),
            Some((FIX_OPEN_SYSTEM, PageId::Versions))
        );
        assert_eq!(
            fix(item(CheckId::MissingMasters, Level::Fail, 1, "")),
            Some((FIX_SHOW_LOAD_ORDER, PageId::LoadOrder))
        );
        assert_eq!(
            fix(warn(CheckId::LoadOrder, "")),
            Some((FIX_SORT, PageId::LoadOrder))
        );
        assert_eq!(
            fix(warn(CheckId::Lod, checks::LOD_NOT_BUILT)),
            Some((FIX_BUILD_LOD, PageId::Lod))
        );
        assert_eq!(
            fix(warn(CheckId::Lod, "Quality changed")),
            Some((FIX_REBUILD_LOD, PageId::Lod))
        );
        assert_eq!(
            fix(warn(CheckId::ModSetup, "")),
            Some((FIX_RUN_TEST, PageId::Stability))
        );
        assert_eq!(
            fix(warn(CheckId::Ttw, "")),
            Some((FIX_INSTALL_TTW, PageId::Mods))
        );
        assert_eq!(fix(warn(CheckId::PluginCount, "")), None);
        assert_eq!(fix(item(CheckId::GameFiles, Level::Fail, 1, "")), None);
        assert_eq!(
            fix(item(CheckId::ScriptExtenders, Level::Fail, 1, "")),
            None
        );
        assert_eq!(fix(item(CheckId::Storage, Level::Ok, 0, "OK")), None);
        assert_eq!(fix(warn(CheckId::Mods, "")), None);
    }

    #[test]
    fn ago_counts_minutes_and_hours() {
        assert_eq!(ago(Duration::from_secs(5)), AGO_NOW);
        assert_eq!(ago(Duration::from_mins(5)), "5 min ago");
        assert_eq!(ago(Duration::from_hours(3)), "3 h ago");
    }

    #[test]
    fn the_unranked_kinds_come_last() {
        assert_eq!(rank(StatusKind::Err), 0);
        assert_eq!(rank(StatusKind::Lock), 4);
    }
}
