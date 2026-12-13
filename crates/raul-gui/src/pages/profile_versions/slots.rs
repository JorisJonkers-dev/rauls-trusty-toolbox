// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Versions page from its [`Snapshot`] with the `ui` components (`VersionsPage.vue`) and answers with
//! [`Act`]s. It holds no state: a component that edits a value in place gets a copy of it, and what the copy became is
//! reported as an act.

use super::view::{
    Act, BarView, Body, Kind, ListView, ProblemView, RowView, SORT_SIZE, SORT_STATE, SORT_TIME,
    STATUSES, Snapshot, status_value, status_words,
};
use super::{
    COL_SIZE, COL_STATUS, COL_VERSION, COMPARE, CREATE_VERSION, CREATE_VERSION_HOVER, CURRENT,
    DELETE_VERSION, EMPTY_MATCH, EMPTY_NONE, GROUP, MORE_ROW, NOT_TESTED, NOT_TESTED_CHIP,
    REVERT_LABEL, SEARCH, STABLE, STATUS_LABEL, TESTED_CHIP, USE_LABEL,
};
use crate::pages::parts::{confirm, page_acts, rec_snack};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::columns::{Column, Columns, Key};
use crate::ui::empty::Empty;
use crate::ui::grid::{Part, RowParts, Track};
use crate::ui::group::Group;
use crate::ui::icon::Icon;
use crate::ui::more::More;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::pager::Pager;
use crate::ui::row::Row;
use crate::ui::search::Search;
use crate::ui::select::Select;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::tip::{Edge, Tip};
use crate::ui::tokens;
use crate::ui::types::{IconName, MenuItem, Tone};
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

/// The width of the page under which the tag and the columns are left out of the rows: the demo's grid needs 604 px
/// and a name beside it. The status, the size and "Current" then move into the line under the name.
pub const NARROW_LIST: f32 = 760.0;

/// The room the page keeps under its last row while the unsaved bar floats over it, so the pager stays reachable.
pub const BAR_ROOM: f32 = tokens::BTN_H * 2.0 + tokens::GAP_L;

