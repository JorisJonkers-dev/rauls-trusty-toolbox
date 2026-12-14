// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Installed page from [`View`] with the `ui` components (`ModsPage.vue`) and answers with [`Event`]s. It
//! holds no state of the page's own but what a gesture needs between frames: the drag of a handle and the text of the
//! name dialog.

use super::view::{
    Answer, BarView, BodyView, BuiltinRow, DialogView, Event, GroupAction, GroupView, ListView,
    LodRow, MANAGED_FOLD, ManagedView, RowAction, RowView, TagView, TtwView, UnlistedView, View,
};
use crate::pages::parts::{confirm, name, page_acts, rec_snack};
use crate::ui::add_row::AddRow;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::chip::Chip;
use crate::ui::detail::Detail;
use crate::ui::drag_ghost::DragGhost;
use crate::ui::drop_line::DropLine;
use crate::ui::empty::Empty;
use crate::ui::grid::{RowParts, Track};
use crate::ui::group::{self, Group};
use crate::ui::hit::Hit;
use crate::ui::more::More;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::row::{Chev, Cls, Grip, Move, Row};
use crate::ui::rows;
use crate::ui::search::Search;
use crate::ui::seg::{Opt, Seg};
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::switch::{Checked, Switch};
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::tokens;
use crate::ui::types::{IconName, MenuItem};
use eframe::egui;
use raul_ui_model::mod_groups::{self as grouping, Filter};

crate::texts!(TEXTS {
    FILTER = "Filter";
    TESTED = "Tested stable";
    NOT_TESTED = "Not tested yet";
    ENABLED = "enabled";
    INSTALL_MOD = "Install mod…";
    UNDO_TITLE = "Undo: {what}";
    BUILT_IN = "Built in";
    BUILT_IN_LOCK = "Cannot be switched off";
    ALWAYS_ON = "Always enabled";
    ALWAYS_ON_TTW = "Always enabled with TTW";
    TTW_TITLE = "Tale of Two Wastelands";
    TTW_GROUP_INSTALL = "Install TTW…";
    TTW_FOLLOWS = "Fallout 3 DLC";
    REGENERATE_GROUP = "Regenerate on the LOD page";
    DELETE_GENERATED = "Delete the generated LOD";
    MOVING = "Moving";
    MOVING_GROUP = "Moving group";
    ADD = "Put {name} in this profile, on";
    DROP_HERE = "Drop here";
    GROUP_OPTIONS = "{name} options";
    ALL_IN = "All mods in {name}";
    TOGGLED = "{name} {state}";
    ON = "enabled";
    OFF = "disabled";
    MOVE_TO_GROUP = "Move to group";
    MOVE_TO_NEW_GROUP = "Move to new group…";
    ITEM_UP = "Move up";
    ITEM_DOWN = "Move down";
});

/// What the person did in the page this frame: the slots of a component all push here, so it is shared, not borrowed.
#[derive(Debug, Default)]
pub struct Events(std::cell::RefCell<Vec<Event>>);

impl Events {
    /// Records one event.
    pub fn push(&self, event: Event) {
        self.0.borrow_mut().push(event);
    }

    /// Every event recorded, in order.
    pub fn take(&self) -> Vec<Event> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

/// The width of a list under which the columns of the tags and the meta are left out.
const NARROW_LIST: f32 = 560.0;

/// The grid of every list of the page (`LIST` in the demo).
fn list_parts(ui: &egui::Ui) -> RowParts {
    // A narrow window has no room for the columns of the tags and the number: the header keeps the room of the
    // count between the name and the switch, and the rows keep their tags under their names.
    let narrow = ui.available_width() < NARROW_LIST;
    RowParts {
        grip: true,
        num: !narrow,
        tags: (!narrow).then_some(Track::Px(200.0)),
        meta: vec![Track::Px(if narrow { 190.0 } else { 120.0 })],
        sw: true,
        menu: true,
        chev: true,
        ..RowParts::default()
    }
}

/// What a drag grabbed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dragged {
    /// A Mod, by its handle.
    Mod(String),
    /// A group, by its handle.
    Group(String),
}

/// Where a drag can land: a row of a Mod, or the card of a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The row of a Mod, in the group `.1`, at the place `.2`.
    Row(String, String, usize),
    /// A group, by its title.
    Group(String),
}

/// The state of the page's gestures that lives between frames.
#[derive(Debug, Default)]
pub struct Scratch {
    /// The name dialog's text.
    pub name: Option<name::Name>,
    /// What is being dragged.
    pub drag: Option<Dragged>,
    /// Where things were drawn the frame before, for the drop line and the ghost.
    pub rects: Vec<(Target, egui::Rect)>,
    /// The handle was let go this frame, with the pointer here.
    pub dropped: Option<egui::Pos2>,
}

