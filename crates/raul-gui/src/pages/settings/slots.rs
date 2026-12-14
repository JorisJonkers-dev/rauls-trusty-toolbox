// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Settings page from its [`Snapshot`] with the `ui` components (`SettingsPage.vue`) and answers with
//! [`Act`]s. It holds no state: a component that edits a value in place gets a copy of it, and what the copy became
//! is reported as an act.

use super::view::{
    Act, BarView, Body, Extra, FoldersView, GeneralView, LocGroup, LocView, MoreView, Problem,
    Snapshot, SwitchRow, Tab,
};
use super::{
    BUG_REPORT, BUG_REPORT_BUTTON, BUG_REPORT_NOTE, CHANNEL_ROLLING, CHANNEL_STABLE, INSTALL_TTW,
    LABEL_ENGINE_CHANNEL, RETRY, RUN_SETUP, RUN_SETUP_NOTE, SECTION_ADVANCED, SECTION_APPEARANCE,
    SECTION_NEXUS, SECTION_UPDATES, SHOW_IN_MODS, TAB_GENERAL, TAB_MORE, TTW_READ_AGAIN,
};
use crate::catalogue as msg;
use crate::pages::folders;
use crate::pages::parts::{confirm, nexus_row};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::grid::{RowParts, Track};
use crate::ui::group::Group;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::row::Row;
use crate::ui::seg::{Opt, Seg};
use crate::ui::status::Status;
use crate::ui::switch::Switch;
use crate::ui::tabs::Tab as TabItem;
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

/// The grid of the folder groups (`LOC` in the demo): the icon, the actions.
fn loc_parts() -> RowParts {
    RowParts {
        lead: Some(Track::Px(24.0)),
        acts: Some(Track::Px(112.0)),
        ..RowParts::default()
    }
}

