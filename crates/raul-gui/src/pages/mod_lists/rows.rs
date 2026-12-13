// SPDX-License-Identifier: GPL-3.0-only
//! The mods of a collection in their groups, built from `crate::ui` (the demo's `CollMods.vue`): a search, the groups
//! with a chip each, and a row for every mod that says where it stands, what to do with it and opens to its facts.
//! The Collections page and the setup wizard's Mods step show the same groups with it: the page hands in the rows and
//! what it knows of each, and gets back what the person asked of a row.

use super::{
    ML_ALL, ML_ASKS, ML_ASKS_SUB, ML_CLEAR, ML_COPY_REASON, ML_D_CHECKED, ML_D_FILE, ML_D_IN_LIST,
    ML_D_IN_LIST_VALUE, ML_D_NO_GROUP, ML_D_NOTE, ML_D_OFF, ML_D_SIZE, ML_D_WHERE, ML_DOWNLOAD_ROW,
    ML_FAILED, ML_FOUND_FILE, ML_HAND_NO_SOURCE, ML_INSTALL_ROW, ML_NEEDS_TTW, ML_NO_MATCH,
    ML_NO_MATCH_FOR, ML_NO_MODS, ML_NOT_FOUND_YET, ML_OFF, ML_OPEN_AGAIN, ML_OPEN_PAGE, ML_PRESENT,
    ML_RETRY, ML_ROW_DOWNLOADING, ML_ROW_INSTALLING, ML_ROW_QUEUED, ML_SEARCH, ML_SHOW_DISABLED,
    ML_SHOW_LOG, ML_SOURCE_LINK, ML_STATE_BUILT, ML_STATE_DOWNLOAD, ML_STATE_HAND, ML_STATE_READY,
    ML_SWITCH, ML_SWITCHED_OFF_WHY, ML_TIMED_OUT_SUB, ML_UNGROUPED, ML_WAITING_FOR,
    ML_WAITING_FOR_FILE, WAIT_MINUTES,
};
use crate::pages::collection_choices as choices;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::chip::Chip;
use crate::ui::detail::Detail;
use crate::ui::empty::Empty;
use crate::ui::grid::{RowParts, Track};
use crate::ui::group::Group;
use crate::ui::hit::Hit;
use crate::ui::kv::KvItem;
use crate::ui::row::{Chev, Row};
use crate::ui::search::Search;
use crate::ui::seg::{Opt, Seg};
use crate::ui::site::Site;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::switch::Switch;
use crate::ui::tag::Tag;
use crate::ui::toggle::Toggle;
use crate::ui::tokens;
use crate::ui::toolbar::Toolbar;
use crate::ui::types::{IconName, Tone};
use eframe::egui;
use raul_ui_model::pages::mod_lists::{
    self as model, Counts, Filter, ListDoc, PlanRow, Row as Stand, Where,
};

/// What the plan view keeps between frames: the search, the filter, the groups folded, and the rows
/// opened. The Collections page and the setup wizard's Mods step show the same plan with it.
#[derive(Debug, Default)]
pub(in crate::pages) struct PlanView {
    pub(super) query: String,
    pub(super) filter: Filter,
    /// Whether the mods the collection switches off show in the list (the demo's "Show disabled").
    pub(super) show_off: bool,
    /// Where the group folds are kept: the page, the profile and the list, so each remembers its own.
    pub(in crate::pages) scope: String,
    pub(super) expanded: Vec<String>,
    /// The groups the person folded while a search or filter showed them all: only until the search or filter ends,
    /// when the folds kept in `scope` apply again.
    pub(super) shut_while_filtered: std::collections::BTreeSet<String>,
    /// What the list says when its tab has no mods and nothing is searched: the page sets it for each tab.
    pub(super) empty: Option<&'static str>,
}

impl PlanView {
    /// The view of a list that was just opened: nothing searched or filtered, the groups as they start.
    pub(in crate::pages) fn reset(&mut self) {
        self.query.clear();
        self.filter = Filter::All;
        self.show_off = false;
        self.expanded.clear();
        self.shut_while_filtered.clear();
        self.empty = None;
    }

    /// Whether the search or the filter narrows the list.
    pub(super) fn narrowed(&self) -> bool {
        !self.query.is_empty() || self.filter != Filter::All
    }