/// The target under `at` among the rects of a frame: a row first, then the card.
pub fn target_at(rects: &[(Target, egui::Rect)], at: egui::Pos2) -> Option<Target> {
    rects
        .iter()
        .find(|(t, r)| matches!(t, Target::Row(..)) && r.contains(at))
        .or_else(|| {
            rects
                .iter()
                .find(|(t, r)| matches!(t, Target::Group(_)) && r.contains(at))
        })
        .map(|(t, _)| t.clone())
}

/// What a drop does: the event for the thing dragged and the target it was let go on.
pub fn drop_event(drag: &Dragged, target: &Target) -> Option<Event> {
    match (drag, target) {
        (Dragged::Mod(name), Target::Row(row, _, place)) if row != name => {
            Some(Event::Place(name.clone(), *place))
        }
        (Dragged::Mod(name), Target::Group(title)) => {
            Some(Event::DropMod(name.clone(), title.clone()))
        }
        (Dragged::Group(name), Target::Group(title)) if name != title => {
            Some(Event::DropGroup(name.clone(), title.clone()))
        }
        (Dragged::Group(name), Target::Row(_, group, _)) if name != group => {
            Some(Event::DropGroup(name.clone(), group.clone()))
        }
        _ => None,
    }
}

fn tag_of(ui: &mut egui::Ui, tag: &TagView) {
    let mut t = Tag::new(tag.label.clone()).tone(tag.tone);
    if let Some(icon) = tag.icon {
        t = t.icon(icon);
    }
    let response = t.show(ui);
    if let Some(hover) = &tag.hover {
        response.on_hover_text(hover);
    }
}

/// The key of the name of a Mod's row, which takes the keyboard focus.
pub fn mod_key(name: &str) -> egui::Id {
    egui::Id::unique(("mods-mod", name))
}

/// The key of the title of a group, which takes the keyboard focus.
pub fn group_key(title: &str) -> egui::Id {
    egui::Id::unique(("mods-group", title))
}

