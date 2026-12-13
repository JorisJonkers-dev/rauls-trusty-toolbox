// SPDX-License-Identifier: GPL-3.0-only
//! What the Collections page shows, as plain data: the page's bar and body, built from what the page knows and
//! drawn by `slots.rs` from `crate::ui`. Nothing here draws, and nothing here changes the page: a pure function of
//! the page's state (`ModLists::snapshot`) to the view, which the tests read without drawing.

use super::rows::{Event, RowMarks};
use super::{
    Counts, ErrorText, FILL_STARTING, Fetch, Filter, Job, JobId, JobView, KeyStatus, ListDoc,
    ML_ABOUT_DESC, ML_ABOUT_MINE, ML_ABOUT_MODS, ML_ABOUT_SOURCE, ML_ABOUT_TTW, ML_ADD_KEY,
    ML_BUNDLED, ML_CHECKING_BUTTON, ML_DONE_NONE, ML_DONE_OFF, ML_DONE_ONE, ML_DONE_TITLE,
    ML_DOWNLOAD_ALL, ML_DOWNLOADING, ML_DOWNLOADING_LIST, ML_EMPTY_DOWNLOAD, ML_EMPTY_INSTALL,
    ML_EMPTY_INSTALLED, ML_ENABLE_ALL, ML_ENABLING, ML_FAILED_ROW, ML_GROUP_INSTALLED,
    ML_HAND_WHY_NONE, ML_HAND_WHY_SITE, ML_INSTALL, ML_INSTALL_FAILED, ML_INSTALL_N,
    ML_INSTALL_ONE, ML_INSTALLING, ML_INSTALLING_LIST, ML_KEY_CHECKING, ML_KEY_UNCHECKED_TITLE,
    ML_LAST_DONE, ML_LAST_FAILED, ML_LAST_NONE, ML_LAST_RUNNING, ML_LAST_STOPPED,
    ML_LEGEND_DOWNLOAD, ML_LEGEND_HAND, ML_LEGEND_INSTALLED, ML_LEGEND_READY, ML_MOD_ONE, ML_MODS,
    ML_NEXT_DOWNLOAD, ML_NEXT_HAND, ML_NEXT_INSTALL, ML_NOT_NEEDED, ML_NOT_SORTED, ML_OF_INSTALLED,
    ML_OPEN, ML_OPEN_NEXT, ML_OPEN_SETTINGS, ML_PLUGINS, ML_READING_PLAN, ML_REPORT_DOWNLOADED,
    ML_REPORT_THERE, ML_REPORT_TITLE, ML_REQUIRED, ML_RETRY_ALL, ML_SHOW, ML_SORT, ML_SORT_UNKNOWN,
    ML_STILL_TO_DOWNLOAD, ML_STOPPED_AT, ML_STOPPED_BODY, ML_STOPPED_TITLE, ML_STOPPING,
    ML_TAB_DOWNLOAD, ML_TAB_INSTALL, ML_TAB_INSTALLED, ML_TAB_LOG, ML_TAB_OVERVIEW, ML_UNGROUPED,
    ML_WAITING_ANSWERS, ModLists, Order, Page, PageCx, PlanRow, Row, Run, Where, choices,
    hand_steps, is_import_error, key_reason, key_unread, model, outcome_text,
};
use crate::ui::kv::KvItem;
use crate::ui::types::{BarSeg, IconName, SegKind, TimeBar, TimeCount, Tone};
use raul_ui_model::progress::Left;

/// A tab of an open collection (`collection.ts`'s `TABS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::pages) enum Tab {
    /// How far the collection is, and what to do next.
    #[default]
    Overview,
    /// The mods still to download.
    Download,
    /// The mods whose archive is here and not installed.
    Install,
    /// The mods the Profile has.
    Installed,
    /// What the last download did for each file.
    Log,
}

impl Tab {
    /// Every tab, left to right.
    pub(in crate::pages) const ALL: [Tab; 5] = [
        Tab::Overview,
        Tab::Download,
        Tab::Install,
        Tab::Installed,
        Tab::Log,
    ];

    /// What the tab strip maps the tab to.
    pub(in crate::pages) fn id(self) -> &'static str {
        match self {
            Tab::Overview => "ov",
            Tab::Download => "dl",
            Tab::Install => "rd",
            Tab::Installed => "in",
            Tab::Log => "log",
        }
    }

    /// The tab of an id.
    pub(in crate::pages) fn of(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }

    /// The tab's words.
    pub(in crate::pages) fn label(self) -> &'static str {
        match self {
            Tab::Overview => ML_TAB_OVERVIEW,
            Tab::Download => ML_TAB_DOWNLOAD,
            Tab::Install => ML_TAB_INSTALL,
            Tab::Installed => ML_TAB_INSTALLED,
            Tab::Log => ML_TAB_LOG,
        }
    }

    /// Which mods the tab lists: the three that list mods show the same list, filtered by where each mod stands.
    pub(in crate::pages) fn filter(self) -> Filter {
        match self {
            Tab::Download => Filter::ToDownload,
            Tab::Install => Filter::Ready,
            Tab::Installed => Filter::Present,
            Tab::Overview | Tab::Log => Filter::All,
        }
    }

    /// What the tab says when it has no mods.
    pub(in crate::pages) fn empty(self) -> Option<&'static str> {
        match self {
            Tab::Download => Some(ML_EMPTY_DOWNLOAD),
            Tab::Install => Some(ML_EMPTY_INSTALL),
            Tab::Installed => Some(ML_EMPTY_INSTALLED),
            Tab::Overview | Tab::Log => None,
        }
    }
}

