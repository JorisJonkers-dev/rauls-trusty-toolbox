// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Stability page from its [`Snapshot`] with the `ui` components (`StabPage.vue`) and answers with [`Act`]s.
//! It holds no state: a component that edits a value in place gets a copy of it, and what the copy became is reported
//! as an act.

use super::view::{
    Act, BarView, Body, Content, HeroView, HistoryView, LogView, Mark, OverviewView, RunRow,
    RunningView, SORT_DATE, SORT_TEST, Snapshot, Tab,
};
use crate::pages::mods_test::{
    CANCEL_RUN, CANNOT_START, COL_DATE, COL_RESULT, COL_TEST, COL_TIME, EXPORT_LOG, FULL_LOG,
    LOG_RUN, MENU_TITLE, MORE_ACTIONS, NO_RUNS, RUN_STABILITY, SHOW_IN_LOG,
};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::columns::{Column, Columns, Key};
use crate::ui::empty::Empty;
use crate::ui::grid::{Part, RowParts, Track};
use crate::ui::job_card::JobCard;
use crate::ui::log::Log;
use crate::ui::more::More;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::pager::Pager;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::run_split::RunSplit;
use crate::ui::select::Select;
use crate::ui::stat_tiles::StatTiles;
use crate::ui::state_hero::StateHero;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tabs::Tab as TabItem;
use crate::ui::text::Text;
use crate::ui::types::{IconName, MenuItem};
use eframe::egui;

/// What the person did in the page this frame: the slots of a component all push here, so it is shared, not borrowed.
#[derive(Debug, Default)]
pub struct Acts(std::cell::RefCell<Vec<Act>>);

impl Acts {
    /// Records one act.
    pub fn push(&self, act: Act) {
        self.0.borrow_mut().push(act);
    }