fn state_word(on: bool) -> &'static str {
    if on { ON } else { OFF }
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, state, Install mod…, search and filter.
pub fn bar(
    ui: &mut egui::Ui,
    bar: &BarView,
    focus_install: bool,
    events: &Events,
) -> Option<egui::Id> {
    let mut install_id = None;
    let mut query = bar.query.clone();
    let mut filter = match bar.filter {
        Filter::All => "all",
        Filter::On => "on",
        Filter::Off => "off",
        Filter::Attention => "att",
    }
    .to_owned();
    let opts = [
        Opt::new("all", super::FILTER_ALL).count(bar.counts[0]),
        Opt::new("on", super::FILTER_ENABLED).count(bar.counts[1]),
        Opt::new("off", super::FILTER_DISABLED).count(bar.counts[2]),
        Opt::new("att", super::FILTER_ATTENTION).count(bar.counts[3]),
    ];
    let main = bar.can_install.then(|| {
        page_acts::Act::new(INSTALL_MOD)
            .icon(IconName::Plus)
            .dis(!bar.install_ready)
    });
    let rest: Vec<page_acts::Act> = bar
        .undo
        .iter()
        .map(|what| {
            page_acts::Act::new(super::UNDO)
                .icon(IconName::Undo)
                .title(UNDO_TITLE.replace("{what}", what))
                .dis(bar.busy)
        })
        .collect();
    let mut pressed = page_acts::Pressed::default();
    // A narrow window has no room on the line for the chips, the count and the button: the test state is the icon
    // alone (its words are on hover) and the count is left to the filters' own counts.
    let narrow = ui.available_width() < NARROW_LIST;
    let mut out = PageBar::new(crate::catalogue::PAGE_MODS).icon(IconName::Mods);
    if let Some(stable) = bar.stable {
        out = out.chips(move |ui| {
            let words = if stable { TESTED } else { NOT_TESTED };
            let status = Status::new().kind(if stable {
                StatusKind::Ok
            } else {
                StatusKind::Warn
            });
            if narrow {
                status.title(words).show(ui);
            } else {
                status.label(words).show(ui);
            }
        });
    }
    if let Some(status) = &bar.status {
        out = out.status(status.clone());
    } else if !narrow {
        let (on, all) = (bar.on, bar.all);
        out = out.status_slot(move |ui| {
            Chip::of(on, all, ENABLED).show(ui);
        });
    }
    if main.is_some() || !rest.is_empty() {
        out = out.actions(|ui| {
            pressed = page_acts::show(ui, main.as_ref(), &rest, focus_install);
        });
    }
    if bar.all > 0 || !bar.query.is_empty() {
        out = out
            .search(|ui| {
                Search::new(&mut query, super::SEARCH_HINT)
                    .ph(super::SEARCH_HINT)
                    .show(ui);
            })
            .filters(|ui| {
                Seg::new(&mut filter, opts, FILTER).show(ui);
            });
    }
    out.show(ui);
    install_id = install_id.or(pressed.main_id);
    if pressed.main {
        events.push(Event::Install);
    }
    if pressed.pick == Some(0) && bar.undo.is_some() {
        events.push(Event::Undo);
    }
    if query != bar.query {
        events.push(Event::Query(query));
    }
    let picked = match filter.as_str() {
        "on" => Filter::On,
        "off" => Filter::Off,
        "att" => Filter::Attention,
        _ => Filter::All,
    };
    if picked != bar.filter {
        events.push(Event::Filter(picked));
    }
    install_id
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page.
pub fn body(
    ui: &mut egui::Ui,
    view: &View,
    scratch: &mut Scratch,
    snack_revert: Option<bool>,
    events: &Events,
) {
    match &view.body {
        BodyView::NoInstance => {
            Text::new()
                .text(super::NO_INSTANCE)
                .spacing(Spacing::Note)
                .show(ui);
            if Button::new().label(super::OPEN_SETTINGS).show(ui).clicked() {
                events.push(Event::OpenSettings);
            }
        }
        BodyView::Reading => {
            Notice::new(NoticeKind::Acc, super::READING)
                .spin(true)
                .show(ui);
        }
        BodyView::List(list) => list_body(ui, list, scratch, snack_revert, events),
    }
}

fn list_body(
    ui: &mut egui::Ui,
    list: &ListView,
    scratch: &mut Scratch,
    snack: Option<bool>,
    events: &Events,
) {
    // Every part that comes and goes is a scope of its own, drawn or not: egui numbers the widgets of a `Ui` as they
    // are added, so a part that leaves would renumber every part after it, and a row would lose the keyboard focus.
    ui.push_id("mods-problem", |ui| {
        if let Some(problem) = &list.problem {
            Notice::new(NoticeKind::Err, problem.what.clone())
                .inline(true)
                .details(format!("{}\n{}", problem.detail, problem.cause))
                .show(ui);
        }
    });
    ui.push_id("mods-snack", |ui| {
        if let Some(revert) = snack
            && let Some(answer) = rec_snack::show(ui, revert)
        {
            events.push(Event::Snack(answer));
        }
    });
    ui.push_id("mods-intro", |ui| {
        if let Some(intro) = &list.intro {
            Text::new()
                .text(intro.clone())
                .spacing(Spacing::Note)
                .show(ui);
        }
    });
    ui.push_id("mods-managed", |ui| {
        if let Some(managed) = &list.managed {
            managed_group(ui, managed, list, events);
        }
    });
    ui.push_id("mods-ttw-group", |ui| {
        if let Some(ttw) = &list.ttw {
            ttw_group(ui, ttw, list, events);
        }
    });
    let before = scratch.rects.clone();
    let mut rects = Vec::new();
    let hover = scratch
        .drag
        .as_ref()
        .and(ui.ctx().pointer_latest_pos())
        .and_then(|at| target_at(&before, at));
    for g in &list.groups {
        user_group(ui, g, list, scratch, &hover, &mut rects, events);
    }
    if list.has_mods || !list.groups.is_empty() {
        let pop = AddRow::new(grouping::NEW_GROUP_BUTTON)
            .k(egui::Id::unique("mods-new-group"))
            .show(ui);
        if pop.clicked() {
            events.push(Event::NewGroup);
        }
    }
    if let Some(none) = &list.none {
        Empty::new(none.clone()).show_with(ui, |ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(grouping::CLEAR_FILTERS)
                .show(ui)
                .clicked()
            {
                events.push(Event::ClearFilters);
            }
        });
    }
    if let Some(unlisted) = &list.unlisted {
        unlisted_group(ui, unlisted, events);
    }
    scratch.rects = rects;
    drag_end(ui, scratch, events);
    if let (Some(drag), Some(at)) = (&scratch.drag, ui.ctx().pointer_latest_pos()) {
        let (label, tag) = match drag {
            Dragged::Mod(n) => (n.clone(), MOVING),
            Dragged::Group(n) => (n.clone(), MOVING_GROUP),
        };
        DragGhost::new(at.x, at.y, label, tag).show(ui);
        ui.ctx().request_repaint();
    }
}

