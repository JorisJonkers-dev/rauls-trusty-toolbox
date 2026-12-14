// SPDX-License-Identifier: GPL-3.0-only
//! From the page's state to what one frame draws: pure functions of the state, tested without drawing.

use super::view::{
    Act, BarView, Body, BuildView, BuildsView, Card, Detail, FoldersView, JobView, NoticeView,
    Press, RowView, Snapshot, TechView, UpdatesView, job_bar, step_of,
};
use super::{
    CHECK_AGAIN, DOWNLOADED, ENGINE_KEEPS, ENGINE_LABEL, ENGINE_STAGE_INSTALLING,
    ENGINE_STAGE_STARTS, ENGINE_UNAVAILABLE, ENGINE_UPDATING, GO_BACK, IN_ENGINE_UPDATE, INSTALLED,
    INSTALLED_NOW, INSTALLED_TAG, PARTS_FAILED, PARTS_UNREAD, Part, READING_PARTS, ROLE_ENGINE,
    ROLE_TOOLBOX, ROLLING_BACK, RULES_DETAIL, RULES_MESSAGES, RULES_NEVER, RULES_NEW,
    RULES_NO_MESSAGES, RULES_ROW, RULES_SUB, RULES_UP_TO_DATE, RULES_UPDATED, RULES_UPDATED_ONE,
    RULES_UPDATING, RULES_USED, RULES_USED_KEY, SECTION_BUILDS, STAGE_CHECKING, STAGE_DOWNLOADING,
    STAGE_INSTALLING, STAGE_RESTARTING, STEP_OF, SUB_DOWNLOADING, SUB_INSTALLING, TECH_INFO,
    TITLE_NOT_HERE, TITLE_READY, TITLE_UPDATED, TITLE_WENT_BACK, TOOLBOX_CURRENT, TOOLBOX_LABEL,
    TOOLBOX_UPDATE, TRY_AGAIN, UPDATE_FAILED, UPDATE_READING, UPDATE_RULES, UPDATE_TO, UPDATING_TO,
    VERSION_UNKNOWN, VERSION_UNREADABLE, Versions, WAITING_NOTE, WENT_BACK, WHATS_NEW,
    engine_shown, toolbox_shown,
};
use crate::catalogue::ErrorText;
use crate::pages::folders::{folder_view, label_of};
use crate::pages::parts::page_acts;
use crate::ui::changelog::{LineKind, Release};
use crate::ui::kv::KvItem;
use crate::ui::notice::Kind as NoticeKind;
use crate::ui::status::Kind as StatusKind;
use crate::ui::types::IconName;
use crate::widgets::Tone;
use raul_ui_model::pages::settings::{Fetch, Key};
use raul_ui_model::pages::versions::{Apply, Update};
use raul_ui_service::parts::{NoteLine, PartsReport, ReleaseNote};

/// The kind of status a header tone says.
pub fn status_kind(tone: Option<Tone>) -> StatusKind {
    match tone {
        Some(Tone::Accent) => StatusKind::Run,
        Some(Tone::Ok) => StatusKind::Ok,
        Some(Tone::Info) => StatusKind::Info,
        Some(Tone::Warn) => StatusKind::Warn,
        _ => StatusKind::Off,
    }
}

/// A failure as a notice: what happened, what is untouched and why, with the words ready to copy.
pub fn failure(error: &ErrorText, why: &str) -> NoticeView {
    NoticeView::new(NoticeKind::Err, error.what)
        .details(format!("{}\n{why}", error.detail))
        .copy(format!("{}\n{why}", error.what))
}

/// How long ago the rules were updated, in the words of their state.
pub fn rules_updated(days: Option<u32>) -> String {
    match days {
        None => RULES_NEVER.to_owned(),
        Some(1) => RULES_UPDATED_ONE.to_owned(),
        Some(days) => RULES_UPDATED.replace("{days}", &days.to_string()),
    }
}

