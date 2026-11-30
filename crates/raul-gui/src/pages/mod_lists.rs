// SPDX-License-Identifier: GPL-3.0-only
//! The Mod lists tab of the Mods page (ADR-0023, #690): choose a list, see what the Profile has and lacks of it, search
//! and filter a long list, install what is downloaded, and let the Toolbox pick up what a person downloads by hand.
//!
//! Every action is a `raul modlist` command (ADR-0003): `list`, `show`, `plan` and `install --dry-run` read; `install`
//! writes and can be cancelled; `watch --once` takes in the files of the download folders that match the list. Opening
//! a page opens the address the plan names, as `raul modlist fetch --open` does. Nothing is made up: an archive's name,
//! size and page are the list's own, and a mod the list gives no size for shows none.

use super::home::{Mark, icon};
use super::mod_lists_import::{self as import, Done, Io, Panel};
use super::settings::{Pending, error_block, failure_of, start, waiting};
use super::{PageCx, Task};
use crate::blocks;
use crate::catalogue::ErrorText;
use crate::dialog::{Answer, Dialog};
use crate::icons::{self, Icon};
use crate::layout;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mod_lists::{
    self as model, Counts, Filter, Install, ListDoc, Overlay, Plan, PlanRow, Row, Summary, Where,
};
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    ML_BUNDLED = "Bundled with the Toolbox";
    ML_MINE = "My lists";
    ML_NONE_OF_YOUR_OWN = "No lists of your own yet.";
    ML_NO_INSTANCE = "Mod lists are installed into the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    ML_OPEN_SETTINGS = "Settings";
    ML_READING = "Reading the Mod lists";
    ML_READING_PLAN = "Reading what the profile has";
    ML_MODS = "{n} mods";
    ML_MOD_ONE = "1 mod";
    ML_NEEDS_TTW = "Needs TTW";
    ML_BACK = "Back to Mod lists";
    ML_TILE_PRESENT = "Present";
    ML_TILE_READY = "Ready to install";
    ML_TILE_DOWNLOAD = "To download";
    ML_TILE_OFF = "Switched off";
    ML_SEARCH = "Search the list";
    ML_SHOW_MORE = "Show {n} more";
    ML_NO_MATCH = "No mods match.";
    ML_NO_MATCH_FOR = "No mods match “{q}”.";
    ML_CLEAR = "Clear filters";
    ML_NO_MODS = "This list has no mods.";
    ML_GROUP_PRESENT = "{n} of {m} present";
    ML_GROUP_FILTERED = "{n} of {m}";
    ML_UNGROUPED = "Mods";
    ML_OFF = "Off";
    ML_PRESENT = "Present";
    ML_IN_DOWNLOADS = "In downloads";
    ML_FAILED = "Failed";
    ML_ASKS = "Asks questions";
    ML_OPEN_PAGE = "Open page";
    ML_SOURCE_LINK = "Source link";
    ML_OPEN_AGAIN = "Open page again";
    ML_WAITING_FOR_FILE = "Waiting for the file";
    ML_FOUND_FILE = "Found the file";
    ML_ANSWER = "Answer…";
    ML_SWITCHED_OFF_WHY = "Switched off: {why}";
    ML_ASKS_SUB = "Its installer asks questions. The archive is staged in the downloads folder.";
    ML_D_WHERE = "Where";
    ML_D_CHECKED = " · checked by its sha256";
    ML_D_FILE = "File";
    ML_D_SIZE = "Size";
    ML_D_IN_LIST = "In the list";
    ML_D_IN_LIST_VALUE = "No. {pos} of {n} · {group}";
    ML_D_NO_GROUP = "No group";
    ML_D_NOTE = "Note";
    ML_D_OFF = "Switched off";
    ML_TTW_TITLE = "{list} needs Tale of Two Wastelands";
    ML_TTW_BODY = "Add it first, then install the list.";
    ML_ADD_TTW = "Add TTW…";
    ML_WATCH_TITLE = "Watching your Downloads folder";
    ML_WATCH_BODY = "A file is used when its name, size and checksum match the list. Other files are left alone.";
    ML_STOP_WATCHING = "Stop watching";
    ML_NEXUS_TITLE = "Add your Nexus key";
    ML_NEXUS_BODY = "Automatic downloads with Premium are planned. For now you download by hand.";
    ML_NOT_NOW = "Not now";
    ML_ADD_KEY = "Add key…";
    ML_INSTALL = "Install";
    ML_INSTALL_N = "Install {n} mods…";
    ML_INSTALL_ONE = "Install 1 mod…";
    ML_OPEN_NEXT = "Open next {n} pages";
    ML_CANCEL = "Cancel";
    ML_INSTALLING = "Installing mods";
    ML_INSTALLING_SUB = "{n} mods · you can leave this page";
    ML_STOPPED_TITLE = "Install stopped";
    ML_STOPPED_BODY = "You cancelled it. The mods installed so far stay.";
    ML_STOPPED_AT = "You cancelled it at {done} of {total}. The mods installed so far stay.";
    ML_DISCARD = "Discard";
    ML_RESUME = "Resume";
    ML_DONE_TITLE = "{n} mods installed";
    ML_DONE_ONE = "1 mod installed";
    ML_DONE_OFF = "{title}, {off} switched off as the list says";
    ML_DONE_NONE = "Nothing was installed";
    ML_STILL_TO_DOWNLOAD = "Still to download";
    ML_WAITING_ANSWERS = "Waiting for your answers";
    ML_FAILED_ROW = "Failed";
    ML_RETRY_ALL = "Retry all";
    ML_PLUGINS = "Plugins";
    ML_NOT_SORTED = "Not sorted yet";
    ML_SORT = "Sort…";
    ML_DONE = "Done";
    ML_SHOW = "Show";
    ML_CONFIRM_TITLE = "Install {n} mods into {profile}?";
    ML_CONFIRM_TITLE_ONE = "Install 1 mod into {profile}?";
    ML_CONFIRM_ADDS = "Adds {n} from the downloads folder, in list order.";
    ML_CONFIRM_OFF = "{n} are switched off, as the list says.";
    ML_CONFIRM_STAYS = "Every mod the profile already has stays as it is. Nothing is removed.";
    ML_CONFIRM_AFTER = "The plugins are not sorted by this: sort the load order afterwards.";
    ML_CONFIRM_LEFT = "{n} are still to download.";
    ML_CONFIRM_LEFT_ONE = "1 is still to download.";
    ML_CONFIRM_ACTION = "Install";
});

crate::errors!(ERRORS {
    ML_LISTS_FAILED = (
        "The Mod lists could not be read",
        "Nothing changed. The line below says why."
    );
    ML_PLAN_FAILED = (
        "What the profile has of the list could not be read",
        "Nothing changed. The line below says why."
    );
    ML_INSTALL_FAILED = (
        "The Mod list was not installed",
        "The mods installed before it stopped stay. The line below says why."
    );
    ML_WATCH_FAILED = (
        "The Downloads folder could not be watched",
        "Nothing was taken in. The line below says why."
    );
});

const INSTALL_DIALOG: &str = "mod-list-install";
/// Seconds between two looks at the download folders while a file is waited for.
const WATCH_EVERY: f64 = 3.0;
/// Seconds "Found the file" stays on a row.
const FOUND_FOR: f64 = 2.0;
/// The height of a row of the plan with its one line (`min-height:52px`).
const ROW_HEIGHT: f32 = 52.0;
/// The line height of the facts under an open row.
const FACT_LINE: f32 = 22.0;
/// The width of the label column of the facts under an open row.
const FACT_LABEL: f32 = 130.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Lists,
    Show,
    Plan,
    Preview,
    Install,
    Watch,
}

/// Where the install of a list stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Run {
    /// Nothing runs and nothing is left to say.
    #[default]
    Idle,
    /// `raul modlist install` runs: how many mods it was asked to put in.
    Running {
        /// The list.
        list: String,
        /// How many mods go in.
        total: usize,
    },
    /// It was cancelled or ended without an answer; the mods installed so far stay.
    Stopped {
        /// The list.
        list: String,
        /// How many mods it was to put in.
        total: usize,
        /// How many are in now, once the plan was read again.
        done: Option<usize>,
    },
    /// It ended and printed what it did.
    Done {
        /// The list.
        list: String,
        /// How many went in.
        installed: usize,
        /// How many of those the list switched off.
        off: usize,
        /// How many did not go in.
        failed: usize,
        /// How many wait for answers.
        asking: usize,
    },
    /// It could not run or its answer could not be read; why.
    Failed {
        /// The list.
        list: String,
        /// The line the command ended with.
        why: String,
    },
}

/// The state of the tab, for fixtures: everything the page would have read.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// The lists raul carries.
    pub lists: Vec<Summary>,
    /// What each says about itself.
    pub docs: Vec<ListDoc>,
    /// The list that is open.
    pub open: Option<String>,
    /// What the profile has of it.
    pub plan: Option<Plan>,
    /// What an install would put in.
    pub preview: Option<Install>,
    /// What the last run left.
    pub overlay: Overlay,
    /// Where the install stands.
    pub run: Run,
    /// The mods whose page was opened and whose file is waited for.
    pub waiting: Vec<String>,
    /// The mods whose file was refused, with why.
    pub wrong: Vec<(String, String)>,
    /// Whether "Add your Nexus key" was put away.
    pub nexus_dismissed: bool,
}

/// The tab.
#[derive(Debug, Default)]
pub struct ModLists {
    state: State,
    pending: Pending<Job>,
    /// The Instance and Profile the answers belong to; the tab reads again when either changes.
    reads_for: Option<(String, String)>,
    /// The lists whose text is still to read, and the one being read.
    show_queue: Vec<String>,
    showing: Option<String>,
    problem: Option<(ErrorText, String)>,
    rows: Vec<PlanRow>,
    query: String,
    filter: Filter,
    folded: Vec<(String, bool)>,
    more: Vec<String>,
    expanded: Vec<String>,
    /// Mods found a moment ago, with when.
    found: Vec<(String, f64)>,
    next_watch: f64,
    install_job: Option<JobId>,
    asked: bool,
    /// Import, export and removal.
    io: Io,
    /// The list to open once My lists is read again (one that was just imported).
    open_after: Option<String>,
    /// The fixture's state is the page's: it reads nothing by itself.
    fixed: bool,
}

impl ModLists {
    /// The tab in `state`, as a fixture shows it; it reads nothing by itself.
    pub fn with(state: State) -> ModLists {
        let mut tab = ModLists {
            state,
            fixed: true,
            ..ModLists::default()
        };
        tab.rebuild();
        tab
    }

    /// The tab with an import or export card open, as a fixture shows it.
    #[must_use]
    pub fn with_io(mut self, panel: Panel) -> ModLists {
        self.io = Io::with(panel);
        self
    }

    /// What the commands are given for the list `id`: its file for one of My lists, its id for a bundled one.
    fn arg_of(&self, id: &str) -> String {
        self.state
            .lists
            .iter()
            .find(|l| l.id == id)
            .map_or_else(|| id.to_owned(), |l| l.arg().to_owned())
    }