/// Ends a drag: the handle was let go over a target, and the page is told what landed where.
fn drag_end(ui: &mut egui::Ui, scratch: &mut Scratch, events: &Events) {
    let Some(at) = scratch.dropped.take() else {
        return;
    };
    let Some(drag) = scratch.drag.take() else {
        return;
    };
    let _ = ui;
    if let Some(target) = target_at(&scratch.rects, at)
        && let Some(event) = drop_event(&drag, &target)
    {
        events.push(event);
    }
}

fn managed_group(ui: &mut egui::Ui, g: &ManagedView, list: &ListView, events: &Events) {
    let mut open = g.open;
    let was = open;
    let (x, of) = (g.x, g.of);
    let out = Group::new(BUILT_IN)
        .parts(list_parts(ui))
        .open(&mut open)
        .chip(move |ui| {
            Chip::of(x, of, ENABLED).show(ui);
        })
        .ctl(|ui| {
            Status::new()
                .kind(StatusKind::Lock)
                .title(BUILT_IN_LOCK)
                .show(ui);
        })
        .show(ui, |ui| {
            for (i, b) in g.builtin.iter().enumerate() {
                builtin_row(ui, b, i + 1);
            }
            for row in &g.lod {
                lod_row(ui, row, list, events);
            }
        });
    if open != was || out.response.changed() && !list.filtered {
        events.push(Event::Fold(MANAGED_FOLD.to_owned()));
    }
}

fn builtin_row(ui: &mut egui::Ui, b: &BuiltinRow, num: usize) {
    ui.push_id(("mods-builtin", &b.name), |ui| {
        let mut row = Row::new()
            .grip(Grip::Off)
            .num(num)
            .name(b.name.clone())
            .note(b.what.clone())
            .sw_slot(|ui| {
                Status::new()
                    .kind(StatusKind::Lock)
                    .title(ALWAYS_ON)
                    .show(ui);
            });
        if b.wip {
            row = row.tags_slot(|ui| {
                Tag::new(super::IN_PROGRESS)
                    .tone(Some(crate::ui::types::Tone::Info))
                    .show(ui);
            });
        }
        row.show(ui);
    });
}

fn lod_row(ui: &mut egui::Ui, row: &LodRow, list: &ListView, events: &Events) {
    ui.push_id(("mods-lod", &row.name), |ui| {
        let mut on = row.on;
        let label = TOGGLED
            .replace("{name}", &row.name)
            .replace("{state}", state_word(row.on));
        let name = row.name.clone();
        let out = Row::new()
            .icon(IconName::Lod)
            .grip(Grip::Off)
            .num("")
            .name(row.name.clone())
            .dim(!row.on)
            .click(true)
            .chev(Chev::Yes)
            .open(row.open)
            .meta([row.when.clone().unwrap_or_default()])
            .tags_slot(|ui| {
                for tag in &row.tags {
                    tag_of(ui, tag);
                }
            })
            .sw_slot(|ui| {
                if Switch::new(&mut on, label.clone())
                    .dis(list.busy)
                    .show(ui)
                    .changed()
                {
                    events.push(Event::Toggle(name.clone(), on));
                }
            })
            .detail(|ui| {
                Detail::new(row.detail.clone())
                    .acts(|ui| {
                        if Button::new()
                            .kind(ButtonKind::Ghost)
                            .icon(IconName::Refresh)
                            .label(super::REGENERATE)
                            .title(REGENERATE_GROUP)
                            .show(ui)
                            .clicked()
                        {
                            events.push(Event::Regenerate);
                        }
                        if Button::new()
                            .kind(ButtonKind::Ghost)
                            .icon(IconName::Trash)
                            .label(super::DELETE)
                            .title(DELETE_GENERATED)
                            .dis(list.busy)
                            .show(ui)
                            .clicked()
                        {
                            events.push(Event::DeleteGenerated(row.name.clone()));
                        }
                    })
                    .show(ui);
            })
            .show(ui);
        if out.open {
            events.push(Event::Open(row.name.clone()));
        }
    });
}

