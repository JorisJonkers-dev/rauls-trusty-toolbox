// SPDX-License-Identifier: GPL-3.0-only
//! Draws the LOD page from [`View`] with the `ui` components (`FarPage.vue`) and answers with [`Event`]s. It holds no
//! state of the page's own.

use super::view::{
    BarView, BodyView, BuildView, Content, Event, HeroView, HistoryView, PluginsView, QualityView,
    SettingsView, Tab, TypesView, View,
};
use crate::pages::lod_settings::ui::{self as tune, Acts};
use crate::pages::parts::page_acts;
use crate::ui::bar::Bar;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::chip::Chip;
use crate::ui::empty::Empty;
use crate::ui::grid::{RowParts, Track};
use crate::ui::group::Group;
use crate::ui::lod_hero::LodHero;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::row::Row;
use crate::ui::select::Select;
use crate::ui::set_row::SetRow;
use crate::ui::set_section::SetSection;
use crate::ui::settings::Settings;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tabs::Tab as TabItem;
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::time_bar::TimeBar;
use crate::ui::tokens;
use crate::ui::types::{IconName, Sev, Tone};
use eframe::egui;
use raul_ui_model::pages::lod_quality::PRESETS;
use raul_ui_model::pages::lod_settings::Field;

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

/// The width of a window under which the status of the bar is its mark alone, and the rows of the types have no
/// bar.
const NARROW: f32 = 560.0;

/// The size of the room the page keeps under its last row while the unsaved bar floats over it.
pub const BAR_ROOM: f32 = tokens::BTN_H * 2.0 + tokens::GAP_L;