/// What a press on the page asks for. The body and the bar only collect them; the page acts after the frame.
pub(in crate::pages) enum Act {
    /// Opens a collection.
    OpenList(String),
    /// Back to the collections.
    Back,
    /// Another tab of the open collection.
    Tab(Tab),
    /// The page's Import collection… button.
    Import,
    /// The Install from Nexus… item.
    NexusOpen,
    /// The Export profile… item.
    ExportOpen,
    /// Settings, where the key and the storage folder are.
    OpenSettings,
    /// Install Tale of Two Wastelands.
    AddTtw,
    /// Installs what is downloaded (or asks the install questions when that is all that is left).
    Install,
    /// Downloads the missing files from Nexus.
    DownloadAll,
    /// Stops the download that runs.
    CancelDownload,
    /// Stops the install that runs.
    CancelInstall,
    /// Switches on the installed mods the Profile has off.
    EnableAll,
    /// Opens the next pages to download by hand.
    OpenNext,
    /// Looks in the Downloads folder now.
    Look,
    /// Stops waiting for the files whose pages were opened.
    StopWatching,
    /// Goes on with an install that stopped or failed.
    Resume,
    /// Drops what an install that stopped or failed left.
    Discard,
    /// Goes on with a download that stopped.
    ResumeDownload,
    /// Drops what a download that stopped left.
    DiscardDownload,
    /// Closes the card of a download that ended.
    CloseDownload,
    /// Closes the card of an install that ended.
    Done,
    /// Shows the mods still to download.
    ShowMissing,
    /// Answers the install questions that wait.
    Choose,
    /// Installs again what failed.
    RetryAll,
    /// Opens the Load order, to sort the plugins.
    Sort,
    /// Marks a mod done by hand, or not.
    Mark(String, bool),
    /// Opens the page of a mod that is done by hand.
    HandOpen(String),
    /// Closes the log of a file.
    HideLog,
    /// Copies the log of a file.
    CopyLog(String),
    /// Closes the card of a file that could not be imported.
    ImportClose,
    /// Picks another file to import.
    ImportAgain,
    /// A press on a row of the groups.
    Row(Event, usize),
    /// A press in the Install from Nexus dialog.
    Nexus(super::NexusAct),
    /// A press in the Export dialog.
    Export(super::ExportAct),
}

/// A collection of the list of collections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pages) struct ListRow {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What it says about itself.
    pub desc: String,
    /// Whether it requires Tale of Two Wastelands.
    pub ttw: bool,
    /// How many mods, in words.
    pub mods: String,
    /// How big the archives are together, in words, when the list says.
    pub size: Option<String>,
}

/// The banner of an install that runs or ended in another collection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pages) struct RunBanner {
    /// The collection to show.
    pub list: String,
    /// What it says.
    pub text: String,
    /// The notice's kind.
    pub kind: BannerKind,
}

/// The kind of a banner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) enum BannerKind {
    /// Running.
    Running,
    /// Stopped.
    Warn,
    /// Failed.
    Err,
}

/// The collections of the page.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(in crate::pages) struct Lists {
    /// A collection file is being read.
    pub reading_file: bool,
    /// The install that runs or stopped, while its collection is not open.
    pub banner: Option<RunBanner>,
    /// The collections the Toolbox carries.
    pub bundled: Vec<ListRow>,
    /// The collections of the person.
    pub mine: Vec<ListRow>,
}

/// How an install run stands, for its card.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::pages) enum RunView {
    /// Nothing to say.
    None,
    /// It runs.
    Running {
        /// The heading.
        title: String,
        /// The state word.
        state: String,
        /// The bar.
        bar: TimeBar,
        /// Whether Cancel was pressed already.
        stopping: bool,
    },
    /// It stopped.
    Stopped {
        /// What it says.
        text: String,
        /// Why, and what stays.
        details: String,
    },
    /// It could not run or its answer could not be read.
    Failed {
        /// What it says.
        text: String,
        /// What the command said.
        details: String,
    },
    /// It ended.
    Done {
        /// The heading.
        title: String,
        /// Whether something failed.
        warn: bool,
        /// A line for each thing left.
        lines: Vec<DoneLine>,
    },
}

/// A line of the card of a finished install.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::pages) struct DoneLine {
    /// What it counts.
    pub name: &'static str,
    /// The count or state, in words.
    pub value: String,
    /// The tone of the value.
    pub tone: DoneTone,
    /// The button at its end and what it asks.
    pub button: Option<(&'static str, DoneAct)>,
}

/// The tone of a line of the finished card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) enum DoneTone {
    /// Done.
    Ok,
    /// Left to do.
    Warn,
    /// Waiting for the person.
    Info,
    /// Failed.
    Fail,
    /// Not known yet.
    Wait,
}

/// What a button of the finished card asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) enum DoneAct {
    /// Shows the mods still to download.
    Show,
    /// Answers the questions.
    Choose,
    /// Installs the failed ones again.
    RetryAll,
    /// Sorts the plugins.
    Sort,
}

/// How a download stands, for its card under the tab.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::pages) enum DownloadView {
    /// Nothing to say.
    None,
    /// It runs.
    Running {
        /// The heading.
        title: String,
        /// The line under it.
        sub: String,
        /// The totals and the time left.
        note: String,
        /// Whether Cancel was pressed already.
        stopping: bool,
        /// Each file of the run.
        items: Vec<crate::ui::download_run::RunItem>,
    },
    /// It was cancelled.
    Stopped,
    /// It ended: what came of it.
    Ended {
        /// What came of it.
        title: String,
        /// The lines under it.
        body: String,
        /// Whether all went well.
        ok: bool,
    },
}

/// One entry of the notices about the Nexus key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) struct KeyNotice {
    /// The heading.
    pub title: &'static str,
    /// The line under it.
    pub body: &'static str,
    /// The kind: info, or an error for a refused key.
    pub kind: KeyKind,
    /// The button, if the notice has one.
    pub button: Option<&'static str>,
}

/// How a key notice looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) enum KeyKind {
    /// The key is being read.
    Reading,
    /// Information.
    Info,
    /// A refused key.
    Err,
}

