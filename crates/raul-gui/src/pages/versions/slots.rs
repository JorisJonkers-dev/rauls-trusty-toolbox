// SPDX-License-Identifier: GPL-3.0-only
//! Draws the System page from its [`Snapshot`] with the `ui` components (`SystemPage.vue`) and answers with [`Act`]s.
//! It holds no state: a component that edits a value in place gets a copy of it, and what the copy became is reported
//! as an act.

use super::view::{
    Act, BarView, Body, BuildsView, Card, Detail, FolderView, FoldersView, JobView, NoticeView,
    Press, RowView, Snapshot, Tab,
};
use super::{
    BUILDS_NOTE, DEV_BUILD, FOLDER_NONE, FOLDERS_READING, IN_USE, REMOVE_BUILD, SECTION_BUILDS,
    TAB_FOLDERS, TAB_UPDATES, USE_BUILD,
};
use crate::catalogue as msg;
use crate::pages::parts::page_acts;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::changelog::Changelog;
use crate::ui::chip::Chip;
use crate::ui::detail::Detail as UiDetail;
use crate::ui::folder::{Folder, Space};
use crate::ui::grid::{RowParts, Track};
use crate::ui::group::Group;
use crate::ui::icon::Icon;
use crate::ui::job_card::JobCard;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::panel::Panel;
use crate::ui::row::{Chev, Row};
use crate::ui::rows::Rows;
use crate::ui::status::Status;
use crate::ui::tabs::Tab as TabItem;
use crate::ui::time_bar::TimeBar;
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

/// The width of the page under which the rows give up their status column and the buttons wrap under the name: the
/// demo's `ROW` grid needs 24 + 300 + 200 px beside a name.
pub const NARROW_ROWS: f32 = 760.0;

/// The grid of the rows (`ROW` in the demo), and the narrow grid that leaves out the status and the buttons: they
/// move under the name.
pub fn row_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts {
            lead: Some(Track::Px(24.0)),
            chev: true,
            ..RowParts::default()
        }
    } else {
        RowParts {
            lead: Some(Track::Px(24.0)),
            meta: vec![Track::Px(300.0)],
            acts: Some(Track::Px(200.0)),
            chev: true,
            ..RowParts::default()
        }
    }
}