    /// Whether a search or a filter of the person's own is on: it shows the groups open, so nothing it finds is
    /// hidden. The tab of a collection filters too, and leaves the folds the person kept alone.
    pub(super) fn searching(&self) -> bool {
        !self.query.is_empty() || (self.empty.is_none() && self.filter != Filter::All)
    }

    /// Whether `row` shows: it passes the search and the filter, or it is one the collection switches off and the
    /// person asked to see those.
    pub(super) fn shows(&self, row: &PlanRow) -> bool {
        model::matches(row, &self.query, self.filter)
            || (self.show_off && row.off() && model::matches(row, &self.query, Filter::All))
    }
}

/// What the page knows of one row beside its facts: the Profile's switch, and what an install did with it.
#[derive(Debug, Default, Clone)]
#[allow(clippy::struct_excessive_bools)] // each is a fact about the row: locked, waiting, found, timed out
pub(in crate::pages) struct RowMarks {
    /// Whether the Profile enables the Mod, when it has it; no switch is drawn for None.
    pub(in crate::pages) on: Option<bool>,
    /// Whether the switch is off for now: something is writing the Profile.
    pub(in crate::pages) locked: bool,
    /// Whether the page waits for the file of the Mod.
    pub(in crate::pages) waiting: bool,
    /// Whether a file of the Mod was found a moment ago.
    pub(in crate::pages) found: bool,
    /// Whether the wait for the file of the Mod ran out.
    pub(in crate::pages) timed_out: bool,
    /// Why the file of the Mod was refused.
    pub(in crate::pages) wrong: Option<String>,
    /// The Mod whose files this one's plugins need and which is not in the Profile yet.
    pub(in crate::pages) master: Option<String>,
    /// What the row's own Download is doing.
    pub(in crate::pages) fetch: RowFetch,
    /// Whether the Mod was installed with other install options than the collection recommends.
    pub(in crate::pages) custom: bool,
}

/// What the row's own Download is doing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(in crate::pages) enum RowFetch {
    /// None is offered: the row has no Nexus file to fetch, or is not one to download.
    #[default]
    None,
    /// The Download button.
    Idle,
    /// A Ready row's Install button.
    Install,
    /// The Install button, off: something else is writing the Profile.
    InstallBlocked,
    /// Installing this one.
    Installing,
    /// The Download button, off: no Premium key, or the whole list is being downloaded.
    Blocked,
    /// Asked, and waiting for the ones before it.
    Queued,
    /// Running, with the share done when the job knows it.
    Running(Option<f32>),
}

/// What a row asks of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) enum Event {
    /// Folds the row open or shut.
    Toggle,
    /// Opens the page the row names.
    Open,
    /// Answers the install questions of the row.
    Answer,
    /// The row's switch: enable (true) or disable (false) this Mod in the Profile.
    Switch(bool),
    /// Opens or closes the log of the row's file.
    ShowLog,
    /// Copies the words the command gave for the failure.
    CopyReason,
    /// The row's own Download: this one Mod's file only.
    Download,
    /// The row's own Install: this one Mod's downloaded file only.
    Install,
}

/// What a row says besides its marks: the facts under it when it is open, and its place in the list.
struct RowView<'a> {
    marks: &'a RowMarks,
    open: bool,
    list_len: usize,
    group: &'a str,
    query: &'a str,
}

/// The grid of the rows of a collection's mods (`CollMods.vue`'s `LIST`).
fn parts(narrow: bool) -> RowParts {
    RowParts {
        num: true,
        lead: Some(Track::Px(24.0)),
        // A narrow row has no column for the site, and its buttons are under the name.
        meta: if narrow {
            Vec::new()
        } else {
            vec![Track::Px(130.0)]
        },
        acts: (!narrow).then_some(Track::MaxContent),
        sw: true,
        chev: true,
        ..RowParts::default()
    }
}

/// The width of a list under which a row has its buttons under its name.
const NARROW_ROW: f32 = 560.0;

/// The ids the chips of the filter carry.
const FILTER_IDS: [(&str, Filter); 5] = [
    ("all", Filter::All),
    ("ready", Filter::Ready),
    ("dl", Filter::ToDownload),
    ("present", Filter::Present),
    ("off", Filter::Off),
];

