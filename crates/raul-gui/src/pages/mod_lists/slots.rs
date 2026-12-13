// SPDX-License-Identifier: GPL-3.0-only
//! The Collections page in the frame's slots, drawn from `crate::ui` only (the demo's `CollsPage.vue` with its
//! `Coll*.vue` parts). The bar, the body and what floats over the page are drawn from the page's [`Snapshot`]; each
//! press is collected as an [`Act`], and the page acts on them after the frame.

use super::rows::{self, PlanView};
use super::view::Act;
use super::view::{
    BannerKind, Body, DoneAct, DoneTone, DownloadView, KeyKind, KeyNotice, Lists, NextAct, Open,
    Problem, RunView, Snapshot, Tab,
};
use super::{
    ExportForm, ML_ABOUT, ML_ADD_NEXUS, ML_ADD_TTW, ML_BUNDLED, ML_CANCEL, ML_CLOSE,
    ML_COPY_DETAILS, ML_COPY_LOG, ML_DISCARD, ML_DONE, ML_DOWNLOAD_STOPPED_BODY,
    ML_DOWNLOAD_STOPPED_TITLE, ML_EXPORT, ML_GROUPS, ML_HAND_COUNT, ML_HAND_DONE, ML_HAND_FILE,
    ML_HAND_FOUND, ML_HAND_TITLE, ML_HAND_WAITING, ML_HIDE_LOG, ML_IMPORT, ML_IMPORT_EMPTY,
    ML_IMPORT_FROM_NEXUS, ML_LAST_RUN, ML_LOOK_IN_DOWNLOADS, ML_MARK_DONE, ML_MINE, ML_MORE,
    ML_NEEDS_TTW, ML_NEXT_NOTHING, ML_NEXT_STEP, ML_NO_INSTANCE, ML_NO_MODS, ML_NO_RUN_YET,
    ML_NONE_OF_YOUR_OWN, ML_NOT_DONE, ML_OPEN_SETTINGS, ML_PICK_ANOTHER, ML_READING,
    ML_READING_FILE, ML_RESUME, ML_SHOW, ML_SOURCE_LINK, ML_STOP_WATCHING, ML_STOPPING, ML_TAB_LOG,
    ML_TTW_BODY, ML_TTW_CHIP, ML_TTW_TITLE, ML_WATCH_BODY, ML_WATCH_TITLE, NexusAdd, PageId,
    Tokens, View, egui,
};
use crate::shell::frame::PageSlots;
use crate::ui::bar::Bar;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::download_run::DownloadRun;
use crate::ui::empty::Empty;
use crate::ui::grid::{RowParts, Track};
use crate::ui::icon::Icon as UiIcon;
use crate::ui::job_card::JobCard;
use crate::ui::kv::Kv;
use crate::ui::more::More;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::panel::Panel;
use crate::ui::row::{Chev, Row as UiRow};
use crate::ui::rows::Rows;
use crate::ui::section::Section;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tabs::Tab as TabItem;
use crate::ui::tag::Tag;
use crate::ui::task_card::TaskCard;
use crate::ui::task_cards::TaskCards;
use crate::ui::text::{Spacing, Text};
use crate::ui::time_bar::TimeBar as UiTimeBar;
use crate::ui::toolbar::Toolbar;
use crate::ui::types::{IconName, MenuItem, Tone};

/// The page in the frame's slots for one frame.
pub(super) struct Slots<'a> {
    /// What the page shows.
    pub snap: &'a Snapshot,
    /// What the search and the folds of the groups keep.
    pub plan: &'a mut PlanView,
    /// The dialog of the Install from Nexus…, while it is open.
    pub nexus: &'a mut Option<NexusAdd>,
    /// The Export dialog, while it is open.
    pub export: &'a mut Option<ExportForm>,
    /// The colours of the changes bar.
    pub tokens: Tokens,
    /// The changes the Profile holds that are not saved as a version.
    pub unsaved: Option<&'a mut crate::changes::Unsaved>,
    /// What was pressed.
    pub acts: std::cell::RefCell<Vec<Act>>,
}