/// A mod that is left for a hand download, with its steps.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // each is a fact about the mod: done, needs a hand, found, has a page
pub(in crate::pages) struct HandRow {
    /// Its id.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Where it comes from, in words.
    pub why: String,
    /// The file it is.
    pub file: Option<String>,
    /// The steps of its note.
    pub steps: Vec<String>,
    /// Whether the person marked it done.
    pub done: bool,
    /// Whether the mod needs the person's action to go on (no file to find, or an installer).
    pub needs_action: bool,
    /// Whether the file is in the downloads folder.
    pub found: bool,
    /// Whether the list gives a page for it.
    pub page: bool,
}

/// The log of the file a row opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pages) struct FileLog {
    /// The file.
    pub file: String,
    /// What the command said of it.
    pub text: String,
}

/// A line of the Run log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pages) struct LogLine {
    /// Which kind of line: `ok`, `there`, `fail` or `hand`.
    pub kind: &'static str,
    /// The mod or file.
    pub name: String,
    /// What came of it.
    pub why: String,
}

/// What the overview says.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::pages) struct Overview {
    /// The bar of how far the collection is.
    pub bar: TimeBar,
    /// The next step, and the button for it.
    pub next: Option<(String, &'static str, IconName, NextAct)>,
    /// What the last run did.
    pub last: String,
    /// How each group stands: its name, its bar and its words.
    pub groups: Vec<(String, Vec<BarSeg>, f32, String)>,
    /// What the collection is.
    pub about: Vec<KvItem>,
}

/// What the next step's button asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::pages) enum NextAct {
    /// Installs what is downloaded.
    Install,
    /// Opens the To download tab.
    Download,
}

/// What the toolbar over a tab's list offers at its end.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(in crate::pages) struct Tools {
    /// Downloads every missing file: its words, and whether it is off or busy.
    pub download: Option<(String, bool, bool)>,
    /// Opens the next pages: its words.
    pub open_next: Option<String>,
    /// Looks in the Downloads folder: whether it is off.
    pub look: Option<bool>,
    /// Installs what is downloaded: its words, and whether it is off.
    pub install: Option<(String, bool)>,
    /// Switches on what the Profile has off: its words, and whether it is off.
    pub enable: Option<(String, bool)>,
}

/// An open collection.
#[derive(Debug, Clone)]
pub(in crate::pages) struct Open {
    /// Its tab.
    pub tab: Tab,
    /// What the list says.
    pub doc: ListDoc,
    /// Where each of its mods stands.
    pub rows: Vec<PlanRow>,
    /// What the page knows of each row.
    pub marks: Vec<RowMarks>,
    /// The counts of the rows.
    /// What shows while the plan is read: the plan is not in yet.
    pub reading: Option<&'static str>,
    /// Whether Tale of Two Wastelands is required and missing.
    pub need_ttw: bool,
    /// The notice about the Nexus key, while files are to download.
    pub key: Option<KeyNotice>,
    /// Whether the page waits for files that were opened.
    pub watching: bool,
    /// How the install stands.
    pub run: RunView,
    /// How the download stands.
    pub download: DownloadView,
    /// The overview.
    pub overview: Overview,
    /// The tools of the tab.
    pub tools: Tools,
    /// The mods left for a hand download.
    pub hand: Vec<HandRow>,
    /// The log of a file.
    pub file_log: Option<FileLog>,
    /// The Run log's lines.
    pub log: Vec<LogLine>,
    /// What the Run log's summary says.
    pub log_title: Option<String>,
    /// The download's failure, drawn under the rows.
    pub late: Option<(ErrorText, String)>,
}

/// What the page's bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pages) struct Bar {
    /// The title: the page's, or the open collection's name.
    pub title: String,
    /// The icon before the title (the list of collections has one).
    pub icon: Option<IconName>,
    /// The count of collections.
    pub status: Option<String>,
    /// Whether a collection is open: Back, and the tabs.
    pub open: bool,
    /// The tab on show.
    pub tab: Tab,
    /// Whether the collection requires Tale of Two Wastelands, and whether it is still missing.
    pub ttw: Option<bool>,
}

/// What is wrong, above the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::pages) struct Problem {
    /// What went wrong.
    pub error: ErrorText,
    /// What the command said.
    pub why: String,
    /// Whether it is a file that could not be imported: Close and Pick another follow.
    pub import: bool,
}

/// What the body shows.
#[derive(Debug, Clone)]
pub(in crate::pages) enum Body {
    /// No Instance: the collections go into it.
    NoInstance,
    /// The collections are being read.
    Reading,
    /// The collections.
    Lists(Lists),
    /// One collection.
    Open(Box<Open>),
}

/// What the dialogs of the page need besides their own fields.
#[derive(Debug, Clone, Default)]
pub(in crate::pages) struct Dialogs {
    /// The active profile.
    pub profile: String,
    /// The names of the profiles.
    pub names: Vec<String>,
    /// Whether the profile has Tale of Two Wastelands switched on.
    pub ttw_ready: bool,
    /// A cancelled save has not ended yet: it still holds the one place for a job that writes.
    pub still_saving: bool,
    /// The export runs.
    pub exporting: bool,
}

/// The whole page.
#[derive(Debug, Clone)]
pub(in crate::pages) struct Snapshot {
    /// The bar.
    pub bar: Bar,
    /// What is wrong.
    pub problem: Option<Problem>,
    /// The body.
    pub body: Body,
    /// What the dialogs need.
    pub dialogs: Dialogs,
}

/// A count in words: `3 mods`.
pub(super) fn mods_words(n: usize) -> String {
    if n == 1 {
        ML_MOD_ONE.to_owned()
    } else {
        ML_MODS.replace("{n}", &n.to_string())
    }
}

/// A seconds count of a time left as the bar's words say it.
fn left_words(left: Left) -> String {
    use crate::ui::time_bar::eta_text;
    match left {
        Left::Estimating => eta_text(None),
        Left::Over => eta_text(Some(0.0)),
        #[allow(clippy::cast_precision_loss)]
        Left::Seconds(s) => eta_text(Some(s as f64)),
    }
}