/// The search field and the filter, as chips (the setup wizard's Mods step; the Collections page has its tabs).
pub(in crate::pages) fn filter_bar(ui: &mut egui::Ui, view: &mut PlanView, c: &Counts) {
    let mut at = FILTER_IDS
        .iter()
        .find(|(_, f)| *f == view.filter)
        .map_or("all", |(id, _)| *id)
        .to_owned();
    let opts: Vec<Opt> = FILTER_IDS
        .iter()
        .map(|(id, f)| {
            let label = if *f == Filter::All { ML_ALL } else { f.label() };
            Opt::new(*id, label).count(f.count(c) as u64)
        })
        .collect();
    let before = at.clone();
    Toolbar::new().show_with(ui, |ui| {
        Search::new(&mut view.query, ML_SEARCH).show(ui);
        Seg::new(&mut at, opts, ML_SEARCH).show(ui);
    });
    if at != before
        && let Some((_, f)) = FILTER_IDS.iter().find(|(id, _)| *id == at)
    {
        view.filter = *f;
        if matches!(view.filter, Filter::Ready | Filter::ToDownload) {
            view.query.clear();
        }
    }
}

/// The search and the "Show disabled" switch of a collection's tabs (`CollMods.vue`'s toolbar).
pub(super) fn tools(ui: &mut egui::Ui, view: &mut PlanView, end: impl FnOnce(&mut egui::Ui)) {
    let wide = ui.available_width() >= WIDE_TOOLS;
    // The switch follows the search when both fit the line, else it has a line of its own.
    let below = ui.available_width() < TOGGLE_BELOW;
    let (toolbar, wrapped) = if wide {
        (Toolbar::new().end(end), None)
    } else {
        (Toolbar::new(), Some(end))
    };
    toolbar.show_with(ui, |ui| {
        Search::new(&mut view.query, ML_SEARCH).show(ui);
        if !below {
            Toggle::new(&mut view.show_off, ML_SHOW_DISABLED).show(ui);
        }
    });
    if below {
        Toggle::new(&mut view.show_off, ML_SHOW_DISABLED).show(ui);
        ui.add_space(tokens::GAP_L);
    }
    if let Some(end) = wrapped {
        // Without the room for the buttons at the end of the line they wrap on a line of their own.
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(tokens::GAP_M, tokens::GAP_M);
            end(ui);
        });
        ui.add_space(tokens::GAP_L);
    }
}

/// The width of the page under which the switch of the tools has a line of its own.
const TOGGLE_BELOW: f32 = 420.0;

/// The width of the page from which the tools of a tab stand at the end of the search line.
const WIDE_TOOLS: f32 = 600.0;