/// The grid of the list of collections: an icon, the words, the tags, the count and the size.
fn list_parts() -> RowParts {
    RowParts {
        lead: Some(Track::Px(24.0)),
        tags: Some(Track::MaxContent),
        meta: vec![Track::Px(90.0), Track::Px(90.0)],
        chev: true,
        ..RowParts::default()
    }
}

/// The grid of the rows of the groups' bars (`CollOverview.vue`'s `GROUP`).
fn group_parts(narrow: bool) -> RowParts {
    let (bar, meta) = if narrow { (70.0, 80.0) } else { (260.0, 130.0) };
    RowParts {
        bar: Some(Track::Px(bar)),
        meta: vec![Track::Px(meta)],
        ..RowParts::default()
    }
}

/// The grid of the lines of a finished install (`CollInstall.vue`'s `ROW`).
fn done_parts() -> RowParts {
    RowParts {
        meta: vec![Track::Px(140.0)],
        acts: Some(Track::Px(110.0)),
        ..RowParts::default()
    }
}

/// The grid of the rows of the Run log.
fn log_parts() -> RowParts {
    RowParts {
        lead: Some(Track::Px(24.0)),
        ..RowParts::default()
    }
}

/// The grid of the rows of the mods left for a hand download.
fn hand_parts(narrow: bool) -> RowParts {
    RowParts {
        // A narrow row has its actions under the name.
        acts: (!narrow).then_some(Track::MaxContent),
        ..RowParts::default()
    }
}

/// The width of the list under which a collection's row keeps its name and its number of mods only.
const NARROW_LIST: f32 = 520.0;

/// A small button of `kind`.
fn small(kind: ButtonKind, label: impl Into<String>) -> Button {
    Button::new().kind(kind).sm(true).label(label)
}

impl PageSlots for Slots<'_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let snap = self.snap;
        let b = &snap.bar;
        let acts = &self.acts;
        let tabs: Vec<TabItem> = Tab::ALL
            .iter()
            .map(|t| TabItem::new(t.id(), t.label()))
            .collect();
        let mut cur = Some(b.tab.id().to_owned());
        let mut bar = PageBar::new(b.title.clone());
        if let Some(icon) = b.icon {
            bar = bar.icon(icon);
        }
        if let Some(status) = &b.status {
            bar = bar.status(status.clone());
        }
        if b.open {
            bar = bar.back(true).tabs(&tabs, &mut cur);
            if let Some(need) = b.ttw {
                bar = bar.chips(move |ui| {
                    Tag::new(ML_TTW_CHIP)
                        .icon(IconName::Ttw)
                        .tone(need.then_some(Tone::Warn))
                        .show(ui);
                });
            }
        }
        let open = b.open;
        bar = bar.actions(|ui| {
            if !open
                && Button::new()
                    .kind(ButtonKind::Primary)
                    .icon(IconName::Plus)
                    .label(ML_IMPORT)
                    .show(ui)
                    .clicked()
            {
                acts.borrow_mut().push(Act::Import);
            }
            let mut nexus = MenuItem::item(ML_ADD_NEXUS);
            nexus.icon = Some(IconName::Link);
            let mut export = MenuItem::item(ML_EXPORT);
            export.icon = Some(IconName::Up);
            let items = [nexus, export];
            match More::new(&items, ML_MORE).show(ui).pick {
                Some(0) => acts.borrow_mut().push(Act::NexusOpen),
                Some(1) => acts.borrow_mut().push(Act::ExportOpen),
                _ => {}
            }
        });
        let out = bar.show(ui);
        if out.back {
            acts.borrow_mut().push(Act::Back);
        }
        if let Some(tab) = cur.as_deref().and_then(Tab::of)
            && tab != b.tab
        {
            acts.borrow_mut().push(Act::Tab(tab));
        }
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let snap = self.snap;
        if let Some(problem) = &snap.problem {
            self.problem(ui, problem);
        }
        match &snap.body {
            Body::NoInstance => {
                let acts = &self.acts;
                Notice::new(NoticeKind::Info, ML_NO_INSTANCE)
                    .action(|ui| {
                        if small(ButtonKind::Primary, ML_OPEN_SETTINGS)
                            .show(ui)
                            .clicked()
                        {
                            acts.borrow_mut().push(Act::OpenSettings);
                        }
                    })
                    .show(ui);
            }
            Body::Reading => {
                Empty::new(ML_READING).loading(true).show(ui);
            }
            Body::Lists(lists) => self.lists(ui, lists),
            Body::Open(open) => self.open(ui, open),
        }
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let snap = self.snap;
        self.nexus_dialog(ui, snap);
        self.export_dialog(ui, snap);
        let t = self.tokens;
        crate::changes::bar(
            ui,
            full,
            &t,
            None,
            self.unsaved.as_deref_mut(),
            View::Page(PageId::Collections),
        );
    }
}