    fn doc(&self, id: &str) -> Option<&ListDoc> {
        self.state.docs.iter().find(|d| d.id == id)
    }

    fn open_doc(&self) -> Option<&ListDoc> {
        self.state.open.as_deref().and_then(|id| self.doc(id))
    }

    /// The rows of the open list again, from what was read.
    fn rebuild(&mut self) {
        self.rows = match (self.open_doc(), &self.state.plan, &self.state.preview) {
            (Some(doc), Some(plan), Some(preview)) => {
                model::rows(doc, plan, preview, &self.state.overlay)
            }
            _ => Vec::new(),
        };
    }

    fn profile(cx: &PageCx<'_>) -> Option<String> {
        Some(cx.shell.active_profile.clone()).filter(|p| !p.is_empty())
    }

    fn run_read(
        &mut self,
        cx: &mut PageCx<'_>,
        job: Job,
        command: &raul_ui_model::pages::settings::Command,
    ) {
        match start(cx, command) {
            Ok(id) => self.pending.add(job, id),
            Err(e) => self.problem = Some((e, command.shown())),
        }
    }

    /// Reads the lists, and each one's text, once for this Instance and Profile.
    fn follow(&mut self, cx: &mut PageCx<'_>) {
        if self.fixed {
            return;
        }
        let key = cx
            .shell
            .instance
            .clone()
            .map(|i| (i, Self::profile(cx).unwrap_or_default()));
        if key == self.reads_for {
            return;
        }
        self.reads_for.clone_from(&key);
        let had_open = self.state.open.take();
        self.state = State::default();
        self.rows.clear();
        self.show_queue.clear();
        self.showing = None;
        if key.is_some() {
            if let Some(instance) = key.as_ref().map(|(i, _)| i.clone()) {
                self.run_read(cx, Job::Lists, &model::list_command(&instance));
            }
            self.open_after = had_open;
        }
    }

    /// Reads the lists again (after one was kept, replaced or removed).
    fn reread_lists(&mut self, cx: &mut PageCx<'_>) {
        if self.fixed {
            return;
        }
        if let Some(instance) = cx.shell.instance.clone() {
            self.run_read(cx, Job::Lists, &model::list_command(&instance));
        }
    }

    fn open_list(&mut self, cx: &mut PageCx<'_>, id: &str) {
        self.state.open = Some(id.to_owned());
        self.query.clear();
        self.filter = Filter::All;
        self.more.clear();
        self.expanded.clear();
        self.reload(cx);
    }

    /// Reads what the profile has of the open list and what an install would put in.
    fn reload(&mut self, cx: &mut PageCx<'_>) {
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let profile = Self::profile(cx);
        if self.fixed {
            return;
        }
        let arg = self.arg_of(&id);
        self.run_read(
            cx,
            Job::Plan,
            &model::plan_command(&arg, &instance, profile.as_deref()),
        );
        self.run_read(
            cx,
            Job::Preview,
            &model::preview_command(&arg, &instance, profile.as_deref()),
        );
    }

