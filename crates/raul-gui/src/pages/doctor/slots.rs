// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Doctor from its [`Snapshot`] with the `ui` components (`DoctorPage.vue`) and answers with [`Act`]s. It
//! holds no state.

use super::view::{Act, Body, CheckRow, Mode, Snapshot};
use super::{CANCEL, EMPTY_TEXT, RUN, RUN_AGAIN};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::empty::Empty;
use crate::ui::grid::{RowParts, Track};
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::status::Status;
use crate::ui::types::IconName;
use eframe::egui;

/// What the person did this frame: the slots of a component all push here, so it is shared, not borrowed.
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

/// The width of the list under which the state moves under the name: the demo's two fixed columns (260 and 150
/// points) need room the narrow window does not have. The app's own addition; the demo's page has one width.
pub const NARROW_LIST: f32 = 640.0;

/// The columns of a check: its state and its fix (`ROW` of `DoctorPage.vue`); a narrow list has the fix only.
fn parts(narrow: bool) -> RowParts {
    if narrow {
        return RowParts {
            acts: Some(Track::MaxContent),
            ..RowParts::default()
        };
    }
    RowParts {
        meta: vec![Track::Px(260.0)],
        acts: Some(Track::Px(150.0)),
        ..RowParts::default()
    }
}

/// The page bar: the status and the note after the title, and the one action.
pub fn bar(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    let bar = &snap.bar;
    // The bar's note is one line that does not shorten, so a narrow window leaves it out (the app's own addition: the
    // demo's page has one width).
    let note = if ui.available_width() < NARROW_LIST {
        String::new()
    } else {
        bar.note.clone()
    };
    PageBar::new(crate::catalogue::PAGE_DOCTOR)
        .icon(IconName::Doctor)
        .note(note)
        .status_slot(|ui| {
            for (kind, label) in &bar.status {
                Status::new().kind(*kind).label(label.clone()).show(ui);
            }
        })
        .actions(|ui| match bar.mode {
            Mode::Running => {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .label(CANCEL)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::Cancel);
                }
            }
            Mode::Ran => {
                if Button::new()
                    .icon(IconName::Refresh)
                    .label(RUN_AGAIN)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::Run);
                }
            }
            Mode::Fresh => {
                if Button::new()
                    .kind(ButtonKind::Primary)
                    .icon(IconName::Refresh)
                    .label(RUN)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::Run);
                }
            }
        })
        .show(ui);
}

/// The body: what a run checks, or the checklist.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    match &snap.body {
        Body::Empty { detail } => {
            Empty::new(EMPTY_TEXT).detail(detail.clone()).show(ui);
        }
        Body::Checks { note, rows } => {
            ui.push_id("doctor-note", |ui| {
                if let Some(note) = note {
                    Notice::new(NoticeKind::Warn, note.clone())
                        .inline(true)
                        .show(ui);
                }
            });
            let narrow = ui.available_width() < NARROW_LIST;
            Rows::new().show(ui, |ui| {
                for row in rows {
                    check(ui, row, narrow, acts);
                }
            });
        }
    }
}

/// One check: its name, its state and, when it is not fine, its fix.
fn check(ui: &mut egui::Ui, row: &CheckRow, narrow: bool, acts: &Acts) {
    let status = |ui: &mut egui::Ui| {
        Status::new()
            .kind(row.kind)
            .label(row.label.clone())
            .show(ui);
    };
    let mut r = Row::new().parts(parts(narrow)).name(row.name);
    r = if narrow {
        r.sub_slot(status)
    } else {
        r.meta([row.label.clone()]).meta_slot(0, status)
    };
    if let Some(fix) = row.fix {
        r = r.acts_slot(move |ui| {
            if Button::new().sm(true).label(fix.label).show(ui).clicked() {
                acts.push(Act::Fix(fix.page));
            }
        });
    }
    r.show(ui);
}
