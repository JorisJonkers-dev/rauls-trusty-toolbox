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