    /// Every act recorded, in order.
    pub fn take(&self) -> Vec<Act> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

/// The width of the page under which the history leaves out its Time column.
pub const NARROW_LIST: f32 = 560.0;

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, tabs, and Run (or Cancel while a test runs) with the other actions in the menu.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    let tabs: Vec<TabItem> = Tab::ALL
        .iter()
        .map(|t| {
            let item = TabItem::new(t.id(), t.label());
            match (t, &bar.log_dot) {
                (Tab::Log, Some((sev, why))) => item.dot(*sev, why.clone()),
                (Tab::History, _) => item.n(bar.runs as u64),
                _ => item,
            }
        })
        .collect();
    let mut cur = Some(bar.tab.id().to_owned());
    let mut run = false;
    let mut cancel = false;
    let mut picked = None;
    let mut export = false;
    PageBar::new(crate::catalogue::PAGE_STABILITY)
        .icon(IconName::Shield)
        .tabs(&tabs, &mut cur)
        .actions(|ui| {
            if bar.running {
                cancel = Button::new()
                    .kind(ButtonKind::Ghost)
                    .icon(IconName::Stop)
                    .label(CANCEL_RUN)
                    .show(ui)
                    .clicked();
                return;
            }
            let out = RunSplit::new(&bar.run.items)
                .label(RUN_STABILITY)
                .icon(IconName::Play)
                .title(bar.run.title.clone())
                .menu_title(MENU_TITLE)
                .dis(bar.run.dis)
                .show(ui);
            run = out.run;
            picked = out.pick;
            let items = [MenuItem::item(EXPORT_LOG)
                .icon(IconName::Dl)
                .dis(!bar.can_export)];
            export = More::new(&items, MORE_ACTIONS).show(ui).pick.is_some();
        })
        .show(ui);
    if run {
        acts.push(Act::Run(None));
    }
    if cancel {
        acts.push(Act::Cancel);
    }
    if let Some(suite) = picked.and_then(|at| bar.run.picks.get(at)).copied() {
        acts.push(Act::Run(Some(suite)));
    }
    if export {
        acts.push(Act::Export);
    }
    if let Some(tab) = cur.as_deref().and_then(Tab::of)
        && tab != bar.tab
    {
        acts.push(Act::Tab(tab));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page: the tab shown.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    // Every part that comes and goes is a scope of its own: egui numbers the widgets of a `Ui` as they are added, so a
    // part that leaves would renumber every part after it.
    ui.push_id("stability-refused", |ui| {
        if let Some(why) = &snap.refused {
            Notice::new(NoticeKind::Warn, CANNOT_START)
                .inline(true)
                .details_with(|ui| {
                    Text::new().text(why.clone()).show(ui);
                })
                .show(ui);
        }
    });
    match &snap.body {
        Body::Overview(view) => overview(ui, view, acts),
        Body::Log(view) => log(ui, view, acts),
        Body::History(view) => history(ui, view, acts),
    }
}

fn overview(ui: &mut egui::Ui, view: &OverviewView, acts: &Acts) {
    match &view.content {
        Content::Running(run) => running(ui, run),
        Content::Hero(hero) => hero_card(ui, hero, acts),
    }
    StatTiles::new(&view.tiles).show(ui);
}

fn running(ui: &mut egui::Ui, run: &RunningView) {
    JobCard::new(run.title.clone(), run.bar.clone())
        .kind(IconName::Shield)
        .show(ui);
}

fn hero_card(ui: &mut egui::Ui, hero: &HeroView, acts: &Acts) {
    let mut show = false;
    let mut out = StateHero::new(hero.icon, hero.tone, hero.title.clone()).sub(hero.sub.clone());
    if hero.show_in_log {
        out = out.action(|ui| {
            show = Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(SHOW_IN_LOG)
                .show(ui)
                .clicked();
        });
    }
    out.show(ui);
    if show {
        acts.push(Act::ShowCrash);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The log

fn log(ui: &mut egui::Ui, view: &LogView, acts: &Acts) {
    if let Some(pick) = &view.runs {
        let mut chosen = pick.labels[pick.chosen].clone();
        ui.horizontal(|ui| {
            Select::new(&mut chosen, pick.labels.clone(), LOG_RUN).show(ui);
        });
        if chosen != pick.labels[pick.chosen]
            && let Some(at) = pick.labels.iter().position(|l| *l == chosen)
        {
            acts.push(Act::ViewRun(pick.views[at]));
        }
    }
    let mut q = view.q.clone();
    let mut only = view.only;
    Log::new(&view.lines, FULL_LOG)
        .search(&mut q, &mut only)
        .tall(true)
        .empty(view.empty)
        .show(ui);
    if q != view.q {
        acts.push(Act::Search(q));
    }
    if only != view.only {
        acts.push(Act::Only(only));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The history

/// The grid of the history: a mark, the test with its time under it when narrow, the date, the time and the result.
pub fn run_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts {
            lead: Some(Track::Px(24.0)),
            meta: vec![Track::Px(96.0), Track::Px(76.0)],
            ..RowParts::default()
        }
    } else {
        RowParts {
            lead: Some(Track::Px(24.0)),
            meta: vec![Track::Px(110.0), Track::Px(80.0), Track::Px(110.0)],
            ..RowParts::default()
        }
    }
}

fn history(ui: &mut egui::Ui, view: &HistoryView, acts: &Acts) {
    if view.total == 0 {
        Empty::new(NO_RUNS).show(ui);
        return;
    }
    let narrow = ui.available_width() < NARROW_LIST;
    let parts = run_parts(narrow);
    let mut cols = vec![
        (Key::Part(Part::Name), Column::new(COL_TEST).sort(SORT_TEST)),
        (Key::Meta(0), Column::new(COL_DATE).sort(SORT_DATE)),
    ];
    if narrow {
        cols.push((Key::Meta(1), Column::new(COL_RESULT)));
    } else {
        cols.push((Key::Meta(1), Column::new(COL_TIME)));
        cols.push((Key::Meta(2), Column::new(COL_RESULT)));
    }
    let mut list = view.list.clone();
    Columns::new(&cols, &mut list).parts(parts.clone()).show(ui);
    if list != view.list {
        acts.push(Act::Sort(list));
    }
    Rows::new().show(ui, |ui| {
        let end = view.rows.len().saturating_sub(1);
        for (at, row) in view.rows.iter().enumerate() {
            run_row(ui, row, &parts, narrow, at == end);
        }
    });
    let (mut page, mut size) = (view.page, view.size);
    Pager::new(&mut page, &mut size, view.total).show(ui);
    if (page, size) != (view.page, view.size) {
        acts.push(Act::Page(page, size));
    }
}

fn run_row(ui: &mut egui::Ui, row: &RunRow, parts: &RowParts, narrow: bool, last: bool) {
    let kind = match row.mark {
        Mark::Ok => StatusKind::Ok,
        Mark::Err => StatusKind::Err,
        Mark::Off => StatusKind::Off,
    };
    let meta = if narrow {
        vec![row.date.clone(), row.result.clone()]
    } else {
        vec![row.date.clone(), row.time.clone(), row.result.clone()]
    };
    let mut item = Row::new()
        .parts(parts.clone())
        .name(row.name.clone())
        .meta(meta)
        .last(last)
        .lead_slot(|ui| {
            Status::new().kind(kind).show(ui);
        });
    if narrow && !row.time.is_empty() {
        item = item.sub(row.time.clone());
    }
    item.show(ui);
}

#[cfg(test)]
mod tests {
    use super::super::view::{Inputs, fresh_list, snapshot};
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_ui_model::pages::mods_test::{
        Chip, Finished, Level, LogLine, Outcome, RunLog, RunMeta, RunResult, State, Suite,
    };

    fn inputs<'a>(state: &'a State, list: &'a crate::ui::types::ListState) -> Inputs<'a> {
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
            size: 2,
            offset: 0,
        }
    }

    fn state() -> State {
        State {
            log: vec![
                LogLine::new(Level::Info, "00:00", "Stability test started", ""),
                LogLine::new(Level::Warning, "03:12", "Missing texture", "A shrub."),
            ],
            runs: vec![
                RunLog {
                    meta: RunMeta {
                        started: 1_732_700_000,
                        secs: 125,
                        result: Some(RunResult::Passed),
                        ..RunMeta::default()
                    },
                    lines: Vec::new(),
                },
                RunLog {
                    meta: RunMeta {
                        started: 1_732_710_000,
                        secs: 60,
                        result: Some(RunResult::Crashed),
                        ..RunMeta::default()
                    },
                    lines: Vec::new(),
                },
            ],
            run: Some(RunMeta {
                started: 1_732_752_000,
                ..RunMeta::default()
            }),
            ..State::default()
        }
    }

    /// The page with `tweak` applied to its inputs, drawn bar over body; what the person did is read back.
    fn page(
        tab: Tab,
        state: State,
        tweak: impl Fn(&mut Inputs<'_>) + 'static,
    ) -> egui_kittest::Harness<'static, Vec<Act>> {
        let list = fresh_list();
        let mut h = testing::harness_state(Vec::new(), move |ui, seen: &mut Vec<Act>| {
            let mut inp = inputs(&state, &list);
            inp.tab = tab;
            tweak(&mut inp);
            let snap = snapshot(&inp);
            let acts = Acts::default();
            bar(ui, &snap.bar, &acts);
            body(ui, &snap, &acts);
            seen.extend(acts.take());
        });
        h.run_steps(3);
        h
    }

    #[test]
    fn run_asks_for_the_test_the_page_holds_and_a_pick_of_the_menu_for_its_own() {
        let mut h = page(Tab::Overview, State::default(), |_| {});
        h.get_by_label(super::RUN_STABILITY).click();
        h.run_steps(2);
        assert_eq!(h.state(), &[Act::Run(None)]);
        h.get_by_label(super::MENU_TITLE).click();
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::MenuItem, "Rapid \u{b7} about 2 min")
            .click();
        h.run_steps(3);
        assert_eq!(h.state()[1], Act::Run(Some(Suite::Rapid)));
    }

    #[test]
    fn run_that_cannot_be_pressed_asks_for_nothing() {
        let mut h = page(Tab::Overview, State::default(), |i| {
            i.refuse = Some("No mod is on.");
        });
        assert!(
            h.get_by_label(super::RUN_STABILITY)
                .accesskit_node()
                .is_disabled()
        );
        h.get_by_label(super::RUN_STABILITY).click();
        h.run_steps(2);
        assert_eq!(h.state(), &Vec::<Act>::new());
    }

    #[test]
    fn a_test_that_runs_shows_cancel_for_run_and_cancel_asks_to_stop() {
        let mut h = page(Tab::Overview, State::default(), |i| i.running = true);
        assert!(h.query_by_label(super::RUN_STABILITY).is_none());
        h.get_by_label(CANCEL_RUN).click();
        h.run_steps(2);
        assert_eq!(h.state(), &[Act::Cancel]);
    }

    #[test]
    fn export_log_is_in_the_menu_and_only_with_a_log_to_export() {
        let mut h = page(Tab::Log, state(), |_| {});
        h.get_by_label(MORE_ACTIONS).click();
        h.run_steps(3);
        h.get_by_label(EXPORT_LOG).click();
        h.run_steps(3);
        assert_eq!(h.state(), &[Act::Export]);
        let mut h = page(Tab::Log, State::default(), |_| {});
        h.get_by_label(MORE_ACTIONS).click();
        h.run_steps(3);
        assert!(h.get_by_label(EXPORT_LOG).accesskit_node().is_disabled());
    }

    #[test]
    fn a_tab_is_picked_and_the_log_tab_carries_its_dot_and_history_its_count() {
        let mut h = page(Tab::Overview, state(), |_| {});
        assert!(h.query_by_label("1 warning").is_some(), "the log's dot");
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "History")
            .click();
        h.run_steps(3);
        assert_eq!(h.state(), &[Act::Tab(Tab::History)]);
    }