/// The groups of the plan, each with its rows: `rows` is the list's Mods in order and `marks` has one entry per
/// row. Folding and opening a row are kept in `view`; the events a row asks the page for come back.
#[allow(clippy::too_many_lines)] // the groups: each with its chip, fold and rows
pub(in crate::pages) fn plan_groups(
    ui: &mut egui::Ui,
    view: &mut PlanView,
    doc: &ListDoc,
    rows: &[PlanRow],
    marks: &[RowMarks],
) -> Vec<(Event, usize)> {
    let filtered = view.narrowed() || view.show_off;
    let searching = view.searching();
    if !searching {
        view.shut_while_filtered.clear();
    }
    // The list's groups, then one section of its own for the Mods that name no group of the list (a Mod of no group
    // has the id `""` here). A group the list gives no Mods to is no section at all.
    let known = |gid: &Option<String>| {
        gid.as_ref()
            .is_some_and(|g| doc.groups.iter().any(|d| d.id == *g))
    };
    let mut groups: Vec<(String, String)> = doc
        .groups
        .iter()
        .map(|g| (g.id.clone(), g.title.clone()))
        .collect();
    if rows.iter().any(|r| !known(&r.item.group)) {
        groups.push((String::new(), ML_UNGROUPED.to_owned()));
    }
    if doc.mods.is_empty() {
        Empty::new(ML_NO_MODS).show(ui);
        return Vec::new();
    }
    if filtered && !rows.iter().any(|r| view.shows(r)) {
        let text = if !view.query.is_empty() {
            ML_NO_MATCH_FOR.replace("{q}", &view.query)
        } else {
            view.empty.unwrap_or(ML_NO_MATCH).to_owned()
        };
        // A tab with nothing in it has nothing to clear: only a search, a shown switched-off mod or a filter of the
        // list itself can be.
        let clearable = !view.query.is_empty()
            || view.show_off
            || (view.empty.is_none() && view.filter != Filter::All);
        let mut clear = false;
        Empty::new(text).show_with(ui, |ui| {
            if clearable {
                clear = Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .label(ML_CLEAR)
                    .show(ui)
                    .clicked();
            }
        });
        if clear {
            view.query.clear();
            view.show_off = false;
            if view.empty.is_none() {
                view.filter = Filter::All;
            }
        }
        return Vec::new();
    }
    let mut events: Vec<(Event, usize)> = Vec::new();
    for (gi, (gid, title)) in groups.iter().enumerate() {
        let members: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                if gid.is_empty() {
                    !known(&r.item.group)
                } else {
                    r.item.group.as_deref() == Some(gid.as_str())
                }
            })
            .map(|(i, _)| i)
            .collect();
        if members.is_empty() {
            continue;
        }
        let visible: Vec<usize> = members
            .iter()
            .copied()
            .filter(|i| view.shows(&rows[*i]))
            .collect();
        if filtered && visible.is_empty() {
            continue;
        }
        // With no search or filter the fold the person kept wins. A search or filter shows the groups open so nothing it
        // finds is hidden, yet a click on a header still folds the group until the search or filter ends.
        let was_open = if searching {
            !view.shut_while_filtered.contains(gid)
        } else {
            crate::pages::settings::group_fold(ui.ctx(), &view.scope, gid).unwrap_or(gi == 0)
        };
        let mut open = was_open;
        let present = members
            .iter()
            .filter(|i| rows[**i].row == Stand::Present)
            .count();
        let (x, of, verb) = if filtered {
            (visible.len(), members.len(), "")
        } else {
            (present, members.len(), ML_GROUP_PRESENT_VERB)
        };
        let failed = members
            .iter()
            .any(|i| matches!(rows[*i].row, Stand::Failed(_)));
        Group::new(title)
            .parts(parts(ui.available_width() < NARROW_ROW))
            .open(&mut open)
            .chip(move |ui| {
                Chip::of(x as u64, of as u64, verb).err(failed).show(ui);
            })
            .show(ui, |ui| {
                let shown: &[usize] = &visible;
                for (n, i) in shown.iter().enumerate() {
                    let row = &rows[*i];
                    let state = RowView {
                        marks: &marks[*i],
                        open: view.expanded.contains(&row.item.id),
                        list_len: doc.mods.len(),
                        group: title,
                        query: &view.query,
                    };
                    if let Some(ev) = plan_row(ui, row, &state, n + 1 == shown.len()) {
                        events.push((ev, *i));
                    }
                }
            });
        if open != was_open {
            if searching {
                if was_open {
                    view.shut_while_filtered.insert(gid.clone());
                } else {
                    view.shut_while_filtered.remove(gid);
                }
            } else {
                crate::pages::settings::set_group_fold(ui.ctx(), &view.scope, gid, open);
            }
        }
    }
    let mut asked = Vec::new();
    for (ev, i) in events {
        match ev {
            Event::Toggle => {
                let id = rows[i].item.id.clone();
                if let Some(at) = view.expanded.iter().position(|e| *e == id) {
                    view.expanded.remove(at);
                } else {
                    view.expanded.push(id);
                }
            }
            other => asked.push((other, i)),
        }
    }
    asked
}

/// What a group's chip says after its count when nothing narrows the list.
const ML_GROUP_PRESENT_VERB: &str = "installed";

/// The words of a row's state, for its leading icon.
fn state_words(row: &PlanRow) -> (StatusKind, &'static str) {
    match &row.row {
        Stand::Present => (StatusKind::Ok, ML_PRESENT),
        Stand::Ready => (StatusKind::Ready, ML_STATE_READY),
        Stand::Failed(_) => (StatusKind::Fail, ML_FAILED),
        Stand::Asks => (StatusKind::Info, ML_ASKS),
        Stand::Built => (StatusKind::Lock, ML_STATE_BUILT),
        Stand::Off => (StatusKind::Off, ML_OFF),
        Stand::ToDownload if row.item.from == Where::ByHand => (StatusKind::Hand, ML_STATE_HAND),
        Stand::ToDownload => (StatusKind::Dl, ML_STATE_DOWNLOAD),
    }
}