/// The releases of the Toolbox's change list, as the changelog shows them.
pub fn releases_of(notes: &[ReleaseNote]) -> Vec<Release> {
    notes
        .iter()
        .map(|n| {
            let release = Release::new(&n.version, &n.date, lines_of(&n.lines));
            if n.with_update {
                release.tag(super::WITH_UPDATE, StatusKind::Info)
            } else if n.installed {
                release.tag(INSTALLED_TAG, StatusKind::Ok)
            } else {
                release
            }
        })
        .collect()
}

/// The lines of a release: a feature or a fix, each with its words.
pub fn lines_of(lines: &[NoteLine]) -> Vec<(LineKind, String)> {
    lines
        .iter()
        .map(|l| {
            let kind = if l.feature {
                LineKind::Feat
            } else {
                LineKind::Fix
            };
            (kind, l.text.clone())
        })
        .collect()
}

impl Versions {
    /// The Folders tab: the game and the storage folders.
    pub(super) fn folders_view(&self) -> FoldersView {
        match &self.folders.state.config {
            Fetch::Idle | Fetch::Loading => FoldersView::Reading,
            Fetch::Failed(why) => FoldersView::Failed(why.clone()),
            Fetch::Ready(_) => FoldersView::Listed(
                [
                    (Key::NewVegas, false),
                    (Key::Fallout3, true),
                    (Key::StorageRoot, false),
                ]
                .into_iter()
                .map(|(key, optional)| {
                    folder_view(
                        key,
                        label_of(key).to_owned(),
                        optional,
                        false,
                        self.folders.state.field(key),
                        self.folders.room(),
                    )
                })
                .collect(),
            ),
        }
    }

    /// What this frame draws.
    pub(super) fn snapshot(&self) -> Snapshot {
        let body = match self.tab {
            super::Tab::Updates => Body::Updates(self.updates_view()),
            super::Tab::Folders => Body::Folders(self.folders_view()),
        };
        Snapshot {
            bar: self.bar_view(),
            body,
            tech: self.tech.then(|| self.tech_view()),
        }
    }

    /// The Technical info: the versions the Toolbox runs with and the system under it, as pairs and as text to copy.
    pub(super) fn tech_view(&self) -> TechView {
        let report = self.parts.ready();
        let unknown = || super::TECH_UNKNOWN.to_owned();
        let toolbox = self.state.raul().map_or_else(unknown, str::to_owned);
        let engine = report.map_or_else(unknown, |r| r.engine.version.clone());
        let builds = report.map_or_else(unknown, |r| {
            if r.builds.is_empty() {
                unknown()
            } else {
                r.builds.join(", ")
            }
        });
        let rules = report.map_or_else(unknown, |r| {
            format!(
                "LOOT masterlist, {}",
                rules_updated(r.loot.updated_days_ago)
            )
        });
        let system = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
        let items = vec![
            KvItem::new(TOOLBOX_LABEL, toolbox).mono(true),
            KvItem::new(ENGINE_LABEL, engine).mono(true),
            KvItem::new(SECTION_BUILDS, builds).mono(true),
            KvItem::new(RULES_ROW, rules),
            KvItem::new(super::TECH_SYSTEM, system).mono(true),
        ];
        let text = items
            .iter()
            .map(|item| format!("{}: {}", item.label, item.value.join(", ")))
            .collect::<Vec<_>>()
            .join("\n");
        TechView { items, text }
    }

    /// The bar: the status with how long ago the check was, and the actions (the main one, the rest in the menu).
    pub(super) fn bar_view(&self) -> BarView {
        let words = self.header_words();
        let (text, tone) = words.first().cloned().unwrap_or_default();
        let (main, rest) = self.bar_acts();
        BarView {
            tab: self.tab,
            status: (status_kind(tone), text),
            note: words.get(1).map(|(text, _)| text.clone()),
            main,
            rest,
        }
    }

