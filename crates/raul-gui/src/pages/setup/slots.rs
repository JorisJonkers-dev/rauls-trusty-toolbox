// SPDX-License-Identifier: GPL-3.0-only
//! Draws the setup wizard from its [`Snapshot`] with the `ui` components (the demo's `src/setup/*.vue` and
//! `UiSetupLayout.vue`) and answers with [`Act`]s. It holds no state: a component that edits a value in place gets
//! a copy of it (the Nexus key being typed, the search and the folds of the list of mods), and what the person did
//! is reported as an act.

use super::view::{
    Act, Body, CardView, CountRow, DoneRow, EngineView, FindView, FolderAct, GameView, InstallRow,
    LodStepView, ModsView, NavView, NoticeKind, NoticeView, PathView, ProfileView, ProgressView,
    Snapshot, StorageView, TtwView,
};
use super::{
    GET_THE_FILE, LABEL_PROFILES, LOD_BUILD, LOD_HERO_HEAD, LOD_ROW_NAME, LOD_STOP, LOW_SPACE,
    MODS_INSTALL, MODS_INSTALL_NONE, MODS_NEEDS_TTW, MODS_STOP, QUALITY_LABEL, READING,
    REQUIRED_FOR, RETRY, ROW_MODS_TTW, SECTION_QUALITY_ROW, SET_UP_ENGINE, SET_UP_ENGINE_AGAIN,
    TTW_CANCEL, TTW_SITE_HOVER, WELCOME_LEAD, WELCOME_TIME, WELCOME_TITLE,
};
use crate::pages::folders::FolderView;
use crate::pages::mod_lists::{self as collections, Event, PlanView, RowMarks};
use crate::pages::parts::{confirm, nexus_row};
use crate::ui::button::{Button, Kind as ButtonKind, Verb};
use crate::ui::choice::{Choice, ChoiceOpt, Mark};
use crate::ui::find_bar::FindBar;
use crate::ui::folder::{Folder, Space};
use crate::ui::grid::{RowParts, Track, step_row};
use crate::ui::hero::Hero;
use crate::ui::lod_hero::LodHero;
use crate::ui::notice::{Kind as UiNoticeKind, Notice};
use crate::ui::panel::Panel;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::seg::{Opt, Seg};
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::step_nav::StepNav;
use crate::ui::step_progress::StepProgress;
use crate::ui::stepper::Stepper;
use crate::ui::time_bar::TimeBar;
use crate::ui::types::{IconName, Tone};
use crate::ui::welcome_mark::WelcomeMark;
use eframe::egui;
use raul_ui_model::pages::mod_lists::Counts;
use raul_ui_model::pages::setup::Starting;
use std::collections::BTreeMap;

/// What the person did in the wizard this frame: the slots of the layout all push here, so it is shared.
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

/// What a step edits in place: its state lives in the page, not in the snapshot.
pub struct Edits<'a> {
    /// The Nexus key being typed.
    pub draft: &'a mut String,
    /// The search, the filter and the folds of the list of mods.
    pub list: &'a mut PlanView,
}

// ---------------------------------------------------------------------------------------------------------------
// The stepper and the buttons under the step

/// The stepper over the step.
pub fn bar(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    let out = Stepper::new(snap.steps.clone(), snap.cur).show(ui);
    if let Some(i) = out.go {
        acts.push(Act::Go(i));
    }
}

/// Back, Skip and Next under the step.
pub fn nav(ui: &mut egui::Ui, nav: &NavView, acts: &Acts) {
    let mut footer = StepNav::new(nav.ready).busy(nav.busy).skip(nav.skip);
    if let Some(label) = &nav.label {
        footer = footer.label(label.clone());
    }
    if let Some((held, why)) = &nav.hold {
        footer = footer.hold(*held).hold_title(why.clone());
    }
    let out = footer.show(ui);
    if out.back {
        acts.push(Act::Back);
    }
    if out.skip {
        acts.push(Act::Skip);
    }
    if out.next {
        acts.push(Act::Next);
    }
    if out.blocked {
        acts.push(Act::Blocked);
    }
}