/// The line under a row's name, and whether it says something is wrong.
fn sub_line(row: &PlanRow, view: &RowView<'_>) -> Option<String> {
    let marks = view.marks;
    let mut sub: Option<String> = None;
    match &row.row {
        Stand::Failed(why) => sub = Some(why.clone()),
        Stand::Asks => sub = Some(ML_ASKS_SUB.to_owned()),
        _ => {}
    }
    if let Some(master) = &marks.master {
        sub = Some(ML_WAITING_FOR.replace("{master}", master));
    }
    if row.row == Stand::ToDownload {
        if marks.fetch == RowFetch::Queued || matches!(marks.fetch, RowFetch::Running(_)) {
            // The words of the run are on the row's status.
        } else if marks.waiting || marks.found {
        } else if marks.timed_out {
            sub = Some(ML_TIMED_OUT_SUB.replace("{min}", &WAIT_MINUTES.to_string()));
        } else if let Some(why) = &marks.wrong {
            sub = Some(why.clone());
        } else if row.item.from == Where::ByHand {
            sub = row
                .item
                .how
                .clone()
                .or_else(|| super::ModLists::hand_wait_words(row))
                .or_else(|| Some(ML_HAND_NO_SOURCE.to_owned()));
        }
    }
    if row.row == Stand::Ready
        && let Some(why) = &marks.wrong
    {
        sub = Some(why.clone());
    }
    if row.off()
        && sub.is_none()
        && let Some(why) = &row.item.why_off
    {
        sub = Some(ML_SWITCHED_OFF_WHY.replace("{why}", why));
    }
    sub
}

/// One row of a group.
#[allow(clippy::too_many_lines)] // the row's slots, each with the buttons of the states it has
fn plan_row(ui: &mut egui::Ui, row: &PlanRow, view: &RowView<'_>, last: bool) -> Option<Event> {
    let marks = view.marks;
    let (kind, words) = state_words(row);
    let sub = sub_line(row, view);
    let event: std::cell::RefCell<Option<Event>> = std::cell::RefCell::new(None);
    let facts = fact_lines(row, view);
    let site = row.item.from.label();
    let mark = row.page.is_some();
    let sw = match (&row.row, marks.on) {
        (Stand::Present, Some(on)) => Some(on),
        _ => None,
    };
    let narrow = ui.available_width() < NARROW_ROW;
    let mut r = Row::new()
        .parts(parts(narrow))
        .num(row.position)
        .name(row.item.name.clone())
        .chev(Chev::Yes)
        .click(true)
        .open(view.open)
        .dim(row.row == Stand::Present && sw != Some(true))
        .last(last)
        .lead_slot(move |ui| {
            Status::new().kind(kind).title(words).show(ui);
        })
        .name_slot({
            let name = row.item.name.clone();
            let query = view.query.to_owned();
            move |ui| {
                Hit::new(name).q(query).show(ui);
            }
        })
        .meta_slot(0, move |ui| {
            Site::new(site).mark(mark).show(ui);
        });
    if let Some(sub) = sub {
        r = r.sub(sub);
    }
    r = if narrow {
        r.extra(|ui| {
            ui.horizontal_wrapped(|ui| row_acts(ui, row, marks, &event));
        })
    } else {
        r.acts_slot(|ui| row_acts(ui, row, marks, &event))
    };
    if let Some(on) = sw {
        let locked = marks.locked;
        let event = &event;
        r = r.sw_slot(move |ui| {
            let mut now = on;
            let response = Switch::new(&mut now, ML_SWITCH).dis(locked).show(ui);
            if response.clicked() {
                *event.borrow_mut() = Some(Event::Switch(now));
            }
        });
    }
    let open_page =
        row.row == Stand::ToDownload && row.item.from != Where::ByHand && row.page.is_some();
    let source = row.item.from == Where::ByHand && row.page.is_some()
        || (row.item.from == Where::Site && row.page.is_some());
    let failed = failed_download(row, marks);
    if view.open {
        let more = &event;
        r = r.detail(move |ui| {
            Detail::new(facts)
                .acts(|ui| {
                    // The log and the reason of a failed download sit under the row: four buttons beside its name
                    // would not fit the row at a window of 1280 points.
                    if failed {
                        if Button::new()
                            .kind(ButtonKind::Ghost)
                            .sm(true)
                            .label(ML_SHOW_LOG)
                            .show(ui)
                            .clicked()
                        {
                            *more.borrow_mut() = Some(Event::ShowLog);
                        }
                        if Button::new()
                            .kind(ButtonKind::Ghost)
                            .sm(true)
                            .label(ML_COPY_REASON)
                            .show(ui)
                            .clicked()
                        {
                            *more.borrow_mut() = Some(Event::CopyReason);
                        }
                    }
                    if open_page
                        && Button::new()
                            .kind(ButtonKind::Sec)
                            .sm(true)
                            .icon(IconName::Ext)
                            .label(ML_OPEN_PAGE)
                            .show(ui)
                            .clicked()
                    {
                        *more.borrow_mut() = Some(Event::Open);
                    }
                    if source
                        && Button::new()
                            .kind(ButtonKind::Ghost)
                            .sm(true)
                            .icon(IconName::Ext)
                            .label(ML_SOURCE_LINK)
                            .show(ui)
                            .clicked()
                    {
                        *more.borrow_mut() = Some(Event::Open);
                    }
                })
                .show(ui);
        });
    }
    let out = r.show(ui);
    let mut asked = event.into_inner();
    if out.open && asked.is_none() {
        asked = Some(Event::Toggle);
    }
    asked
}