    /// The bar's actions. While something runs there are none (the job card has its own Cancel); the main one is the
    /// Toolbox step and the engine update together, or the check when nothing is due, and the check goes to the menu
    /// beside the other one.
    #[allow(clippy::type_complexity)]
    fn bar_acts(&self) -> (Option<(Act, page_acts::Act)>, Vec<(Act, page_acts::Act)>) {
        if self.state.update == Update::Checking || self.toolbox_busy() {
            return (None, Vec::new());
        }
        let check = (
            Act::Check,
            page_acts::Act::new(CHECK_AGAIN).icon(IconName::Refresh),
        );
        let tech = (Act::Technical, page_acts::Act::new(TECH_INFO));
        let Some((label, _)) = self.primary() else {
            return (Some(check), vec![tech]);
        };
        // While a part is read or changed the engine update cannot start: the button waits, rather than take a
        // press and drop it.
        let ready = self.reading.is_none() || !self.engine_due();
        let mut main = page_acts::Act::new(label).icon(IconName::Dl).dis(!ready);
        if let Some(line) = self.available_line() {
            main = main.title(line);
        }
        (Some((Act::Primary, main)), vec![check, tech])
    }

    /// The Updates tab.
    fn updates_view(&self) -> UpdatesView {
        let report = match &self.parts {
            Fetch::Ready(report) => Some(report),
            _ => None,
        };
        UpdatesView {
            cards: self.cards(),
            rows: self.rows(report),
            builds: report.map(|r| self.builds(r)),
        }
    }

    /// The notices and job cards at the top, in the demo's order: what runs or went wrong with the check and the
    /// update, then the engine, then why updates are not here, then what has been installed.
    pub(super) fn cards(&self) -> Vec<Card> {
        let mut cards = Vec::new();
        if self.state.update == Update::Checking {
            cards.push(Card::Notice(
                NoticeView::new(NoticeKind::Acc, super::TITLE_CHECKING).spin(),
            ));
        }
        cards.extend(self.apply_cards());
        match &self.state.update {
            Update::Idle | Update::Checking | Update::Checked { .. } => {}
            Update::Failed(why) if why == super::WAITING.what => cards.push(Card::Notice(
                NoticeView::new(NoticeKind::Info, WAITING_NOTE),
            )),
            Update::Failed(why) => cards.push(Card::Notice(failure(
                &UPDATE_FAILED,
                &super::without_command_hints(why),
            ))),
        }
        if let Some(why) = &self.restart_error {
            // The press was taken and the Toolbox did not start: the window stays, and says why.
            cards.push(Card::Notice(failure(&super::RESTART_FAILED, why)));
        }
        if let Pace::Running(fraction) = self.under.engine {
            cards.push(Card::Job(self.engine_job(fraction)));
        }
        if let Some(why) = &self.parts_error {
            cards.push(Card::Notice(failure(&PARTS_FAILED, why)));
        }
        if let Some(reason) = self.state.not_updatable() {
            let mut notice = NoticeView::new(NoticeKind::Info, TITLE_NOT_HERE);
            if !reason.is_empty() {
                notice = notice.details(reason);
            }
            cards.push(Card::Notice(notice));
        }
        if let Apply::Installed(v) = &self.state.apply {
            let previous = match &self.state.status {
                Fetch::Ready(s) => s.previous.clone(),
                _ => None,
            };
            let details = match previous {
                Some(p) => INSTALLED.replace("{previous}", &p),
                None => INSTALLED_NOW.to_owned(),
            };
            cards.push(Card::Notice(
                NoticeView::new(NoticeKind::Ok, TITLE_UPDATED.replace("{version}", v))
                    .details(details),
            ));
        }
        cards.extend(self.read_cards());
        cards
    }