    fn start_show(&mut self, cx: &mut PageCx<'_>) {
        if self.showing.is_some() {
            return;
        }
        if let Some(id) = self.show_queue.pop() {
            self.showing = Some(id.clone());
            let arg = self.arg_of(&id);
            self.run_read(cx, Job::Show, &model::show_command(&arg));
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Lists => match read(&result, model::parse_lists) {
                    Ok(lists) => {
                        // The texts of the lists that are still there are kept; the others are read.
                        self.state
                            .docs
                            .retain(|d| lists.iter().any(|l| l.id == d.id));
                        self.show_queue = lists
                            .iter()
                            .rev()
                            .filter(|l| !self.state.docs.iter().any(|d| d.id == l.id))
                            .map(|l| l.id.clone())
                            .collect();
                        self.state.lists = lists;
                        if let Some(id) = self.open_after.take() {
                            self.open_list(cx, &id);
                        }
                    }
                    Err(why) => {
                        self.problem = Some((ML_LISTS_FAILED, why));
                    }
                },
                Job::Show => {
                    let id = self.showing.take();
                    match read(&result, model::parse_list) {
                        Ok(doc) => {
                            self.state.docs.push(doc);
                            self.rebuild();
                        }
                        Err(why) => {
                            self.problem = Some((
                                ML_LISTS_FAILED,
                                format!("{}: {why}", id.unwrap_or_default()),
                            ));
                        }
                    }
                }
                Job::Plan => match read(&result, model::parse_plan) {
                    Ok(plan) => {
                        self.state.plan = Some(plan);
                        self.rebuild();
                    }
                    Err(why) => self.problem = Some((ML_PLAN_FAILED, why)),
                },
                Job::Preview => match read(&result, model::parse_install) {
                    Ok(preview) => {
                        self.stopped_at(&preview);
                        self.state.preview = Some(preview);
                        self.rebuild();
                    }
                    Err(why) => self.problem = Some((ML_PLAN_FAILED, why)),
                },
                Job::Install => self.installed(cx, &result),
                Job::Watch => self.watched(cx, &result),
            }
        }
        self.start_show(cx);
    }

    /// Once the plan is read again after a stop, how many of the mods went in before it.
    fn stopped_at(&mut self, preview: &Install) {
        if let Run::Stopped { total, done, .. } = &mut self.state.run
            && done.is_none()
        {
            *done = Some(total.saturating_sub(preview.steps.len()));
        }
    }

    fn installed(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        self.install_job = None;
        let Run::Running { list, total } = std::mem::take(&mut self.state.run) else {
            return;
        };
        if matches!(result, Ok(out) if out.code.is_none()) {
            self.state.run = Run::Stopped {
                list,
                total,
                done: None,
            };
            self.reload(cx);
            return;
        }
        match read_install(result) {
            Ok(run) => {
                let off = run
                    .steps
                    .iter()
                    .filter(|s| s.result == model::StepResult::Installed)
                    .filter(|s| {
                        self.doc(&list)
                            .and_then(|d| d.mods.iter().find(|m| m.id == s.id))
                            .is_some_and(|m| !m.enabled)
                    })
                    .count();
                self.state.overlay = Overlay::of(&run);
                cx.shell.status = Some(ML_DONE_TITLE.replace("{n}", &run.installed().to_string()));
                self.state.run = Run::Done {
                    list,
                    installed: run.installed(),
                    off,
                    failed: run.failed().count(),
                    asking: run.asking(),
                };
            }
            Err(why) => self.state.run = Run::Failed { list, why },
        }
        self.reload(cx);
    }

    fn watched(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        let report = match read(result, model::parse_watch) {
            Ok(w) => w,
            Err(why) => {
                self.state.waiting.clear();
                self.problem = Some((ML_WATCH_FAILED, why));
                return;
            }
        };
        let now = cx.shell.now;
        let mut changed = false;
        for (_, name) in &report.found {
            if let Some(m) = self
                .open_doc()
                .and_then(|d| d.mods.iter().find(|m| m.name == *name))
            {
                let id = m.id.clone();
                self.state.waiting.retain(|w| *w != id);
                self.found.push((id, now));
                changed = true;
            }
        }
        for (id, why) in report.refused {
            self.state.waiting.retain(|w| *w != id);
            self.state.wrong.retain(|(w, _)| *w != id);
            self.state.wrong.push((id, why));
        }
        if report.wanted == Some(0) {
            self.state.waiting.clear();
        }
        if changed {
            self.reload(cx);
        }
    }

    /// While files are waited for, looks at the download folders every few seconds.
    fn tick_watch(&mut self, cx: &mut PageCx<'_>) {
        self.found.retain(|(_, at)| cx.shell.now - at < FOUND_FOR);
        if self.state.waiting.is_empty() || self.fixed || self.pending.has(Job::Watch) {
            return;
        }
        if let Some(ctx) = &cx.repaint {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        if cx.shell.now < self.next_watch {
            return;
        }
        self.next_watch = cx.shell.now + WATCH_EVERY;
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let command =
            model::watch_command(&self.arg_of(&id), &instance, Self::profile(cx).as_deref());
        self.run_read(cx, Job::Watch, &command);
    }

    fn ask_install(&mut self, cx: &mut PageCx<'_>, counts: &Counts) {
        let n = counts.installable();
        let profile = Self::profile(cx).unwrap_or_default();
        let title = if n == 1 {
            ML_CONFIRM_TITLE_ONE.replace("{profile}", &profile)
        } else {
            ML_CONFIRM_TITLE
                .replace("{n}", &n.to_string())
                .replace("{profile}", &profile)
        };
        let off = self
            .rows
            .iter()
            .filter(|r| r.row == Row::Ready && !r.item.enabled)
            .count();
        let mut body = vec![ML_CONFIRM_ADDS.replace("{n}", &n.to_string())];
        if off > 0 {
            body.push(ML_CONFIRM_OFF.replace("{n}", &off.to_string()));
        }
        body.push(ML_CONFIRM_STAYS.to_owned());
        body.push(ML_CONFIRM_AFTER.to_owned());
        if counts.to_download == 1 {
            body.push(ML_CONFIRM_LEFT_ONE.to_owned());
        } else if counts.to_download > 1 {
            body.push(ML_CONFIRM_LEFT.replace("{n}", &counts.to_download.to_string()));
        }
        self.asked = true;
        cx.dialogs.open(Dialog {
            action: Some(ML_CONFIRM_ACTION.to_owned()),
            command: self.state.open.as_deref().and_then(|id| {
                cx.shell.instance.as_deref().map(|i| {
                    model::install_command(&self.arg_of(id), i, Self::profile(cx).as_deref())
                        .shown()
                })
            }),
            ..Dialog::info(INSTALL_DIALOG, title, body)
        });
    }

    fn start_install(&mut self, cx: &mut PageCx<'_>) {
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let total = Counts::of(&self.rows).installable();
        let command =
            model::install_command(&self.arg_of(&id), &instance, Self::profile(cx).as_deref());
        match start(cx, &command) {
            Ok(job) => {
                self.install_job = Some(job);
                self.pending.add(Job::Install, job);
                self.state.overlay = Overlay::default();
                self.state.run = Run::Running { list: id, total };
                self.problem = None;
            }
            Err(e) => {
                self.state.run = Run::Failed {
                    list: id,
                    why: e.what.to_owned(),
                };
            }
        }
    }

    fn open_page(&mut self, cx: &mut PageCx<'_>, ui: &egui::Ui, row: &PlanRow, watch: bool) {
        if let Some(url) = row.page.as_deref().filter(|u| model::openable(u)) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        self.state.wrong.retain(|(id, _)| *id != row.item.id);
        if watch && !self.state.waiting.contains(&row.item.id) {
            self.state.waiting.push(row.item.id.clone());
            self.next_watch = 0.0;
        }
        cx.shell.status = None;
    }

    // ---- drawing ----

    /// The tab's content.
    pub fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        self.follow(cx);
        self.take_answers(cx);
        let lists = self.state.lists.clone();
        for done in self.io.take(cx, &lists) {
            match done {
                Done::Kept { id, open, .. } => {
                    // A list of the same id that was replaced is read again.
                    self.state.docs.retain(|d| d.id != id);
                    if open {
                        self.open_after = Some(id);
                    }
                    self.reread_lists(cx);
                }
                Done::Removed => {
                    self.state.open = None;
                    self.rows.clear();
                    self.reread_lists(cx);
                }
            }
        }
        if cx.dialogs.take_answer(import::REMOVE_DIALOG) == Some(Answer::Confirmed)
            && let Some(id) = self.state.open.clone()
        {
            self.io.remove(cx, &id);
        }
        if cx.dialogs.take_answer(INSTALL_DIALOG) == Some(Answer::Confirmed) && self.asked {
            self.start_install(cx);
        }
        self.tick_watch(cx);
        if cx.shell.instance.is_none() {
            blocks::notice_card(ui, &t, Mark::Info, ML_MINE, ML_NO_INSTANCE, |ui| {
                if widgets::button(ui, ButtonKind::Ghost, ML_OPEN_SETTINGS).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::Settings));
                }
            });
            return;
        }
        if let Some((e, why)) = &self.problem {
            error_block(ui, &t, e, Some(why));
        }
        if matches!(self.state.run, Run::Running { .. }) || self.pending.has(Job::Install) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
        if self.state.open.is_some() && self.open_doc().is_some() {
            self.plan_view(ui, cx, &t);
        } else {
            self.choose(ui, cx, &t);
        }
    }

    /// The buttons of the floating bar, right to left.
    #[allow(clippy::too_many_lines)] // the bar of each view, in the order its buttons are drawn
    pub fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.open_doc().is_none() {
            // The choose view: import a list, or export the profile as one (the primary pill comes first).
            let free = !self.io.busy() && cx.shell.instance.is_some();
            if widgets::bar_button(
                ui,
                free,
                ButtonKind::Primary,
                Some(Icon::Plus),
                import::MLI_IMPORT_LIST,
            )
            .clicked()
            {
                self.io.start_import();
            }
            if widgets::bar_button(
                ui,
                free,
                ButtonKind::Ghost,
                Some(Icon::Up),
                import::MLI_EXPORT_PROFILE,
            )
            .clicked()
            {
                self.io.start_export(cx);
            }
            return;
        }
        let counts = Counts::of(&self.rows);
        let running = matches!(self.state.run, Run::Running { .. });
        let need = self.needs_ttw();
        let n = counts.installable();
        let label = match n {
            0 => ML_INSTALL.to_owned(),
            1 => ML_INSTALL_ONE.to_owned(),
            n => ML_INSTALL_N.replace("{n}", &n.to_string()),
        };
        if running {
            if widgets::bar_button(ui, true, ButtonKind::Ghost, None, ML_CANCEL).clicked()
                && let Some(job) = self.install_job
                && cx.jobs.cancel(job).is_err()
            {
                self.problem = Some((ML_INSTALL_FAILED, ML_CANCEL.to_owned()));
            }
            return;
        }
        let go = widgets::bar_button(
            ui,
            !need && n > 0,
            ButtonKind::Primary,
            Some(Icon::Dl),
            &label,
        );
        if go.clicked() {
            self.ask_install(cx, &counts);
        }
        let next = model::next_pages(&self.rows, &self.state.waiting);
        if !next.is_empty()
            && widgets::bar_button(
                ui,
                true,
                ButtonKind::Ghost,
                Some(Icon::Ext),
                &ML_OPEN_NEXT.replace("{n}", &next.len().to_string()),
            )
            .clicked()
        {
            let rows: Vec<PlanRow> = next.into_iter().cloned().collect();
            for row in &rows {
                if let Some(url) = row.page.as_deref().filter(|u| model::openable(u)) {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                }
                if !self.state.waiting.contains(&row.item.id) {
                    self.state.waiting.push(row.item.id.clone());
                }
            }
            self.next_watch = 0.0;
        }
        // A list of My lists can be taken out again; the mods it installed stay.
        let own = self
            .state
            .open
            .as_deref()
            .and_then(|id| self.state.lists.iter().find(|l| l.id == id))
            .filter(|l| l.path.is_some())
            .map(|l| l.name.clone());
        if let Some(name) = own
            && widgets::bar_button(
                ui,
                !self.io.busy(),
                ButtonKind::Ghost,
                Some(Icon::Trash),
                import::MLI_REMOVE,
            )
            .clicked()
        {
            cx.dialogs.open(
                Dialog::confirm(
                    import::REMOVE_DIALOG,
                    import::MLI_REMOVE_TITLE.replace("{name}", &name),
                    import::MLI_REMOVE_BODY,
                    import::MLI_REMOVE_ACTION,
                )
                .danger(),
            );
        }
    }

    /// Whether the open list needs Tale of Two Wastelands and the profile does not have it: the list's own
    /// Tale of Two Wastelands entry is not present.
    fn needs_ttw(&self) -> bool {
        let Some(doc) = self.open_doc() else {
            return false;
        };
        doc.needs_ttw()
            && self
                .rows
                .iter()
                .any(|r| r.item.from == Where::Tool && r.row != Row::Present)
    }

    fn choose(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        if self.state.lists.is_empty() && self.problem.is_none() && !self.fixed {
            waiting(ui, t, ML_READING, &model::list_command(""));
            return;
        }
        let lists = self.state.lists.clone();
        self.io.ui(ui, cx, t, &lists);
        self.run_banner(ui, cx, t);
        let mut opened = None;
        let mut import = false;
        for (title, own) in [(ML_BUNDLED, false), (ML_MINE, true)] {
            let shown: Vec<&Summary> = lists.iter().filter(|l| l.path.is_some() == own).collect();
            widgets::card(ui, |ui| {
                let head = widgets::section_header(ui, title);
                count_at(ui, t, &head.rect, &shown.len().to_string());
                for list in &shown {
                    let doc = self.doc(&list.id);
                    let need = doc.is_some_and(ListDoc::needs_ttw);
                    let size = doc.and_then(ListDoc::total_bytes).map(model::size_words);
                    let sub = doc.and_then(|d| d.description.clone()).unwrap_or_default();
                    let click = tall_click_row(ui, t, &list.name, &sub, |ui| {
                        if need {
                            widgets::tag_icon(ui, Tone::Neutral, Some(Icon::Ttw), ML_NEEDS_TTW);
                        }
                        widgets::tag(ui, Tone::Neutral, &mods_words(list.mods));
                        if let Some(size) = &size {
                            widgets::tag(ui, Tone::Neutral, size);
                        }
                    });
                    if click {
                        opened = Some(list.id.clone());
                    }
                }
                if own && shown.is_empty() {
                    blocks::empty_state(ui, t, ML_NONE_OF_YOUR_OWN);
                    import = widgets::small_button_icon(
                        ui,
                        ButtonKind::Ghost,
                        Some(Icon::Plus),
                        import::MLI_IMPORT_A_LIST,
                    )
                    .clicked();
                }
            });
        }
        if import {
            self.io.start_import();
        }
        if let Some(id) = opened {
            self.open_list(cx, &id);
        }
    }

    /// The banner of an install that runs or ended, while its list is not the one that is open.
    fn run_banner(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let (list, text, mark) = match &self.state.run {
            Run::Running { list, .. } => (list.clone(), ML_INSTALLING, Mark::Working),
            Run::Stopped { list, .. } => (list.clone(), ML_STOPPED_TITLE, Mark::Warning),
            Run::Failed { list, .. } => (list.clone(), ML_INSTALL_FAILED.what, Mark::Problem),
            Run::Done { .. } | Run::Idle => return,
        };
        let name = self.doc(&list).map_or(list.clone(), |d| d.name.clone());
        let title = format!("{text} · {name}");
        let shown = blocks::notice_card(ui, t, mark, &title, "", |ui| {
            widgets::button(ui, ButtonKind::Primary, ML_SHOW).clicked()
        });
        if shown {
            self.open_list(cx, &list);
        }
    }

    #[allow(clippy::too_many_lines)] // one view: the head, the banners, the tiles, the search and the groups
    fn plan_view(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some(doc) = self.open_doc().cloned() else {
            return;
        };
        let counts = Counts::of(&self.rows);
        let need = self.needs_ttw();
        let mut back = false;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                back = back_button(ui, t);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(&doc.name)
                            .size(crate::theme::base(ui.ctx()) * 1.35)
                            .strong(),
                    );
                    if let Some(d) = &doc.description {
                        ui.label(RichText::new(d).color(t.muted.color()));
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if doc.needs_ttw() {
                        let tone = if need { Tone::Warn } else { Tone::Ok };
                        widgets::tag_icon(ui, tone, Some(Icon::Ttw), ML_NEEDS_TTW);
                    }
                    if let Some(size) = doc.total_bytes() {
                        widgets::tag(ui, Tone::Neutral, &model::size_words(size));
                    }
                    widgets::tag(ui, Tone::Neutral, &mods_words(doc.mods.len()));
                });
            });
        });
        if back {
            self.state.open = None;
            self.rows.clear();
            self.state.plan = None;
            self.state.preview = None;
            return;
        }
        self.run_banner_inside(ui, cx, t, &doc);
        if need {
            let add = blocks::notice_card(
                ui,
                t,
                Mark::Warning,
                &ML_TTW_TITLE.replace("{list}", &doc.name),
                ML_TTW_BODY,
                |ui| widgets::button(ui, ButtonKind::Primary, ML_ADD_TTW).clicked(),
            );
            if add {
                cx.shell.go_to = Some(View::Flow(Flow::Ttw));
            }
        }
        if self.state.plan.is_none() || self.state.preview.is_none() {
            if self.problem.is_none() {
                waiting(
                    ui,
                    t,
                    ML_READING_PLAN,
                    &model::plan_command(&doc.id, "", None),
                );
            }
            return;
        }
        if counts.to_download > 0 && !self.state.nexus_dismissed {
            let (add, later) =
                blocks::notice_card(ui, t, Mark::Info, ML_NEXUS_TITLE, ML_NEXUS_BODY, |ui| {
                    let add = widgets::button(ui, ButtonKind::Primary, ML_ADD_KEY).clicked();
                    let later = widgets::button(ui, ButtonKind::Quiet, ML_NOT_NOW).clicked();
                    (add, later)
                });
            if add {
                cx.shell.go_to = Some(View::Page(PageId::Settings));
            }
            if later {
                self.state.nexus_dismissed = true;
            }
        }
        if !self.state.waiting.is_empty() {
            let stop =
                blocks::notice_card(ui, t, Mark::Working, ML_WATCH_TITLE, ML_WATCH_BODY, |ui| {
                    widgets::button(ui, ButtonKind::Quiet, ML_STOP_WATCHING).clicked()
                });
            if stop {
                self.state.waiting.clear();
            }
        }
        Self::tiles(ui, t, &counts);
        self.search(ui, t, &counts);
        self.groups(ui, cx, t, &doc);
    }

    /// The run card of the open list: progress, a stop, the summary, or the way on after a problem.
    fn run_banner_inside(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        doc: &ListDoc,
    ) {
        let counts = Counts::of(&self.rows);
        match self.state.run.clone() {
            Run::Running { list, total } if list == doc.id => {
                widgets::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        icon(ui, t, Mark::Working);
                        ui.label(RichText::new(ML_INSTALLING).strong());
                        ui.label(
                            RichText::new(ML_INSTALLING_SUB.replace("{n}", &total.to_string()))
                                .color(t.muted.color()),
                        );
                    });
                    ui.add_space(8.0);
                    widgets::progress(ui, None);
                });
            }
            Run::Stopped { list, total, done } if list == doc.id => {
                let body = done.map_or_else(
                    || ML_STOPPED_BODY.to_owned(),
                    |d| {
                        ML_STOPPED_AT
                            .replace("{done}", &d.to_string())
                            .replace("{total}", &total.to_string())
                    },
                );
                let (discard, resume) =
                    blocks::notice_card(ui, t, Mark::Warning, ML_STOPPED_TITLE, &body, |ui| {
                        let resume = widgets::button_icon(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Play),
                            ML_RESUME,
                        )
                        .clicked();
                        let discard = widgets::button(ui, ButtonKind::Quiet, ML_DISCARD).clicked();
                        (discard, resume)
                    });
                if discard {
                    self.state.run = Run::Idle;
                }
                if resume {
                    self.start_install(cx);
                }
            }
            Run::Failed { list, why } if list == doc.id => {
                let (dismiss, again) =
                    blocks::notice_card(ui, t, Mark::Problem, ML_INSTALL_FAILED.what, &why, |ui| {
                        let again = widgets::button(ui, ButtonKind::Primary, ML_RESUME).clicked();
                        let dismiss = widgets::button(ui, ButtonKind::Quiet, ML_DISCARD).clicked();
                        (dismiss, again)
                    });
                if dismiss {
                    self.state.run = Run::Idle;
                }
                if again {
                    self.start_install(cx);
                }
            }
            Run::Done {
                list,
                installed,
                off,
                failed,
                asking,
            } if list == doc.id => {
                self.done_card(ui, cx, t, (installed, off, failed, asking), &counts);
            }
            _ => {}
        }
    }

    fn done_card(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        (installed, off, failed, asking): (usize, usize, usize, usize),
        counts: &Counts,
    ) {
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
        let mut show_missing = false;
        let mut answer = false;
        let mut retry = false;
        let mut sort = false;
        let mut done = false;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                icon(ui, t, if failed > 0 { Mark::Warning } else { Mark::Ok });
                ui.label(RichText::new(title).strong());
            });
            let line = |ui: &mut egui::Ui,
                        name: &str,
                        tone: Tone,
                        value: &str,
                        button: Option<&str>|
             -> bool {
                let mut clicked = false;
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(b) = button {
                                clicked = widgets::small_button(ui, ButtonKind::Ghost, b).clicked();
                            }
                            widgets::status_text(ui, tone, value);
                        });
                    });
                });
                clicked
            };
            show_missing = line(
                ui,
                ML_STILL_TO_DOWNLOAD,
                if counts.to_download > 0 {
                    Tone::Warn
                } else {
                    Tone::Ok
                },
                &counts.to_download.to_string(),
                (counts.to_download > 0).then_some(ML_SHOW),
            );
            if asking > 0 {
                answer = line(
                    ui,
                    ML_WAITING_ANSWERS,
                    Tone::Info,
                    &asking.to_string(),
                    Some(ML_ANSWER),
                );
            }
            if failed > 0 {
                retry = line(
                    ui,
                    ML_FAILED_ROW,
                    Tone::Err,
                    &failed.to_string(),
                    Some(ML_RETRY_ALL),
                );
            }
            if installed > 0 {
                sort = line(ui, ML_PLUGINS, Tone::Warn, ML_NOT_SORTED, Some(ML_SORT));
            }
            ui.add_space(4.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), widgets::sizes::BUTTON_HEIGHT),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    done = widgets::button(ui, ButtonKind::Primary, ML_DONE).clicked();
                },
            );
        });
        if show_missing {
            self.filter = Filter::ToDownload;
            self.query.clear();
        }
        if answer {
            cx.shell.task = Some(Task::InstallMod);
            cx.shell.go_to = Some(View::Page(PageId::Mods));
        }
        if retry {
            self.start_install(cx);
        }
        if sort {
            cx.shell.go_to = Some(View::Page(PageId::LoadOrder));
        }
        if done {
            self.state.run = Run::Idle;
        }
    }

    fn tiles(ui: &mut egui::Ui, t: &Tokens, c: &Counts) {
        widgets::card(ui, |ui| {
            ui.columns(4, |cols| {
                let base = crate::theme::base(cols[0].ctx());
                for (col, (label, value, colour)) in cols.iter_mut().zip([
                    (ML_TILE_PRESENT, c.present, t.ok.color()),
                    (ML_TILE_READY, c.ready, t.text.color()),
                    (
                        ML_TILE_DOWNLOAD,
                        c.to_download,
                        if c.to_download > 0 {
                            t.warn.color()
                        } else {
                            t.text.color()
                        },
                    ),
                    (ML_TILE_OFF, c.off, t.text.color()),
                ]) {
                    col.label(RichText::new(label).color(t.muted.color()));
                    col.label(
                        RichText::new(value.to_string())
                            .size(base * 1.7)
                            .strong()
                            .color(colour),
                    );
                }
            });
        });
    }

    fn search(&mut self, ui: &mut egui::Ui, t: &Tokens, c: &Counts) {
        let labels: Vec<String> = Filter::ALL
            .iter()
            .map(|f| format!("{} {}", f.label(), f.count(c)))
            .collect();
        let at = Filter::ALL
            .iter()
            .position(|f| *f == self.filter)
            .unwrap_or(0);
        // The five chips as one control need about 450 points; a narrower window wraps them as buttons.
        let wide = ui.available_width() >= 760.0;
        let picked = blocks::search_bar(ui, t, &mut self.query, ML_SEARCH, 240.0, |ui| {
            if wide {
                widgets::segmented(ui, &labels, at)
            } else {
                chips(ui, &labels, at)
            }
        });
        if let Some(i) = picked {
            self.filter = Filter::ALL[i];
            if matches!(self.filter, Filter::Ready | Filter::ToDownload) {
                self.query.clear();
            }
        }
    }

    #[allow(clippy::too_many_lines)] // the groups, each a card with its rows
    fn groups(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, doc: &ListDoc) {
        let filtered = !self.query.is_empty() || self.filter != Filter::All;
        let groups: Vec<(String, String)> = if doc.groups.is_empty() {
            vec![(String::new(), ML_UNGROUPED.to_owned())]
        } else {
            doc.groups
                .iter()
                .map(|g| (g.id.clone(), g.title.clone()))
                .collect()
        };
        if doc.mods.is_empty() {
            blocks::empty_state(ui, t, ML_NO_MODS);
            return;
        }
        if filtered
            && !self
                .rows
                .iter()
                .any(|r| model::matches(r, &self.query, self.filter))
        {
            let text = if self.query.is_empty() {
                ML_NO_MATCH.to_owned()
            } else {
                ML_NO_MATCH_FOR.replace("{q}", &self.query)
            };
            let clear = blocks::notice_card(ui, t, Mark::Info, &text, "", |ui| {
                widgets::button(ui, ButtonKind::Ghost, ML_CLEAR).clicked()
            });
            if clear {
                self.query.clear();
                self.filter = Filter::All;
            }
            return;
        }
        let mut shown = 0;
        let mut events: Vec<(Event, usize)> = Vec::new();
        for (gi, (gid, title)) in groups.iter().enumerate() {
            let rows: Vec<usize> = self
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| r.item.group.clone().unwrap_or_default() == *gid)
                .map(|(i, _)| i)
                .collect();
            let visible: Vec<usize> = rows
                .iter()
                .copied()
                .filter(|i| model::matches(&self.rows[*i], &self.query, self.filter))
                .collect();
            if filtered && visible.is_empty() {
                continue;
            }
            let open = filtered
                || self
                    .folded
                    .iter()
                    .find(|(g, _)| g == gid)
                    .map_or(gi == 0, |(_, o)| *o);
            let cap = model::shown(visible.len(), filtered, self.more.contains(gid), shown);
            let part: &[usize] = if open { &visible[..cap] } else { &[] };
            shown += part.len();
            let present = rows
                .iter()
                .filter(|i| self.rows[**i].row == Row::Present)
                .count();
            let counted = if filtered {
                ML_GROUP_FILTERED
                    .replace("{n}", &visible.len().to_string())
                    .replace("{m}", &rows.len().to_string())
            } else {
                ML_GROUP_PRESENT
                    .replace("{n}", &present.to_string())
                    .replace("{m}", &rows.len().to_string())
            };
            let mut fold = false;
            widgets::card(ui, |ui| {
                let head = widgets::section_header_open(ui, title, Some(open));
                count_at(ui, t, &head.rect, &counted);
                fold = head.clicked();
                for i in part {
                    let row = &self.rows[*i];
                    let key = row.item.id.clone();
                    let open_row = self.expanded.contains(&key);
                    let state = RowView {
                        waiting: self.state.waiting.contains(&key),
                        found: self.found.iter().any(|(f, _)| *f == key),
                        wrong: self
                            .state
                            .wrong
                            .iter()
                            .find(|(w, _)| *w == key)
                            .map(|(_, why)| why.clone()),
                        open: open_row,
                        list_len: doc.mods.len(),
                        group: title.clone(),
                        query: self.query.clone(),
                    };
                    if let Some(ev) = plan_row(ui, t, row, &state) {
                        events.push((ev, *i));
                    }
                }
                if part.len() < visible.len() {
                    let rest = visible.len() - part.len();
                    if tall_click_row(
                        ui,
                        t,
                        &ML_SHOW_MORE.replace("{n}", &rest.to_string()),
                        "",
                        |_| {},
                    ) {
                        events.push((Event::More(gid.clone()), 0));
                    }
                }
            });
            if fold {
                let now = !open;
                self.folded.retain(|(g, _)| g != gid);
                self.folded.push((gid.clone(), now));
            }
        }
        for (ev, i) in events {
            let row = self.rows[i].clone();
            match ev {
                Event::Toggle => {
                    let id = row.item.id.clone();
                    if let Some(at) = self.expanded.iter().position(|e| *e == id) {
                        self.expanded.remove(at);
                    } else {
                        self.expanded.push(id);
                    }
                }
                Event::Open => {
                    let watch = row.item.from != Where::ByHand && row.row == Row::ToDownload;
                    self.open_page(cx, ui, &row, watch);
                }
                Event::Answer => {
                    cx.shell.task = Some(Task::InstallMod);
                    cx.shell.go_to = Some(View::Page(PageId::Mods));
                }
                Event::More(g) => self.more.push(g),
            }
        }
    }
}