/// The clock of a run: when it started, and what its pace says is left.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Clock {
    /// The job it counts.
    pub job: Option<JobId>,
    /// When it started, on the shell's clock.
    pub start: f64,
    /// What its pace says.
    pub eta: raul_ui_model::progress::Smoother,
}

impl Clock {
    /// Takes in the pace of `job` at `now`.
    pub(super) fn observe(&mut self, job: Option<JobId>, now: f64, fraction: Option<f32>) {
        if self.job != job {
            *self = Clock {
                job,
                start: now,
                eta: raul_ui_model::progress::Smoother::new(),
            };
        }
        if job.is_some() {
            self.eta.observe((now - self.start).max(0.0), fraction);
        }
    }

    /// The time left at `now`.
    pub(super) fn left(&self, now: f64) -> Left {
        self.eta.left((now - self.start).max(0.0))
    }
}

impl ModLists {
    /// The page as data, from what it knows now.
    pub(super) fn snapshot(&self, cx: &PageCx<'_>) -> Snapshot {
        let open = self.open_doc().is_some() && self.state.open.is_some();
        let late = self.download_problem_is_late();
        let problem = self
            .problem
            .as_ref()
            .filter(|_| !late)
            .map(|(error, why)| Problem {
                error: *error,
                why: why.clone(),
                import: is_import_error(error),
            });
        let body = if cx.shell.instance.is_none() {
            Body::NoInstance
        } else if open {
            Body::Open(Box::new(self.open_body(cx)))
        } else if self.state.lists.is_empty() && self.problem.is_none() && !self.fixed {
            Body::Reading
        } else {
            Body::Lists(self.lists_body())
        };
        let ttw = self
            .open_doc()
            .filter(|d| d.needs_ttw())
            .map(|_| self.needs_ttw());
        let bar = Bar {
            title: self.open_doc().map_or_else(
                || crate::catalogue::PAGE_COLLECTIONS.to_owned(),
                |d| d.name.clone(),
            ),
            icon: (!open).then_some(IconName::Box),
            status: (!open).then(|| self.state_line()),
            open,
            tab: self.tab,
            ttw: if open { ttw } else { None },
        };
        let names = cx.shell.profile_names.clone();
        let dialogs =
            Dialogs {
                profile: Self::profile(cx).unwrap_or_default(),
                names,
                ttw_ready: self.state.enabled.iter().any(|(n, on)| {
                    *on && n.to_ascii_lowercase().contains("tale of two wastelands")
                }),
                still_saving: self.nexus.as_ref().is_some_and(|a| !a.saving)
                    && self.pending.has(Job::NexusSave),
                exporting: self.pending.has(Job::Export),
            };
        Snapshot {
            bar,
            problem,
            body,
            dialogs,
        }
    }

    /// The collections.
    fn lists_body(&self) -> Lists {
        let row = |l: &model::Summary| {
            let doc = self.doc(&l.id);
            ListRow {
                id: l.id.clone(),
                name: l.name.clone(),
                desc: doc.and_then(|d| d.description.clone()).unwrap_or_default(),
                ttw: doc.is_some_and(ListDoc::needs_ttw),
                mods: mods_words(l.mods),
                size: doc.and_then(ListDoc::total_bytes).map(model::size_words),
            }
        };
        let banner = {
            let (list, text, kind) = match &self.state.run {
                Run::Running { list, .. } if self.stopping() => {
                    (list, ML_STOPPING, BannerKind::Running)
                }
                Run::Running { list, .. } => (list, ML_INSTALLING, BannerKind::Running),
                Run::Stopped { list, .. } => (list, ML_STOPPED_TITLE, BannerKind::Warn),
                Run::Failed { list, .. } => (list, ML_INSTALL_FAILED.what, BannerKind::Err),
                Run::Done { .. } | Run::Idle => (&String::new(), "", BannerKind::Running),
            };
            (!list.is_empty()).then(|| {
                let name = self.doc(list).map_or(list.clone(), |d| d.name.clone());
                RunBanner {
                    list: list.clone(),
                    text: format!("{text} · {name}"),
                    kind,
                }
            })
        };
        Lists {
            reading_file: self
                .showing
                .as_ref()
                .is_some_and(|id| !self.state.lists.iter().any(|l| l.id == *id)),
            banner,
            bundled: self
                .state
                .lists
                .iter()
                .filter(|l| l.bundled)
                .map(row)
                .collect(),
            mine: self
                .state
                .lists
                .iter()
                .filter(|l| !l.bundled)
                .map(row)
                .collect(),
        }
    }

    /// The open collection.
    #[allow(clippy::too_many_lines)] // one view: every part of the open collection
    fn open_body(&self, cx: &PageCx<'_>) -> Open {
        let doc = self.open_doc().cloned().unwrap_or_else(|| ListDoc {
            id: String::new(),
            name: String::new(),
            description: None,
            requires: Vec::new(),
            groups: Vec::new(),
            mods: Vec::new(),
        });
        let counts = Counts::of(&self.rows);
        let need = self.needs_ttw();
        let running = matches!(self.state.run, Run::Running { .. });
        let ready_plan = self.state.plan.is_some() && self.state.preview.is_some();
        let reading = (!ready_plan && self.problem.is_none()).then_some(ML_READING_PLAN);
        let marks = self.marks(cx);
        let hand_todo = self
            .rows
            .iter()
            .filter(|r| r.row == Row::ToDownload && r.item.from == Where::ByHand)
            .count();
        let key = (counts.to_download > 0)
            .then(|| match key_reason(cx.shell.nexus_key.as_ref()) {
                Ok(()) => None,
                Err((title, body)) => Some(key_notice(cx.shell.nexus_key.as_ref(), title, body)),
            })
            .flatten();
        let watching = !self.state.waiting.is_empty() && self.waiting_list_is_open();
        let run = self.run_view(cx, &doc, &counts);
        let download = self.download_view(cx);
        let overview = self.overview(cx, &doc, &counts, need, running, hand_todo);
        let tools = self.tools(cx, &counts, need, running);
        let (log, log_title) = self.log_lines();
        let file_log = self.file_log_view(cx);
        let late = if self.download_problem_is_late() {
            self.problem.clone()
        } else {
            None
        };
        Open {
            tab: self.tab,
            doc,
            rows: self.rows.clone(),
            marks,
            reading,
            need_ttw: need,
            key,
            watching,
            run,
            download,
            overview,
            tools,
            hand: self.hand_rows(cx),
            file_log,
            log,
            log_title,
            late,
        }
    }