/// The grid of the list (`LIST` in the demo, without the fps the CLI does not report).
pub fn list_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts {
            lead: Some(Track::Px(24.0)),
            acts: Some(Track::MaxContent),
            ..RowParts::default()
        }
    } else {
        RowParts {
            lead: Some(Track::Px(24.0)),
            tags: Some(Track::Px(90.0)),
            meta: vec![Track::Px(118.0), Track::Px(72.0)],
            acts: Some(Track::Px(300.0)),
            ..RowParts::default()
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, count, the tested state, Create version…, search and the status filter.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    let mut query = bar.query.clone();
    let mut status = status_words(&bar.status).to_owned();
    let narrow = ui.available_width() < NARROW_LIST;
    let create = page_acts::Act::new(CREATE_VERSION)
        .icon(IconName::Plus)
        .title(CREATE_VERSION_HOVER)
        .dis(!bar.can_create);
    let mut pressed = page_acts::Pressed::default();
    let mut out = PageBar::new(bar.title.clone()).icon(IconName::Clock);
    if let Some(count) = &bar.count
        && !narrow
    {
        out = out.count(count.clone());
    }
    if let Some(stable) = bar.stable {
        out = out.chips(move |ui| {
            let (kind, words) = if stable {
                (StatusKind::Ok, TESTED_CHIP)
            } else {
                (StatusKind::Warn, NOT_TESTED_CHIP)
            };
            // A narrow window has no room for the words: the icon says it and the words are on hover.
            if narrow {
                Status::new().kind(kind).title(words).show(ui);
            } else {
                Status::new().kind(kind).label(words).show(ui);
            }
        });
    }
    out = out.actions(|ui| {
        pressed = page_acts::show(ui, Some(&create), &[], false);
    });
    if bar.searchable {
        out = out
            .search(|ui| {
                Search::new(&mut query, SEARCH).ph(SEARCH).show(ui);
            })
            .filters(|ui| {
                Select::new(&mut status, STATUSES.map(|(_, words)| words), STATUS_LABEL).show(ui);
            });
    }
    out.show(ui);
    if pressed.main {
        acts.push(Act::Create);
    }
    if query != bar.query {
        acts.push(Act::Search(query));
    }
    let value = status_value(&status);
    if value != bar.status {
        acts.push(Act::Status(value.to_owned()));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    // Every part that comes and goes is a scope of its own: egui numbers the widgets of a `Ui` as they are added, so a
    // part that leaves would renumber every part after it.
    ui.push_id("versions-snack", |ui| {
        if let Some(revert) = snap.snack
            && let Some(answer) = rec_snack::show(ui, revert)
        {
            acts.push(Act::Snack(answer));
        }
    });
    ui.push_id("versions-problem", |ui| {
        if let Some(problem) = &snap.problem {
            problem_notice(ui, problem);
        }
    });
    match &snap.body {
        Body::Reading => {
            Notice::new(NoticeKind::Acc, super::LOADING)
                .spin(true)
                .show(ui);
        }
        Body::NoInstance => {
            Text::new()
                .text(super::NO_INSTANCE)
                .spacing(Spacing::Note)
                .show(ui);
        }
        Body::Failed(problem) => problem_notice(ui, problem),
        Body::List(list) => list_body(ui, list, snap.busy, acts),
    }
}

fn problem_notice(ui: &mut egui::Ui, problem: &ProblemView) {
    Notice::new(NoticeKind::Err, problem.what.clone())
        .inline(true)
        .details(format!("{}\n{}", problem.detail, problem.cause))
        .show(ui);
}

fn columns() -> [(Key, Column); 3] {
    [
        (
            Key::Part(Part::Name),
            Column::new(COL_VERSION).sort(SORT_TIME),
        ),
        (Key::Meta(0), Column::new(COL_STATUS).sort(SORT_STATE)),
        (Key::Meta(1), Column::new(COL_SIZE).sort(SORT_SIZE)),
    ]
}

fn list_body(ui: &mut egui::Ui, list: &ListView, busy: bool, acts: &Acts) {
    let narrow = ui.available_width() < NARROW_LIST;
    let cols = columns();
    let mut sorted = list.list.clone();
    Group::new(GROUP)
        .parts(list_parts(narrow))
        .foldable(false)
        .show(ui, |ui| {
            Columns::new(&cols, &mut sorted).show(ui);
            let end = list.rows.len().saturating_sub(1);
            for (index, row) in list.rows.iter().enumerate() {
                version_row(ui, row, narrow, busy, index == end, acts);
            }
            if list.rows.is_empty() {
                let text = if list.none { EMPTY_NONE } else { EMPTY_MATCH };
                Empty::new(text).show(ui);
            }
        });
    if sorted != list.list {
        acts.push(Act::Sort(sorted));
    }
    let (mut page, mut size) = (list.page, list.size);
    Pager::new(&mut page, &mut size, list.total).show(ui);
    if (page, size) != (list.page, list.size) {
        acts.push(Act::Page(page, size));
    }
}

/// What a pick of a row's menu does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pick {
    Compare,
    Delete,
}

/// The items of a row's menu: Delete for a version that is not the current one, and Compare when the row has no
/// room for its own button.
fn menu_of(row: &RowView, narrow: bool, busy: bool) -> Vec<(Pick, MenuItem)> {
    let mut items = Vec::new();
    if narrow {
        items.push((
            Pick::Compare,
            MenuItem::item(COMPARE).icon(IconName::Camera),
        ));
    }
    if !row.current {
        items.push((
            Pick::Delete,
            MenuItem::item(DELETE_VERSION)
                .icon(IconName::Trash)
                .danger(true)
                .dis(busy),
        ));
    }
    items
}

fn version_row(
    ui: &mut egui::Ui,
    row: &RowView,
    narrow: bool,
    busy: bool,
    last: bool,
    acts: &Acts,
) {
    ui.push_id(("versions-row", &row.id), |ui| {
        let menu = menu_of(row, narrow, busy);
        let items: Vec<MenuItem> = menu.iter().map(|(_, item)| item.clone()).collect();
        let mut ask = None;
        let mut compare = false;
        let mut picked = None;
        let sub = if narrow {
            row.narrow_sub()
        } else {
            row.sub.clone()
        };
        Row::new()
            .name(row.name.clone())
            .sub(sub)
            .last(last)
            .lead_slot(|ui| {
                let (icon, tone) = if row.current {
                    (IconName::Ok, Some(Tone::Ok))
                } else {
                    (IconName::Off, Some(Tone::Muted))
                };
                Icon::new(icon).tone(tone).show(ui);
            })
            .tags_slot(|ui| {
                if row.current {
                    Tag::new(CURRENT).tone(Tone::Acc).show(ui);
                }
            })
            .meta_slot(0, |ui| {
                let (kind, words) = if row.stable {
                    (StatusKind::Ok, STABLE)
                } else {
                    (StatusKind::Off, NOT_TESTED)
                };
                Status::new().kind(kind).label(words).show(ui);
            })
            .meta_slot(1, |ui| {
                Tip::new(row.share.clone()).edge(Edge::L).show(ui, |ui| {
                    ui.label(row.size.clone());
                });
            })
            .acts_slot(|ui| {
                if !row.current {
                    let (icon, label) = if row.later {
                        (IconName::Redo, USE_LABEL)
                    } else {
                        (IconName::Undo, REVERT_LABEL)
                    };
                    if Button::new()
                        .kind(ButtonKind::Sec)
                        .sm(true)
                        .icon(icon)
                        .label(label)
                        .dis(busy)
                        .show(ui)
                        .clicked()
                    {
                        ask = Some(if row.later { Kind::Use } else { Kind::Revert });
                    }
                }
                if !narrow
                    && Button::new()
                        .kind(ButtonKind::Ghost)
                        .sm(true)
                        .icon(IconName::Camera)
                        .label(COMPARE)
                        .show(ui)
                        .clicked()
                {
                    compare = true;
                }
                if !items.is_empty() {
                    picked = More::new(&items, MORE_ROW.replace("{name}", &row.name))
                        .show(ui)
                        .pick;
                }
            })
            .show(ui);
        if let Some(kind) = ask {
            acts.push(Act::Ask(kind, row.id.clone()));
        }
        match picked.and_then(|at| menu.get(at)).map(|(pick, _)| *pick) {
            Some(Pick::Compare) => compare = true,
            Some(Pick::Delete) => acts.push(Act::Ask(Kind::Delete, row.id.clone())),
            None => {}
        }
        if compare {
            acts.push(Act::Compare);
        }
    });
}

// ---------------------------------------------------------------------------------------------------------------
// What floats

/// The question, over the page.
pub fn over(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    if let Some(ask) = &snap.ask
        && let Some(answer) = confirm::show(ui, ask)
    {
        acts.push(Act::Answer(answer));
    }
}
