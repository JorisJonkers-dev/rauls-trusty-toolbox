// SPDX-License-Identifier: GPL-3.0-only
//! Draws the TTW page from its [`Snapshot`] with the `ui` components (`TtwPage.vue` and `TtwInstall.vue`) and answers
//! with [`Act`]s. It holds no state.

use super::view::{
    Act, Body, ButtonView, FolderView, InstallView, Mode, NoticeView, Press, ProgressView, RowView,
    Snapshot, bar_press,
};
use super::{BROWSE_FILE, GET_FILE, TITLE};
use crate::catalogue as msg;
use crate::ui::button::{Button, Kind as ButtonKind, Verb};
use crate::ui::find_bar::FindBar;
use crate::ui::folder::Folder;
use crate::ui::grid::{RowParts, Track};
use crate::ui::icon::Icon;
use crate::ui::notice::Notice;
use crate::ui::page_bar::PageBar;
use crate::ui::panel::Panel;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::status::Status;
use crate::ui::step_progress::StepProgress;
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

/// The page bar: the title and the one action (`TtwPage.vue`): Cancel while it runs, Done once it is in, else Close.
pub fn bar(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    let press = bar_press(snap.mode);
    PageBar::new(TITLE)
        .icon(IconName::Ttw)
        .actions(|ui| {
            let mut button = Button::new().kind(press.kind).label(press.label.clone());
            if press.act == Act::Close {
                button = button.icon(IconName::X);
            }
            if matches!(snap.mode, Mode::Running { cancelling: true }) {
                button = button.dis(true);
            }
            if button.show(ui).clicked() {
                acts.push(press.act.clone());
            }
        })
        .show(ui);
}

/// The body: the install, or why there is none yet.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    match &snap.body {
        Body::NoInstance(notice) | Body::Reading(notice) | Body::Unreadable(notice) => {
            ui.push_id("ttw-notice", |ui| notice_card(ui, notice, acts));
        }
        Body::Install(view) => install(ui, view, acts),
    }
}

/// The install: one panel with the two folders, the TTW row, its progress and what went wrong, and the notices
/// about the result under it.
fn install(ui: &mut egui::Ui, view: &InstallView, acts: &Acts) {
    Panel::new().show(ui, |ui| {
        ui.push_id("ttw-fo3", |ui| fallout3(ui, &view.fallout3, acts));
        ui.push_id("ttw-file", |ui| file(ui, &view.file, acts));
        Rows::new().divided(true).show(ui, |ui| {
            ui.push_id("ttw-row", |ui| ttw_row(ui, &view.row, acts));
        });
        ui.push_id("ttw-progress", |ui| {
            if let Some(progress) = &view.progress {
                step_progress(ui, progress);
            }
        });
        for (i, notice) in view.inside.iter().enumerate() {
            ui.push_id(("ttw-inside", i), |ui| notice_card(ui, notice, acts));
        }
    });
    for (i, notice) in view.after.iter().enumerate() {
        ui.push_id(("ttw-after", i), |ui| notice_card(ui, notice, acts));
    }
}

/// What a folder's search says under its field.
fn find_bar(ui: &mut egui::Ui, view: &FolderView) {
    FindBar::new(view.p, view.places.iter().copied(), view.fail.clone())
        .ok(view.ok.clone())
        .show(ui);
}

/// The Fallout 3 folder: typed in, browsed for or looked for on the drives.
fn fallout3(ui: &mut egui::Ui, view: &FolderView, acts: &Acts) {
    let out = Folder::new(
        egui::Id::unique("ttw-fallout3-folder"),
        view.label,
        view.path.clone(),
        view.state,
    )
    .find(true)
    .show_with(ui, |ui| find_bar(ui, view));
    if let Some(path) = out.commit {
        acts.push(Act::CommitFallout3(path));
    }
    if out.browse {
        acts.push(Act::BrowseFallout3);
    }
    if out.find {
        acts.push(Act::FindFallout3);
    }
    if out.open {
        acts.push(Act::OpenFallout3);
    }
    notices(ui, "ttw-fo3-notice", &view.notices, acts);
}