    /// What the page knows of each row, for the rows' buttons and words.
    pub(super) fn marks(&self, cx: &PageCx<'_>) -> Vec<RowMarks> {
        let locked = self.switches_locked();
        self.rows
            .iter()
            .enumerate()
            .map(|(idx, row)| {
                let key = &row.item.id;
                RowMarks {
                    fetch: self.row_fetch(cx, row),
                    master: model::waiting_for(&self.rows, &self.masters, idx),
                    on: self.profile_on(row),
                    locked,
                    waiting: self.state.waiting.contains(key),
                    timed_out: self.state.timed_out.contains(key),
                    found: self.found.iter().any(|(f, _)| f == key),
                    wrong: self
                        .state
                        .wrong
                        .iter()
                        .find(|(w, _)| w == key)
                        .map(|(_, why)| why.clone())
                        .or_else(|| {
                            matches!(row.row, Row::ToDownload | Row::Ready)
                                .then(|| self.one_failed.get(&row.item.id).cloned())
                                .flatten()
                        })
                        .or_else(|| {
                            let file = row.item.file.as_ref()?;
                            let raw = self.fill_failed.get(file)?;
                            (row.row == Row::ToDownload).then(|| model::plain_reason(raw))
                        })
                        .or_else(|| {
                            // A mod the run could not choose a file for says why, and waits for a hand.
                            let why = self.unresolved.get(&row.item.name)?;
                            (row.row == Row::ToDownload).then(|| why.clone())
                        }),
                    custom: self.choices.is_custom(key),
                }
            })
            .collect()
    }

    /// The install's card.
    fn run_view(&self, cx: &PageCx<'_>, doc: &ListDoc, counts: &Counts) -> RunView {
        match &self.state.run {
            Run::Running { list, total } if *list == doc.id => {
                let job = self.install_job.and_then(|id| cx.jobs.table().get(id));
                let stopping = self.stopping();
                RunView::Running {
                    title: ML_INSTALLING_LIST.replace("{name}", &doc.name),
                    state: if stopping {
                        ML_STOPPING.to_owned()
                    } else {
                        ML_INSTALLING.to_owned()
                    },
                    bar: self.install_bar(cx, job, *total),
                    stopping,
                }
            }
            Run::Stopped { list, total, done } if *list == doc.id => {
                // With no count of what was to go in, none is said of what went in.
                let details = done.filter(|_| *total > 0).map_or_else(
                    || ML_STOPPED_BODY.to_owned(),
                    |d| {
                        ML_STOPPED_AT
                            .replace("{done}", &d.to_string())
                            .replace("{total}", &total.to_string())
                    },
                );
                RunView::Stopped {
                    text: ML_STOPPED_TITLE.to_owned(),
                    details,
                }
            }
            Run::Failed { list, why } if *list == doc.id => RunView::Failed {
                text: ML_INSTALL_FAILED.what.to_owned(),
                details: why.clone(),
            },
            Run::Done {
                list,
                installed,
                off,
                failed,
                asking,
            } if *list == doc.id => self.done_view((*installed, *off, *failed, *asking), counts),
            _ => RunView::None,
        }
    }

    /// The bar of a collection's install run: the mod it is at, the counts of how each ended, the time left.
    fn install_bar(&self, cx: &PageCx<'_>, job: Option<&JobView>, total: usize) -> TimeBar {
        let now = cx.shell.now;
        let right = left_words(self.install_clock.left(now));
        if let Some(j) = job
            && let Some(tally) = j.tally
            && tally.total > 0
        {
            let seg = |kind, n: u64| BarSeg::new(kind, big(n));
            return TimeBar {
                label: None,
                segs: Some(vec![
                    seg(SegKind::Ok, tally.done),
                    seg(SegKind::Hitch, tally.skipped),
                    seg(SegKind::Fail, tally.failed),
                ]),
                total: Some(big(tally.total)),
                pct: None,
                left: Some(j.phase.clone()),
                centre: None,
                right: Some(right),
                ..TimeBar::default()
            };
        }
        let fraction = job.and_then(JobView::progress_fraction);
        let left = job
            .and_then(|j| j.log_tail.last().cloned())
            .unwrap_or_default();
        TimeBar {
            pct: Some(fraction.map_or(0.0, |f| (f * 100.0).round())),
            // An added collection is installed before its Mods are counted: no number is made up.
            total: (total > 0).then_some(num(total)),
            left: Some(left),
            right: Some(right),
            ..TimeBar::default()
        }
    }