/// The grid of the engine builds: the icon, the build, what is done with it.
fn build_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts {
            lead: Some(Track::Px(24.0)),
            ..RowParts::default()
        }
    } else {
        RowParts {
            lead: Some(Track::Px(24.0)),
            acts: Some(Track::MaxContent),
            ..RowParts::default()
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, the status and when the check was, the tabs and the actions.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    let tabs = [
        TabItem::new(Tab::Updates.id(), TAB_UPDATES),
        TabItem::new(Tab::Folders.id(), TAB_FOLDERS),
    ];
    let mut cur = Some(bar.tab.id().to_owned());
    let main = bar.main.as_ref().map(|(_, act)| act);
    let rest: Vec<page_acts::Act> = bar.rest.iter().map(|(_, act)| act.clone()).collect();
    let mut pressed = page_acts::Pressed::default();
    let (kind, words) = &bar.status;
    let mut out = PageBar::new(msg::PAGE_VERSIONS)
        .icon(IconName::Versions)
        .tabs(&tabs, &mut cur)
        .status_slot(|ui| {
            Status::new().kind(*kind).label(words.clone()).show(ui);
        });
    if let Some(note) = &bar.note {
        out = out.note(note.clone());
    }
    if main.is_some() || !rest.is_empty() {
        out = out.actions(|ui| {
            pressed = page_acts::show(ui, main, &rest, false);
        });
    }
    out.show(ui);
    if let Some(tab) = cur.as_deref().and_then(Tab::of)
        && tab != bar.tab
    {
        acts.push(Act::Tab(tab));
    }
    if pressed.main
        && let Some((act, _)) = &bar.main
    {
        acts.push(act.clone());
    }
    if let Some(at) = pressed.pick
        && let Some((act, _)) = bar.rest.get(at)
    {
        acts.push(act.clone());
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    match &snap.body {
        Body::Updates(updates) => {
            // Every part that comes and goes is a scope of its own: egui numbers the widgets of a `Ui` as they are
            // added, so a part that leaves would renumber every part after it.
            for (at, card) in updates.cards.iter().enumerate() {
                ui.push_id(("system-card", at), |ui| match card {
                    Card::Notice(notice) => notice_card(ui, notice, acts),
                    Card::Job(job) => job_card(ui, job, acts),
                });
            }
            ui.push_id("system-rows", |ui| rows(ui, &updates.rows, acts));
            if let Some(builds) = &updates.builds {
                ui.push_id("system-builds", |ui| builds_group(ui, builds, acts));
            }
        }
        Body::Folders(folders) => {
            ui.push_id("system-folders", |ui| folders_panel(ui, folders, acts));
        }
    }
}

/// A small button of a card or a row.
fn small(kind: ButtonKind, label: impl Into<String>) -> Button {
    Button::new().kind(kind).sm(true).label(label)
}

/// A press in a notice: its button.
fn press(ui: &mut egui::Ui, press: &Press, acts: &Acts) {
    if Button::new()
        .kind(ButtonKind::Primary)
        .label(press.label.clone())
        .dis(press.dis)
        .show(ui)
        .clicked()
    {
        acts.push(press.act.clone());
    }
}

fn notice_card(ui: &mut egui::Ui, view: &NoticeView, acts: &Acts) {
    let mut notice = Notice::new(view.kind, view.text.clone()).spin(view.spin);
    if let Some(details) = &view.details {
        notice = notice.details(details.clone());
    }
    if let Some(copy) = &view.copy {
        let copy = copy.clone();
        notice = notice.more(move |ui| {
            if Button::new()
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
    if let Some(action) = &view.action {
        notice = notice.action(|ui| press(ui, action, acts));
    }
    notice.show(ui);
}

fn job_card(ui: &mut egui::Ui, view: &JobView, acts: &Acts) {
    let mut card = JobCard::new(view.title.clone(), view.bar.clone()).kind(IconName::Refresh);
    if let Some(note) = &view.note {
        card = card.note(note.clone());
    }
    if view.cancel {
        card = card.action(|ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .label(msg::CANCEL)
                .show(ui)
                .clicked()
            {
                acts.push(Act::Cancel);
            }
        });
    }
    card.show(ui);
}

// ---------------------------------------------------------------------------------------------------------------
// The rows

fn rows(ui: &mut egui::Ui, rows: &[RowView], acts: &Acts) {
    let narrow = ui.available_width() < NARROW_ROWS;
    Rows::new().show(ui, |ui| {
        for row in rows {
            ui.push_id(("system-row", row.name.as_str()), |ui| {
                part_row(ui, row, narrow, acts);
            });
        }
    });
}

/// The buttons of a row: the dev build tag, the update and the way back.
fn row_acts(ui: &mut egui::Ui, row: &RowView, acts: &Acts) {
    if row.dev {
        Status::new()
            .kind(crate::ui::status::Kind::Warn)
            .label(DEV_BUILD)
            .show(ui);
    }
    if let Some(update) = &row.update
        && small(ButtonKind::Sec, update.label.clone())
            .icon(IconName::Dl)
            .dis(update.dis)
            .show(ui)
            .clicked()
    {
        acts.push(update.act.clone());
    }
    if let Some(back) = &row.back
        && small(ButtonKind::Ghost, back.label.clone())
            .icon(IconName::Undo)
            .dis(back.dis)
            .show(ui)
            .clicked()
    {
        acts.push(back.act.clone());
    }
}

fn part_row(ui: &mut egui::Ui, row: &RowView, narrow: bool, acts: &Acts) {
    let (kind, words) = &row.status;
    let mut r = Row::new()
        .parts(row_parts(narrow))
        .name(row.name.clone())
        .sub(if narrow {
            format!("{} · {words}", row.sub)
        } else {
            row.sub.clone()
        })
        .click(true)
        .chev(Chev::Yes)
        .open(row.open)
        .lead_slot(|ui| {
            Icon::new(row.icon).size(20.0).show(ui);
        });
    let has_acts = row.dev || row.update.is_some() || row.back.is_some();
    r = if narrow {
        if has_acts {
            r.extra(|ui| {
                ui.horizontal_wrapped(|ui| row_acts(ui, row, acts));
            })
        } else {
            r
        }
    } else {
        r.meta_slot(0, |ui| {
            Status::new().kind(*kind).label(words.clone()).show(ui);
        })
        .acts_slot(|ui| row_acts(ui, row, acts))
    };
    if row.open {
        r = r.detail(|ui| detail(ui, &row.detail));
    }
    if r.show(ui).open {
        acts.push(Act::Open(row.part));
    }
}

fn detail(ui: &mut egui::Ui, detail: &Detail) {
    match detail {
        Detail::None => {}
        Detail::Rules { title, items } => {
            UiDetail::new(items.clone()).title(title.clone()).show(ui);
        }
        Detail::Notes { title, releases } => {
            let mut log = Changelog::new(releases);
            if let Some(title) = title {
                log = log.title(title.clone());
            }
            log.show(ui);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The engine builds

fn builds_group(ui: &mut egui::Ui, builds: &BuildsView, acts: &Acts) {
    let narrow = ui.available_width() < NARROW_ROWS;
    let mut open = builds.open;
    let count = builds.builds.len();
    let out = Group::new(SECTION_BUILDS)
        .parts(build_parts(narrow))
        .open(&mut open)
        .chip(move |ui| {
            Chip::n(count).show(ui);
        })
        .show(ui, |ui| {
            let end = builds.builds.len().saturating_sub(1);
            for (at, build) in builds.builds.iter().enumerate() {
                ui.push_id(("system-build", build.version.as_str()), |ui| {
                    let r = Row::new()
                        .parts(build_parts(narrow))
                        .name(format!("{} {}", super::ENGINE_LABEL, build.version))
                        .last(at == end)
                        .lead_slot(|ui| {
                            Icon::new(IconName::Bolt).size(20.0).show(ui);
                        });
                    let buttons = |ui: &mut egui::Ui| {
                        if build.in_use {
                            Status::new()
                                .kind(crate::ui::status::Kind::Ok)
                                .label(IN_USE)
                                .show(ui);
                            return;
                        }
                        if build.changing {
                            TimeBar::of(super::view::job_bar(None, String::new())).show(ui);
                        }
                        if small(ButtonKind::Ghost, REMOVE_BUILD)
                            .dis(builds.busy)
                            .show(ui)
                            .clicked()
                        {
                            acts.push(Act::RemoveBuild(build.version.clone()));
                        }
                        if small(ButtonKind::Sec, USE_BUILD)
                            .dis(builds.busy)
                            .show(ui)
                            .clicked()
                        {
                            acts.push(Act::UseBuild(build.version.clone()));
                        }
                    };
                    if narrow {
                        r.extra(|ui| {
                            ui.horizontal_wrapped(buttons);
                        })
                        .show(ui);
                    } else {
                        r.acts_slot(buttons).show(ui);
                    }
                });
            }
            ui.label(BUILDS_NOTE);
        });
    if out.response.changed() || open != builds.open {
        acts.push(Act::ToggleBuilds);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The folders

fn folders_panel(ui: &mut egui::Ui, view: &FoldersView, acts: &Acts) {
    match view {
        FoldersView::Reading => {
            Notice::new(NoticeKind::Acc, FOLDERS_READING)
                .spin(true)
                .show(ui);
        }
        FoldersView::Failed(why) => {
            Notice::new(NoticeKind::Err, super::FOLDERS_UNREAD.what)
                .details(format!("{}\n{why}", super::FOLDERS_UNREAD.detail))
                .action(|ui| {
                    press(
                        ui,
                        &Press {
                            label: super::TRY_AGAIN.to_owned(),
                            act: Act::RetryFolders,
                            dis: false,
                        },
                        acts,
                    );
                })
                .show(ui);
        }
        FoldersView::Listed(folders) => {
            Panel::new().show(ui, |ui| {
                for folder in folders {
                    ui.push_id(("system-folder", folder.key.name()), |ui| {
                        one_folder(ui, folder, acts);
                    });
                }
            });
        }
    }
}

fn one_folder(ui: &mut egui::Ui, view: &FolderView, acts: &Acts) {
    let id = egui::Id::NULL
        .with("system-folder-field")
        .with(view.key.name());
    let mut folder =
        Folder::new(id, view.label.clone(), view.path.clone(), view.state).none(FOLDER_NONE);
    if let Some(why) = &view.why {
        folder = folder.why(why.clone());
    }
    if let Some((free, need)) = view.space {
        folder = folder.space(Space::new(free, need));
    }
    let out = folder.show(ui);
    if let Some(path) = out.commit {
        acts.push(Act::Commit(view.key, path));
    }
    if out.browse {
        acts.push(Act::Browse(view.key));
    }
    if out.open {
        acts.push(Act::OpenFolder(view.key));
    }
}