/// What floats over the screen: the confirmation, when one is asked.
pub fn over(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    if let Some(ask) = &snap.dialog
        && let Some(answer) = confirm::show(ui, ask)
    {
        acts.push(Act::RemoveKey(answer == confirm::Answer::Ok));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The steps

/// The step on show.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, edits: &mut Edits<'_>, acts: &Acts) {
    match &snap.body {
        Body::Welcome => welcome(ui, acts),
        Body::Reading => {
            Notice::new(UiNoticeKind::Acc, READING).spin(true).show(ui);
        }
        Body::Unreadable(why) => unreadable(ui, why, acts),
        Body::Game(game) => game_step(ui, game, acts),
        Body::Storage(storage) => storage_step(ui, storage, acts),
        Body::Engine(engine) => engine_step(ui, engine, acts),
        Body::Ttw(ttw) => ttw_step(ui, ttw, acts),
        Body::Profile(profile) => profile_step(ui, profile, acts),
        Body::Mods(mods) => mods_step(ui, mods, edits, acts),
        Body::Lod(lod) => lod_step(ui, lod, acts),
        Body::Done(rows) => done_step(ui, rows),
    }
}

fn welcome(ui: &mut egui::Ui, acts: &Acts) {
    Hero::new(WELCOME_TITLE, WELCOME_LEAD)
        .note(WELCOME_TIME)
        .mark(|ui| {
            WelcomeMark::new().show(ui);
        })
        .action(|ui| {
            if Button::new()
                .kind(ButtonKind::Primary)
                .lg(true)
                .label(super::START)
                .trail(IconName::Chev)
                .show(ui)
                .clicked()
            {
                acts.push(Act::Start);
            }
        })
        .show(ui);
}

fn unreadable(ui: &mut egui::Ui, why: &str, acts: &Acts) {
    let mut retry = false;
    Notice::new(UiNoticeKind::Err, super::UNREADABLE.what)
        .details(format!("{}\n{why}", super::UNREADABLE.detail))
        .action(|ui| {
            retry = Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(RETRY)
                .show(ui)
                .clicked();
        })
        .show(ui);
    if retry {
        acts.push(Act::Retry);
    }
}

/// A search bar under a folder.
fn find_bar(ui: &mut egui::Ui, find: &FindView) {
    FindBar::new(find.p, find.places.clone(), find.fail.clone())
        .ok(find.ok.clone())
        .show(ui);
}

/// The extra buttons of a folder.
type Extra<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// A folder with its search bar and its `extra` buttons; what was done in it goes to `acts`.
fn path(ui: &mut egui::Ui, view: &PathView, extra: Option<Extra<'_>>, acts: &Acts) {
    let folder: &FolderView = &view.folder;
    let id = egui::Id::NULL.with("setup-folder").with(folder.id);
    let mut shown = Folder::new(id, folder.label.clone(), folder.path.clone(), folder.state)
        .none(folder.none.clone())
        .find(folder.find)
        .fixed(folder.fixed)
        .divided(view.divided);
    if let Some(off) = &folder.find_off {
        shown = shown.find_off(off.clone());
    }
    if let Some(why) = &folder.why {
        shown = shown.why(why.clone());
    }
    if let Some((free, need)) = folder.space {
        shown = shown.space(Space::new(free, need));
    }
    if let Some(extra) = extra {
        shown = shown.extra(extra);
    }
    let out = match &view.find {
        Some(find) => shown.show_with(ui, |ui| find_bar(ui, find)),
        None => shown.show(ui),
    };
    let Some(key) = folder.key else {
        return;
    };
    if let Some(typed) = out.commit {
        acts.push(Act::Folder(key, FolderAct::Commit(typed)));
    }
    if out.browse {
        acts.push(Act::Folder(key, FolderAct::Browse));
    }
    if out.find {
        acts.push(Act::Folder(key, FolderAct::Find));
    }
    if out.open {
        acts.push(Act::Folder(key, FolderAct::Open));
    }
}

fn game_step(ui: &mut egui::Ui, game: &GameView, acts: &Acts) {
    Panel::new().show(ui, |ui| path(ui, &game.path, None, acts));
}

fn storage_step(ui: &mut egui::Ui, storage: &StorageView, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        path(
            ui,
            &PathView {
                folder: storage.folder.clone(),
                find: None,
                divided: false,
            },
            None,
            acts,
        );
        if storage.low {
            Notice::new(UiNoticeKind::Warn, LOW_SPACE)
                .inline(true)
                .show(ui);
        }
    });
}

