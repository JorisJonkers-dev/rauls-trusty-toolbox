// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Load order page from [`View`] with the `ui` components (`LoadPage.vue`) and answers with [`Event`]s. It
//! holds no state of the page's own but what a drag needs between frames: the handle that is held, and where the
//! rows were drawn the frame before.

use super::view::{
    BarView, BodyView, Event, ListView, LockedView, MovesView, PluginsView, RowView, View,
};
use crate::pages::parts::{page_acts, rec_snack};
use crate::ui::button::Button;
use crate::ui::chip::Chip;
use crate::ui::drag_ghost::DragGhost;
use crate::ui::drop_line::DropLine;
use crate::ui::empty::Empty;
use crate::ui::grid::{RowParts, Track};
use crate::ui::group::Group;
use crate::ui::hit::Hit;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::row::{Cls, Grip, Move, Row};
use crate::ui::search::Search;
use crate::ui::seg::{Opt, Seg};
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::switch::Switch;
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::tokens;
use crate::ui::types::IconName;
use eframe::egui;
use raul_ui_model::pages::load_order::{Filter, Place};

crate::texts!(TEXTS {
    FILTER = "Filter";
    TESTED = "Tested stable";
    NOT_TESTED = "Not tested yet";
    MOVING = "Moving";
    SWITCHED = "{name} {state}";
    ON = "on";
    OFF = "off";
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

/// The width of a list under which the columns of the tags and the number are left out.
const NARROW_LIST: f32 = 560.0;

/// The size of the room the page keeps under its last row while the unsaved bar floats over it.
pub const BAR_ROOM: f32 = tokens::BTN_H * 2.0 + tokens::GAP_L;

/// The state of a drag that lives between frames.
#[derive(Debug, Default)]
pub struct Scratch {
    /// The plugin whose handle is held.
    pub drag: Option<String>,
    /// Where the rows were drawn the frame before: for the drop line and for where a drop lands.
    pub rects: Vec<(String, egui::Rect)>,
    /// The handle was let go this frame, with the pointer here.
    pub dropped: Option<egui::Pos2>,
}

/// The key of the name of a plugin's row, which takes the keyboard focus.
pub fn plugin_key(name: &str) -> egui::Id {
    egui::Id::unique(("load-order-plugin", name))
}

/// Where a plugin dropped at height `y` goes: next to the plugin of `rects` (the rows shown, top to bottom) that
/// follows the drop, or after the last one; `None` when that is where it already is.
pub fn drop_target(rects: &[(String, egui::Rect)], name: &str, y: f32) -> Option<Place> {
    let others: Vec<&(String, egui::Rect)> = rects.iter().filter(|(n, _)| n != name).collect();
    let before = others.iter().filter(|(_, r)| r.center().y < y).count();
    let now = rects.iter().position(|(n, _)| n == name)?;
    if before == now {
        return None;
    }
    match others.get(before) {
        Some((other, _)) => Some(Place::Before(other.clone())),
        None => others.last().map(|(other, _)| Place::After(other.clone())),
    }
}

fn state_word(on: bool) -> &'static str {
    if on { ON } else { OFF }
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, state, the actions, the search and the filter.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, events: &Events) {
    let mut query = bar.search.as_ref().map(|s| s.query.clone());
    let current = bar.search.as_ref().map_or("all", |s| match s.filter {
        Filter::All => "all",
        Filter::OutOfOrder => "ooo",
    });
    let mut chosen = current.to_owned();
    let narrow = ui.available_width() < NARROW_LIST;
    let mut pressed = page_acts::Pressed::default();
    let main = bar.main.as_ref().map(|(_, act)| act);
    let rest: Vec<page_acts::Act> = bar.rest.iter().map(|(_, act)| act.clone()).collect();
    let mut out = PageBar::new(crate::catalogue::PAGE_LOAD_ORDER).icon(IconName::Load);
    if let Some(stable) = bar.stable {
        out = out.chips(move |ui| {
            let status = Status::new().kind(if stable {
                StatusKind::Ok
            } else {
                StatusKind::Warn
            });
            let words = if stable { TESTED } else { NOT_TESTED };
            if narrow {
                status.title(words).show(ui);
            } else {
                status.label(words).show(ui);
            }
        });
    }
    // A narrow window has no room on the line for the count: the states are icons, and their words are on hover.
    out = out.status_slot(|ui| {
        if !narrow {
            ui.label(&bar.counts);
        }
        for (kind, words) in &bar.statuses {
            let status = Status::new().kind(*kind).inline(!narrow);
            if narrow {
                status.title(words.clone()).show(ui);
            } else {
                status.label(words.clone()).show(ui);
            }
        }
    });
    if main.is_some() || !rest.is_empty() {
        out = out.actions(|ui| {
            pressed = page_acts::show(ui, main, &rest, false);
        });
    }
    if let Some(search) = &bar.search {
        let opts = [
            Opt::new("all", super::FILTER_ALL).count(search.counts[0]),
            Opt::new("ooo", search.second).count(search.counts[1]),
        ];
        let query = query.as_mut().expect("a search has its text");
        out = out
            .search(|ui| {
                Search::new(query, super::SEARCH_HINT)
                    .ph(super::SEARCH_HINT)
                    .show(ui);
            })
            .filters(|ui| {
                Seg::new(&mut chosen, opts, FILTER).show(ui);
            });
    }
    out.show(ui);
    if pressed.main
        && let Some((act, _)) = &bar.main
    {
        events.push(Event::Do(*act));
    }
    if let Some(at) = pressed.pick
        && let Some((act, _)) = bar.rest.get(at)
    {
        events.push(Event::Do(*act));
    }
    if let (Some(query), Some(search)) = (query, &bar.search) {
        if query != search.query {
            events.push(Event::Query(query));
        }
        if chosen != current {
            events.push(Event::Filter(if chosen == "ooo" {
                Filter::OutOfOrder
            } else {
                Filter::All
            }));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page.
pub fn body(ui: &mut egui::Ui, view: &View, scratch: &mut Scratch, events: &Events) {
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
        BodyView::List(list) => list_body(ui, list, scratch, events),
    }
}

fn list_parts(ui: &egui::Ui) -> RowParts {
    // A narrow window has no room for the columns of the tags and the number: the rows keep their tags under their
    // names.
    let narrow = ui.available_width() < NARROW_LIST;
    RowParts {
        grip: true,
        num: !narrow,
        tags: (!narrow).then_some(Track::Px(200.0)),
        sw: true,
        ..RowParts::default()
    }
}

fn list_body(ui: &mut egui::Ui, list: &ListView, scratch: &mut Scratch, events: &Events) {
    // Every part that comes and goes is a scope of its own, drawn or not: egui numbers the widgets of a `Ui` as they
    // are added, so a part that leaves would renumber every part after it, and a row would lose the keyboard focus.
    ui.push_id("load-problem", |ui| {
        if let Some(problem) = &list.problem {
            Notice::new(NoticeKind::Err, problem.what.clone())
                .inline(true)
                .details(problem.details.clone())
                .show(ui);
        }
    });
    ui.push_id("load-note", |ui| {
        if let Some(note) = &list.note {
            let mut notice = Notice::new(note.kind, note.text.clone()).spin(note.spin);
            if let Some(details) = &note.details {
                notice = notice.details(details.clone());
            }
            notice.show(ui);
        }
    });
    ui.push_id("load-moves", |ui| {
        if let Some(moves) = &list.moves {
            moves_group(ui, moves);
            Text::new()
                .text(super::RESTORE_NOTE)
                .spacing(Spacing::Note)
                .show(ui);
        }
    });
    ui.push_id("load-snack", |ui| {
        if let Some(revert) = list.snack
            && let Some(answer) = rec_snack::show(ui, revert)
        {
            events.push(Event::Snack(answer));
        }
    });
    for locked in &list.locked {
        ui.push_id(("load-locked", locked.key), |ui| {
            locked_group(ui, locked, events);
        });
    }
    if let Some(plugins) = &list.plugins {
        ui.push_id("load-plugins", |ui| {
            plugins_group(ui, plugins, scratch, events);
        });
    }
}

fn moves_group(ui: &mut egui::Ui, moves: &MovesView) {
    Group::new(moves.title.clone())
        .parts(RowParts {
            tags: Some(Track::MaxContent),
            ..RowParts::default()
        })
        .foldable(false)
        .show(ui, |ui| {
            let n = moves.moves.len();
            for (i, m) in moves.moves.iter().enumerate() {
                ui.push_id(("load-move", &m.name), |ui| {
                    Row::new()
                        .name(m.name.clone())
                        .mono(true)
                        .last(i + 1 == n)
                        .tags_slot(|ui| {
                            Tag::new(m.tag.clone())
                                .tone(Some(crate::ui::types::Tone::Acc))
                                .icon(if m.up { IconName::Up } else { IconName::Down })
                                .show(ui);
                        })
                        .show(ui);
                });
            }
            if moves.moves.is_empty() {
                Row::new()
                    .name(super::ALREADY_SORTED_BODY)
                    .last(true)
                    .show(ui);
            }
        });
}

fn locked_group(ui: &mut egui::Ui, g: &LockedView, events: &Events) {
    let mut open = g.open;
    let was = open;
    let count = g.count.clone();
    Group::new(g.title)
        .parts(list_parts(ui))
        .open(&mut open)
        .chip(move |ui| {
            Chip::label(count).show(ui);
        })
        .ctl(|ui| {
            Status::new()
                .kind(StatusKind::Lock)
                .title(super::LOCKED_GROUP)
                .show(ui);
        })
        .show(ui, |ui| {
            let n = g.rows.len();
            for (i, (num, name)) in g.rows.iter().enumerate() {
                ui.push_id(("load-locked-row", name), |ui| {
                    Row::new()
                        .grip(Grip::Off)
                        .num(*num)
                        .name(name.clone())
                        .mono(true)
                        .last(i + 1 == n)
                        .sw_slot(|ui| {
                            Status::new()
                                .kind(StatusKind::Lock)
                                .title(super::LOCKED_HOVER.replace("{name}", name))
                                .show(ui);
                        })
                        .show(ui);
                });
            }
        });
    if open != was {
        events.push(Event::Fold(g.key));
    }
}

fn plugins_group(ui: &mut egui::Ui, g: &PluginsView, scratch: &mut Scratch, events: &Events) {
    let before = scratch.rects.clone();
    let hover = scratch
        .drag
        .as_ref()
        .zip(ui.ctx().pointer_latest_pos())
        .and_then(|(name, at)| drop_target(&before, name, at.y));
    let last = g.rows.last().map(|r| r.name.clone());
    let drawn = std::cell::RefCell::new(Vec::new());
    Group::new(super::SECTION_PLUGINS)
        .parts(list_parts(ui))
        .foldable(false)
        .chip(|ui| {
            Chip::n(g.count).show(ui);
        })
        .show(ui, |ui| {
            let n = g.rows.len();
            let dragged = scratch.drag.clone();
            crate::ui::rows::windowed_with(
                ui,
                "load-order-rows",
                &g.rows,
                |row| row.name.clone(),
                |row| dragged.as_deref() == Some(row.name.as_str()),
                |ui, i, row| {
                    let line = matches!(&hover, Some(Place::Before(n)) if *n == row.name);
                    plugin_row(ui, row, g, &mut *scratch, line, &drawn, events, i + 1 == n);
                },
                |_, row, rect| drawn.borrow_mut().push((row.name.clone(), rect)),
            );
            if let (Some(Place::After(name)), Some(last)) = (&hover, &last)
                && name == last
            {
                DropLine::new().show(ui);
            }
            if let Some(text) = &g.empty {
                Empty::new(text.clone()).show(ui);
            }
        });
    scratch.rects = drawn.into_inner();
    end_drag(ui, scratch, events);
    if let (Some(name), Some(at)) = (&scratch.drag, ui.ctx().pointer_latest_pos()) {
        DragGhost::new(at.x, at.y, name.clone(), MOVING)
            .mono(true)
            .show(ui);
        ui.ctx().request_repaint();
    }
}

/// Ends a drag: the handle was let go over the rows, and the page is told where the plugin landed.
fn end_drag(ui: &egui::Ui, scratch: &mut Scratch, events: &Events) {
    let Some(at) = scratch.dropped.take() else {
        return;
    };
    let Some(name) = scratch.drag.take() else {
        return;
    };
    ui.ctx().request_repaint();
    if let Some(to) = drop_target(&scratch.rects, &name, at.y) {
        events.push(Event::Place(name, to));
    }
}

#[allow(clippy::too_many_arguments)] // one row of the list: what it shows, what it draws into, where it reports
fn plugin_row(
    ui: &mut egui::Ui,
    row: &RowView,
    group: &PluginsView,
    scratch: &mut Scratch,
    line: bool,
    drawn: &std::cell::RefCell<Vec<(String, egui::Rect)>>,
    events: &Events,
    last: bool,
) {
    ui.push_id(("load-row", &row.name), |ui| {
        if line {
            DropLine::new().show(ui);
        }
        let lifted = scratch.drag.as_deref() == Some(row.name.as_str());
        let mut on = row.on;
        let label = SWITCHED
            .replace("{name}", &row.name)
            .replace("{state}", state_word(row.on));
        let mut builder = Row::new()
            .grip(if row.live { Grip::Yes } else { Grip::Off })
            .num(row.num)
            .name(row.name.clone())
            .mono(true)
            .dim(!row.on)
            .last(last)
            .name_slot(|ui| {
                Hit::new(row.name.clone())
                    .q(group.query.clone())
                    .font(tokens::mono(ui, 0.9 * tokens::FS))
                    .show(ui);
            })
            .tags_slot(|ui| {
                for tag in &row.tags {
                    let mut t = Tag::new(tag.label.clone()).tone(Some(tag.tone));
                    if let Some(icon) = tag.icon {
                        t = t.icon(icon);
                    }
                    t.show(ui);
                }
            })
            .sw_slot(|ui| {
                if Switch::new(&mut on, label.clone())
                    .dis(!row.live)
                    .show(ui)
                    .changed()
                {
                    events.push(Event::Toggle(row.name.clone(), on));
                }
            });
        if let Some(sub) = &row.sub {
            builder = builder.sub(sub.clone());
        }
        if !row.lines.is_empty() {
            builder = builder.extra(|ui| {
                for line in &row.lines {
                    Status::new()
                        .kind(line.kind)
                        .label(line.text.clone())
                        .wrap(true)
                        .show(ui);
                }
            });
        }
        if lifted {
            builder = builder.cls(Cls::Dragsrc);
        } else if row.moved {
            builder = builder.cls(Cls::Moved);
        }
        if row.live {
            builder = builder.reorder(plugin_key(&row.name));
        }
        let out = builder.show(ui);
        drawn
            .borrow_mut()
            .push((row.name.clone(), out.response.rect));
        let to = match out.moved {
            Some(Move::Up) => row.step.0.clone(),
            Some(Move::Down) => row.step.1.clone(),
            None => None,
        };
        if let Some(to) = to {
            events.push(Event::Place(row.name.clone(), to));
        }
        if let Some(grip) = out.grip {
            if grip.drag_started() {
                scratch.drag = Some(row.name.clone());
            }
            if grip.drag_stopped() {
                scratch.dropped = ui.ctx().pointer_latest_pos();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::view::{Do, View};
    use super::super::{CURRENT, INSTANCE, LoadOrder, listed, preview, with_sections};
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_ui_model::pages::load_order::State;

    fn view_of(state: State) -> View {
        LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })
        .current_view(None)
    }

    type Seen = (Scratch, Vec<Event>);

    fn body_of(view: View) -> egui_kittest::Harness<'static, Seen> {
        let mut h = testing::harness_state((Scratch::default(), Vec::new()), move |ui, seen| {
            let events = Events::default();
            body(ui, &view, &mut seen.0, &events);
            seen.1.extend(events.take());
        });
        h.run_steps(3);
        h
    }

    fn bar_of(view: View) -> egui_kittest::Harness<'static, Vec<Event>> {
        let mut h = testing::harness_state(Vec::new(), move |ui, seen: &mut Vec<Event>| {
            let events = Events::default();
            bar(ui, &view.bar, &events);
            seen.extend(events.take());
        });
        h.run_steps(3);
        h
    }

    fn rect(y: f32) -> egui::Rect {
        egui::Rect::from_min_size(egui::pos2(0.0, y), egui::vec2(100.0, 20.0))
    }

    #[test]
    fn a_drop_lands_before_the_row_that_follows_it_or_after_the_last() {
        let rects: Vec<(String, egui::Rect)> = ["A", "B", "C"]
            .into_iter()
            .zip([0.0, 20.0, 40.0])
            .map(|(n, y)| (n.to_owned(), rect(y)))
            .collect();
        assert_eq!(
            drop_target(&rects, "C", 5.0),
            Some(Place::Before("A".into()))
        );
        assert_eq!(
            drop_target(&rects, "A", 45.0),
            Some(Place::Before("C".into()))
        );
        assert_eq!(
            drop_target(&rects, "A", 500.0),
            Some(Place::After("C".into()))
        );
        assert_eq!(drop_target(&rects, "B", 25.0), None, "where it already is");
        assert_eq!(drop_target(&rects, "Gone", 25.0), None);
    }

    #[test]
    fn a_handle_let_go_over_the_rows_moves_the_plugin_where_it_was_dropped() {
        let rects = vec![("A".to_owned(), rect(0.0)), ("B".to_owned(), rect(20.0))];
        let mut h = testing::harness_state(
            (
                Scratch {
                    drag: Some("A".into()),
                    rects,
                    dropped: Some(egui::pos2(5.0, 100.0)),
                },
                Vec::new(),
            ),
            |ui, (scratch, seen): &mut Seen| {
                let events = Events::default();
                end_drag(ui, scratch, &events);
                seen.extend(events.take());
            },
        );
        h.run_steps(2);
        assert_eq!(
            h.state().1,
            [Event::Place("A".into(), Place::After("B".into()))]
        );
        assert!(h.state().0.drag.is_none() && h.state().0.dropped.is_none());
    }

    #[test]
    fn a_page_without_an_instance_offers_settings() {
        let mut h = body_of(LoadOrder::with(State::default()).current_view(None));
        h.get_by_label(super::super::OPEN_SETTINGS).click();
        h.run_steps(3);
        assert_eq!(h.state().1, [Event::OpenSettings]);
    }

    #[test]
    fn a_switch_reports_the_plugin_and_whether_it_is_on_now() {
        let mut h = body_of(view_of(listed(CURRENT)));
        let switches = h
            .get_all_by_role(egui::accesskit::Role::Switch)
            .map(|n| n.accesskit_node().data().label().map(str::to_owned))
            .collect::<Vec<_>>();
        assert_eq!(switches.len(), 7);
        h.get_by_role_and_label(egui::accesskit::Role::Switch, "SampleRadio.esp off")
            .click();
        h.run_steps(3);
        assert_eq!(h.state().1, [Event::Toggle("SampleRadio.esp".into(), true)]);
    }

    #[test]
    fn the_rows_of_a_preview_have_no_working_switch_and_the_moves_are_listed() {
        let h = body_of(view_of(preview()));
        let mut switches = h.get_all_by_role(egui::accesskit::Role::Switch);
        assert!(switches.all(|n| n.accesskit_node().data().is_disabled()));
        h.get_by_label("The 3 moves");
        assert!(h.query_all_by_label_contains("Up ").next().is_some());
        h.get_by_label(super::super::RESTORE_NOTE);
    }

    #[test]
    fn a_locked_section_folds_from_its_header_and_its_rows_have_no_switch() {
        let mut h = body_of(view_of(with_sections()));
        assert!(
            h.get_all_by_role(egui::accesskit::Role::Switch).count() == 3,
            "only the person's three plugins have a switch"
        );
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Unfold Base game")
            .click();
        h.run_steps(3);
        assert_eq!(h.state().1, [Event::Fold("base")]);
    }

    #[test]
    fn alt_and_the_arrows_on_a_name_move_the_plugin_one_place() {
        let mut h = body_of(view_of(listed(CURRENT)));
        let focus = |h: &egui_kittest::Harness<'static, Seen>, name: &str| {
            h.get_all_by_role_and_label(egui::accesskit::Role::Label, name)
                .find(|n| {
                    n.accesskit_node()
                        .data()
                        .supports_action(egui::accesskit::Action::Focus)
                })
                .expect("a name that takes the focus")
                .focus();
        };
        focus(&h, "SampleLighting.esp");
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
        h.run_steps(2);
        assert_eq!(
            h.state().1,
            [
                Event::Place(
                    "SampleLighting.esp".into(),
                    Place::Before("SampleQuestPack.esp".into())
                ),
                Event::Place(
                    "SampleLighting.esp".into(),
                    Place::After("SampleInterior.esp".into())
                ),
            ]
        );
    }

    #[test]
    fn dragging_a_handle_over_the_rows_shows_the_line_and_the_ghost_and_lets_go_with_a_place() {
        let mut h = body_of(view_of(listed(CURRENT)));
        let grip = h
            .get_by_role_and_label(egui::accesskit::Role::Button, "Move SampleRadio.esp")
            .rect()
            .center();
        let target = h
            .get_all_by_label("SampleLighting.esp")
            .next()
            .unwrap()
            .rect();
        h.drag_at(grip);
        h.run_steps(2);
        assert_eq!(h.state().0.drag.as_deref(), Some("SampleRadio.esp"));
        h.hover_at(egui::pos2(grip.x, target.top()));
        h.run_steps(2);
        assert!(
            h.query_all_by_label(MOVING).next().is_some(),
            "the ghost is up"
        );
        h.drop_at(egui::pos2(grip.x, target.top()));
        h.run_steps(4);
        assert!(
            h.state()
                .1
                .iter()
                .any(|e| matches!(e, Event::Place(n, Place::Before(_)) if n == "SampleRadio.esp")),
            "{:?}",
            h.state().1
        );
    }

    #[test]
    fn the_untested_bar_and_the_note_are_drawn_and_answer() {
        let mut view = view_of(preview());
        if let BodyView::List(list) = &mut view.body {
            list.snack = Some(true);
        }
        let mut h = body_of(view);
        h.get_by_label("Not now").click();
        h.run_steps(3);
        assert_eq!(h.state().1, [Event::Snack(rec_snack::Answer::NotNow)]);
    }

    #[test]
    fn the_bar_reports_its_main_action_its_menu_the_search_and_the_filter() {
        let mut state = listed(CURRENT);
        state.journal = Some("j".into());
        let mut h = bar_of(view_of(state.clone()));
        h.get_by_label(super::super::SORT).click();
        h.run_steps(3);
        h.get_by_label("More actions").click();
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::MenuItem, super::super::UNDO)
            .click();
        h.run_steps(3);
        assert_eq!(h.state()[0], Event::Do(Do::Sort));
        assert_eq!(h.state()[1], Event::Do(Do::Undo));
        let mut h = bar_of(view_of(listed(CURRENT)));
        h.get_by_role(egui::accesskit::Role::SearchInput).focus();
        h.run_steps(2);
        h.get_by_role(egui::accesskit::Role::SearchInput)
            .type_text("radio");
        h.run_steps(3);
        assert!(
            h.state()
                .iter()
                .any(|e| matches!(e, Event::Query(q) if q.contains("radio"))),
            "{:?}",
            h.state()
        );
        let mut h = bar_of(view_of(listed(CURRENT)));
        h.get_by_label("Out of order 0").click();
        h.run_steps(3);
        assert_eq!(h.state(), &[Event::Filter(Filter::OutOfOrder)]);
    }

    #[test]
    fn a_narrow_bar_keeps_the_states_as_icons_with_their_words_on_hover_and_drops_the_count() {
        let mut p = LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..listed(CURRENT)
        });
        p.untested = true;
        p.state.order_errors = None;
        p.state.current[0].masters = vec![raul_ui_model::pages::load_order::Master {
            name: CURRENT[1].to_owned(),
            present: true,
            active: true,
        }];
        let view = p.current_view(None);
        let mut h = testing::harness_state((), |ui, ()| {
            ui.allocate_ui(egui::vec2(400.0, 200.0), |ui| {
                bar(ui, &view.bar, &Events::default());
            });
        });
        h.run_steps(3);
        assert!(h.query_by_label("7 plugins \u{b7} 6 enabled").is_none());
        h.get_by_role_and_label(egui::accesskit::Role::Image, "1 out of order");
        h.get_by_role_and_label(egui::accesskit::Role::Image, "untested change");
    }

    #[test]
    fn the_bar_of_a_preview_applies_and_cancels_and_says_it_is_not_tested() {
        let mut p = LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..preview()
        });
        p.untested = true;
        let view = p.current_view(None);
        let mut h = bar_of(view);
        h.get_by_label("Not tested yet");
        h.get_by_label("Apply 3 moves").click();
        h.run_steps(3);
        h.get_by_label("More actions").click();
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::MenuItem, super::super::CANCEL)
            .click();
        h.run_steps(3);
        assert_eq!(h.state(), &[Event::Do(Do::Apply), Event::Do(Do::Cancel)]);
    }
}