    /// The cards of the Toolbox's own change: the step that runs, or what it answered.
    fn apply_cards(&self) -> Vec<Card> {
        let newer = self
            .state
            .newer()
            .map_or(String::new(), |r| r.version.clone());
        let fraction = self.toolbox_fraction();
        match &self.state.apply {
            Apply::Idle | Apply::Installed(_) => Vec::new(),
            Apply::Downloading | Apply::Installing => {
                let left = match fraction {
                    Some(f) => step_line(
                        step_of(Some(f)),
                        [
                            STAGE_DOWNLOADING,
                            STAGE_CHECKING,
                            STAGE_INSTALLING,
                            STAGE_RESTARTING,
                        ],
                    ),
                    None if matches!(self.state.apply, Apply::Downloading) => {
                        SUB_DOWNLOADING.to_owned()
                    }
                    None => SUB_INSTALLING.to_owned(),
                };
                vec![Card::Job(JobView {
                    title: UPDATING_TO.replace("{version}", &newer),
                    bar: job_bar(fraction, left),
                    note: None,
                    cancel: true,
                })]
            }
            Apply::RollingBack => vec![Card::Job(JobView {
                title: ROLLING_BACK.to_owned(),
                bar: job_bar(fraction, String::new()),
                note: None,
                cancel: true,
            })],
            Apply::Ready(v) => vec![Card::Notice(
                NoticeView::new(NoticeKind::Ok, TITLE_READY)
                    .details(DOWNLOADED.replace("{version}", v)),
            )],
            Apply::WentBack(v) => vec![Card::Notice(
                NoticeView::new(NoticeKind::Ok, TITLE_WENT_BACK)
                    .details(WENT_BACK.replace("{version}", v)),
            )],
            Apply::Failed(why) => vec![Card::Notice(failure(&super::APPLY_FAILED, why))],
        }
    }

    /// The card of the engine change that runs: its step, and that the game keeps running on the engine it has.
    fn engine_job(&self, fraction: Option<f32>) -> JobView {
        let line = self.engine_line();
        let to = line
            .as_ref()
            .and_then(|e| e.update_to.clone())
            .unwrap_or_default();
        let current = line.map_or_else(String::new, |e| e.version);
        let installing = ENGINE_STAGE_INSTALLING.replace("{current}", &current);
        let left = step_line(
            step_of(fraction),
            [
                STAGE_DOWNLOADING,
                STAGE_CHECKING,
                installing.as_str(),
                ENGINE_STAGE_STARTS,
            ],
        );
        JobView {
            title: ENGINE_UPDATING.replace("{version}", &to),
            bar: job_bar(fraction, left),
            note: Some(ENGINE_KEEPS.replace("{current}", &current)),
            cancel: false,
        }
    }

    /// What the reads say: the version that is not read, and the engine and rules that are not.
    fn read_cards(&self) -> Vec<Card> {
        let mut cards = Vec::new();
        if self.state.raul().is_none() {
            match &self.state.shipped {
                Fetch::Failed(why) if why == super::WAITING.what => cards.push(Card::Notice(
                    NoticeView::new(NoticeKind::Info, WAITING_NOTE),
                )),
                Fetch::Failed(why) => cards.push(Card::Notice(failure(
                    &VERSION_UNREADABLE,
                    &super::without_command_hints(why),
                ))),
                Fetch::Idle | Fetch::Loading => cards.push(Card::Notice(
                    NoticeView::new(NoticeKind::Acc, UPDATE_READING).spin(),
                )),
                Fetch::Ready(_) => {}
            }
        }
        match &self.parts {
            Fetch::Failed(why) => {
                let words = super::without_command_hints(why);
                cards.push(Card::Notice(
                    NoticeView::new(NoticeKind::Err, PARTS_UNREAD)
                        .details(words.clone())
                        .copy(format!("{PARTS_UNREAD}\n{words}"))
                        .action(Press {
                            label: TRY_AGAIN.to_owned(),
                            act: Act::RetryParts,
                            dis: self.reading.is_some(),
                        }),
                ));
            }
            Fetch::Idle | Fetch::Loading => cards.push(Card::Notice(
                NoticeView::new(NoticeKind::Acc, READING_PARTS).spin(),
            )),
            Fetch::Ready(_) => {}
        }
        cards
    }