/// The notice of a step.
fn notice(ui: &mut egui::Ui, view: &NoticeView) {
    let kind = match view.kind {
        NoticeKind::Info => UiNoticeKind::Info,
        NoticeKind::Err => UiNoticeKind::Err,
    };
    let mut notice = Notice::new(kind, view.text.clone()).inline(true);
    if let Some(details) = &view.details {
        notice = notice.details(details.clone());
    }
    notice.show(ui);
}

/// The bar of the work of a step.
fn progress(ui: &mut egui::Ui, view: &ProgressView) {
    if view.indeterminate {
        let mut bar = TimeBar::new().ind(true);
        if let Some(doing) = &view.doing {
            bar = bar.left(doing.clone());
        }
        bar.show(ui);
        return;
    }
    let mut bar = StepProgress::new(view.pct).err(view.err).done(view.done);
    if let Some((at, names)) = &view.stage {
        bar = bar.stages(names.clone()).stage(*at);
    }
    bar.show(ui);
    if let Some(doing) = &view.doing {
        ui.label(doing.clone());
    }
}

fn engine_step(ui: &mut egui::Ui, engine: &EngineView, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        Rows::new().show(ui, |ui| {
            let (kind, words) = engine.status.clone();
            Row::new()
                .parts(step_row())
                .name(engine.name.clone())
                .sub(engine.sub.clone())
                .lead_slot(move |ui| {
                    Status::new().kind(kind).show(ui);
                })
                .meta_slot(0, move |ui| {
                    Status::new().kind(kind).label(words.clone()).show(ui);
                })
                .acts_slot(|ui| {
                    if let Some((again, nudge)) = engine.retry {
                        let label = if again {
                            SET_UP_ENGINE_AGAIN
                        } else {
                            SET_UP_ENGINE
                        };
                        if Button::new()
                            .kind(ButtonKind::Sec)
                            .verb(if again { Verb::Retry } else { Verb::Install })
                            .label(label)
                            .nudge(nudge)
                            .show(ui)
                            .clicked()
                        {
                            acts.push(Act::SetUpEngine);
                        }
                    }
                })
                .last(true)
                .show(ui);
        });
        if engine.working {
            progress(
                ui,
                &ProgressView {
                    pct: 0.0,
                    stage: None,
                    done: false,
                    indeterminate: true,
                    doing: engine.doing.clone(),
                    err: false,
                },
            );
        }
        if let Some(why) = &engine.failed {
            notice(
                ui,
                &NoticeView {
                    kind: NoticeKind::Err,
                    text: super::SET_UP_FAILED.what.to_owned(),
                    details: Some(format!("{}\n{why}", super::SET_UP_FAILED.detail)),
                },
            );
        }
        if let Some(words) = &engine.unavailable {
            Notice::new(UiNoticeKind::Info, words.clone())
                .inline(true)
                .show(ui);
        }
    });
}