enum Event {
    Toggle,
    Open,
    Answer,
    More(String),
}

struct RowView {
    waiting: bool,
    found: bool,
    wrong: Option<String>,
    open: bool,
    list_len: usize,
    group: String,
    query: String,
}

fn mods_words(n: usize) -> String {
    if n == 1 {
        ML_MOD_ONE.to_owned()
    } else {
        ML_MODS.replace("{n}", &n.to_string())
    }
}

/// What a finished command printed, read by `parse`, or why it could not be read.
fn read<T>(
    result: &Result<Output, String>,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse(&out.stdout).map_err(|_| failure_of(out))
}

/// The answer of an install: a run that had failed mods still prints its document, so it is read whatever the exit code.
fn read_install(result: &Result<Output, String>) -> Result<Install, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    model::parse_install(&out.stdout).map_err(|_| failure_of(out))
}

/// The filter chips as separate buttons that wrap; the chosen one is the primary one. Returns the one clicked.
fn chips(ui: &mut egui::Ui, labels: &[String], at: usize) -> Option<usize> {
    let mut picked = None;
    for (i, label) in labels.iter().enumerate() {
        let kind = if i == at {
            ButtonKind::Primary
        } else {
            ButtonKind::Ghost
        };
        if widgets::small_button(ui, kind, label).clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// A count at the right of a section header, left of its fold button.
fn count_at(ui: &mut egui::Ui, t: &Tokens, header: &egui::Rect, text: &str) {
    let right = header.right() - widgets::sizes::SECTION_PADDING - widgets::sizes::FOLD_SIZE - 10.0;
    let width = 160.0;
    let area = egui::Rect::from_min_max(
        egui::pos2(right - width, header.top()),
        egui::pos2(right, header.bottom()),
    );
    ui.put(
        area,
        egui::Label::new(RichText::new(text).color(t.muted.color())),
    );
}

/// The round back button of the list's head.
fn back_button(ui: &mut egui::Ui, t: &Tokens) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(widgets::sizes::ICON_BUTTON, widgets::sizes::ICON_BUTTON),
        egui::Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ML_BACK));
    let fill = if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    ui.painter()
        .circle_filled(rect.center(), rect.width() / 2.0, fill.color());
    icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        Icon::Chev,
        t.text.color(),
        std::f32::consts::PI,
    );
    response.on_hover_text(ML_BACK).clicked()
}