    /// The rows: the load order rules, the Toolbox and the engine. While the parts are not read there are the
    /// Toolbox's alone; when they cannot be read the rows of the rules and the engine say so.
    fn rows(&self, report: Option<&PartsReport>) -> Vec<RowView> {
        let mut rows = Vec::new();
        match (report, &self.parts) {
            (Some(report), _) => {
                rows.push(self.rules_row(report));
                rows.push(self.toolbox_row());
                rows.push(self.engine_row(report));
            }
            (None, Fetch::Failed(_)) => {
                rows.push(unavailable_row(
                    Part::Rules,
                    RULES_ROW,
                    RULES_SUB,
                    IconName::Load,
                ));
                rows.push(self.toolbox_row());
                rows.push(unavailable_row(
                    Part::Engine,
                    ENGINE_LABEL,
                    ROLE_ENGINE,
                    IconName::Bolt,
                ));
            }
            (None, _) => rows.push(self.toolbox_row()),
        }
        rows
    }

    /// The row of the load order rules: when they were updated, and how many messages are new.
    fn rules_row(&self, report: &PartsReport) -> RowView {
        let running = matches!(self.under.loot, Pace::Running(_));
        let updated = rules_updated(report.loot.updated_days_ago);
        let messages = report.loot.new_messages;
        let status = if running {
            (StatusKind::Run, RULES_UPDATING.to_owned())
        } else if messages > 0 {
            (
                StatusKind::Dl,
                RULES_NEW.replace("{n}", &messages.to_string()),
            )
        } else {
            (
                StatusKind::Ok,
                RULES_UP_TO_DATE.replace("{updated}", &updated),
            )
        };
        let news = if messages > 0 {
            super::RULES_MESSAGES_COUNT.replace("{n}", &messages.to_string())
        } else {
            RULES_NO_MESSAGES.to_owned()
        };
        RowView {
            part: Part::Rules,
            name: RULES_ROW.to_owned(),
            sub: RULES_SUB.to_owned(),
            icon: IconName::Load,
            status,
            dev: false,
            // The demo offers the update only when new rules are out; the Toolbox cannot tell whether the
            // masterlist moved on, so the rules can always be updated by hand.
            update: Some(Press {
                label: UPDATE_RULES.to_owned(),
                act: Act::UpdateRules,
                dis: running || self.reading.is_some(),
            }),
            back: None,
            open: self.open == Some(Part::Rules),
            detail: Detail::Rules {
                title: RULES_DETAIL.to_owned(),
                items: vec![
                    KvItem::new(RULES_MESSAGES, news),
                    KvItem::new(RULES_USED_KEY, RULES_USED),
                ],
            },
        }
    }

    /// The Toolbox's row: its version, the update, the way back and the change list.
    fn toolbox_row(&self) -> RowView {
        let version = self.state.raul().map(toolbox_shown);
        let newer = self
            .state
            .newer()
            .filter(|_| !self.installed())
            .map(|r| r.version.clone());
        let busy = self.toolbox_busy();
        let status = match (&version, &newer) {
            (Some(v), Some(n)) => (
                StatusKind::Dl,
                TOOLBOX_UPDATE.replace("{from}", v).replace("{to}", n),
            ),
            (Some(v), None) => (StatusKind::Ok, TOOLBOX_CURRENT.replace("{version}", v)),
            (None, _) => match &self.state.shipped {
                Fetch::Idle | Fetch::Loading => (StatusKind::Run, UPDATE_READING.to_owned()),
                Fetch::Failed(_) | Fetch::Ready(_) => (StatusKind::Off, VERSION_UNKNOWN.to_owned()),
            },
        };
        let notes = match &self.parts {
            Fetch::Ready(r) => r.notes.as_slice(),
            _ => &[],
        };
        RowView {
            part: Part::Toolbox,
            name: TOOLBOX_LABEL.to_owned(),
            sub: ROLE_TOOLBOX.to_owned(),
            icon: IconName::App,
            status,
            dev: false,
            update: newer.as_ref().filter(|_| !busy).map(|n| Press {
                label: UPDATE_TO.replace("{version}", n),
                act: Act::UpdateToolbox,
                dis: false,
            }),
            back: self.state.go_back_to().filter(|_| !busy).map(|p| Press {
                label: GO_BACK.replace("{version}", p),
                act: Act::GoBack,
                dis: false,
            }),
            open: self.open == Some(Part::Toolbox),
            detail: if notes.is_empty() {
                Detail::None
            } else {
                Detail::Notes {
                    title: Some(WHATS_NEW.to_owned()),
                    releases: releases_of(notes),
                }
            },
        }
    }