/// The grid of the rows of More (`MORE` in the demo): the actions and the switch.
fn more_parts() -> RowParts {
    RowParts {
        acts: Some(Track::MaxContent),
        sw: true,
        ..RowParts::default()
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, what the page is doing and the tabs.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    let tabs = [
        TabItem::new(Tab::General.id(), TAB_GENERAL),
        TabItem::new(Tab::More.id(), TAB_MORE),
    ];
    let mut cur = Some(bar.tab.id().to_owned());
    let (kind, words) = &bar.status;
    PageBar::new(msg::PAGE_SETTINGS)
        .icon(IconName::Settings)
        .tabs(&tabs, &mut cur)
        .status_slot(|ui| {
            Status::new().kind(*kind).label(words.clone()).show(ui);
        })
        .show(ui);
    if let Some(tab) = cur.as_deref().and_then(Tab::of)
        && tab != bar.tab
    {
        acts.push(Act::Tab(tab));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page. `draft` is the Nexus key being typed: the field edits it in place.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, draft: &mut String, acts: &Acts) {
    match &snap.body {
        Body::General(general) => general_tab(ui, general, draft, acts),
        Body::More(more) => more_tab(ui, more, acts),
    }
}

/// What floats over the page: the confirmation, when one is asked.
pub fn over(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    if let Some(confirm) = &snap.dialog
        && let Some(answer) = confirm::show(ui, confirm)
    {
        acts.push(Act::Answer(answer));
    }
}

fn general_tab(ui: &mut egui::Ui, general: &GeneralView, draft: &mut String, acts: &Acts) {
    match &general.folders {
        FoldersView::Reading => folders::reading(ui),
        FoldersView::Failed(why) => {
            if folders::failed(ui, why) {
                acts.push(Act::Folder(folders::Act::Retry));
            }
        }
        FoldersView::Listed(groups) => {
            for group in groups {
                ui.push_id(("settings-group", group.group.key()), |ui| {
                    loc_group(ui, group, acts);
                });
            }
        }
    }
    ui.push_id("settings-nexus", |ui| {
        Group::new(SECTION_NEXUS).foldable(false).show(ui, |ui| {
            for act in nexus_row::show(ui, &general.nexus, draft) {
                acts.push(Act::Nexus(act));
            }
        });
    });
}

fn loc_group(ui: &mut egui::Ui, group: &LocGroup, acts: &Acts) {
    let mut open = group.open;
    Group::new(group.title)
        .parts(loc_parts())
        .open(&mut open)
        .show(ui, |ui| {
            for row in &group.rows {
                ui.push_id(("settings-loc", row.folder.id), |ui| loc_row(ui, row, acts));
            }
        });
    if open != group.open {
        acts.push(Act::Fold(group.group, open));
    }
}

/// A button in the field of a folder: an icon with its words as the title.
fn field_button(ui: &mut egui::Ui, icon: IconName, title: &str) -> bool {
    Button::new()
        .kind(ButtonKind::Ghost)
        .sm(true)
        .icon(icon)
        .title(title)
        .show(ui)
        .clicked()
}

fn loc_row(ui: &mut egui::Ui, row: &LocView, acts: &Acts) {
    let extra: crate::pages::folders::ExtraSlot<'_> = match row.extra {
        Extra::None => None,
        Extra::ShowTtw => Some(Box::new(|ui| {
            if field_button(ui, IconName::Mods, SHOW_IN_MODS) {
                acts.push(Act::ShowTtw);
            }
        })),
        Extra::InstallTtw => Some(Box::new(|ui| {
            if field_button(ui, IconName::Plus, INSTALL_TTW) {
                acts.push(Act::InstallTtw);
            }
        })),
        Extra::ReadTtw => Some(Box::new(|ui| {
            if field_button(ui, IconName::Refresh, TTW_READ_AGAIN) {
                acts.push(Act::ReadTtw);
            }
        })),
        Extra::RetryRoom => Some(Box::new(|ui| {
            if folders::retry_room(ui) {
                acts.push(Act::Folder(folders::Act::RetrySpace));
            }
        })),
    };
    let pressed = folders::show(ui, &row.folder, extra);
    match row.folder.key {
        Some(key) => {
            for act in pressed.acts(key) {
                acts.push(Act::Folder(act));
            }
        }
        // The cache is the only folder without a key that opens.
        None if pressed.open => acts.push(Act::OpenCache),
        None => {}
    }
}

fn more_tab(ui: &mut egui::Ui, more: &MoreView, acts: &Acts) {
    let mut look = more.look_open;
    Group::new(SECTION_APPEARANCE)
        .parts(more_parts())
        .open(&mut look)
        .show(ui, |ui| {
            let end = more.look.len().saturating_sub(1);
            for (at, row) in more.look.iter().enumerate() {
                switch_row(ui, row, at == end, acts);
            }
        });
    if look != more.look_open {
        acts.push(Act::Fold(super::view::Group::Look, look));
    }
    let mut updates = more.updates_open;
    Group::new(SECTION_UPDATES)
        .parts(more_parts())
        .open(&mut updates)
        .show(ui, |ui| {
            switch_row(ui, &more.update, false, acts);
            Row::new()
                .name(LABEL_ENGINE_CHANNEL)
                .sub(more.channel.0.clone())
                .acts(true)
                .acts_slot(|ui| {
                    // No command sets the channel, so the control is shown and cannot be pressed.
                    let mut value = if more.channel.1 { "rolling" } else { "stable" }.to_owned();
                    ui.add_enabled_ui(false, |ui| {
                        Seg::new(
                            &mut value,
                            [
                                Opt::new("stable", CHANNEL_STABLE),
                                Opt::new("rolling", CHANNEL_ROLLING),
                            ],
                            LABEL_ENGINE_CHANNEL,
                        )
                        .show(ui);
                    });
                })
                .last(true)
                .show(ui);
        });
    if updates != more.updates_open {
        acts.push(Act::Fold(super::view::Group::Updates, updates));
    }
    if let Some(problem) = &more.problem {
        problem_notice(ui, problem, acts);
    }
    let mut advanced = more.advanced_open;
    Group::new(SECTION_ADVANCED)
        .parts(more_parts())
        .open(&mut advanced)
        .show(ui, |ui| {
            Row::new()
                .name(BUG_REPORT)
                .sub(BUG_REPORT_NOTE)
                .acts(true)
                .acts_slot(|ui| {
                    if Button::new()
                        .sm(true)
                        .icon(IconName::Archive)
                        .label(BUG_REPORT_BUTTON)
                        .show(ui)
                        .clicked()
                    {
                        acts.push(Act::BugReport);
                    }
                })
                .show(ui);
            Row::new()
                .name(RUN_SETUP)
                .sub(RUN_SETUP_NOTE)
                .acts(true)
                .acts_slot(|ui| {
                    if Button::new()
                        .sm(true)
                        .danger(true)
                        .icon(IconName::Refresh)
                        .label(RUN_SETUP)
                        .show(ui)
                        .clicked()
                    {
                        acts.push(Act::StartAgain);
                    }
                })
                .last(true)
                .show(ui);
        });
    if advanced != more.advanced_open {
        acts.push(Act::Fold(super::view::Group::Advanced, advanced));
    }
}

/// A row with a switch at its end.
fn switch_row(ui: &mut egui::Ui, row: &SwitchRow, last: bool, acts: &Acts) {
    let mut on = row.on;
    let mut line = Row::new().name(row.name).sw(true);
    if let Some(sub) = row.sub {
        line = line.sub(sub);
    }
    line.sw_slot(|ui| {
        if Switch::new(&mut on, row.label)
            .dis(row.dis)
            .show(ui)
            .changed()
        {
            acts.push(Act::Switch(row.toggle, on));
        }
    })
    .last(last)
    .show(ui);
}

/// What went wrong with the update check setting, under both rows of Updates.
fn problem_notice(ui: &mut egui::Ui, problem: &Problem, acts: &Acts) {
    let mut retry = false;
    let mut notice = Notice::new(NoticeKind::Err, problem.what)
        .inline(true)
        .details(format!("{}\n{}", problem.detail, problem.said));
    if problem.retry {
        notice = notice.action(|ui| {
            retry = Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(RETRY)
                .show(ui)
                .clicked();
        });
    }
    notice.show(ui);
    if retry {
        acts.push(Act::RetryAutoCheck);
    }
}
