// SPDX-License-Identifier: GPL-3.0-only
//! Draws Home from its [`Snapshot`] with the `ui` components (`HomePage.vue`) and answers with [`Act`]s. It holds no
//! state: what the person pressed is reported as an act.

use super::view::{Act, Check, Failed, Fix, Hero, Job, Sessions, Snapshot, Stop, StopRow};
use super::{
    CANCEL, CHECK_AGAIN, CHECKS_TITLE, JOB_TITLE, LAST_PLAYED_TITLE, PLAY_ANYWAY,
};
use crate::catalogue as msg;
use crate::pages::parts::rec_snack::{self, Answer};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::grid::{RowParts, Track};
use crate::ui::job_card::JobCard;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::section::Section;
use crate::ui::state_hero::StateHero;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::text::{Spacing, Text};
use crate::ui::types::IconName;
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

/// The width of the page under which the rows give up their status column and their buttons: the demo's grids need
/// 300 px for the status and the buttons of a stopped check, and 200 + 110 px for a check, beside a name.
pub const NARROW_ROWS: f32 = 560.0;

/// The grid of the checks (`CHECKS`): the name, the status and the fix.
fn check_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts::default()
    } else {
        RowParts {
            meta: vec![Track::Px(200.0)],
            acts: Some(Track::Px(110.0)),
            ..RowParts::default()
        }
    }
}

/// The grid of the checks that stopped play, or warn (`STOPS`): the name, why, and the fixes.
fn stop_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts::default()
    } else {
        RowParts {
            meta: vec![Track::Px(300.0)],
            acts: Some(Track::MaxContent),
            ..RowParts::default()
        }
    }
}

/// The grid of the sessions (`SESSIONS`): the profile, the day and the time played.
fn session_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts::default()
    } else {
        RowParts {
            meta: vec![Track::Px(110.0), Track::Px(90.0)],
            ..RowParts::default()
        }
    }
}

/// A small button of a row.
fn small(kind: ButtonKind, label: impl Into<String>) -> Button {
    Button::new().kind(kind).sm(true).label(label)
}

/// The page bar: the title alone, as the demo has it.
pub fn bar(ui: &mut egui::Ui) {
    PageBar::new(msg::PAGE_HOME).icon(IconName::Home).show(ui);
}

/// The body of the page.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    // Every part that comes and goes is a scope of its own: egui numbers the widgets of a `Ui` as they are added, so a
    // part that leaves would renumber every part after it.
    ui.push_id("home-job", |ui| {
        if let Some(job) = &snap.job {
            job_card(ui, job, acts);
        }
    });
    ui.push_id("home-stop", |ui| {
        if let Some(stop) = &snap.stop {
            stopped(ui, stop, acts);
        }
    });
    ui.push_id("home-failed", |ui| {
        if let Some(failed) = &snap.failed {
            not_started(ui, failed);
        }
    });
    ui.push_id("home-snack", |ui| {
        if let Some(revert) = snap.snack
            && let Some(answer) = rec_snack::show(ui, revert)
        {
            acts.push(match answer {
                Answer::NotNow => Act::NotNow,
                Answer::Revert => Act::Revert,
                Answer::Run => Act::RunTest,
            });
        }
    });
    hero(ui, &snap.hero, acts);
    ui.push_id("home-checks", |ui| checks(ui, &snap.checks, acts));
    ui.push_id("home-sessions", |ui| {
        if let Some(sessions) = &snap.sessions {
            last_played(ui, sessions);
        }
    });
}

/// The checks before play, with their way out.
fn job_card(ui: &mut egui::Ui, job: &Job, acts: &Acts) {
    JobCard::new(JOB_TITLE, job.bar.clone())
        .kind(IconName::Play)
        .action(|ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .label(CANCEL)
                .show(ui)
                .clicked()
            {
                acts.push(Act::CancelWait);
            }
        })
        .show(ui);
}

/// The game that did not start.
fn not_started(ui: &mut egui::Ui, failed: &Failed) {
    Notice::new(NoticeKind::Err, failed.what.clone())
        .inline(true)
        .details(failed.detail.clone())
        .show(ui);
}

// ---------------------------------------------------------------------------------------------------------------
// The checks that stopped play, or warn

fn stopped(ui: &mut egui::Ui, stop: &Stop, acts: &Acts) {
    let kind = if stop.warn {
        NoticeKind::Warn
    } else {
        NoticeKind::Err
    };
    Notice::new(kind, stop.head.clone())
        .inline(true)
        .action(|ui| {
            if stop.warn {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .label(CANCEL)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::CancelCheck);
                }
                if Button::new()
                    .kind(ButtonKind::Primary)
                    .icon(IconName::Play)
                    .label(PLAY_ANYWAY)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::PlayAnyway);
                }
                return;
            }
            if Button::new()
                .kind(ButtonKind::Ghost)
                .icon(IconName::Copy)
                .label(msg::COPY_DETAILS)
                .show(ui)
                .clicked()
            {
                acts.push(Act::Copy(stop.details.clone()));
            }
            if stop.log
                && Button::new()
                    .kind(ButtonKind::Ghost)
                    .icon(IconName::Term)
                    .label(msg::OPEN_LOG)
                    .show(ui)
                    .clicked()
            {
                acts.push(Act::OpenLog);
            }
            if Button::new()
                .kind(ButtonKind::Ghost)
                .icon(IconName::Refresh)
                .label(CHECK_AGAIN)
                .show(ui)
                .clicked()
            {
                acts.push(Act::CheckAgain);
            }
            if let Some(fix) = &stop.first
                && Button::new()
                    .kind(ButtonKind::Primary)
                    .label(fix.label.clone())
                    .show(ui)
                    .clicked()
            {
                acts.push(Act::Go(fix.go));
            }
        })
        .show(ui);
    let narrow = ui.available_width() < NARROW_ROWS;
    Rows::new().show(ui, |ui| {
        for row in &stop.rows {
            ui.push_id(("home-stop-row", row.name.as_str()), |ui| {
                stop_row(ui, row, stop.warn, narrow, acts);
            });
        }
    });
}