    /// The engine's row: its version and the update out for it, with its release notes.
    fn engine_row(&self, report: &PartsReport) -> RowView {
        let engine = &report.engine;
        let status = match &engine.update_to {
            Some(to) => (
                StatusKind::Dl,
                TOOLBOX_UPDATE
                    .replace("{from}", &engine.version)
                    .replace("{to}", to),
            ),
            None => (
                StatusKind::Ok,
                TOOLBOX_CURRENT.replace(
                    "{version}",
                    &engine_shown(&engine.version, engine.built_from_source),
                ),
            ),
        };
        let release = match &engine.update_to {
            Some(to) => Some(
                Release::new(to, "", lines_of(&engine.notes))
                    .tag(IN_ENGINE_UPDATE, StatusKind::Info),
            ),
            None if !engine.notes.is_empty() => {
                Some(Release::new(&engine.version, "", lines_of(&engine.notes)))
            }
            None => None,
        };
        RowView {
            part: Part::Engine,
            name: ENGINE_LABEL.to_owned(),
            sub: ROLE_ENGINE.to_owned(),
            icon: IconName::Bolt,
            status,
            dev: engine.dev_build,
            update: engine
                .update_to
                .as_ref()
                .filter(|_| !self.toolbox_busy())
                .map(|to| Press {
                    label: UPDATE_TO.replace("{version}", to),
                    act: Act::UpdateEngine,
                    // A press while a part is read or changed could start nothing: the button waits.
                    dis: self.reading.is_some(),
                }),
            back: None,
            open: self.open == Some(Part::Engine),
            detail: match release {
                Some(release) => Detail::Notes {
                    title: None,
                    releases: vec![release],
                },
                None => Detail::None,
            },
        }
    }

    /// The kept engine builds.
    fn builds(&self, report: &PartsReport) -> BuildsView {
        let changing = self
            .changing_build
            .as_ref()
            .filter(|_| self.under.build != Pace::Idle);
        BuildsView {
            open: self.builds_open,
            builds: report
                .builds
                .iter()
                .map(|build| BuildView {
                    version: build.clone(),
                    in_use: *build == report.engine.version,
                    changing: changing == Some(build),
                })
                .collect(),
            busy: self.reading.is_some(),
        }
    }
}

use super::Pace;

/// "Step 2 of 4 · Checking the download".
fn step_line(step: usize, stages: [&str; 4]) -> String {
    STEP_OF
        .replace("{n}", &(step + 1).to_string())
        .replace("{stage}", stages.get(step).copied().unwrap_or_default())
}

/// A row of a part that cannot be read in this build: it says so and offers nothing.
fn unavailable_row(part: Part, name: &str, sub: &str, icon: IconName) -> RowView {
    RowView {
        part,
        name: name.to_owned(),
        sub: sub.to_owned(),
        icon,
        status: (StatusKind::Off, ENGINE_UNAVAILABLE.to_owned()),
        dev: false,
        update: None,
        back: None,
        open: false,
        detail: Detail::None,
    }
}