fn ttw_step(ui: &mut egui::Ui, ttw: &TtwView, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        path(ui, &ttw.fo3, None, acts);
        path(
            ui,
            &ttw.file,
            Some(Box::new(|ui| {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .icon(IconName::Link)
                    .label(GET_THE_FILE)
                    .title(TTW_SITE_HOVER)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::GetTtwFile);
                }
            })),
            acts,
        );
        Rows::new().divided(true).show(ui, |ui| {
            let (kind, words) = ttw.status.clone();
            Row::new()
                .parts(step_row())
                .name(ttw.name.clone())
                .sub(ttw.sub.clone())
                .lead_slot(|ui| {
                    crate::ui::icon::Icon::new(IconName::Ttw)
                        .size(20.0)
                        .show(ui);
                })
                .meta_slot(0, move |ui| {
                    Status::new().kind(kind).label(words.clone()).show(ui);
                })
                .acts_slot(|ui| {
                    if let Some(install) = &ttw.install {
                        let button = Button::new()
                            .kind(ButtonKind::Primary)
                            .sm(true)
                            .icon(if install.retry {
                                IconName::Refresh
                            } else {
                                IconName::Box
                            })
                            .label(install.label.clone())
                            .dis(install.disabled)
                            .nudge(install.nudge);
                        if button.show(ui).clicked() {
                            acts.push(Act::InstallTtw);
                        }
                    }
                    if ttw.cancel
                        && Button::new()
                            .kind(ButtonKind::Sec)
                            .sm(true)
                            .verb(Verb::Stop)
                            .label(TTW_CANCEL)
                            .show(ui)
                            .clicked()
                    {
                        acts.push(Act::StopTtw);
                    }
                })
                .last(true)
                .show(ui);
        });
        if let Some(bar) = &ttw.progress {
            progress(ui, bar);
        }
        for n in &ttw.notices {
            notice(ui, n);
        }
    });
}

/// The marks of a card.
fn card_mark(card: &CardView, locked: bool) -> Mark {
    let mut mark = Mark::new()
        .icon(if card.starting == Starting::Empty {
            IconName::Plus
        } else {
            IconName::User
        })
        .lock(locked);
    for (words, warn) in &card.facts {
        mark = mark.meta(words.clone(), warn.then_some(Tone::Err));
    }
    mark
}

/// The value a card has in the choice.
fn card_value(starting: Starting) -> &'static str {
    match starting {
        Starting::Keep => "keep",
        Starting::Beautiful => "beautiful",
        Starting::Empty => "empty",
    }
}

fn profile_step(ui: &mut egui::Ui, profile: &ProfileView, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        let opts: Vec<ChoiceOpt> = profile
            .cards
            .iter()
            .map(|c| ChoiceOpt::new(card_value(c.starting), c.title.clone(), c.text.clone()))
            .collect();
        let marks: BTreeMap<String, Mark> = profile
            .cards
            .iter()
            .map(|c| {
                (
                    card_value(c.starting).to_owned(),
                    card_mark(c, profile.locked),
                )
            })
            .collect();
        let mut value = card_value(profile.chosen).to_owned();
        let out = Choice::new(&mut value, &opts, LABEL_PROFILES)
            .marks(&marks)
            .cols(profile.cards.len().min(3))
            .keys("wizProf")
            .show(ui);
        if let Some(picked) = out.pick
            && let Some(card) = profile
                .cards
                .iter()
                .find(|c| card_value(c.starting) == picked)
        {
            acts.push(Act::Profile(card.starting));
        }
        for n in &profile.notices {
            notice(ui, n);
        }
    });
}

/// The rows of the counts of the Mods step.
fn count_row(ui: &mut egui::Ui, row: &CountRow, last: bool) {
    let parts = RowParts {
        lead: Some(Track::Px(24.0)),
        meta: vec![Track::Px(56.0), Track::Px(130.0)],
        ..RowParts::default()
    };
    let lead = row.lead;
    let status = row.status.clone();
    Row::new()
        .parts(parts)
        .name(row.name.clone())
        .sub(row.sub.clone())
        .meta([row.count.to_string()])
        .lead_slot(move |ui| {
            Status::new().kind(lead).show(ui);
        })
        .meta_slot(1, move |ui| {
            if let Some((kind, words)) = &status {
                Status::new().kind(*kind).label(words.clone()).show(ui);
            }
        })
        .last(last)
        .show(ui);
}