#[allow(clippy::too_many_lines)] // one group of the demo, part by part
fn ttw_group(ui: &mut egui::Ui, g: &TtwView, list: &ListView, events: &Events) {
    let mut open = g.open;
    let was = open;
    let (x, of) = (g.x, g.of);
    let mut on = g.on;
    let label = TOGGLED
        .replace("{name}", TTW_TITLE)
        .replace("{state}", state_word(g.on));
    let switch_label = if g.on {
        super::TTW_SWITCH_ON.to_owned()
    } else {
        super::TTW_SWITCH_OFF.to_owned()
    };
    let installed = g.installed;
    let out = Group::new(TTW_TITLE)
        .parts(list_parts(ui))
        .open(&mut open)
        .chip(move |ui| {
            Chip::of(x, of, ENABLED).show(ui);
        })
        .ctl(|ui| {
            if installed {
                let mut checked = Checked::from(g.on);
                if Switch::tri(&mut checked, switch_label.clone())
                    .dis(!g.can_toggle)
                    .show(ui)
                    .changed()
                {
                    events.push(Event::Toggle(
                        raul_ui_model::pages::home::TTW_MOD.to_owned(),
                        !g.on,
                    ));
                }
            } else {
                Status::new()
                    .kind(StatusKind::Lock)
                    .title(BUILT_IN_LOCK)
                    .show(ui);
            }
        })
        .show(ui, |ui| {
            if !g.installed {
                ui.push_id("mods-ttw-missing", |ui| {
                    Row::new()
                        .icon(IconName::Ttw)
                        .grip(Grip::Off)
                        .num(1)
                        .name(TTW_TITLE)
                        .meta([g.sub.clone()])
                        .tags_slot(|ui| {
                            for tag in &g.tags {
                                tag_of(ui, tag);
                            }
                            if Button::new()
                                .sm(true)
                                .icon(IconName::Plus)
                                .label(TTW_GROUP_INSTALL)
                                .show(ui)
                                .clicked()
                            {
                                events.push(Event::InstallTtw);
                            }
                        })
                        .show(ui);
                });
                return;
            }
            ui.push_id("mods-ttw", |ui| {
                let toggle = Checked::from(g.on);
                let mut checked = toggle;
                let name = raul_ui_model::pages::home::TTW_MOD;
                let out = Row::new()
                    .grip(Grip::Off)
                    .num(1)
                    .name(TTW_TITLE)
                    .dim(!g.on)
                    .meta([g.version.clone()])
                    .click(true)
                    .chev(Chev::Yes)
                    .open(g.row_open)
                    .tags_slot(|ui| {
                        for tag in &g.tags {
                            tag_of(ui, tag);
                        }
                    })
                    .sw_slot(|ui| {
                        if Switch::tri(&mut checked, label.clone())
                            .dis(!g.can_toggle)
                            .show(ui)
                            .changed()
                        {
                            on = !g.on;
                            events.push(Event::Toggle(name.to_owned(), on));
                        }
                    })
                    .detail(|ui| {
                        Detail::new(g.detail.clone()).show(ui);
                    })
                    .show(ui);
                if out.open {
                    events.push(Event::Open(name.to_owned()));
                }
            });
            for (i, (n, file)) in g.parts.iter().enumerate() {
                ui.push_id(("mods-ttw-part", n), |ui| {
                    let mut shown = Checked::from(g.on);
                    Row::new()
                        .grip(Grip::Off)
                        .num(i + 2)
                        .name(n.clone())
                        .dim(!g.on)
                        .meta([file.clone()])
                        .tags_slot(|ui| {
                            Tag::new(TTW_FOLLOWS).show(ui);
                        })
                        .sw_slot(|ui| {
                            Switch::tri(
                                &mut shown,
                                TOGGLED
                                    .replace("{name}", n)
                                    .replace("{state}", state_word(g.on)),
                            )
                            .dis(true)
                            .show(ui);
                        })
                        .show(ui);
                });
            }
            for (i, (n, file)) in g.locked.iter().enumerate() {
                ui.push_id(("mods-ttw-locked", n), |ui| {
                    Row::new()
                        .grip(Grip::Off)
                        .num(g.parts.len() + i + 2)
                        .name(n.clone())
                        .dim(!g.on)
                        .meta([file.clone()])
                        .sw_slot(|ui| {
                            Status::new()
                                .kind(StatusKind::Lock)
                                .title(ALWAYS_ON_TTW)
                                .show(ui);
                        })
                        .show(ui);
                });
            }
        });
    if open != was || out.response.changed() && !list.filtered {
        events.push(Event::Fold(super::TTW_FOLD.to_owned()));
    }
}

/// The place of "Move to new group…" in [`row_menu`]: after Move up, Move down and a line.
const NEW_GROUP_ITEM: usize = 3;