/// A tall row (`min-height:64px`) that is one click target: a title, a muted line under it, `end` at the right and a
/// chevron. Returns whether it was clicked.
fn tall_click_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    sub: &str,
    end: impl FnOnce(&mut egui::Ui),
) -> bool {
    let base = crate::theme::base(ui.ctx());
    let height = layout::ROW_TALL_HEIGHT;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let fill = if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    ui.painter()
        .rect_filled(rect, f32::from(layout::ROW_RADIUS), fill.color());
    let inner = rect.shrink2(egui::vec2(layout::ROW_PADDING_X, 0.0));
    let mut trailing = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    let (chev, _) = trailing.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    icons::paint(trailing.painter(), chev, Icon::Chev, t.muted.color());
    end(&mut trailing);
    let left = trailing.min_rect().left() - layout::ROW_PARTS_GAP;
    let painter = ui.painter().with_clip_rect(egui::Rect::from_min_max(
        rect.min,
        egui::pos2(left, rect.bottom()),
    ));
    let title_galley = painter.layout_no_wrap(
        title.to_owned(),
        egui::FontId::proportional(base),
        t.text.color(),
    );
    let sub_galley = (!sub.is_empty()).then(|| {
        painter.layout_no_wrap(
            sub.to_owned(),
            egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE),
            t.muted.color(),
        )
    });
    let block = title_galley.size().y
        + sub_galley
            .as_ref()
            .map_or(0.0, |g| widgets::sizes::ROW_SUB_GAP + g.size().y);
    let y = rect.center().y - block / 2.0;
    let x = rect.left() + layout::ROW_PADDING_X;
    let title_h = title_galley.size().y;
    painter.galley(egui::pos2(x, y), title_galley, t.text.color());
    if let Some(sub) = sub_galley {
        painter.galley(
            egui::pos2(x, y + title_h + widgets::sizes::ROW_SUB_GAP),
            sub,
            t.muted.color(),
        );
    }
    response.clicked()
}

/// One row of the plan: its number, name, tags, state and action; opened, the facts of the mod under it.
#[allow(clippy::too_many_lines)] // one row, drawn in one place so its parts line up
fn plan_row(ui: &mut egui::Ui, t: &Tokens, row: &PlanRow, view: &RowView) -> Option<Event> {
    let base = crate::theme::base(ui.ctx());
    let facts = if view.open {
        fact_lines(row, view)
    } else {
        Vec::new()
    };
    let width = ui.available_width();
    let facts_width = (width - layout::ROW_PADDING_X * 2.0 - FACT_LABEL).max(120.0);
    let fact_galleys: Vec<_> = facts
        .iter()
        .map(|(label, value)| {
            let l = ui.painter().layout_no_wrap(
                label.clone(),
                egui::FontId::proportional(base),
                t.muted.color(),
            );
            let v = ui.painter().layout(
                value.clone(),
                egui::FontId::proportional(base),
                t.text.color(),
                facts_width,
            );
            (l, v)
        })
        .collect();
    let facts_height: f32 = fact_galleys
        .iter()
        .map(|(_, v)| v.size().y.max(FACT_LINE))
        .sum::<f32>()
        + if facts.is_empty() { 0.0 } else { 12.0 };
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, ROW_HEIGHT + facts_height),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, view.open, row.item.name.as_str())
    });
    let fill = if view.open {
        t.sel
    } else if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    ui.painter()
        .rect_filled(rect, f32::from(layout::ROW_RADIUS), fill.color());
    let line = egui::Rect::from_min_size(rect.min, egui::vec2(width, ROW_HEIGHT));
    let inner = line.shrink2(egui::vec2(layout::ROW_PADDING_X, 0.0));
    let mut event = response.clicked().then_some(Event::Toggle);
    let mut trailing = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    trailing.spacing_mut().item_spacing.x = 8.0;
    // The chevron, then the action, the state and the tags, right to left.
    let (chev, _) = trailing.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    icons::paint_turned(
        trailing.painter(),
        chev,
        Icon::Chev,
        t.muted.color(),
        if view.open {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        },
    );
    let mut sub: Option<String> = None;
    match &row.row {
        Row::Failed(why) => sub = Some(why.clone()),
        Row::Asks => sub = Some(ML_ASKS_SUB.to_owned()),
        _ => {}
    }
    if row.row == Row::ToDownload {
        if view.waiting {
            widgets::status_text(&mut trailing, Tone::Accent, ML_WAITING_FOR_FILE);
        } else if view.found {
            widgets::status_text(&mut trailing, Tone::Ok, ML_FOUND_FILE);
        } else if let Some(why) = &view.wrong {
            if widgets::small_button_icon(
                &mut trailing,
                ButtonKind::Ghost,
                Some(Icon::Ext),
                ML_OPEN_AGAIN,
            )
            .clicked()
            {
                event = Some(Event::Open);
            }
            sub = Some(why.clone());
        } else if row.item.from == Where::ByHand {
            if row.page.is_some()
                && widgets::small_button_icon(
                    &mut trailing,
                    ButtonKind::Quiet,
                    Some(Icon::Ext),
                    ML_SOURCE_LINK,
                )
                .clicked()
            {
                event = Some(Event::Open);
            }
            sub.clone_from(&row.item.note);
        } else if row.page.is_some()
            && widgets::small_button_icon(
                &mut trailing,
                ButtonKind::Ghost,
                Some(Icon::Ext),
                ML_OPEN_PAGE,
            )
            .clicked()
        {
            event = Some(Event::Open);
        }
    }
    if row.row == Row::Asks
        && widgets::small_button(&mut trailing, ButtonKind::Ghost, ML_ANSWER).clicked()
    {
        event = Some(Event::Answer);
    }
    match &row.row {
        Row::Present => {
            widgets::status_text(&mut trailing, Tone::Ok, ML_PRESENT);
        }
        Row::Ready => {
            widgets::tag_icon(
                &mut trailing,
                Tone::Accent,
                Some(Icon::Archive),
                ML_IN_DOWNLOADS,
            );
        }
        Row::Failed(_) => {
            widgets::status_text(&mut trailing, Tone::Err, ML_FAILED);
        }
        Row::Asks => {
            widgets::tag_icon(&mut trailing, Tone::Info, Some(Icon::Info), ML_ASKS);
        }
        Row::Built if row.item.from == Where::Tool => {
            widgets::tag_icon(&mut trailing, Tone::Warn, Some(Icon::Ttw), ML_NEEDS_TTW);
        }
        Row::Built | Row::ToDownload | Row::Off => {}
    }
    if row.row != Row::Present && row.item.from != Where::Tool {
        let tone = match row.item.from {
            Where::Nexus => Tone::Accent,
            Where::ByHand => Tone::Warn,
            _ => Tone::Neutral,
        };
        widgets::tag(&mut trailing, tone, row.item.from.label());
    }
    if row.off() {
        widgets::tag(&mut trailing, Tone::Warn, ML_OFF);
        if sub.is_none()
            && let Some(why) = &row.item.why_off
        {
            sub = Some(ML_SWITCHED_OFF_WHY.replace("{why}", why));
        }
    }
    // The number, the name and the line under it, kept clear of the parts at the right.
    let right = trailing.min_rect().left() - layout::ROW_PARTS_GAP;
    let painter = ui.painter().with_clip_rect(egui::Rect::from_min_max(
        line.min,
        egui::pos2(right.max(line.left()), line.bottom()),
    ));
    let number = painter.layout_no_wrap(
        row.position.to_string(),
        egui::FontId::proportional(base),
        t.muted.color(),
    );
    let name_colour = if row.row == Row::Present {
        t.muted
    } else {
        t.text
    };
    let name = highlighted(
        &painter,
        &row.item.name,
        &view.query,
        base,
        name_colour.color(),
        t.accent.color(),
    );
    let name_h = name.size().y;
    let sub_size = sub.as_ref().map(|s| {
        painter
            .layout_no_wrap(
                s.clone(),
                egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE),
                t.muted.color(),
            )
            .size()
    });
    let block = name_h + sub_size.map_or(0.0, |g| widgets::sizes::ROW_SUB_GAP + g.y);
    let y = line.center().y - block / 2.0;
    let x0 = line.left() + layout::ROW_PADDING_X;
    let ny = line.center().y - number.size().y / 2.0;
    painter.galley(egui::pos2(x0, ny), number, t.muted.color());
    let x1 = x0 + 36.0;
    painter.galley(egui::pos2(x1, y), name, name_colour.color());
    // The line under the name is a label, so it is read out like the name is.
    if let (Some(text), Some(size)) = (&sub, sub_size) {
        let colour = if matches!(row.row, Row::Failed(_)) || view.wrong.is_some() {
            t.err
        } else {
            t.muted
        };
        let at = egui::Rect::from_min_size(
            egui::pos2(x1, y + name_h + widgets::sizes::ROW_SUB_GAP),
            egui::vec2((right - x1).max(40.0), size.y),
        );
        ui.put(
            at,
            egui::Label::new(
                RichText::new(text)
                    .size(widgets::sizes::ROW_SUB_SIZE)
                    .color(colour.color()),
            )
            .truncate(),
        );
    }
    // The facts under an open row, as labels so they are read out.
    let mut fy = rect.top() + ROW_HEIGHT;
    for ((label, value), (l, v)) in facts.iter().zip(fact_galleys) {
        let x = rect.left() + layout::ROW_PADDING_X + 36.0;
        let h = v.size().y.max(FACT_LINE);
        ui.put(
            egui::Rect::from_min_size(egui::pos2(x, fy), egui::vec2(FACT_LABEL - 8.0, l.size().y)),
            egui::Label::new(RichText::new(label).color(t.muted.color())).truncate(),
        );
        ui.put(
            egui::Rect::from_min_size(
                egui::pos2(x + FACT_LABEL, fy),
                egui::vec2(facts_width, v.size().y),
            ),
            egui::Label::new(RichText::new(value).color(t.text.color())).wrap(),
        );
        fy += h;
    }
    ui.add_space(
        widgets::sizes::ROWS_GAP - ui.spacing().item_spacing.y.min(widgets::sizes::ROWS_GAP),
    );
    event
}