fn install_row(ui: &mut egui::Ui, row: &InstallRow, acts: &Acts) {
    let parts = RowParts {
        lead: Some(Track::Px(24.0)),
        acts: Some(Track::MaxContent),
        ..RowParts::default()
    };
    Row::new()
        .parts(parts)
        .name(super::ROW_MODS_INSTALL)
        .sub(row.sub.clone())
        .lead_slot(|ui| {
            Status::new().kind(StatusKind::Ready).show(ui);
        })
        .acts_slot(|ui| {
            if row.cancel
                && Button::new()
                    .kind(ButtonKind::Sec)
                    .sm(true)
                    .verb(Verb::Stop)
                    .label(MODS_STOP)
                    .show(ui)
                    .clicked()
            {
                acts.push(Act::CancelList);
            }
            let label = if row.ready > 0 {
                MODS_INSTALL.replace("{n}", &row.ready.to_string())
            } else {
                MODS_INSTALL_NONE.to_owned()
            };
            let mut button = Button::new()
                .kind(ButtonKind::Primary)
                .sm(true)
                .icon(IconName::Dl)
                .label(label)
                .busy(row.busy)
                .dis(row.why.is_some());
            if let Some(why) = &row.why {
                button = button.title(why.clone());
            }
            if button.show(ui).clicked() {
                acts.push(Act::InstallList);
            }
        })
        .last(true)
        .show(ui);
}

fn mods_step(ui: &mut egui::Ui, mods: &ModsView, edits: &mut Edits<'_>, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        Rows::new().show(ui, |ui| {
            for act in nexus_row::show(ui, &mods.nexus, edits.draft) {
                acts.push(Act::Nexus(act));
            }
            if let Some(need) = &mods.ttw {
                let sub = if need.required {
                    REQUIRED_FOR.replace("{list}", &need.list)
                } else {
                    MODS_NEEDS_TTW.replace("{list}", &need.list)
                };
                let kind = if need.required {
                    StatusKind::Err
                } else {
                    StatusKind::Warn
                };
                Row::new()
                    .parts(RowParts {
                        lead: Some(Track::Px(24.0)),
                        acts: Some(Track::MaxContent),
                        ..RowParts::default()
                    })
                    .name(ROW_MODS_TTW)
                    .sub(sub)
                    .lead_slot(move |ui| {
                        Status::new().kind(kind).show(ui);
                    })
                    .acts_slot(|ui| {
                        if Button::new()
                            .kind(ButtonKind::Sec)
                            .sm(true)
                            .icon(IconName::Back)
                            .label(super::MODS_INSTALL_TTW)
                            .show(ui)
                            .clicked()
                        {
                            acts.push(Act::ToTtw);
                        }
                    })
                    .show(ui);
            }
            let n = mods.counts.len();
            for (i, row) in mods.counts.iter().enumerate() {
                ui.push_id(("setup-count", i), |ui| count_row(ui, row, i + 1 == n));
            }
        });
        if !mods.counts.is_empty() || mods.install.cancel {
            install_row_in(ui, &mods.install, acts);
        }
        if let Some(bar) = &mods.progress {
            progress(ui, bar);
        }
        for n in &mods.notices {
            notice(ui, n);
        }
        if mods.reading {
            Notice::new(UiNoticeKind::Acc, super::MODS_READING)
                .spin(true)
                .inline(true)
                .show(ui);
        }
    });
    list_of_mods(ui, mods, edits, acts);
}

fn install_row_in(ui: &mut egui::Ui, row: &InstallRow, acts: &Acts) {
    Rows::new()
        .divided(true)
        .show(ui, |ui| install_row(ui, row, acts));
}

/// Every mod of the list with where it stands: the search and the filter, then the groups, drawn by the
/// Collections page's own list. A mod's switch is not offered here; the Mods page has it.
fn list_of_mods(ui: &mut egui::Ui, mods: &ModsView, edits: &mut Edits<'_>, acts: &Acts) {
    let Some((doc, rows)) = &mods.list else {
        if let Some(why) = &mods.list_unread {
            Notice::new(UiNoticeKind::Info, why.clone())
                .inline(true)
                .show(ui);
        }
        return;
    };
    let counts = Counts::of(rows);
    collections::filter_bar(ui, edits.list, &counts);
    let marks: Vec<RowMarks> = rows.iter().map(|_| RowMarks::default()).collect();
    edits.list.scope = format!("setup-mods\u{1f}{}", doc.id);
    for (event, i) in collections::plan_groups(ui, edits.list, doc, rows, &marks) {
        match event {
            Event::Open => {
                if let Some(url) = rows[i]
                    .page
                    .as_deref()
                    .filter(|u| raul_ui_model::pages::mod_lists::openable(u))
                {
                    acts.push(Act::OpenUrl(url.to_owned()));
                }
            }
            Event::Answer => acts.push(Act::AnswerOptions),
            Event::Toggle
            | Event::Switch(_)
            | Event::ShowLog
            | Event::CopyReason
            | Event::Download
            | Event::Install => {}
        }
    }
}