fn row_menu(row: &RowView, list: &ListView) -> Vec<MenuItem> {
    let mut items = vec![
        MenuItem::item(ITEM_UP)
            .icon(IconName::Up)
            .dis(!row.up || list.busy),
        MenuItem::item(ITEM_DOWN)
            .icon(IconName::Down)
            .dis(!row.down || list.busy),
        MenuItem::sep(),
        MenuItem::item(MOVE_TO_NEW_GROUP)
            .icon(IconName::Plus)
            .dis(list.busy || !list.idle),
        MenuItem::sep(),
        MenuItem::head(MOVE_TO_GROUP),
    ];
    for target in &list.targets {
        let here = *target == row.group;
        items.push(
            MenuItem::item(target.clone())
                .icon(if here {
                    IconName::Check
                } else {
                    IconName::Folder
                })
                .cur(here)
                .dis(here || list.busy || !list.idle),
        );
    }
    items.push(MenuItem::sep());
    items.push(
        MenuItem::item(super::DELETE)
            .icon(IconName::Trash)
            .danger(true)
            .dis(list.busy),
    );
    items
}

/// The action an item of [`row_menu`] stands for.
fn row_action(row: &RowView, list: &ListView, pick: usize) -> Option<RowAction> {
    let items = row_menu(row, list);
    let item = items.get(pick)?;
    Some(match pick {
        0 => RowAction::Up,
        1 => RowAction::Down,
        NEW_GROUP_ITEM => RowAction::ToNewGroup,
        n if n == items.len() - 1 => RowAction::Delete,
        _ => RowAction::ToGroup(item.label.clone().unwrap_or_default()),
    })
}

#[allow(clippy::too_many_arguments)]
#[allow(clippy::similar_names, clippy::ref_option)] // the row, its list and whether it ends it
fn mod_row(
    ui: &mut egui::Ui,
    row: &RowView,
    list: &ListView,
    scratch: &mut Scratch,
    hover: &Option<Target>,
    rects: &mut Vec<(Target, egui::Rect)>,
    events: &Events,
    last: bool,
) {
    ui.push_id(("mods-row", &row.name), |ui| {
        let dragging = scratch.drag == Some(Dragged::Mod(row.name.clone()));
        if let Some(Target::Row(n, ..)) = hover
            && *n == row.name
            && matches!(&scratch.drag, Some(Dragged::Mod(m)) if *m != row.name)
        {
            DropLine::new().show(ui);
        }
        let mut checked = Checked::from(row.on);
        let label = TOGGLED
            .replace("{name}", &row.name)
            .replace("{state}", state_word(row.on));
        let items = row_menu(row, list);
        let mut pick = None;
        let mut flipped = false;
        let mut builder = Row::new()
            .grip(if row.changeable {
                Grip::Yes
            } else {
                Grip::Fixed
            })
            .num(row.place)
            .name(row.name.clone())
            .dim(!row.on)
            .meta([row.version.clone()])
            .click(true)
            .chev(Chev::Yes)
            .open(row.open)
            .last(last)
            .name_slot(|ui| {
                Hit::new(row.name.clone()).q(list.query.clone()).show(ui);
            })
            .tags_slot(|ui| {
                for tag in &row.tags {
                    tag_of(ui, tag);
                }
            })
            .detail(|ui| {
                Detail::new(row.detail.clone()).show(ui);
            });
        if dragging {
            builder = builder.cls(Cls::Dragsrc);
        }
        if row.changeable {
            builder = builder
                .reorder(mod_key(&row.name))
                .sw_slot(|ui| {
                    flipped = Switch::tri(&mut checked, label.clone())
                        .dis(list.busy)
                        .show(ui)
                        .changed();
                })
                .menu_slot(|ui| {
                    pick = More::new(&items, GROUP_OPTIONS.replace("{name}", &row.name))
                        .show(ui)
                        .pick;
                });
        } else {
            builder = builder.sw_slot(|ui| {
                Status::new()
                    .kind(StatusKind::Lock)
                    .title(ALWAYS_ON)
                    .show(ui);
            });
        }
        let out = builder.show(ui);
        rects.push((
            Target::Row(row.name.clone(), row.group.clone(), row.place),
            out.response.rect,
        ));
        if out.open {
            events.push(Event::Open(row.name.clone()));
        }
        if flipped {
            events.push(Event::Toggle(row.name.clone(), !row.on));
        }
        if let Some(pick) = pick
            && let Some(action) = row_action(row, list, pick)
        {
            events.push(Event::RowMenu(row.name.clone(), action));
        }
        match out.moved {
            Some(Move::Up) if row.up => {
                events.push(Event::RowMenu(row.name.clone(), RowAction::Up));
            }
            Some(Move::Down) if row.down => {
                events.push(Event::RowMenu(row.name.clone(), RowAction::Down));
            }
            _ => {}
        }
        if let Some(grip) = out.grip {
            if grip.drag_started() {
                scratch.drag = Some(Dragged::Mod(row.name.clone()));
            }
            if grip.drag_stopped() {
                scratch.dropped = ui.ctx().pointer_latest_pos();
            }
        }
    });
}