    /// The card of a finished install.
    fn done_view(
        &self,
        (installed, off, failed, asking): (usize, usize, usize, usize),
        counts: &Counts,
    ) -> RunView {
        let mut title = match installed {
            0 => ML_DONE_NONE.to_owned(),
            1 => ML_DONE_ONE.to_owned(),
            n => ML_DONE_TITLE.replace("{n}", &n.to_string()),
        };
        if off > 0 {
            title = ML_DONE_OFF
                .replace("{title}", &title)
                .replace("{off}", &off.to_string());
        }
        let mut lines = vec![DoneLine {
            name: ML_STILL_TO_DOWNLOAD,
            value: counts.to_download.to_string(),
            tone: if counts.to_download > 0 {
                DoneTone::Warn
            } else {
                DoneTone::Ok
            },
            button: (counts.to_download > 0).then_some((ML_SHOW, DoneAct::Show)),
        }];
        if asking > 0 {
            lines.push(DoneLine {
                name: ML_WAITING_ANSWERS,
                value: asking.to_string(),
                tone: DoneTone::Info,
                button: Some((choices::CHOOSE, DoneAct::Choose)),
            });
        }
        if failed > 0 {
            lines.push(DoneLine {
                name: ML_FAILED_ROW,
                value: failed.to_string(),
                tone: DoneTone::Fail,
                button: Some((ML_RETRY_ALL, DoneAct::RetryAll)),
            });
        }
        // A sorted order needs no row.
        if installed > 0 {
            let checking = self.pending.has(Job::Order);
            match self.order {
                Order::Sorted => {}
                Order::Unsorted => lines.push(DoneLine {
                    name: ML_PLUGINS,
                    value: ML_NOT_SORTED.to_owned(),
                    tone: DoneTone::Warn,
                    button: Some((ML_SORT, DoneAct::Sort)),
                }),
                Order::Unknown if checking => lines.push(DoneLine {
                    name: ML_PLUGINS,
                    value: ML_CHECKING_BUTTON.to_owned(),
                    tone: DoneTone::Wait,
                    button: None,
                }),
                Order::Unknown => lines.push(DoneLine {
                    name: ML_PLUGINS,
                    value: ML_SORT_UNKNOWN.to_owned(),
                    tone: DoneTone::Wait,
                    button: Some((ML_SORT, DoneAct::Sort)),
                }),
            }
        }
        RunView::Done {
            title,
            warn: failed > 0,
            lines,
        }
    }

    /// The download's card.
    fn download_view(&self, cx: &PageCx<'_>) -> DownloadView {
        let Some(open) = self.state.open.as_deref() else {
            return DownloadView::None;
        };
        match &self.download {
            Fetch::Running {
                job,
                list,
                stopping,
            } if list == open => {
                let view = cx.jobs.table().get(*job);
                let phase = view.map_or_default(|j| j.phase.clone());
                let fraction = view.and_then(JobView::progress_fraction);
                let sub = if phase.is_empty() {
                    FILL_STARTING.to_owned()
                } else if *stopping {
                    ML_STOPPING.to_owned()
                } else {
                    phase
                };
                let name = self.doc(list).map_or(String::new(), |d| d.name.clone());
                let mut items = self.run_items(cx, fraction);
                let total_bytes: u64 = items.iter().map(|(_, size)| *size).sum();
                let done_bytes: u64 = items
                    .iter()
                    .filter(|(item, _)| item.st == crate::ui::download_run::St::Done)
                    .map(|(_, size)| *size)
                    .sum();
                let note = [
                    format!(
                        "{} of {}",
                        model::size_words(done_bytes),
                        model::size_words(total_bytes)
                    ),
                    left_words(self.download_clock.left(cx.shell.now)),
                ]
                .join(" · ");
                DownloadView::Running {
                    title: ML_DOWNLOADING_LIST.replace("{name}", &name),
                    sub,
                    note,
                    stopping: *stopping,
                    items: items.drain(..).map(|(item, _)| item).collect(),
                }
            }
            Fetch::Stopped { list } if list == open => DownloadView::Stopped,
            Fetch::Ended { list, outcome } if list == open => {
                let (title, body) = outcome_text(outcome);
                let ok = outcome.failed.is_empty()
                    && outcome.by_hand.is_empty()
                    && outcome.stopped.is_none();
                DownloadView::Ended { title, body, ok }
            }
            _ => DownloadView::None,
        }
    }

    /// Each file the download fetches, with where it stands: those that came in, the one that downloads, the rest
    /// in line.
    fn run_items(
        &self,
        cx: &PageCx<'_>,
        fraction: Option<f32>,
    ) -> Vec<(crate::ui::download_run::RunItem, u64)> {
        use crate::ui::download_run::{RunItem, St};
        let _ = cx;
        let mut now_given = false;
        self.rows
            .iter()
            .filter(|r| {
                r.item.from == Where::Nexus
                    && (r.row == Row::ToDownload
                        || self.landed.contains(&r.item.name)
                        || r.row == Row::Ready)
            })
            .map(|r| {
                let size = r.item.size.unwrap_or(0);
                let landed = self.landed.contains(&r.item.name) || r.row == Row::Ready;
                let (st, p) = if landed {
                    (St::Done, None)
                } else if !now_given {
                    now_given = true;
                    (St::Running, fraction)
                } else {
                    (St::Queued, None)
                };
                let mut item = RunItem::new(
                    r.item.id.clone(),
                    r.item.name.clone(),
                    r.item.size.map_or_default(model::size_words),
                    st,
                );
                item.p = p;
                item.auto = true;
                (item, size)
            })
            .collect()
    }

    /// The mods left to get by hand, each with its steps.
    fn hand_rows(&self, cx: &PageCx<'_>) -> Vec<HandRow> {
        let Some(list) = self.state.open.as_deref() else {
            return Vec::new();
        };
        let scope = format!("by-hand-done\u{1f}{}\u{1f}{list}", cx.shell.active_profile);
        let marked = |id: &str| {
            cx.repaint
                .as_ref()
                .and_then(|ctx| super::super::settings::group_fold(ctx, &scope, id))
                == Some(true)
        };
        self.rows
            .iter()
            .filter(|r| {
                r.item.from == Where::ByHand
                    && r.item.enabled
                    && !matches!(r.row, Row::Present | Row::Off)
            })
            .map(|r| HandRow {
                id: r.item.id.clone(),
                name: r.item.name.clone(),
                why: match r.page.as_deref().and_then(model::site_of) {
                    Some(site) => ML_HAND_WHY_SITE.replace("{site}", &site),
                    None => ML_HAND_WHY_NONE.to_owned(),
                },
                file: r.item.file.clone(),
                steps: r.item.how.as_deref().map_or_default(hand_steps),
                done: marked(&r.item.id),
                needs_action: r.item.file.is_none()
                    || r.item
                        .how
                        .as_deref()
                        .is_some_and(|h| h.to_lowercase().contains("installer")),
                found: r.row == Row::Ready,
                page: r.page.is_some(),
            })
            .collect()
    }