/// Whether a row still to download has a file the run fetched and could not use.
fn failed_download(row: &PlanRow, marks: &RowMarks) -> bool {
    row.row == Stand::ToDownload
        && marks.wrong.is_some()
        && !marks.waiting
        && !marks.found
        && !marks.timed_out
        && !matches!(marks.fetch, RowFetch::Running(_) | RowFetch::Queued)
}

/// The words and buttons at the end of a row, by where the mod stands.
#[allow(clippy::too_many_lines)] // one row: each state with its own button or words
fn row_acts(
    ui: &mut egui::Ui,
    row: &PlanRow,
    marks: &RowMarks,
    out: &std::cell::RefCell<Option<Event>>,
) {
    let ask = |event: Event| *out.borrow_mut() = Some(event);
    if marks.custom && row.row == Stand::Present {
        Tag::new(choices::CUSTOM).tone(Tone::Info).show(ui);
    }
    let small = |kind: ButtonKind, icon: Option<IconName>, label: &str, dis: bool| {
        let mut b = Button::new().kind(kind).sm(true).label(label).dis(dis);
        if let Some(icon) = icon {
            b = b.icon(icon);
        }
        b
    };
    let download = |ui: &mut egui::Ui| match marks.fetch {
        RowFetch::Idle => small(ButtonKind::Sec, Some(IconName::Dl), ML_DOWNLOAD_ROW, false)
            .show(ui)
            .clicked(),
        RowFetch::Blocked => {
            small(ButtonKind::Sec, Some(IconName::Dl), ML_DOWNLOAD_ROW, true).show(ui);
            false
        }
        _ => false,
    };
    match &row.row {
        Stand::ToDownload => {
            if let RowFetch::Running(fraction) = marks.fetch {
                let text = fraction.map_or_else(
                    || format!("{ML_ROW_DOWNLOADING}…"),
                    |f| format!("{ML_ROW_DOWNLOADING} {} %", (f * 100.0).round()),
                );
                Status::new().kind(StatusKind::Dling).label(text).show(ui);
            } else if marks.fetch == RowFetch::Queued {
                Status::new()
                    .kind(StatusKind::Wait)
                    .label(ML_ROW_QUEUED)
                    .show(ui);
            } else if marks.waiting {
                Status::new()
                    .kind(StatusKind::Dling)
                    .label(ML_WAITING_FOR_FILE)
                    .show(ui);
            } else if marks.found {
                Status::new()
                    .kind(StatusKind::Ok)
                    .label(ML_FOUND_FILE)
                    .show(ui);
            } else if marks.timed_out {
                Status::new()
                    .kind(StatusKind::Warn)
                    .label(ML_NOT_FOUND_YET)
                    .show(ui);
                if download(ui) {
                    ask(Event::Download);
                }
                if small(ButtonKind::Sec, None, ML_RETRY, false)
                    .show(ui)
                    .clicked()
                {
                    ask(Event::Open);
                }
            } else if marks.wrong.is_some() {
                if download(ui) {
                    ask(Event::Download);
                }
                if small(ButtonKind::Ghost, Some(IconName::Ext), ML_OPEN_AGAIN, false)
                    .show(ui)
                    .clicked()
                {
                    ask(Event::Open);
                }
            } else if row.item.from == Where::ByHand {
                if row.page.is_some()
                    && small(
                        ButtonKind::Ghost,
                        Some(IconName::Ext),
                        ML_SOURCE_LINK,
                        false,
                    )
                    .show(ui)
                    .clicked()
                {
                    ask(Event::Open);
                }
            } else {
                if download(ui) {
                    ask(Event::Download);
                }
                if row.page.is_some()
                    && small(ButtonKind::Sec, Some(IconName::Ext), ML_OPEN_PAGE, false)
                        .show(ui)
                        .clicked()
                {
                    ask(Event::Open);
                }
            }
        }
        Stand::Ready => match marks.fetch {
            RowFetch::Installing => {
                Status::new()
                    .kind(StatusKind::Run)
                    .label(ML_ROW_INSTALLING)
                    .show(ui);
            }
            RowFetch::Install | RowFetch::InstallBlocked
                if small(
                    ButtonKind::Sec,
                    Some(IconName::Dl),
                    ML_INSTALL_ROW,
                    marks.fetch == RowFetch::InstallBlocked,
                )
                .show(ui)
                .clicked() =>
            {
                ask(Event::Install);
            }
            _ => {}
        },
        Stand::Asks => {
            let install = small(ButtonKind::Sec, None, choices::INSTALL_ASKS, false).show(ui);
            // A screen reader hears which Mod: every such row says "Install".
            let named = choices::INSTALL_NAMED.replace("{name}", &row.item.name);
            install.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, named.as_str())
            });
            if install.clicked() {
                ask(Event::Answer);
            }
        }
        Stand::Built if row.item.from == Where::Tool => {
            Tag::new(ML_NEEDS_TTW)
                .tone(Tone::Warn)
                .icon(IconName::Ttw)
                .show(ui);
        }
        Stand::Present | Stand::Built | Stand::Failed(_) | Stand::Off => {}
    }
}