/// The TTW installer file: the Toolbox decides where it is (found, or browsed for), so the field only shows it; the
/// buttons in it get the file and browse for it.
fn file(ui: &mut egui::Ui, view: &FolderView, acts: &Acts) {
    let out = Folder::new(
        egui::Id::unique("ttw-file-folder"),
        view.label,
        view.path.clone(),
        view.state,
    )
    .divided(true)
    .fixed(!view.typed)
    .find(true)
    .extra(|ui| {
        if Button::new()
            .kind(ButtonKind::Ghost)
            .sm(true)
            .icon(IconName::Link)
            .label(GET_FILE)
            .show(ui)
            .clicked()
        {
            acts.push(Act::GetFile);
        }
        // A field that is typed in has the folder button of its own; this one stands in for it.
        if !view.typed
            && Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .icon(IconName::Folder)
                .title(BROWSE_FILE)
                .show(ui)
                .clicked()
        {
            acts.push(Act::BrowseFile);
        }
    })
    .show_with(ui, |ui| find_bar(ui, view));
    if let Some(path) = out.commit {
        acts.push(Act::CommitFile(path));
    }
    if out.browse {
        acts.push(Act::BrowseFile);
    }
    if out.find {
        acts.push(Act::FindFile);
    }
    if out.open {
        acts.push(Act::OpenFile);
    }
    notices(ui, "ttw-file-notice", &view.notices, acts);
}

/// The notices of one part of the panel; each is a scope of its own, so one that comes and goes does not renumber
/// the widgets after it.
fn notices(ui: &mut egui::Ui, scope: &'static str, list: &[NoticeView], acts: &Acts) {
    for (i, notice) in list.iter().enumerate() {
        ui.push_id((scope, i), |ui| notice_card(ui, notice, acts));
    }
}

/// The TTW row: its icon, name and size, its status and its button.
fn ttw_row(ui: &mut egui::Ui, view: &RowView, acts: &Acts) {
    let parts = RowParts {
        lead: Some(Track::Px(24.0)),
        meta: vec![Track::MaxContent],
        acts: Some(Track::MaxContent),
        ..RowParts::default()
    };
    let (kind, words) = view.status;
    let mut row = Row::new()
        .parts(parts)
        .name(view.name)
        .sub(view.sub.clone())
        .lead_slot(|ui| {
            Icon::new(IconName::Ttw).size(20.0).show(ui);
        })
        .meta([words])
        .meta_slot(0, |ui| {
            Status::new().kind(kind).label(words).show(ui);
        });
    if let Some(button) = &view.button {
        row = row.acts_slot(|ui| install_button(ui, button, acts));
    }
    row.show(ui);
}

/// Install, or what continues a run that stopped.
fn install_button(ui: &mut egui::Ui, view: &ButtonView, acts: &Acts) {
    let mut button = Button::new()
        .kind(ButtonKind::Primary)
        .sm(true)
        .dis(view.dis)
        .busy(view.busy);
    button = if view.act == Act::Install {
        button.verb(Verb::Install)
    } else {
        button.label(view.label)
    };
    if button.show(ui).clicked() {
        acts.push(view.act.clone());
    }
}

/// The progress of the install under the row.
fn step_progress(ui: &mut egui::Ui, view: &ProgressView) {
    let mut progress = StepProgress::new(view.pct.unwrap_or(0.0))
        .ind(view.pct.is_none())
        .stages(view.stages.iter().copied())
        .stage(view.stage)
        .done(view.done);
    if !view.right.is_empty() {
        progress = progress.right(view.right.clone());
    }
    progress.show(ui);
}

/// A button of a notice.
fn press(ui: &mut egui::Ui, press: &Press, acts: &Acts) {
    if Button::new()
        .kind(press.kind)
        .sm(press.kind != ButtonKind::Sec)
        .label(press.label.clone())
        .show(ui)
        .clicked()
    {
        acts.push(press.act.clone());
    }
}

/// A notice with its buttons and, when it offers it, "Copy details".
fn notice_card(ui: &mut egui::Ui, view: &NoticeView, acts: &Acts) {
    let mut notice = Notice::new(view.kind, view.text.clone())
        .inline(view.inline)
        .spin(view.spin);
    if let Some(details) = &view.details {
        notice = notice.details(details.clone());
    }
    if !view.action.is_empty() {
        notice = notice.action(|ui| {
            for p in &view.action {
                press(ui, p, acts);
            }
        });
    }
    if view.copy.is_some() || !view.more.is_empty() {
        notice = notice.more(|ui| {
            for p in &view.more {
                press(ui, p, acts);
            }
            if let Some(copy) = &view.copy
                && Button::new()
                    .kind(ButtonKind::Ghost)
                    .icon(IconName::Copy)
                    .label(msg::COPY_DETAILS)
                    .show(ui)
                    .clicked()
            {
                ui.ctx().copy_text(copy.clone());
            }
        });
    }
    notice.show(ui);
}