/// The name with the part the search matched in the accent colour.
fn highlighted(
    painter: &egui::Painter,
    name: &str,
    query: &str,
    size: f32,
    colour: egui::Color32,
    accent: egui::Color32,
) -> std::sync::Arc<egui::Galley> {
    let font = egui::FontId::proportional(size);
    let lower = name.to_lowercase();
    let at = (!query.is_empty())
        .then(|| lower.find(&query.to_lowercase()))
        .flatten();
    let mut job = egui::text::LayoutJob::default();
    let format = |c| egui::TextFormat::simple(font.clone(), c);
    match at.filter(|a| name.is_char_boundary(*a) && name.is_char_boundary(a + query.len())) {
        Some(a) => {
            job.append(&name[..a], 0.0, format(colour));
            job.append(&name[a..a + query.len()], 0.0, format(accent));
            job.append(&name[a + query.len()..], 0.0, format(colour));
        }
        None => job.append(name, 0.0, format(colour)),
    }
    painter.layout_job(job)
}

/// What the facts under an open row say.
fn fact_lines(row: &PlanRow, view: &RowView) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut place = row.item.from.label().to_owned();
    if row.item.from == Where::Site {
        place.push_str(ML_D_CHECKED);
    }
    out.push((ML_D_WHERE.to_owned(), place));
    if let Some(f) = &row.item.file {
        out.push((ML_D_FILE.to_owned(), f.clone()));
    }
    if let Some(s) = row.item.size {
        out.push((ML_D_SIZE.to_owned(), model::size_words(s)));
    }
    let group = if view.group.is_empty() {
        ML_D_NO_GROUP.to_owned()
    } else {
        view.group.clone()
    };
    out.push((
        ML_D_IN_LIST.to_owned(),
        ML_D_IN_LIST_VALUE
            .replace("{pos}", &row.position.to_string())
            .replace("{n}", &view.list_len.to_string())
            .replace("{group}", &group),
    ));
    if let Some(n) = &row.item.note {
        out.push((ML_D_NOTE.to_owned(), n.clone()));
    }
    if !row.item.enabled
        && let Some(why) = &row.item.why_off
    {
        out.push((ML_D_OFF.to_owned(), why.clone()));
    }
    out
}

// ---- fixtures ----

const INSTANCE: &str = "/users/player/raul-storage/instance";

#[allow(clippy::too_many_lines)] // one made-up list, mod by mod
fn fixture_doc() -> ListDoc {
    use raul_ui_model::pages::mod_lists::{Group, ListMod};
    let groups = [
        ("fixes", "Fixes"),
        ("textures", "Textures"),
        ("hand", "Built or made by hand"),
    ]
    .iter()
    .map(|(id, title)| Group {
        id: (*id).to_owned(),
        title: (*title).to_owned(),
    })
    .collect();
    let mut mods = Vec::new();
    let mut add = |id: &str,
                   name: &str,
                   group: &str,
                   from: Where,
                   file: Option<&str>,
                   size: Option<u64>,
                   on: bool,
                   why: Option<&str>,
                   note: Option<&str>| {
        mods.push(ListMod {
            id: id.to_owned(),
            name: name.to_owned(),
            group: Some(group.to_owned()),
            enabled: on,
            why_off: why.map(str::to_owned),
            from,
            file: file.map(str::to_owned),
            size,
            page: match from {
                Where::Nexus | Where::Site | Where::ByHand => Some(format!(
                    "https://www.nexusmods.com/newvegas/mods/{}?tab=files",
                    mods.len() + 100
                )),
                _ => None,
            },
            note: note.map(str::to_owned),
        });
    };
    add(
        "ttw",
        "Tale of Two Wastelands",
        "fixes",
        Where::Tool,
        None,
        None,
        true,
        None,
        None,
    );
    add(
        "alpha-fix",
        "Alpha Fix",
        "fixes",
        Where::Nexus,
        Some("alpha-fix-1.2.7z"),
        Some(15_000_000),
        true,
        None,
        None,
    );
    add(
        "beta-patch",
        "Beta Patch",
        "fixes",
        Where::Nexus,
        Some("beta-patch-2.0.7z"),
        Some(4_000_000),
        true,
        None,
        None,
    );
    add(
        "gamma-roads",
        "Gamma Roads",
        "textures",
        Where::Nexus,
        Some("gamma-roads-1.0.7z"),
        Some(210_000_000),
        true,
        None,
        None,
    );
    add(
        "delta-signs",
        "Delta Signs",
        "textures",
        Where::Site,
        Some("delta-signs-1.1.7z"),
        Some(90_000_000),
        true,
        None,
        None,
    );
    add(
        "epsilon-rocks",
        "Epsilon Rocks",
        "textures",
        Where::Nexus,
        Some("epsilon-rocks-3.1.7z"),
        Some(320_000_000),
        true,
        None,
        None,
    );
    add(
        "old-lod",
        "Old LOD Terrain",
        "textures",
        Where::Nexus,
        Some("old-lod-1.0.7z"),
        Some(60_000_000),
        false,
        Some("Replaced by the LOD the Toolbox builds"),
        None,
    );
    add(
        "generated-lod",
        "Generated LOD",
        "hand",
        Where::Generated,
        None,
        None,
        true,
        None,
        None,
    );
    add(
        "hand-cut-set",
        "Hand-cut Rock Set",
        "hand",
        Where::ByHand,
        Some("hand-cut-rocks.7z"),
        None,
        true,
        None,
        Some("A cut of a larger mod. Ask the list’s author for the file."),
    );
    ListDoc {
        id: "synthetic".to_owned(),
        name: "Synthetic".to_owned(),
        description: Some(
            "A made-up list for the pictures: textures, light and weather turned up.".to_owned(),
        ),
        requires: vec!["fnv".to_owned(), "fo3".to_owned()],
        groups,
        mods,
    }
}

fn fixture_state(present: &[&str], ready: &[&str]) -> State {
    use raul_ui_model::pages::mod_lists::{PlanItem, Stand, Step, StepResult};
    let doc = fixture_doc();
    let items = doc
        .mods
        .iter()
        .enumerate()
        .map(|(i, m)| PlanItem {
            position: i + 1,
            id: m.id.clone(),
            stand: if present.contains(&m.id.as_str()) {
                Stand::Present
            } else if !m.enabled && !ready.contains(&m.id.as_str()) {
                Stand::Skipped
            } else {
                Stand::Missing
            },
            page: m.page.clone(),
        })
        .collect();
    State {
        lists: vec![Summary {
            id: doc.id.clone(),
            name: doc.name.clone(),
            mods: doc.mods.len(),
            path: None,
        }],
        open: Some(doc.id.clone()),
        plan: Some(Plan { items }),
        preview: Some(Install {
            profile: "Default".to_owned(),
            present: present.len(),
            steps: ready
                .iter()
                .map(|id| Step {
                    id: (*id).to_owned(),
                    archive: format!("{id}.7z"),
                    result: StepResult::Would,
                })
                .collect(),
        }),
        docs: vec![doc],
        ..State::default()
    }
}

fn page(name: &'static str, state: State) -> super::Fixture {
    page_with(name, ModLists::with(state))
}

fn page_with(name: &'static str, lists: ModLists) -> super::Fixture {
    let mut mods = super::mods::Mods::with(raul_ui_model::pages::mods::State::default());
    mods.test.state.tab = raul_ui_model::pages::mods_test::Tab::ModLists;
    mods.lists = lists;
    let mut f = super::Fixture::new(name, mods);
    f.shell.instance = Some(INSTANCE.to_owned());
    "Default".clone_into(&mut f.shell.active_profile);
    f
}