/// What the facts under an open row say.
fn fact_lines(row: &PlanRow, view: &RowView<'_>) -> Vec<KvItem> {
    let mut out = Vec::new();
    let mut place = row.item.from.label().to_owned();
    if row.item.from == Where::Site {
        place.push_str(ML_D_CHECKED);
    }
    out.push(KvItem::new(ML_D_WHERE, place));
    if let Some(f) = &row.item.file {
        out.push(KvItem::new(ML_D_FILE, f.clone()).mono(true));
    }
    if let Some(s) = row.item.size {
        out.push(KvItem::new(ML_D_SIZE, model::size_words(s)));
    }
    let group = if view.group.is_empty() {
        ML_D_NO_GROUP.to_owned()
    } else {
        view.group.to_owned()
    };
    out.push(KvItem::new(
        ML_D_IN_LIST,
        ML_D_IN_LIST_VALUE
            .replace("{pos}", &row.position.to_string())
            .replace("{n}", &view.list_len.to_string())
            .replace("{group}", &group),
    ));
    if let Some(n) = &row.item.how {
        out.push(KvItem::new(ML_D_NOTE, n.clone()));
    }
    if !row.item.enabled
        && let Some(why) = &row.item.why_off
    {
        out.push(KvItem::new(ML_D_OFF, why.clone()));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::pages::mod_lists::Overlay;

    #[test]
    fn the_facts_under_a_row_come_from_the_list() {
        let state = super::super::fixture_state(&[], &[]);
        let doc = state.docs[0].clone();
        let rows = model::rows(
            &doc,
            state.plan.as_ref().unwrap(),
            state.preview.as_ref().unwrap(),
            &Overlay::default(),
        );
        let marks = RowMarks::default();
        let view = RowView {
            marks: &marks,
            open: true,
            list_len: doc.mods.len(),
            group: "Textures",
            query: "",
        };
        let delta = rows.iter().find(|r| r.item.id == "delta-signs").unwrap();
        let facts = fact_lines(delta, &view);
        let has = |label: &str, f: &dyn Fn(&str) -> bool| {
            facts
                .iter()
                .any(|k| k.label == label && k.value.iter().any(|v| f(v)))
        };
        assert!(has(ML_D_WHERE, &|v| v.contains("checked by its sha256")));
        assert!(has(ML_D_FILE, &|v| v == "delta-signs-1.1.7z"));
        assert!(has(ML_D_SIZE, &|v| v == "90 MB"));
        let off = rows.iter().find(|r| r.item.id == "old-lod").unwrap();
        assert!(fact_lines(off, &view).iter().any(|k| k.label == ML_D_OFF));
    }
}