    #[test]
    fn a_start_that_was_refused_says_why_over_the_body() {
        let h = page(Tab::Overview, State::default(), |i| {
            i.refused = Some("A job is running.");
        });
        assert!(h.query_by_label(CANNOT_START).is_some());
        assert!(h.query_by_label("A job is running.").is_some());
    }

    #[test]
    fn a_crash_offers_show_in_log() {
        let crashed = State {
            last: Some(Finished {
                at_secs: 1_732_752_000,
                outcome: Outcome::Crashed {
                    place: "Freeside".to_owned(),
                    minutes: 3,
                },
                suite: Suite::Extended,
            }),
            ..State::default()
        };
        let mut h = page(Tab::Overview, crashed, |_| {});
        h.get_by_label(SHOW_IN_LOG).click();
        h.run_steps(2);
        assert_eq!(h.state(), &[Act::ShowCrash]);
        let h = page(Tab::Overview, State::default(), |_| {});
        assert!(h.query_by_label(SHOW_IN_LOG).is_none());
    }

    #[test]
    fn a_running_test_is_a_job_card_and_four_tiles_stand_under_it() {
        let mut running = State::default();
        running.start(80);
        let h = page(Tab::Overview, running, |i| i.running = true);
        assert!(h.query_by_label("Extended stability test").is_some());
        assert!(h.query_by_label("Locations loaded").is_some());
    }