fn group_menu(g: &GroupView, busy: bool) -> Vec<MenuItem> {
    vec![
        MenuItem::item(grouping::MENU_RENAME)
            .icon(IconName::Edit)
            .dis(busy),
        MenuItem::item(grouping::MENU_MOVE_UP)
            .icon(IconName::Up)
            .dis(busy || !g.up),
        MenuItem::item(grouping::MENU_MOVE_DOWN)
            .icon(IconName::Down)
            .dis(busy || !g.down),
        MenuItem::sep(),
        MenuItem::item(grouping::MENU_DELETE)
            .icon(IconName::Trash)
            .danger(true)
            .title(g.delete_note.clone())
            .dis(busy),
    ]
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines, clippy::ref_option)] // the group of the demo, part by part
fn user_group(
    ui: &mut egui::Ui,
    g: &GroupView,
    list: &ListView,
    scratch: &mut Scratch,
    hover: &Option<Target>,
    rects: &mut Vec<(Target, egui::Rect)>,
    events: &Events,
) {
    ui.push_id(("mods-group-card", &g.title), |ui| {
        let dragging_mod = matches!(scratch.drag, Some(Dragged::Mod(_)));
        let dragging_group = scratch.drag == Some(Dragged::Group(g.title.clone()));
        let over_group = matches!(hover, Some(Target::Group(t)) if *t == g.title)
            || matches!(hover, Some(Target::Row(_, t, _)) if *t == g.title);
        if matches!(&scratch.drag, Some(Dragged::Group(n)) if *n != g.title) && over_group {
            DropLine::new().show(ui);
        }
        let mut open = g.open;
        let was = open;
        let mut checked = g.switch.unwrap_or(Checked::Off);
        let items = group_menu(g, list.busy || !list.idle);
        let mut pick = None;
        let mut flipped = false;
        let card = ui.scope(|ui| {
            let mut group = Group::new(g.title.clone())
                .parts(list_parts(ui))
                .open(&mut open)
                .lifted(dragging_group)
                .drop(dragging_mod && over_group && !g.open && !g.rows.is_empty())
                .chip(|ui| {
                    Chip::of(g.x, g.of, ENABLED).warn(g.warn).show(ui);
                });
            if !g.ungrouped {
                group = group.grip(group::Grip::Yes).reorder(group_key(&g.title));
            }
            if g.switch.is_some() {
                group = group.ctl(|ui| {
                    flipped = Switch::tri(&mut checked, ALL_IN.replace("{name}", &g.title))
                        .dis(list.busy)
                        .show(ui)
                        .changed();
                });
            }
            if !g.ungrouped {
                group = group.menu(|ui| {
                    pick = More::new(&items, GROUP_OPTIONS.replace("{name}", &g.title))
                        .show(ui)
                        .pick;
                });
            }
            group.show(ui, |ui| {
                let n = g.rows.len();
                let dragged = scratch.drag.clone();
                let mut gaps = Vec::new();
                rows::windowed_with(
                    ui,
                    ("mods-rows", &g.title),
                    &g.rows,
                    |row| row.name.clone(),
                    |row| row.open || dragged == Some(Dragged::Mod(row.name.clone())),
                    |ui, i, row| mod_row(ui, row, list, scratch, hover, rects, events, i + 1 == n),
                    |_, row, rect| {
                        gaps.push((
                            Target::Row(row.name.clone(), row.group.clone(), row.place),
                            rect,
                        ));
                    },
                );
                rects.extend(gaps);
                if g.rows.is_empty()
                    && let Some(text) = &g.empty
                {
                    let over = dragging_mod && over_group;
                    Empty::new(if over {
                        DROP_HERE.to_owned()
                    } else {
                        text.clone()
                    })
                    .drop(dragging_mod)
                    .over(over)
                    .show(ui);
                }
            })
        });
        let out = card.inner;
        rects.push((Target::Group(g.title.clone()), card.response.rect));
        if open != was && !list.filtered {
            events.push(Event::Fold(g.title.clone()));
        }
        if flipped {
            events.push(Event::GroupSwitch(g.title.clone()));
        }
        if let Some(pick) = pick {
            let action = match pick {
                0 => Some(GroupAction::Rename),
                1 => Some(GroupAction::Up),
                2 => Some(GroupAction::Down),
                4 => Some(GroupAction::Delete),
                _ => None,
            };
            if let Some(action) = action {
                events.push(Event::GroupMenu(g.title.clone(), action));
            }
        }
        match out.moved {
            Some(Move::Up) => events.push(Event::MoveGroup(g.title.clone(), true)),
            Some(Move::Down) => events.push(Event::MoveGroup(g.title.clone(), false)),
            None => {}
        }
        if let Some(grip) = out.grip {
            if grip.drag_started() {
                scratch.drag = Some(Dragged::Group(g.title.clone()));
            }
            if grip.drag_stopped() {
                scratch.dropped = ui.ctx().pointer_latest_pos();
            }
        }
    });
}