    /// The log of the file a row opened.
    fn file_log_view(&self, cx: &PageCx<'_>) -> Option<FileLog> {
        let file = self.log_file.clone()?;
        let mut lines: Vec<String> = Vec::new();
        if let Fetch::Running { job, .. } = &self.download
            && let Some(j) = cx.jobs.table().get(*job)
        {
            lines.extend(j.log_tail.iter().filter(|l| l.contains(&file)).cloned());
        }
        if let Some(raw) = self.fill_failed.get(&file)
            && !lines.iter().any(|l| l.contains(raw.as_str()))
        {
            lines.push(format!("failed: {file}: {raw}"));
        }
        Some(FileLog {
            file,
            text: lines.join("\n"),
        })
    }

    /// The lines of the Run log: what the last download did for each file.
    fn log_lines(&self) -> (Vec<LogLine>, Option<String>) {
        let Some(report) = &self.report else {
            return (Vec::new(), None);
        };
        let mut lines = Vec::new();
        for (file, why) in &report.failed {
            lines.push(LogLine {
                kind: "fail",
                name: file.clone(),
                why: model::plain_reason(why),
            });
        }
        for (name, why) in &report.by_hand {
            lines.push(LogLine {
                kind: "hand",
                name: name.clone(),
                why: why.clone(),
            });
        }
        for name in &report.downloaded {
            lines.push(LogLine {
                kind: "ok",
                name: name.clone(),
                why: ML_REPORT_DOWNLOADED.to_owned(),
            });
        }
        for name in &report.there {
            lines.push(LogLine {
                kind: "there",
                name: name.clone(),
                why: ML_REPORT_THERE.to_owned(),
            });
        }
        let title = ML_REPORT_TITLE
            .replace("{d}", &report.downloaded.len().to_string())
            .replace("{t}", &report.there.len().to_string())
            .replace("{f}", &report.failed.len().to_string())
            .replace("{h}", &report.by_hand.len().to_string());
        (lines, Some(title))
    }

    /// The overview: how far the collection is, what comes next, how each group stands, what it is.
    #[allow(clippy::too_many_lines)] // one view: the bar, what is next, the groups and what the collection is
    fn overview(
        &self,
        cx: &PageCx<'_>,
        doc: &ListDoc,
        counts: &Counts,
        need: bool,
        running: bool,
        hand: usize,
    ) -> Overview {
        let _ = cx;
        let built = self.rows.iter().filter(|r| r.row == Row::Built).count();
        let total = counts.all.saturating_sub(built + counts.off).max(1);
        let ready = counts.ready.saturating_sub(counts.failed);
        let to_download = counts.to_download.saturating_sub(hand);
        let seg = |kind, n: usize| BarSeg::new(kind, num(n));
        let count = |icon, n: usize, label: &str, tone| TimeCount {
            icon,
            count: n as u64,
            label: label.to_owned(),
            tone,
        };
        let bar = TimeBar {
            label: Some(
                ML_OF_INSTALLED
                    .replace("{x}", &counts.present.to_string())
                    .replace("{t}", &total.to_string())
                    .replace("{r}", &total.saturating_sub(counts.present).to_string()),
            ),
            segs: Some(vec![
                seg(SegKind::Ok, counts.present),
                seg(SegKind::Ready, ready),
                seg(SegKind::Hand, hand),
                seg(SegKind::Fail, counts.failed),
            ]),
            total: Some(num(total)),
            centre: Some(format!(
                "{} %",
                (100.0 * num(counts.present) / num(total)).round()
            )),
            counts: vec![
                count(
                    IconName::Ok,
                    counts.present,
                    ML_LEGEND_INSTALLED,
                    Some(Tone::Ok),
                ),
                count(IconName::Box, ready, ML_LEGEND_READY, None),
                count(IconName::Dl, to_download, ML_LEGEND_DOWNLOAD, None),
                count(IconName::Hand, hand, ML_LEGEND_HAND, Some(Tone::Warn)),
            ],
            ..TimeBar::default()
        };
        let installable = counts.installable() + counts.asking;
        let next = if installable > 0 && !need && !running {
            Some((
                ML_NEXT_INSTALL.replace("{mods}", &mods_words(installable)),
                ML_INSTALL,
                IconName::Dl,
                NextAct::Install,
            ))
        } else if to_download > 0 {
            Some((
                ML_NEXT_DOWNLOAD.replace("{mods}", &mods_words(to_download)),
                ML_OPEN,
                IconName::Dl,
                NextAct::Download,
            ))
        } else if hand > 0 {
            Some((
                ML_NEXT_HAND.replace("{n}", &hand.to_string()),
                ML_OPEN,
                IconName::Hand,
                NextAct::Download,
            ))
        } else {
            None
        };
        let last = match &self.state.run {
            Run::Idle => ML_LAST_NONE.to_owned(),
            Run::Running { .. } => ML_LAST_RUNNING.to_owned(),
            Run::Stopped { .. } => ML_LAST_STOPPED.to_owned(),
            Run::Failed { .. } => ML_LAST_FAILED.to_owned(),
            Run::Done { installed, .. } => ML_LAST_DONE.replace("{n}", &installed.to_string()),
        };
        let groups = {
            let mut groups: Vec<(String, String)> = doc
                .groups
                .iter()
                .map(|g| (g.id.clone(), g.title.clone()))
                .collect();
            let known = |g: &Option<String>| {
                g.as_ref()
                    .is_some_and(|g| doc.groups.iter().any(|d| d.id == *g))
            };
            if self.rows.iter().any(|r| !known(&r.item.group)) {
                groups.push((String::new(), ML_UNGROUPED.to_owned()));
            }
            groups
                .into_iter()
                .filter_map(|(gid, title)| {
                    let members: Vec<&PlanRow> = self
                        .rows
                        .iter()
                        .filter(|r| {
                            if gid.is_empty() {
                                !known(&r.item.group)
                            } else {
                                r.item.group.as_deref() == Some(gid.as_str())
                            }
                        })
                        .collect();
                    if members.is_empty() {
                        return None;
                    }
                    let n = |f: &dyn Fn(&PlanRow) -> bool| members.iter().filter(|r| f(r)).count();
                    let present = n(&|r| r.row == Row::Present);
                    let ready = n(&|r| matches!(r.row, Row::Ready | Row::Asks));
                    let failed = n(&|r| matches!(r.row, Row::Failed(_)));
                    // What the Toolbox builds itself and what the collection switches off is not to install.
                    let need =
                        members.len() - n(&|r| r.row == Row::Built) - n(&|r| r.row == Row::Off);
                    Some((
                        title,
                        vec![
                            seg(SegKind::Ok, present),
                            seg(SegKind::Ready, ready),
                            seg(SegKind::Fail, failed),
                        ],
                        num(need.max(1)),
                        ML_GROUP_INSTALLED
                            .replace("{n}", &present.to_string())
                            .replace("{t}", &need.to_string()),
                    ))
                })
                .collect()
        };
        let bundled = self.state.lists.iter().any(|l| l.id == doc.id && l.bundled);
        let mut about = vec![
            KvItem::new(
                ML_ABOUT_DESC,
                doc.description.clone().unwrap_or_else(|| "—".to_owned()),
            ),
            KvItem::new(
                ML_ABOUT_SOURCE,
                if bundled { ML_BUNDLED } else { ML_ABOUT_MINE },
            ),
        ];
        about.push(KvItem::new(
            ML_ABOUT_MODS,
            match doc.total_bytes() {
                Some(size) => format!("{} · {}", doc.mods.len(), model::size_words(size)),
                None => doc.mods.len().to_string(),
            },
        ));
        about.push(KvItem::new(
            ML_ABOUT_TTW,
            if doc.needs_ttw() {
                ML_REQUIRED
            } else {
                ML_NOT_NEEDED
            },
        ));
        Overview {
            bar,
            next,
            last,
            groups,
            about,
        }
    }