fn lod_step(ui: &mut egui::Ui, lod: &LodStepView, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        if let Some(waits) = &lod.waits {
            Notice::new(UiNoticeKind::Info, waits.clone())
                .inline(true)
                .icon(IconName::Info)
                .show(ui);
            return;
        }
        LodHero::new(lod.state, lod.q)
            .head(LOD_HERO_HEAD)
            .sub(lod.sub.clone())
            .show(ui);
        Rows::new().show(ui, |ui| {
            let quality = &lod.quality;
            Row::new()
                .parts(RowParts {
                    lead: Some(Track::Px(24.0)),
                    acts: Some(Track::MaxContent),
                    ..RowParts::default()
                })
                .name(SECTION_QUALITY_ROW)
                .sub(quality.sub.clone())
                .lead_slot(|ui| {
                    Status::new().kind(StatusKind::Info).show(ui);
                })
                .acts_slot(|ui| {
                    if quality.enabled || quality.chosen.is_some() {
                        let mut value = quality
                            .chosen
                            .and_then(|p| quality.presets.iter().find(|(q, _)| *q == p))
                            .map_or_else(String::new, |(_, name)| name.clone());
                        let before = value.clone();
                        let opts: Vec<Opt> = quality
                            .presets
                            .iter()
                            .map(|(_, name)| Opt::new(name.clone(), name.clone()))
                            .collect();
                        Seg::new(&mut value, opts, QUALITY_LABEL).show(ui);
                        if value != before
                            && quality.enabled
                            && let Some((preset, _)) =
                                quality.presets.iter().find(|(_, name)| *name == value)
                        {
                            acts.push(Act::Quality(*preset));
                        }
                    }
                })
                .show(ui);
            let (kind, words) = lod.row.status.clone();
            Row::new()
                .parts(step_row())
                .name(LOD_ROW_NAME)
                .sub(lod.row.sub.clone())
                .lead_slot(move |ui| {
                    Status::new().kind(kind).show(ui);
                })
                .meta_slot(0, move |ui| {
                    Status::new().kind(kind).label(words.clone()).show(ui);
                })
                .acts_slot(|ui| {
                    if let Some(build) = &lod.row.build
                        && Button::new()
                            .kind(ButtonKind::Primary)
                            .sm(true)
                            .verb(Verb::Run)
                            .label(LOD_BUILD)
                            .dis(!build.enabled)
                            .nudge(build.nudge)
                            .show(ui)
                            .clicked()
                    {
                        acts.push(Act::Build);
                    }
                    if lod.row.stop
                        && Button::new()
                            .kind(ButtonKind::Sec)
                            .sm(true)
                            .verb(Verb::Stop)
                            .label(LOD_STOP)
                            .show(ui)
                            .clicked()
                    {
                        acts.push(Act::StopBuild);
                    }
                })
                .last(true)
                .show(ui);
        });
        if let Some(bar) = &lod.progress {
            progress(ui, bar);
        }
        if let Some(failed) = &lod.failed {
            notice(ui, failed);
        }
    });
}

fn done_step(ui: &mut egui::Ui, rows: &[DoneRow]) {
    Panel::new().show(ui, |ui| {
        Rows::new().show(ui, |ui| {
            let n = rows.len();
            for (i, r) in rows.iter().enumerate() {
                let (kind, words) = r.status.clone();
                ui.push_id(("setup-done", i), |ui| {
                    Row::new()
                        .parts(RowParts {
                            meta: vec![Track::MaxContent],
                            ..RowParts::default()
                        })
                        .name(r.name.clone())
                        .meta_slot(0, move |ui| {
                            Status::new().kind(kind).label(words.clone()).show(ui);
                        })
                        .last(i + 1 == n)
                        .show(ui);
                });
            }
        });
    });
}