fn unlisted_group(ui: &mut egui::Ui, g: &UnlistedView, events: &Events) {
    ui.push_id("mods-unlisted", |ui| {
        Text::new()
            .text(g.info.clone())
            .spacing(Spacing::Note)
            .show(ui);
        Group::new(g.title.clone())
            .parts(RowParts {
                tags: Some(Track::Px(200.0)),
                meta: vec![Track::Px(200.0)],
                sw: true,
                ..RowParts::default()
            })
            .show(ui, |ui| {
                let n = g.rows.len();
                for (i, m) in g.rows.iter().enumerate() {
                    ui.push_id(("mods-unlisted-row", &m.name), |ui| {
                        let mut on = false;
                        let elsewhere = if m.listed_in.is_empty() {
                            String::new()
                        } else {
                            super::UNLISTED_ELSEWHERE.replace("{profiles}", &m.listed_in.join(", "))
                        };
                        Row::new()
                            .name(m.name.clone())
                            .meta([elsewhere])
                            .last(i + 1 == n)
                            .tags_slot(|ui| {
                                if !m.plugins.is_empty() {
                                    Tag::new(super::UNLISTED_PLUGINS)
                                        .tone(Some(crate::ui::types::Tone::Warn))
                                        .show(ui)
                                        .on_hover_text(super::UNLISTED_PLUGINS_HOVER);
                                }
                            })
                            .sw_slot(|ui| {
                                if Switch::new(&mut on, ADD.replace("{name}", &m.name))
                                    .dis(!g.can_add || !m.plugins.is_empty())
                                    .show(ui)
                                    .changed()
                                    && on
                                {
                                    events.push(Event::Adopt(m.name.clone()));
                                }
                            })
                            .show(ui);
                    });
                }
            });
    });
}

// ---------------------------------------------------------------------------------------------------------------
// What floats over the page

/// The open dialog, over the window.
pub fn over(ui: &mut egui::Ui, dialog: &DialogView, scratch: &mut Scratch, events: &Events) {
    let answer = match dialog {
        DialogView::Remove(c) | DialogView::Group(c) | DialogView::Others(c) => {
            confirm::show(ui, c).map(|a| match a {
                confirm::Answer::Ok => Answer::Ok,
                confirm::Answer::Cancel => Answer::Cancel,
            })
        }
        DialogView::Name => scratch.name.as_mut().and_then(|n| {
            name::show(ui, n).map(|a| match a {
                name::Answer::Ok => Answer::Ok,
                name::Answer::Cancel => Answer::Cancel,
            })
        }),
    };
    if let Some(answer) = answer {
        events.push(Event::Answer(answer));
    }
}

/// The size of the room the page keeps under its last row while the unsaved bar floats over it, so New group stays
/// reachable.
pub const BAR_ROOM: f32 = tokens::BTN_H * 2.0 + tokens::GAP_L;

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    fn bar_with(stable: Option<bool>) -> BarView {
        BarView {
            stable,
            on: 2,
            all: 3,
            status: None,
            undo: None,
            can_install: true,
            install_ready: true,
            query: String::new(),
            filter: Filter::All,
            counts: [3, 2, 1, 0],
            busy: false,
        }
    }

    /// The page bar of `stable` drawn in a window `width` wide.
    fn drawn(stable: Option<bool>, width: f32) -> egui_kittest::Harness<'static> {
        let view = bar_with(stable);
        let events = Events::default();
        let mut h = egui_kittest::Harness::builder()
            .with_size([width, 200.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                bar(ui, &view, false, &events);
            });
        h.run_steps(6);
        h
    }

    #[test]
    fn the_bar_says_tested_stable_or_not_tested_yet_after_the_title_and_nothing_while_no_mod_is_on()
    {
        // The demo's `ModsPage.vue`: a status chip after the title once a mod is on.
        let tested = drawn(Some(true), 1000.0);
        assert!(tested.query_by_label(TESTED).is_some());
        assert!(tested.query_by_label(NOT_TESTED).is_none());
        let untested = drawn(Some(false), 1000.0);
        assert!(untested.query_by_label(NOT_TESTED).is_some());
        assert!(untested.query_by_label(TESTED).is_none());
        let none = drawn(None, 1000.0);
        assert!(none.query_by_label(TESTED).is_none() && none.query_by_label(NOT_TESTED).is_none());
    }
}