    #[test]
    fn the_log_reports_a_search_and_warnings_only_and_a_run_picked() {
        let mut h = page(Tab::Log, state(), |_| {});
        assert!(h.query_by_label(FULL_LOG).is_some());
        h.get_by_label("Search the log").focus();
        h.run_steps(2);
        h.get_by_label("Search the log").type_text("shrub");
        h.run_steps(3);
        assert!(h.state().contains(&Act::Search("shrub".to_owned())));
        h.get_by_role_and_label(egui::accesskit::Role::Switch, "Warnings only")
            .click();
        h.run_steps(3);
        assert!(h.state().contains(&Act::Only(true)));
        h.get_by_label(LOG_RUN).click();
        h.run_steps(3);
        h.get_by_label_contains("Crashed").click();
        h.run_steps(3);
        assert!(
            h.state().iter().any(|a| matches!(a, Act::ViewRun(Some(1)))),
            "{:?}",
            h.state()
        );
    }

    #[test]
    fn the_history_lists_the_runs_and_reports_a_sort_and_a_page() {
        let mut h = page(Tab::History, state(), |_| {});
        assert_eq!(
            h.query_all_by_label("Extended test").count(),
            2,
            "a page holds two rows, the newest first"
        );
        assert!(h.query_by_label("Running").is_some());
        h.get_by_role_and_label(egui::accesskit::Role::Button, COL_DATE)
            .click();
        h.run_steps(3);
        assert!(h.state().iter().any(|a| matches!(a, Act::Sort(_))));
    }

    #[test]
    fn the_history_reports_the_page_the_pager_goes_to() {
        let mut long = state();
        for at in 0..12 {
            long.runs.push(RunLog {
                meta: RunMeta {
                    started: 1_732_000_000 + at,
                    result: Some(RunResult::Passed),
                    ..RunMeta::default()
                },
                lines: Vec::new(),
            });
        }
        let mut h = page(Tab::History, long, |i| i.size = 10);
        h.get_by_label("Next").click();
        h.run_steps(3);
        assert!(h.state().contains(&Act::Page(1, 10)), "{:?}", h.state());
    }

    #[test]
    fn a_history_with_no_runs_says_so_and_a_narrow_one_keeps_the_columns_it_has_room_for() {
        let h = page(Tab::History, State::default(), |_| {});
        assert!(h.query_by_label(NO_RUNS).is_some());
        assert_eq!(run_parts(false).meta.len(), 3);
        assert_eq!(run_parts(true).meta.len(), 2);
        let h = page(Tab::History, state(), |_| {});
        assert!(h.query_all_by_label("Crashed").count() >= 1);
    }

    #[test]
    fn the_acts_are_taken_once() {
        let acts = Acts::default();
        acts.push(Act::Cancel);
        assert_eq!(acts.take(), [Act::Cancel]);
        assert_eq!(acts.take(), Vec::<Act>::new());
    }
}