impl Slots<'_> {
    /// What went wrong, with what the command said, and for a file that could not be imported the way on.
    fn problem(&mut self, ui: &mut egui::Ui, problem: &Problem) {
        let acts = &self.acts;
        let said = super::super::settings::without_command_hints(&problem.why);
        let details = [problem.error.detail, said.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        let copy = said.clone();
        let import = problem.import;
        Notice::new(NoticeKind::Err, problem.error.what)
            .details(details)
            .action(|ui| {
                if import {
                    if small(ButtonKind::Ghost, ML_CLOSE).show(ui).clicked() {
                        acts.borrow_mut().push(Act::ImportClose);
                    }
                    if Button::new()
                        .kind(ButtonKind::Primary)
                        .label(ML_PICK_ANOTHER)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::ImportAgain);
                    }
                } else if small(ButtonKind::Sec, ML_COPY_DETAILS)
                    .icon(IconName::Copy)
                    .show(ui)
                    .clicked()
                {
                    ui.ctx().copy_text(copy.clone());
                }
            })
            .show(ui);
    }

    /// The collections: the bundled ones and the person's own.
    fn lists(&mut self, ui: &mut egui::Ui, lists: &Lists) {
        let acts = &self.acts;
        if lists.reading_file {
            Notice::new(NoticeKind::Info, ML_READING_FILE)
                .icon(IconName::Refresh)
                .spin(true)
                .show(ui);
        }
        if let Some(banner) = &lists.banner {
            let kind = match banner.kind {
                BannerKind::Running => NoticeKind::Acc,
                BannerKind::Warn => NoticeKind::Warn,
                BannerKind::Err => NoticeKind::Err,
            };
            let running = banner.kind == BannerKind::Running;
            Notice::new(kind, banner.text.clone())
                .icon(if running {
                    IconName::Refresh
                } else {
                    IconName::Warn
                })
                .spin(running)
                .action(|ui| {
                    if Button::new()
                        .kind(ButtonKind::Primary)
                        .label(ML_SHOW)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::OpenList(banner.list.clone()));
                    }
                })
                .show(ui);
        }
        let list_rows = |ui: &mut egui::Ui,
                         rows: &[super::view::ListRow],
                         acts: &std::cell::RefCell<Vec<Act>>| {
            // A narrow window has no room for the size and the Requires TTW tag next to the name: the open
            // collection says both.
            let narrow = ui.available_width() < NARROW_LIST;
            Rows::new().show(ui, |ui| {
                for (n, r) in rows.iter().enumerate() {
                    let size = if narrow {
                        String::new()
                    } else {
                        r.size.clone().unwrap_or_default()
                    };
                    let mut row = UiRow::new()
                        .parts(list_parts())
                        .name(r.name.clone())
                        .click(true)
                        .chev(Chev::Yes)
                        .last(n + 1 == rows.len())
                        .lead_slot(|ui| {
                            UiIcon::new(IconName::Box).size(20.0).show(ui);
                        })
                        .meta([r.mods.clone(), size]);
                    if !r.desc.is_empty() {
                        row = row.sub(r.desc.clone());
                    }
                    if r.ttw && !narrow {
                        row = row.tags_slot(|ui| {
                            Tag::new(ML_NEEDS_TTW).icon(IconName::Ttw).show(ui);
                        });
                    }
                    if row.show(ui).open {
                        acts.borrow_mut().push(Act::OpenList(r.id.clone()));
                    }
                }
            });
        };
        Section::new().title(ML_BUNDLED).show(ui, |ui| {
            list_rows(ui, &lists.bundled, acts);
        });
        Section::new().title(ML_MINE).show(ui, |ui| {
            if lists.mine.is_empty() {
                Empty::new(ML_NONE_OF_YOUR_OWN).show_with(ui, |ui| {
                    if small(ButtonKind::Ghost, ML_IMPORT_EMPTY).show(ui).clicked() {
                        acts.borrow_mut().push(Act::Import);
                    }
                    if small(ButtonKind::Ghost, ML_IMPORT_FROM_NEXUS)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::NexusOpen);
                    }
                });
            } else {
                list_rows(ui, &lists.mine, acts);
            }
        });
    }

    /// An open collection: its tab, and the download under it.
    fn open(&mut self, ui: &mut egui::Ui, open: &Open) {
        self.plan.filter = open.tab.filter();
        self.plan.empty = open.tab.empty();
        match open.tab {
            Tab::Overview => self.overview(ui, open),
            Tab::Log => self.log(ui, open),
            Tab::Download | Tab::Install | Tab::Installed => self.mods(ui, open),
        }
        self.download_card(ui, open);
    }

    /// The notice that says the collection requires Tale of Two Wastelands.
    fn ttw_notice(&mut self, ui: &mut egui::Ui, open: &Open) {
        if !open.need_ttw {
            return;
        }
        let acts = &self.acts;
        Notice::new(
            NoticeKind::Warn,
            ML_TTW_TITLE.replace("{list}", &open.doc.name),
        )
        .icon(IconName::Ttw)
        .details(ML_TTW_BODY)
        .action(|ui| {
            if Button::new()
                .kind(ButtonKind::Primary)
                .icon(IconName::Plus)
                .label(ML_ADD_TTW)
                .show(ui)
                .clicked()
            {
                acts.borrow_mut().push(Act::AddTtw);
            }
        })
        .show(ui);
    }

    /// The notices about the Nexus key and about the folder that is watched.
    fn key_and_watch(&mut self, ui: &mut egui::Ui, open: &Open) {
        let acts = &self.acts;
        if let Some(key) = &open.key {
            key_notice(ui, key, acts);
        }
        if open.watching {
            Notice::new(NoticeKind::Info, ML_WATCH_TITLE)
                .icon(IconName::Refresh)
                .spin(true)
                .details(ML_WATCH_BODY)
                .action(|ui| {
                    if small(ButtonKind::Ghost, ML_STOP_WATCHING)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::StopWatching);
                    }
                })
                .show(ui);
        }
    }

    /// The overview: how far it is, what stops it, what to do next, how each group stands, what it is.
    fn overview(&mut self, ui: &mut egui::Ui, open: &Open) {
        let ov = &open.overview;
        Panel::new().show(ui, |ui| {
            UiTimeBar::of(ov.bar.clone()).show(ui);
        });
        self.ttw_notice(ui, open);
        if open.doc.mods.is_empty() {
            Empty::new(ML_NO_MODS).show(ui);
        }
        self.run_card(ui, open);
        self.key_and_watch(ui, open);
        let acts = &self.acts;
        TaskCards::new().show(ui, |ui| {
            let sub = ov
                .next
                .as_ref()
                .map_or(ML_NEXT_NOTHING, |(text, ..)| text.as_str());
            TaskCard::new(IconName::Play, ML_NEXT_STEP, sub).show(ui, |ui| {
                if let Some((_, label, icon, act)) = &ov.next
                    && small(ButtonKind::Sec, *label)
                        .icon(*icon)
                        .show(ui)
                        .clicked()
                {
                    acts.borrow_mut().push(match act {
                        NextAct::Install => Act::Install,
                        NextAct::Download => Act::Tab(Tab::Download),
                    });
                }
            });
            TaskCard::new(IconName::Term, ML_LAST_RUN, ov.last.clone()).show(ui, |ui| {
                if small(ButtonKind::Ghost, ML_TAB_LOG).show(ui).clicked() {
                    acts.borrow_mut().push(Act::Tab(Tab::Log));
                }
            });
        });
        Section::new().title(ML_GROUPS).card(true).show(ui, |ui| {
            let narrow = ui.available_width() < NARROW_LIST;
            Rows::new().show(ui, |ui| {
                for (n, (title, segs, total, text)) in ov.groups.iter().enumerate() {
                    UiRow::new()
                        .parts(group_parts(narrow))
                        .name(title.clone())
                        .meta([text.clone()])
                        .last(n + 1 == ov.groups.len())
                        .bar_slot(|ui| {
                            Bar::new().segs(segs.clone()).total(*total).show(ui);
                        })
                        .show(ui);
                }
            });
        });
        Section::new().title(ML_ABOUT).card(true).show(ui, |ui| {
            Kv::new(ov.about.clone()).show(ui);
        });
    }

    /// The card of the install run: it runs, it stopped, it failed, or it ended.
    #[allow(clippy::too_many_lines)] // the card of the install run in each of its states
    fn run_card(&mut self, ui: &mut egui::Ui, open: &Open) {
        let acts = &self.acts;
        match &open.run {
            RunView::None => {}
            RunView::Running {
                title,
                state,
                bar,
                stopping,
            } => {
                let stopping = *stopping;
                JobCard::new(title.clone(), bar.clone())
                    .kind(IconName::Box)
                    .state_text(state.clone())
                    .action(|ui| {
                        let label = if stopping { ML_STOPPING } else { ML_CANCEL };
                        if small(ButtonKind::Ghost, label)
                            .dis(stopping)
                            .show(ui)
                            .clicked()
                        {
                            acts.borrow_mut().push(Act::CancelInstall);
                        }
                    })
                    .show(ui);
            }
            RunView::Stopped { text, details } => {
                Notice::new(NoticeKind::Warn, text.clone())
                    .details(details.clone())
                    .action(|ui| {
                        if Button::new()
                            .kind(ButtonKind::Sec)
                            .icon(IconName::Play)
                            .label(ML_RESUME)
                            .show(ui)
                            .clicked()
                        {
                            acts.borrow_mut().push(Act::Resume);
                        }
                    })
                    .more(|ui| {
                        if small(ButtonKind::Ghost, ML_DISCARD).show(ui).clicked() {
                            acts.borrow_mut().push(Act::Discard);
                        }
                    })
                    .show(ui);
            }
            RunView::Failed { text, details } => {
                Notice::new(NoticeKind::Err, text.clone())
                    .details(details.clone())
                    .action(|ui| {
                        if Button::new()
                            .kind(ButtonKind::Sec)
                            .label(ML_RESUME)
                            .show(ui)
                            .clicked()
                        {
                            acts.borrow_mut().push(Act::Resume);
                        }
                    })
                    .more(|ui| {
                        if small(ButtonKind::Ghost, ML_DISCARD).show(ui).clicked() {
                            acts.borrow_mut().push(Act::Discard);
                        }
                    })
                    .show(ui);
            }
            RunView::Done { title, warn, lines } => {
                Panel::new().show(ui, |ui| {
                    Notice::new(
                        if *warn {
                            NoticeKind::Warn
                        } else {
                            NoticeKind::Ok
                        },
                        title.clone(),
                    )
                    .inline(true)
                    .show(ui);
                    Rows::new().show(ui, |ui| {
                        for line in lines {
                            let kind = match line.tone {
                                DoneTone::Ok => StatusKind::Ok,
                                DoneTone::Warn => StatusKind::Warn,
                                DoneTone::Info => StatusKind::Info,
                                DoneTone::Fail => StatusKind::Fail,
                                DoneTone::Wait => StatusKind::Wait,
                            };
                            let mut row = UiRow::new()
                                .parts(done_parts())
                                .name(line.name)
                                .meta([line.value.clone()])
                                .meta_slot(0, |ui| {
                                    Status::new().kind(kind).label(line.value.clone()).show(ui);
                                });
                            if let Some((label, act)) = line.button {
                                row = row.acts_slot(move |ui| {
                                    if small(ButtonKind::Sec, label).show(ui).clicked() {
                                        acts.borrow_mut().push(match act {
                                            DoneAct::Show => Act::ShowMissing,
                                            DoneAct::Choose => Act::Choose,
                                            DoneAct::RetryAll => Act::RetryAll,
                                            DoneAct::Sort => Act::Sort,
                                        });
                                    }
                                });
                            }
                            row.show(ui);
                        }
                    });
                    Toolbar::new()
                        .end(|ui| {
                            if Button::new()
                                .kind(ButtonKind::Primary)
                                .label(ML_DONE)
                                .show(ui)
                                .clicked()
                            {
                                acts.borrow_mut().push(Act::Done);
                            }
                        })
                        .show(ui);
                });
            }
        }
    }

    /// The mods of one of the three tabs that list them: the search, what the tab can do, the groups.
    fn mods(&mut self, ui: &mut egui::Ui, open: &Open) {
        self.ttw_notice(ui, open);
        self.run_card(ui, open);
        if let Some(reading) = open.reading {
            Empty::new(reading).loading(true).show(ui);
            return;
        }
        if open.tab == Tab::Download {
            self.key_and_watch(ui, open);
        }
        let tools = &open.tools;
        let acts = &self.acts;
        let tab = open.tab;
        rows::tools(ui, self.plan, |ui| match tab {
            Tab::Download => {
                if let Some((label, dis, busy)) = &tools.download
                    && small(ButtonKind::Sec, label.clone())
                        .icon(IconName::Dl)
                        .dis(*dis)
                        .busy(*busy)
                        .show(ui)
                        .clicked()
                {
                    acts.borrow_mut().push(Act::DownloadAll);
                }
                if let Some(label) = &tools.open_next
                    && small(ButtonKind::Ghost, label.clone())
                        .icon(IconName::Ext)
                        .show(ui)
                        .clicked()
                {
                    acts.borrow_mut().push(Act::OpenNext);
                }
                if let Some(dis) = tools.look
                    && small(ButtonKind::Ghost, ML_LOOK_IN_DOWNLOADS)
                        .icon(IconName::Dl)
                        .dis(dis)
                        .show(ui)
                        .clicked()
                {
                    acts.borrow_mut().push(Act::Look);
                }
            }
            Tab::Install => {
                if let Some((label, dis)) = &tools.install
                    && small(ButtonKind::Primary, label.clone())
                        .icon(IconName::Dl)
                        .dis(*dis)
                        .show(ui)
                        .clicked()
                {
                    acts.borrow_mut().push(Act::Install);
                }
            }
            Tab::Installed => {
                if let Some((label, dis)) = &tools.enable
                    && small(ButtonKind::Sec, label.clone())
                        .icon(IconName::Check)
                        .dis(*dis)
                        .show(ui)
                        .clicked()
                {
                    acts.borrow_mut().push(Act::EnableAll);
                }
            }
            Tab::Overview | Tab::Log => {}
        });
        for (ev, i) in rows::plan_groups(ui, self.plan, &open.doc, &open.rows, &open.marks) {
            self.acts.borrow_mut().push(Act::Row(ev, i));
        }
        if open.tab == Tab::Download {
            self.by_hand(ui, open);
        }
        self.file_log(ui, open);
        if let Some((e, why)) = &open.late {
            self.problem(
                ui,
                &Problem {
                    error: *e,
                    why: why.clone(),
                    import: false,
                },
            );
        }
    }

    /// The mods left for a hand download, with their steps and a mark for each that is done.
    fn by_hand(&mut self, ui: &mut egui::Ui, open: &Open) {
        if open.hand.is_empty() {
            return;
        }
        let acts = &self.acts;
        let left = open.hand.iter().filter(|h| !h.done).count();
        Section::new()
            .title(ML_HAND_TITLE)
            .card(true)
            .show(ui, |ui| {
                Text::new()
                    .spacing(Spacing::Note)
                    .text(
                        ML_HAND_COUNT
                            .replace("{n}", &left.to_string())
                            .replace("{m}", &open.hand.len().to_string()),
                    )
                    .show(ui);
                let narrow = ui.available_width() < NARROW_LIST;
                Rows::new().show(ui, |ui| {
                    for (n, h) in open.hand.iter().enumerate() {
                        let mut sub = vec![h.why.clone()];
                        if let Some(file) = &h.file {
                            sub.push(ML_HAND_FILE.replace("{file}", file));
                        }
                        sub.extend(
                            h.steps
                                .iter()
                                .enumerate()
                                .map(|(i, s)| format!("{}. {s}", i + 1)),
                        );
                        let hand_acts = |ui: &mut egui::Ui| {
                            if h.page
                                && small(ButtonKind::Ghost, ML_SOURCE_LINK)
                                    .icon(IconName::Ext)
                                    .show(ui)
                                    .clicked()
                            {
                                acts.borrow_mut().push(Act::HandOpen(h.id.clone()));
                            }
                            if h.done {
                                Tag::new(ML_HAND_DONE).tone(Tone::Ok).show(ui);
                                if small(ButtonKind::Ghost, ML_NOT_DONE).show(ui).clicked() {
                                    acts.borrow_mut().push(Act::Mark(h.id.clone(), false));
                                }
                            } else {
                                if h.found && !h.needs_action {
                                    Tag::new(ML_HAND_FOUND).tone(Tone::Acc).show(ui);
                                } else {
                                    Tag::new(ML_HAND_WAITING).tone(Tone::Warn).show(ui);
                                }
                                if h.needs_action
                                    && small(ButtonKind::Sec, ML_MARK_DONE).show(ui).clicked()
                                {
                                    acts.borrow_mut().push(Act::Mark(h.id.clone(), true));
                                }
                            }
                        };
                        let row = UiRow::new()
                            .parts(hand_parts(narrow))
                            .name(h.name.clone())
                            .sub(sub.join("\n"))
                            .tall(true)
                            .last(n + 1 == open.hand.len());
                        if narrow {
                            row.extra(move |ui| {
                                ui.horizontal_wrapped(hand_acts);
                            })
                            .show(ui);
                        } else {
                            row.acts_slot(hand_acts).show(ui);
                        }
                    }
                });
            });
    }

    /// The log of the file a row opened.
    fn file_log(&mut self, ui: &mut egui::Ui, open: &Open) {
        let Some(log) = &open.file_log else {
            return;
        };
        let acts = &self.acts;
        Section::new()
            .title(log.file.clone())
            .card(true)
            .show(ui, |ui| {
                Toolbar::new()
                    .end(|ui| {
                        if small(ButtonKind::Ghost, ML_HIDE_LOG).show(ui).clicked() {
                            acts.borrow_mut().push(Act::HideLog);
                        }
                        if small(ButtonKind::Ghost, ML_COPY_LOG).show(ui).clicked() {
                            acts.borrow_mut().push(Act::CopyLog(log.text.clone()));
                        }
                    })
                    .show(ui);
                Text::new()
                    .spacing(Spacing::Block)
                    .text(log.text.clone())
                    .show(ui);
            });
    }

    /// The Run log: what the last download did for each file.
    fn log(&mut self, ui: &mut egui::Ui, open: &Open) {
        self.run_card(ui, open);
        let Some(title) = &open.log_title else {
            if matches!(open.run, RunView::None) {
                Empty::new(ML_NO_RUN_YET).show(ui);
            }
            return;
        };
        Text::new()
            .spacing(Spacing::Note)
            .text(title.clone())
            .show(ui);
        Rows::new().show(ui, |ui| {
            for (n, line) in open.log.iter().enumerate() {
                let (kind, icon_tone) = match line.kind {
                    "fail" => (IconName::Err, Tone::Err),
                    "hand" => (IconName::Hand, Tone::Warn),
                    "there" => (IconName::Ok, Tone::Info),
                    _ => (IconName::Ok, Tone::Ok),
                };
                UiRow::new()
                    .parts(log_parts())
                    .name(line.name.clone())
                    .sub(line.why.clone())
                    .last(n + 1 == open.log.len())
                    .lead_slot(move |ui| {
                        UiIcon::new(kind).size(16.0).tone(icon_tone).show(ui);
                    })
                    .show(ui);
            }
        });
        self.file_log(ui, open);
    }

    /// The download under the tabs: the run itself, and what it came to when it stopped.
    fn download_card(&mut self, ui: &mut egui::Ui, open: &Open) {
        let acts = &self.acts;
        match &open.download {
            DownloadView::None => {}
            DownloadView::Running {
                title,
                sub,
                note,
                stopping,
                items,
            } => {
                let stopping = *stopping;
                Panel::new().show(ui, |ui| {
                    let out = DownloadRun::new(items)
                        .title(title.clone())
                        .icon(IconName::Dl)
                        .sub(sub.clone())
                        .note(note.clone())
                        .acts(|ui| {
                            let label = if stopping { ML_STOPPING } else { ML_CANCEL };
                            if small(ButtonKind::Ghost, label)
                                .dis(stopping)
                                .show(ui)
                                .clicked()
                            {
                                acts.borrow_mut().push(Act::CancelDownload);
                            }
                        })
                        .show(ui);
                    if let Some(id) = out.get
                        && let Some(i) = open.rows.iter().position(|r| r.item.id == id)
                    {
                        acts.borrow_mut().push(Act::Row(rows::Event::Download, i));
                    }
                    if let Some((id, _)) = out.open
                        && let Some(i) = open.rows.iter().position(|r| r.item.id == id)
                    {
                        acts.borrow_mut().push(Act::Row(rows::Event::Open, i));
                    }
                });
            }
            DownloadView::Stopped => {
                Notice::new(NoticeKind::Warn, ML_DOWNLOAD_STOPPED_TITLE)
                    .details(ML_DOWNLOAD_STOPPED_BODY)
                    .action(|ui| {
                        if Button::new()
                            .kind(ButtonKind::Sec)
                            .icon(IconName::Play)
                            .label(ML_RESUME)
                            .show(ui)
                            .clicked()
                        {
                            acts.borrow_mut().push(Act::ResumeDownload);
                        }
                    })
                    .more(|ui| {
                        if small(ButtonKind::Ghost, ML_DISCARD).show(ui).clicked() {
                            acts.borrow_mut().push(Act::DiscardDownload);
                        }
                    })
                    .show(ui);
            }
            DownloadView::Ended { title, body, ok } => {
                Notice::new(
                    if *ok {
                        NoticeKind::Ok
                    } else {
                        NoticeKind::Warn
                    },
                    title.clone(),
                )
                .details(body.clone())
                .action(|ui| {
                    if small(ButtonKind::Sec, ML_CLOSE).show(ui).clicked() {
                        acts.borrow_mut().push(Act::CloseDownload);
                    }
                })
                .show(ui);
            }
        }
    }
}

/// A notice about the Nexus key.
fn key_notice(ui: &mut egui::Ui, key: &KeyNotice, acts: &std::cell::RefCell<Vec<Act>>) {
    let (kind, icon) = match key.kind {
        KeyKind::Reading => (NoticeKind::Info, IconName::Refresh),
        KeyKind::Info => (NoticeKind::Info, IconName::Key),
        KeyKind::Err => (NoticeKind::Err, IconName::Err),
    };
    let mut notice = Notice::new(kind, key.title)
        .icon(icon)
        .spin(key.kind == KeyKind::Reading);
    if !key.body.is_empty() {
        notice = notice.details(key.body);
    }
    if let Some(label) = key.button {
        notice = notice.action(move |ui| {
            if Button::new()
                .kind(ButtonKind::Primary)
                .label(label)
                .show(ui)
                .clicked()
            {
                acts.borrow_mut().push(Act::OpenSettings);
            }
        });
    }
    notice.show(ui);
}