    /// What the toolbox at the end of each tab offers.
    fn tools(&self, cx: &PageCx<'_>, counts: &Counts, need: bool, running: bool) -> Tools {
        let n = counts.installable() + counts.asking;
        let missing = self
            .rows
            .iter()
            .filter(|r| r.row == Row::ToDownload && r.item.from == Where::Nexus)
            .count();
        let busy = self.pending.has(Job::Download);
        let one_busy = self.one_run.is_some() || !self.one_queue.is_empty();
        let premium = key_reason(cx.shell.nexus_key.as_ref()).is_ok();
        let download = (missing > 0).then(|| {
            let label = if busy {
                ML_DOWNLOADING.to_owned()
            } else {
                ML_DOWNLOAD_ALL.replace("{n}", &missing.to_string())
            };
            (label, !premium || busy || one_busy, busy)
        });
        let next = model::next_pages(&self.rows, &self.state.waiting);
        let open_next = (!next.is_empty() && !matches!(self.download, Fetch::Running { .. }))
            .then(|| ML_OPEN_NEXT.replace("{n}", &next.len().to_string()));
        let look = model::has_files_to_get(&self.rows).then(|| self.pending.has(Job::Watch));
        let install_label = match n {
            0 => ML_INSTALL.to_owned(),
            1 => ML_INSTALL_ONE.to_owned(),
            n => ML_INSTALL_N.replace("{n}", &n.to_string()),
        };
        let off = self.enable_now();
        let switching = self.pending.has(Job::Switch);
        let all_off = self.switched_off().len();
        let enable = (all_off > 0 || switching).then(|| {
            let label = if switching {
                ML_ENABLING.to_owned()
            } else {
                ML_ENABLE_ALL.replace("{n}", &off.len().to_string())
            };
            (label, off.is_empty() || switching)
        });
        Tools {
            download,
            open_next,
            look,
            install: Some((
                install_label,
                need || n == 0 || running || self.inst_run.is_some(),
            )),
            enable,
        }
    }
}

/// The notice about the Nexus key, from what `key_reason` says.
fn key_notice(key: Option<&KeyStatus>, title: &'static str, body: &'static str) -> KeyNotice {
    let refused = key.is_some_and(|k| k.check.as_deref() == Some("refused"));
    let none = key.is_some_and(|k| !k.key_set() && !key_unread(k));
    if body.is_empty() {
        return KeyNotice {
            title: if title.is_empty() {
                ML_KEY_CHECKING
            } else {
                title
            },
            body: "",
            kind: KeyKind::Reading,
            button: None,
        };
    }
    KeyNotice {
        title,
        body,
        kind: if refused { KeyKind::Err } else { KeyKind::Info },
        button: if none {
            Some(ML_ADD_KEY)
        } else if refused || title == ML_KEY_UNCHECKED_TITLE {
            Some(ML_OPEN_SETTINGS)
        } else {
            None
        },
    }
}

/// A count as the bar's number.
#[allow(clippy::cast_precision_loss)] // a count of mods or of bytes drawn as a width: a rounded last digit is no harm
fn num(n: usize) -> f32 {
    n as f32
}

/// A count of bytes or of mods in a tally as the bar's number.
#[allow(clippy::cast_precision_loss)] // as above
fn big(n: u64) -> f32 {
    n as f32
}