/// The states of the tab the pictures and the layout test draw.
#[allow(clippy::too_many_lines)] // one list of states
pub fn fixtures() -> Vec<super::Fixture> {
    let mut choose = fixture_state(&[], &[]);
    choose.open = None;
    let to_download = fixture_state(&["ttw"], &["alpha-fix", "beta-patch"]);
    let mut needs_ttw = fixture_state(&[], &["alpha-fix"]);
    needs_ttw.nexus_dismissed = true;
    let mut waiting = fixture_state(&["ttw"], &[]);
    waiting.waiting = vec!["alpha-fix".to_owned()];
    waiting.wrong = vec![(
        "beta-patch".to_owned(),
        "beta-patch-2.0.7z is 5 bytes, the list says 4 MB. It was not used.".to_owned(),
    )];
    let mut installing = fixture_state(&["ttw"], &["alpha-fix", "beta-patch"]);
    installing.run = Run::Running {
        list: "synthetic".to_owned(),
        total: 2,
    };
    let mut done = fixture_state(&["ttw", "alpha-fix"], &["beta-patch"]);
    done.run = Run::Done {
        list: "synthetic".to_owned(),
        installed: 1,
        off: 0,
        failed: 1,
        asking: 0,
    };
    done.overlay = Overlay {
        failed: vec![(
            "beta-patch".to_owned(),
            "The archive is damaged: it ends too early.".to_owned(),
        )],
        asking: Vec::new(),
    };
    let mut stopped = fixture_state(&["ttw", "alpha-fix"], &["beta-patch"]);
    stopped.run = Run::Stopped {
        list: "synthetic".to_owned(),
        total: 2,
        done: Some(1),
    };
    let mut asking = fixture_state(&["ttw"], &["alpha-fix"]);
    asking.overlay = Overlay {
        failed: Vec::new(),
        asking: vec!["alpha-fix".to_owned()],
    };
    asking.run = Run::Done {
        list: "synthetic".to_owned(),
        installed: 0,
        off: 0,
        failed: 0,
        asking: 1,
    };
    let mut mine = choose.clone();
    mine.lists.push(Summary {
        id: "example-list".to_owned(),
        name: "Example list".to_owned(),
        mods: 12,
        path: Some(format!("{INSTANCE}/lists/example-list.toml")),
    });
    let mut other = fixture_doc();
    "example-list".clone_into(&mut other.id);
    "Example list".clone_into(&mut other.name);
    other.description = Some("A small list of generic example mods.".to_owned());
    mine.docs.push(other.clone());
    let preview = Panel::Preview {
        path: "/downloads/example-list.toml".to_owned(),
        list: other.clone(),
        have: Some(1),
        needs_ttw: true,
    };
    let same_name = Panel::Preview {
        path: "/downloads/synthetic.toml".to_owned(),
        list: fixture_doc(),
        have: Some(0),
        needs_ttw: false,
    };
    let refused = |why: raul_ui_model::pages::mod_lists::Why,
                   line,
                   message: &str,
                   problems: &[&str]| Panel::Refused {
        file: "broken.toml".to_owned(),
        refusal: raul_ui_model::pages::mod_lists::Refusal {
            why,
            line,
            message: message.to_owned(),
            problems: problems.iter().map(|p| (*p).to_owned()).collect(),
        },
    };
    let syntax = refused(
        raul_ui_model::pages::mod_lists::Why::Syntax,
        Some(3),
        "expected `=`",
        &[],
    );
    let rules = refused(
        raul_ui_model::pages::mod_lists::Why::Rules,
        None,
        "the Mod list breaks the rules of the format",
        &[
            "the list id `broken rules` is not a slug (a-z, 0-9 and -)",
            "Mod id `example-1` is used twice",
            "Mod `example-3` is in group `missing-group`, which the list does not define",
        ],
    );
    let exported = Panel::Exported(raul_ui_model::pages::mod_lists::Exported {
        name: "Default list".to_owned(),
        mods: 14,
        by_hand: 2,
        path: "/home/player/Documents/Mod lists/default-list.toml".to_owned(),
    });
    let with =
        |state: &State, panel: Panel| page_with("", ModLists::with(state.clone()).with_io(panel));
    let named = |name: &'static str, mut f: super::Fixture| {
        f.name = name;
        f
    };
    vec![
        named("mod-lists-import-pick", with(&choose, Panel::Pick)),
        named("mod-lists-import-preview", with(&mine, preview)),
        named("mod-lists-import-duplicate", with(&mine, same_name)),
        named("mod-lists-import-error-syntax", with(&choose, syntax)),
        named("mod-lists-import-error-rules", with(&choose, rules)),
        named("mod-lists-export-form", with(&choose, Panel::Export)),
        named("mod-lists-export-done", with(&choose, exported)),
        page("mod-lists-my-lists", mine.clone()),
        page("mod-lists-choose", choose),
        page("mod-list-plan", to_download),
        page("mod-list-needs-ttw", needs_ttw),
        page("mod-list-waiting-for-file", waiting),
        page("mod-list-installing", installing),
        page("mod-list-done", done),
        page("mod-list-stopped", stopped),
        page("mod-list-questions", asking),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_ui_service::Exec;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    const LIST: &str = r#"{"id":"tiny","name":"Tiny","description":"A made-up list.","requires":[],
        "groups":[{"id":"g","title":"Things"}],
        "mods":[
          {"id":"alpha","name":"Alpha","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":1,"file":2,"file_name":"alpha.7z","size":2000000}},
          {"id":"beta","name":"Beta","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":3,"file_name":"beta.7z"}},
          {"id":"gamma","name":"Gamma","group":"g","enabled":false,"why_off":"Replaced","source":{"type":"manual","url":"https://example.org/gamma","file_name":"gamma.7z"},"note":"Ask the author."}
        ]}"#;
    const PLAN: &str = r#"{"list":"tiny","name":"Tiny","counts":{},"items":[
          {"position":1,"id":"alpha","name":"Alpha","group":"g","state":"missing","acquire":{"how":"nexus","page":"https://www.nexusmods.com/newvegas/mods/1?tab=files&file_id=2"}},
          {"position":2,"id":"beta","name":"Beta","group":"g","state":"missing","acquire":{"how":"nexus","page":"https://www.nexusmods.com/newvegas/mods/3?tab=files"}},
          {"position":3,"id":"gamma","name":"Gamma","group":"g","state":"skipped","acquire":null}]}"#;

    /// Answers the `raul modlist` commands the tab runs with canned documents; the file is found by the watch once,
    /// and what the install prints is set by the test.
    struct Canned {
        found: AtomicBool,
        refuse: AtomicBool,
        kept: AtomicBool,
        install: Mutex<Output>,
        calls: Mutex<Vec<String>>,
    }

    impl Canned {
        fn new(install: Output) -> Canned {
            Canned {
                found: AtomicBool::new(false),
                refuse: AtomicBool::new(false),
                kept: AtomicBool::new(false),
                install: Mutex::new(install),
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    fn ok(stdout: &str) -> Output {
        Output {
            code: Some(0),
            stdout: stdout.to_owned(),
            stderr: String::new(),
        }
    }

    impl Exec for Canned {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.join(" "));
            let found = self.found.load(Ordering::SeqCst);
            Ok(match args.get(1).map(String::as_str) {
                Some("list") if self.kept.load(Ordering::SeqCst) => {
                    ok(r#"{"lists":[{"id":"tiny","name":"Tiny","mods":3}],
                        "own":[{"id":"mine","name":"Mine","mods":3,"path":"/i/lists/mine.toml"}]}"#)
                }
                Some("list") => ok(r#"{"lists":[{"id":"tiny","name":"Tiny","mods":3}]}"#),
                Some("check") if args.iter().any(|a| a.contains("bad")) => ok(
                    r#"{"ok":false,"kind":"syntax","line":3,"message":"expected `=`","problems":[]}"#,
                ),
                Some("check") => ok(&format!(
                    r#"{{"ok":true,"list":{}}}"#,
                    LIST.replace(
                        r#""id":"tiny","name":"Tiny""#,
                        r#""id":"mine","name":"Mine""#
                    )
                )),
                Some("import") => {
                    self.kept.store(true, Ordering::SeqCst);
                    ok(
                        r#"{"ok":true,"id":"mine","name":"Mine","mods":3,"path":"/i/lists/mine.toml","replaced":false}"#,
                    )
                }
                Some("remove") => {
                    self.kept.store(false, Ordering::SeqCst);
                    ok(r#"{"ok":true,"id":"mine","removed":"/i/lists/mine.toml"}"#)
                }
                Some("export") => ok(
                    r#"{"id":"default-list","name":"Default list","mods":14,"by_hand":2,"path":"/out/default-list.toml","toml":null}"#,
                ),
                Some("show") if args.iter().any(|a| a.contains("mine")) => ok(&LIST.replace(
                    r#""id":"tiny","name":"Tiny""#,
                    r#""id":"mine","name":"Mine""#,
                )),
                Some("show") => ok(LIST),
                Some("plan") => ok(PLAN),
                Some("watch") if self.refuse.load(Ordering::SeqCst) => ok(
                    r#"{"found":[],"refused":[{"id":"alpha","file":"alpha.7z","why":"alpha.7z is 5 bytes, the list says 9"}],"imported":0,"wanted":1}"#,
                ),
                Some("watch") => {
                    self.found.store(true, Ordering::SeqCst);
                    ok(
                        r#"{"found":[{"file":"alpha.7z","name":"Alpha"}],"refused":[],"imported":1,"wanted":1}"#,
                    )
                }
                Some("install") if args.iter().any(|a| a == "--dry-run") => {
                    let steps = if found {
                        r#"{"id":"alpha","name":"Alpha","archive":"alpha.7z","result":"would-install"}"#
                    } else {
                        ""
                    };
                    ok(&format!(
                        r#"{{"list":"tiny","profile":"Default","dry_run":true,"present":0,"steps":[{steps}],"missing":[],"elsewhere":[]}}"#
                    ))
                }
                Some("install") => self.install.lock().unwrap().clone(),
                _ => return Err("not a Mod list command".to_owned()),
            })
        }
    }

    fn harness(exec: &Arc<Canned>) -> Harness<'static, App> {
        let mut mods = super::super::mods::Mods::with(raul_ui_model::pages::mods::State::default());
        mods.test.state.tab = raul_ui_model::pages::mods_test::Tab::ModLists;
        let mut fixture = super::super::Fixture::new("mod-lists", mods);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        let app = App::fixture(fixture, Jobs::new(exec.clone()));
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h
    }

    /// Frames until the jobs the tab starts have ended and it has taken their answers.
    fn settle(h: &mut Harness<'static, App>) {
        for _ in 0..4 {
            h.run_steps(4);
            assert!(
                h.state_mut()
                    .wait_for_jobs(std::time::Duration::from_secs(60))
            );
        }
        h.run_steps(4);
    }

    fn open_tiny(h: &mut Harness<'static, App>) {
        h.get_by_label("Tiny").click();
        settle(h);
    }

    fn install_output(stdout: &str, code: Option<i64>) -> Output {
        Output {
            code,
            stdout: stdout.to_owned(),
            stderr: "raul modlist install: stopped".to_owned(),
        }
    }

    #[test]
    fn the_tab_reads_the_lists_and_shows_each_with_its_text_and_count() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let h = harness(&exec);
        assert!(h.query_by_label("Tiny").is_some());
        assert!(h.query_by_label(ML_MINE).is_some());
        assert!(h.query_by_label(ML_NONE_OF_YOUR_OWN).is_some());
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist list") && calls.contains("modlist show tiny"),
            "{calls}"
        );
    }

    #[test]
    fn the_plan_counts_what_the_profile_has_and_a_row_opens_to_its_facts() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(h.query_by_label("All 3").is_some());
        assert!(h.query_by_label("To download 2").is_some());
        assert!(h.query_by_label("Off 1").is_some());
        assert!(
            h.query_by_label(ML_NEXUS_TITLE).is_some(),
            "automatic downloads are planned"
        );
        h.get_by_label("Alpha").click();
        h.run_steps(3);
        assert!(
            h.query_by_label_contains("alpha.7z").is_some(),
            "the open row shows its file"
        );
        // The filter keeps what it says and a search with no match offers a way back.
        h.get_by_label("Present 0").click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_NO_MATCH).is_some());
        h.get_by_label(ML_CLEAR).click();
        h.run_steps(3);
        assert!(h.query_by_label("Beta").is_some());
        // Back returns to the choose view.
        h.get_by_label(ML_BACK).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_BUNDLED).is_some());
    }

    #[test]
    fn opening_a_page_waits_for_the_file_and_the_watch_takes_it_in() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        h.run_steps(2);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist watch tiny") && calls.contains("--once"),
            "{calls}"
        );
        assert!(
            h.query_by_label(ML_IN_DOWNLOADS).is_some(),
            "the file the watch took in is ready to install"
        );
        assert!(h.query_by_label(ML_INSTALL_ONE).is_some());
    }

    #[test]
    fn a_refused_file_says_why_and_offers_the_page_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.refuse.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert!(h.query_by_label(ML_OPEN_AGAIN).is_some());
        assert!(h.query_by_label_contains("It was not used.").is_some());
        assert!(
            h.query_by_label(ML_WATCH_TITLE).is_none(),
            "nothing is waited for any more"
        );
    }

    #[test]
    fn open_next_pages_waits_for_every_page_it_opened_and_stop_watching_ends_it() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.refuse.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_by_label("Open next 2 pages").click();
        h.run_steps(2);
        assert!(h.query_by_label(ML_STOP_WATCHING).is_some());
        h.get_by_label(ML_STOP_WATCHING).click();
        h.run_steps(2);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_none());
    }

    #[test]
    fn install_asks_then_reports_what_went_in_and_what_failed() {
        let exec = Arc::new(Canned::new(install_output(
            r#"{"list":"tiny","profile":"Default","dry_run":false,"present":0,"missing":[],"elsewhere":[],"steps":[
               {"id":"alpha","archive":"alpha.7z","result":"installed"},
               {"id":"beta","archive":"beta.7z","result":"failed","why":"The archive ends too early."}]}"#,
            Some(4),
        )));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        assert!(h.state().dialogs().is_open(), "Install asks first");
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist install tiny") && calls.contains("--no-sort"),
            "{calls}"
        );
        assert!(
            h.query_by_label(ML_DONE_ONE).is_some()
                || h.query_by_label_contains("installed").is_some()
        );
        assert!(
            h.query_all_by_label(ML_FAILED).next().is_some(),
            "the failed mod says so"
        );
        assert!(h.query_by_label_contains("ends too early").is_some());
        // Retry all runs the install again; Done puts the card away.
        h.get_by_label(ML_RETRY_ALL).click();
        settle(&mut h);
        h.get_by_label(ML_DONE).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_DONE).is_none());
    }

    #[test]
    fn a_run_that_did_not_finish_is_stopped_and_can_be_resumed_or_discarded() {
        let exec = Arc::new(Canned::new(install_output("", None)));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        assert!(h.query_by_label(ML_STOPPED_TITLE).is_some());
        h.get_by_label(ML_DISCARD).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_STOPPED_TITLE).is_none());
    }

    #[test]
    fn an_install_that_cannot_be_read_says_why_and_offers_to_try_again() {
        let exec = Arc::new(Canned::new(Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul modlist install: refused: the Instance is in use".to_owned(),
        }));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        assert!(
            h.query_by_label_contains("the Instance is in use")
                .is_some()
        );
        assert!(h.query_by_label(ML_RESUME).is_some());
    }

    #[test]
    fn every_fixture_state_draws_and_the_rows_say_what_they_know() {
        for f in fixtures() {
            let name = f.name;
            let app = App::fixture(f, Jobs::new(Arc::new(Canned::new(ok("{}")))));
            let mut h = Harness::builder()
                .with_size([1280.0, 1600.0])
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    app
                });
            h.run_steps(4);
            match name {
                "mod-lists-choose" => assert!(h.query_by_label(ML_BUNDLED).is_some()),
                "mod-lists-import-pick" => assert!(h.query_by_label(import::MLI_CHECK).is_some()),
                "mod-lists-import-preview" | "mod-lists-import-duplicate" => {
                    assert!(h.query_by_label(import::MLI_KEEP).is_some());
                }
                "mod-lists-import-error-syntax" | "mod-lists-import-error-rules" => {
                    assert!(h.query_by_label(import::MLI_PICK_ANOTHER).is_some());
                }
                "mod-lists-export-form" => assert!(h.query_by_label(import::MLI_EXPORT).is_some()),
                "mod-lists-export-done" => {
                    assert!(h.query_by_label(import::MLI_ADD_TO_MINE).is_some());
                }
                "mod-lists-my-lists" => assert!(h.query_by_label("Example list").is_some()),
                "mod-list-waiting-for-file" => {
                    assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
                    assert!(h.query_by_label(ML_WAITING_FOR_FILE).is_some());
                }
                "mod-list-needs-ttw" => assert!(h.query_by_label(ML_ADD_TTW).is_some()),
                "mod-list-installing" => assert!(h.query_by_label(ML_INSTALLING).is_some()),
                "mod-list-stopped" => assert!(h.query_by_label(ML_STOPPED_TITLE).is_some()),
                "mod-list-questions" => assert!(h.query_all_by_label(ML_ANSWER).next().is_some()),
                _ => assert!(h.query_all_by_label(ML_TILE_PRESENT).next().is_some()),
            }
        }
    }

    #[test]
    fn the_size_words_and_the_fact_lines_come_from_the_list() {
        assert_eq!(mods_words(1), "1 mod");
        assert_eq!(mods_words(332), "332 mods");
        let state = fixture_state(&[], &[]);
        let doc = state.docs[0].clone();
        let rows = model::rows(
            &doc,
            state.plan.as_ref().unwrap(),
            state.preview.as_ref().unwrap(),
            &Overlay::default(),
        );
        let view = RowView {
            waiting: false,
            found: false,
            wrong: None,
            open: true,
            list_len: doc.mods.len(),
            group: "Textures".to_owned(),
            query: String::new(),
        };
        let delta = rows.iter().find(|r| r.item.id == "delta-signs").unwrap();
        let facts = fact_lines(delta, &view);
        assert!(
            facts
                .iter()
                .any(|(l, v)| l == ML_D_WHERE && v.contains("checked by its sha256"))
        );
        assert!(
            facts
                .iter()
                .any(|(l, v)| l == ML_D_FILE && v == "delta-signs-1.1.7z")
        );
        assert!(facts.iter().any(|(l, v)| l == ML_D_SIZE && v == "90 MB"));
        let off = rows.iter().find(|r| r.item.id == "old-lod").unwrap();
        assert!(fact_lines(off, &view).iter().any(|(l, _)| l == ML_D_OFF));
    }

    /// A file dropped on the window, as the integration reports it.
    #[derive(Debug)]
    struct Dropped(std::path::PathBuf);

    impl egui::DroppedFile for Dropped {
        fn path(&self) -> &std::path::Path {
            &self.0
        }

        fn bytes(&self) -> Result<Vec<u8>, String> {
            std::fs::read(&self.0).map_err(|e| e.to_string())
        }
    }

    fn text_input<'a>(h: &'a Harness<'static, App>) -> egui_kittest::Node<'a> {
        h.get_by_role(egui::accesskit::Role::TextInput)
    }

    fn pick_file(h: &mut Harness<'static, App>, path: &str) {
        h.get_by_label(import::MLI_IMPORT_LIST).click();
        h.run_steps(3);
        text_input(h).click();
        text_input(h).type_text(path);
        h.run_steps(2);
        h.get_by_label(import::MLI_CHECK).click();
        settle(h);
    }

    #[test]
    fn a_file_that_is_a_list_is_previewed_and_kept_in_my_lists() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        pick_file(&mut h, "/downloads/mine.toml");
        assert!(
            h.query_by_label("Mine").is_some(),
            "the preview names the list"
        );
        assert!(h.query_by_label(import::MLI_KEEP).is_some());
        h.get_by_label(import::MLI_KEEP).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist check /downloads/mine.toml"),
            "{calls}"
        );
        assert!(
            calls.contains("modlist import /downloads/mine.toml --instance"),
            "{calls}"
        );
        assert!(
            h.query_by_label("Mine").is_some(),
            "the list is a row of My lists"
        );
        assert!(
            h.query_by_label(import::MLI_KEEP).is_none(),
            "the card is gone"
        );
    }

    #[test]
    fn install_now_keeps_the_list_and_opens_its_plan() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        pick_file(&mut h, "/downloads/mine.toml");
        h.get_by_label(import::MLI_INSTALL_NOW).click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_BACK).is_some(),
            "the plan of the new list is open"
        );
        assert!(
            h.query_by_label(import::MLI_REMOVE).is_some(),
            "a list of My lists can be removed"
        );
    }

    #[test]
    fn a_file_that_is_not_a_list_says_why_with_its_line_and_can_be_picked_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        pick_file(&mut h, "/downloads/bad.toml");
        assert!(h.query_by_label("This is not a Mod list file").is_some());
        assert!(h.query_by_label_contains("Line 3").is_some());
        h.get_by_label(import::MLI_PICK_ANOTHER).click();
        h.run_steps(3);
        assert!(h.query_by_label(import::MLI_CHECK).is_some());
        h.get_by_label(import::MLI_CANCEL).click();
        h.run_steps(3);
        assert!(h.query_by_label(import::MLI_CHECK).is_none());
    }

    #[test]
    fn a_list_of_my_lists_is_removed_after_asking() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.kept.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        h.get_by_label("Mine").click();
        settle(&mut h);
        h.get_by_label(import::MLI_REMOVE).click();
        h.run_steps(3);
        assert!(h.state().dialogs().is_open(), "Remove asks first");
        h.get_all_by_label(import::MLI_REMOVE_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(calls.contains("modlist remove mine --instance"), "{calls}");
        assert!(
            h.query_by_label(ML_BUNDLED).is_some(),
            "back on the choose view"
        );
        assert!(h.query_by_label(ML_NONE_OF_YOUR_OWN).is_some());
    }

    #[test]
    fn the_profile_is_exported_with_a_name_a_target_and_a_folder() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        h.get_by_label(import::MLI_EXPORT_PROFILE).click();
        h.run_steps(3);
        assert!(h.query_by_label(import::MLI_EXPORT).is_some());
        // No folder yet: Export waits for one (no dialog can open in a test, so it is typed).
        let folder = h
            .query_all_by_role(egui::accesskit::Role::TextInput)
            .last()
            .unwrap();
        folder.click();
        folder.type_text("/out");
        h.run_steps(2);
        h.get_by_label(import::MLI_WITH_TTW).click();
        h.run_steps(2);
        h.get_by_label(import::MLI_EXPORT).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist export")
                && calls.contains("--target ttw")
                && calls.contains("-o /out/default-list.toml"),
            "{calls}"
        );
        assert!(
            h.query_by_label("default-list.toml").is_some(),
            "the card names the file"
        );
        assert!(h.query_by_label_contains("by hand").is_some());
        h.get_by_label(import::MLI_ADD_TO_MINE).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist import /out/default-list.toml"),
            "{calls}"
        );
    }

    #[test]
    fn a_dropped_file_is_checked_at_once() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        h.input_mut()
            .dropped_files
            .push(Arc::new(Dropped(std::path::PathBuf::from(
                "/downloads/mine.toml",
            ))));
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist check /downloads/mine.toml"),
            "{calls}"
        );
        assert!(h.query_by_label(import::MLI_KEEP).is_some());
    }
}