/// The buttons of a row of the warned checks: the way back, the run, or the page of the check.
fn stop_buttons(ui: &mut egui::Ui, row: &StopRow, acts: &Acts) {
    if row.test {
        if row.revert
            && small(ButtonKind::Sec, rec_snack::REVERT)
                .icon(IconName::Undo)
                .show(ui)
                .clicked()
        {
            acts.push(Act::Revert);
        }
        if small(ButtonKind::Sec, rec_snack::RUN).show(ui).clicked() {
            acts.push(Act::RunTest);
        }
    }
    if let Some(label) = row.button
        && small(ButtonKind::Sec, label).show(ui).clicked()
    {
        acts.push(Act::Go(row.go));
    }
}

fn stop_row(ui: &mut egui::Ui, row: &StopRow, warn: bool, narrow: bool, acts: &Acts) {
    let kind = if warn {
        StatusKind::Warn
    } else {
        StatusKind::Err
    };
    let has_buttons = row.test || row.button.is_some();
    let mut r = Row::new()
        .parts(stop_parts(narrow))
        .name(row.name.clone())
        .click(true);
    r = if narrow {
        let r = r.sub_slot(|ui| {
            Status::new().kind(kind).label(row.why.clone()).show(ui);
        });
        if has_buttons {
            r.extra(|ui| {
                ui.horizontal_wrapped(|ui| stop_buttons(ui, row, acts));
            })
        } else {
            r
        }
    } else {
        r.meta_slot(0, |ui| {
            Status::new().kind(kind).label(row.why.clone()).show(ui);
        })
        .acts_slot(|ui| stop_buttons(ui, row, acts))
    };
    if r.show(ui).open {
        acts.push(Act::Go(row.go));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The state

fn hero(ui: &mut egui::Ui, hero: &Hero, acts: &Acts) {
    let mut go = None;
    let mut out = StateHero::new(hero.kind.icon(), hero.kind.tone(), hero.title.clone())
        .sub(hero.sub.clone());
    if let Some(aside) = &hero.aside {
        out = out.aside(aside.clone());
    }
    if let Some(next) = &hero.next {
        out = out.aside(next.aside.clone()).action(|ui| {
            if Button::new()
                .kind(ButtonKind::Primary)
                .label(next.label.clone())
                .show(ui)
                .clicked()
            {
                go = Some(next.go);
            }
        });
    }
    out.show(ui);
    if let Some(view) = go {
        acts.push(Act::Go(view));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The checks

fn checks(ui: &mut egui::Ui, checks: &[Check], acts: &Acts) {
    let narrow = ui.available_width() < NARROW_ROWS;
    Section::new().title(CHECKS_TITLE).show(ui, |ui| {
        Rows::new().show(ui, |ui| {
            for check in checks {
                ui.push_id(("home-check", check.name.as_str()), |ui| {
                    check_row(ui, check, narrow, acts);
                });
            }
        });
    });
}

fn fix_button(ui: &mut egui::Ui, fix: &Fix, acts: &Acts) {
    let mut button = small(ButtonKind::Sec, fix.label.clone());
    if let Some(icon) = fix.icon {
        button = button.icon(icon);
    }
    if button.show(ui).clicked() {
        acts.push(Act::Go(fix.go));
    }
}

fn check_row(ui: &mut egui::Ui, check: &Check, narrow: bool, acts: &Acts) {
    let status = |ui: &mut egui::Ui| {
        Status::new()
            .kind(check.kind)
            .label(check.words.clone())
            .show(ui);
    };
    let mut r = Row::new()
        .parts(check_parts(narrow))
        .name(check.name.clone());
    r = if narrow {
        let r = r.sub_slot(status);
        match &check.fix {
            Some(fix) => r.extra(|ui| fix_button(ui, fix, acts)),
            None => r,
        }
    } else {
        let r = r.meta_slot(0, status);
        match &check.fix {
            Some(fix) => r.acts_slot(|ui| fix_button(ui, fix, acts)),
            None => r,
        }
    };
    r.show(ui).response.on_hover_text(check.hover.clone());
}

// ---------------------------------------------------------------------------------------------------------------
// The sessions

fn last_played(ui: &mut egui::Ui, sessions: &Sessions) {
    let narrow = ui.available_width() < NARROW_ROWS;
    Section::new().title(LAST_PLAYED_TITLE).show(ui, |ui| {
        Rows::new().show(ui, |ui| {
            for (at, s) in sessions.rows.iter().enumerate() {
                ui.push_id(("home-session", at), |ui| {
                    let r = Row::new().parts(session_parts(narrow)).name(s.name.clone());
                    let r = if narrow {
                        r.sub(format!("{} · {}", s.day, s.time))
                    } else {
                        r.meta([s.day.clone(), s.time.clone()])
                    };
                    r.show(ui);
                });
            }
        });
        Text::new()
            .spacing(Spacing::Note)
            .text(sessions.total.clone())
            .show(ui);
    });
}