/// The width of the bar of a type's row.
const TYPE_BAR: f32 = 220.0;

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, state, the actions and the tabs.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, events: &Events) {
    let narrow = ui.available_width() < NARROW;
    let tabs: Vec<TabItem> = Tab::ALL
        .iter()
        .map(|t| {
            let item = TabItem::new(t.id(), t.label());
            match t {
                Tab::Plugins => match &bar.plugins_dot {
                    Some(why) => item.dot(Sev::Warn, why.clone()),
                    None => item,
                },
                Tab::History if bar.history_count => item.n(1),
                _ => item,
            }
        })
        .collect();
    let mut cur = Some(bar.tab.id().to_owned());
    let main = bar.main.as_ref().map(|(_, act)| act);
    let rest: Vec<page_acts::Act> = bar.rest.iter().map(|(_, act)| act.clone()).collect();
    let mut pressed = page_acts::Pressed::default();
    let mut advanced = false;
    let mut out = PageBar::new(crate::catalogue::PAGE_LOD)
        .icon(IconName::Lod)
        .tabs(&tabs, &mut cur);
    if let Some(status) = &bar.status {
        out = match status.kind {
            Some(kind) => out.status_slot(move |ui| {
                let s = Status::new().kind(kind);
                if narrow {
                    s.title(status.label.clone()).show(ui);
                } else {
                    s.label(status.label.clone()).show(ui);
                }
            }),
            None => out.status(status.label.clone()),
        };
        if bar.checking && !narrow {
            out = out.note(super::CHECKING_HINT);
        }
    }
    let shown = bar.advanced;
    if main.is_some() || !rest.is_empty() || shown.is_some() {
        out = out.actions(|ui| {
            if let Some(on) = shown {
                advanced = Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .icon(if on {
                        IconName::Check
                    } else {
                        IconName::Sliders
                    })
                    .label(super::view::SHOW_ADVANCED)
                    .pressed(on)
                    .show(ui)
                    .clicked();
            }
            pressed = page_acts::show(ui, main, &rest, false);
        });
    }
    out.show(ui);
    if advanced {
        events.push(Event::Advanced);
    }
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
    if let Some(tab) = cur.as_deref().and_then(Tab::of)
        && tab != bar.tab
    {
        events.push(Event::Tab(tab));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page. `drafts` are the texts of the advanced settings, which the fields edit in place.
pub fn body(ui: &mut egui::Ui, view: &View, drafts: &mut [Field], events: &Events, acts: &Acts) {
    let tab = match &view.body {
        BodyView::NoInstance => {
            Text::new()
                .text(super::NO_INSTANCE)
                .spacing(Spacing::Note)
                .show(ui);
            if Button::new().label(super::OPEN_SETTINGS).show(ui).clicked() {
                events.push(Event::OpenSettings);
            }
            return;
        }
        BodyView::Tab(tab) => tab,
    };
    // Every part that comes and goes is a scope of its own, drawn or not: egui numbers the widgets of a `Ui` as they
    // are added, so a part that leaves would renumber every part after it.
    ui.push_id("lod-problem", |ui| {
        if let Some(problem) = &tab.problem {
            Notice::new(NoticeKind::Err, problem.what.clone())
                .inline(true)
                .details(problem.details.clone())
                .show(ui);
        }
    });
    ui.push_id("lod-retry", |ui| {
        if tab.retry && Button::new().label(super::RETRY).show(ui).clicked() {
            events.push(Event::RetryPlan);
        }
    });
    match &tab.content {
        Content::Build(build) => build_tab(ui, build),
        Content::Settings(settings) => settings_tab(ui, settings, drafts, events, acts),
        Content::Plugins(plugins) => plugins_tab(ui, plugins, events),
        Content::History(history) => history_tab(ui, history.as_ref()),
    }
}

fn build_tab(ui: &mut egui::Ui, view: &BuildView) {
    if view.reading {
        Empty::new(super::STATE_PLANNING).loading(true).show(ui);
        return;
    }
    ui.push_id("lod-hero", |ui| {
        if let Some(hero) = &view.hero {
            hero_card(ui, hero);
        }
    });
    ui.push_id("lod-types", |ui| {
        if let Some(types) = &view.types {
            types_group(ui, types);
        }
    });
}

fn hero_card(ui: &mut egui::Ui, h: &HeroView) {
    let mut card = LodHero::new(h.st, h.q).head(h.head.clone());
    if let Some(sub) = &h.sub {
        card = card.sub(sub.clone());
    }
    if !h.facts.is_empty() {
        card = card.facts(h.facts.clone());
    }
    if let Some((kind, label)) = &h.chip {
        let (kind, label) = (*kind, label.clone());
        card = card.chip(move |ui| {
            Status::new().kind(kind).label(label).show(ui);
        });
    }
    match &h.job {
        Some(job) => {
            let job = job.clone();
            card.show_with(ui, move |ui| {
                TimeBar::of(job).show(ui);
            });
        }
        None => {
            card.show(ui);
        }
    }
}

fn types_group(ui: &mut egui::Ui, view: &TypesView) {
    let narrow = ui.available_width() < NARROW;
    let parts = RowParts {
        bar: (!narrow).then_some(Track::Px(TYPE_BAR)),
        acts: Some(Track::MaxContent),
        ..RowParts::default()
    };
    let chip = view.chip.clone();
    Group::new(super::view::TYPES_TITLE)
        .parts(parts)
        .foldable(false)
        .chip(move |ui| {
            Chip::label(chip).show(ui);
        })
        .show(ui, |ui| {
            let n = view.rows.len();
            for (i, r) in view.rows.iter().enumerate() {
                ui.push_id(("lod-type", r.name), |ui| {
                    let (p, kind, text) = (r.p, r.kind, r.text);
                    let mut row = Row::new().name(r.name).last(i + 1 == n);
                    if !narrow {
                        row = row.bar_slot(move |ui| {
                            Bar::new().p(p).show(ui);
                        });
                    }
                    row.acts_slot(move |ui| {
                        Status::new().kind(kind).label(text).show(ui);
                    })
                    .show(ui);
                });
            }
        });
}

fn settings_tab(
    ui: &mut egui::Ui,
    view: &SettingsView,
    drafts: &mut [Field],
    events: &Events,
    acts: &Acts,
) {
    Settings::new().show(ui, |ui| {
        quality(ui, &view.quality, events);
        tune::show(ui, &view.tune, drafts, acts);
    });
}

fn quality(ui: &mut egui::Ui, q: &QualityView, events: &Events) {
    SetSection::new(super::SECTION_QUALITY).show(ui, |ui| {
        let mut value = q.value.clone();
        let mut row = SetRow::new(super::view::PRESET).help(q.help.clone());
        if let Some(status) = &q.status {
            row = row.need(status.clone());
        }
        if let Some(err) = &q.err {
            row = row.err(err.clone());
        }
        row.show_with(ui, |ui| {
            if q.err.is_some()
                && Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .label(super::RETRY)
                    .show(ui)
                    .clicked()
            {
                events.push(Event::RetrySettings);
            }
            Select::new(&mut value, q.opts.clone(), super::view::LOD_QUALITY)
                .dis(!q.enabled)
                .show(ui);
        });
        if value != q.value
            && let Some(row) = PRESETS.iter().find(|r| r.name == value)
        {
            events.push(Event::Preset(row.preset));
        }
        SetRow::new(super::view::SIZE_AND_TIME)
            .title(q.estimate_hover)
            .show_with(ui, |ui| {
                Text::new().text(q.estimate.clone()).show(ui);
            });
        if let Some(size) = &q.last_build {
            SetRow::new(super::view::LAST_BUILD_ROW).show_with(ui, |ui| {
                Tag::new(size.clone()).tone(Tone::Muted).show(ui);
            });
        }
    });
}

fn plugins_tab(ui: &mut egui::Ui, view: &PluginsView, events: &Events) {
    let parts = RowParts {
        lead: Some(Track::Px(24.0)),
        ..RowParts::default()
    };
    let chip = view.chip.clone();
    Group::new(view.title.clone())
        .parts(parts)
        .foldable(false)
        .chip(move |ui| {
            if let Some(chip) = chip {
                Chip::label(chip).show(ui);
            }
        })
        .show(ui, |ui| {
            for (name, words) in &view.left {
                ui.push_id(("lod-left", name), |ui| {
                    Row::new()
                        .name(name.clone())
                        .sub(words.clone())
                        .mono(true)
                        .lead_slot(|ui| {
                            Status::new().kind(StatusKind::Warn).show(ui);
                        })
                        .show(ui);
                });
            }
            if view.left.is_empty() {
                Row::new()
                    .name(super::view::PLUGINS_ALL)
                    .last(true)
                    .lead_slot(|ui| {
                        Status::new().kind(StatusKind::Ok).show(ui);
                    })
                    .show(ui);
            }
        });
    if !view.left.is_empty() {
        ui.horizontal(|ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(super::MASTERS_LOAD_ORDER)
                .show(ui)
                .clicked()
            {
                events.push(Event::OpenLoadOrder);
            }
            if Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(super::MASTERS_COLLECTIONS)
                .show(ui)
                .clicked()
            {
                events.push(Event::OpenCollections);
            }
        });
    }
}

fn history_tab(ui: &mut egui::Ui, view: Option<&HistoryView>) {
    let Some(build) = view else {
        Empty::new(super::view::NO_BUILD).show(ui);
        return;
    };
    let parts = RowParts {
        lead: Some(Track::Px(24.0)),
        tags: Some(Track::Px(90.0)),
        meta: vec![Track::Px(90.0)],
        ..RowParts::default()
    };
    Group::new(super::view::BUILDS)
        .parts(parts)
        .foldable(false)
        .show(ui, |ui| {
            Row::new()
                .name(build.name.clone())
                .sub(build.ago.clone())
                .meta(build.size.iter().cloned())
                .last(true)
                .lead_slot(|ui| {
                    Status::new().kind(StatusKind::Ok).show(ui);
                })
                .tags_slot(|ui| {
                    Tag::new(super::view::CURRENT).tone(Tone::Acc).show(ui);
                })
                .show(ui);
        });
}
