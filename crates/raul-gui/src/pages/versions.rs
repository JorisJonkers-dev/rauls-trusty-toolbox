// SPDX-License-Identifier: GPL-3.0-only
//! About and Update (the Versions page): raul's own version, the update check and a block of details to copy
//! (UI-RULES P3, P5, T4).
//!
//! It shows the one version a person sees, the Toolbox's own, as plain text, with the one update action beside it as
//! a real button: Check for updates, or Update once a newer release is known. It runs `raul update check`, which
//! reads the release list and downloads nothing. Every packaged Component comes with raul and changes only when raul
//! does, so no Component version and no per-Component action is shown. Nothing reaches the network before that
//! click.

use super::home::Mark;
use super::settings::{Pending, WAITING, error_block, failure_of, start, waiting};
use super::{Fixture, Page, PageCx, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::versions::{
    Apply, Release, Shipped, State, Step, Update, UpdateStatus, download_command,
    install_update_command, parse_applied, parse_status, parse_update, parse_version,
    rollback_command, status_command, update_command, version_command,
};
use raul_ui_model::pages::{Attention, PageId, View};
use raul_ui_service::Output;
use raul_ui_service::parts::{FakeParts, Parts, PartsReport, Unavailable};
use std::sync::Arc;

crate::texts!(TEXTS {
    STATE_CHECKING = "Checking for updates…";
    STATE_UPDATING = "Updating";
    STATE_NEWER = "Update available";
    STATE_NEWEST = "Up to date";
    STATE_IDLE = "Update check not run";
    SECTION_TOOLBOX = "Toolbox and engine";
    ROLE_ENGINE = "Runs the game";
    ENGINE_LABEL = "Engine";
    ENGINE_UNAVAILABLE = "Not available in this build";
    DEV_BUILD = "Dev build";
    WHATS_NEW = "What's new";
    WITH_UPDATE = "With the update";
    INSTALLED_TAG = "Installed";
    TAG_FEATURE = "Feature";
    TAG_FIX = "Fix";
    SECTION_BUILDS = "Engine builds";
    IN_USE = "In use";
    USE_BUILD = "Use this build…";
    REMOVE_BUILD = "Remove…";
    BUILDS_NOTE = "Older builds stay so you can go back if a new one misbehaves.";
    SECTION_LOOT = "LOOT sorting rules";
    LOOT_ROW = "LOOT's community rules for sorting plugins";
    LOOT_USED = "Used by Sort on Load order";
    LOOT_UPDATED_ONE = "Updated 1 day ago";
    LOOT_UPDATED = "Updated {days} days ago";
    LOOT_NEVER = "Never updated";
    LOOT_MESSAGES = "{n} new messages";
    UPDATE_LOOT = "Update LOOT rules";
    ROLE_TOOLBOX = "This app";
    UPDATE_TO = "Update to {version}";
    UPDATE_ALL = "Update all";
    TRY_AGAIN = "Try again";
    CHECK_AGAIN = "Check again";
    INSTALL = "Install update";
    RESTART = "Restart";
    TOOLBOX_LABEL = "Raul's Toolbox";
    TITLE_READY = "Ready to install";
    TITLE_UPDATED = "Updated to {version}";
    TITLE_WENT_BACK = "Went back";
    TITLE_NOT_HERE = "Updates come from elsewhere";
    TITLE_AVAILABLE = "Update available";
    TITLE_CHECKING = "Checking for updates…";
    AVAILABLE_NOTE = "Raul's Toolbox {version} is ready";
    GO_BACK = "Go back to {version}…";
    UPDATING_TO = "Updating to {version}";
    SUB_DOWNLOADING = "Downloading";
    SUB_INSTALLING = "Installing and checking that it works";
    DOWNLOADED = "Version {version} is downloaded and checked. Installing it replaces the version you run.";
    INSTALLED = "{previous} is kept, so you can go back. Restart to use it.";
    INSTALLED_NOW = "Restart to use it.";
    ROLLING_BACK = "Going back to the version before.";
    WENT_BACK = "Version {version} is back. Restart to use it.";
    NOT_HERE = "{reason}";
    COPY_DETAILS = "Copy details";
    UPDATE_READING = "Reading the version";
    WAITING_NOTE = "This build cannot read it from the window yet.";
});

crate::errors!(ERRORS {
    UPDATE_FAILED = (
        "The update check could not finish",
        "Nothing changed. The line below says why."
    );
    APPLY_FAILED = (
        "The update did not finish",
        "Nothing is half done: the version you run is still in place. The line below says why."
    );
    PARTS_FAILED = (
        "The change did not happen",
        "Nothing changed. The line below says why."
    );
    VERSION_UNREADABLE = (
        "The version could not be read",
        "Nothing changed. The line below says why."
    );
});

/// The About and Update page.
#[derive(Debug, Default)]
pub struct Versions {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    loaded: bool,
    /// Set by Update all: the download is installed as soon as it is checked, without a press in between.
    all: bool,
    /// The parts the page reads besides the Toolbox's own version: the engine, its builds, the LOOT rules and the
    /// release notes. Read when the page opens and after a change.
    parts: Fetch<PartsReport>,
    /// The source of those parts; a build without one says it cannot read them.
    source: PartsSource,
    /// Why the last change to a part did not happen.
    parts_error: Option<String>,
    /// Whether the Toolbox's What's new list is open.
    expanded: bool,
}

/// The parts source of the page, as a shared handle (a page is compared and shown, so it is not a bare trait object).
#[derive(Clone)]
pub struct PartsSource(Arc<dyn Parts>);

impl Default for PartsSource {
    fn default() -> Self {
        Self(Arc::new(Unavailable))
    }
}

impl std::fmt::Debug for PartsSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PartsSource")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Version,
    Update,
    Status,
    Download,
    Install,
    Rollback,
}

impl Versions {
    /// The page in `state`, as a fixture shows it.
    pub fn with(state: State) -> Versions {
        Versions {
            state,
            ..Versions::default()
        }
    }

    /// The page with `source` for its parts, read now: a fixture shows the same picture every time.
    #[must_use]
    pub fn with_parts(mut self, source: Arc<dyn Parts>) -> Versions {
        self.source = PartsSource(source);
        self.read_parts();
        self
    }

    fn read_parts(&mut self) {
        self.parts = match self.source.0.read() {
            Ok(report) => Fetch::Ready(report),
            Err(why) => Fetch::Failed(why),
        };
    }

    fn read_version(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &version_command()) {
            Ok(id) => {
                self.pending.add(Job::Version, id);
                self.state.shipped = Fetch::Loading;
            }
            Err(e) => self.state.shipped = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Check for updates: `raul update check` reads the release list and downloads nothing.
    fn check_updates(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &update_command()) {
            Ok(id) => {
                self.pending.add(Job::Update, id);
                self.state.update = Update::Checking;
            }
            Err(e) => self.state.update = Update::Failed(e.what.to_owned()),
        }
    }

    /// Read what this install can do about updates; local, nothing is fetched.
    fn read_status(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &status_command()) {
            Ok(id) => {
                self.pending.add(Job::Status, id);
                self.state.status = Fetch::Loading;
            }
            Err(e) => self.state.status = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Run one step of applying an update and note it as under way.
    fn run_step(&mut self, cx: &mut PageCx<'_>, step: &Step) {
        let (command, job, under_way) = match step {
            Step::Download(v) => (download_command(v), Job::Download, Apply::Downloading),
            Step::Install => (install_update_command(), Job::Install, Apply::Installing),
            Step::Restart => {
                restart(cx.repaint.as_ref());
                return;
            }
        };
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(job, id);
                self.state.apply = under_way;
            }
            Err(e) => self.state.apply = Apply::Failed(e.what.to_owned()),
        }
    }

    fn go_back(&mut self, cx: &mut PageCx<'_>) {
        match start(cx, &rollback_command()) {
            Ok(id) => {
                self.pending.add(Job::Rollback, id);
                self.state.apply = Apply::RollingBack;
            }
            Err(e) => self.state.apply = Apply::Failed(e.what.to_owned()),
        }
    }

    /// Reads what a finished step answered: its version, or the one line that says why it did not work.
    fn take_step(result: &Result<Output, String>, key: &str) -> Result<String, String> {
        match result {
            Ok(out) if out.code == Some(0) => {
                parse_applied(&out.stdout, key).map_err(|_| APPLY_FAILED.detail.to_owned())
            }
            Ok(out) => Err(failure_of(out)),
            Err(why) => Err(why.clone()),
        }
    }

    /// Reads what the update check answered, or why there is none.
    fn take_update(&mut self, result: &Result<Output, String>) {
        self.state.update = match result {
            Ok(out) => {
                update_answer(out).map_or_else(Update::Failed, |(running, newer)| Update::Checked {
                    raul: running.raul,
                    newer,
                })
            }
            Err(why) => Update::Failed(why.clone()),
        };
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Version => {
                    self.state.shipped = match &result {
                        Ok(out) => parse_version(&out.stdout)
                            .map_or_else(|_| Fetch::Failed(failure_of(out)), Fetch::Ready),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                }
                Job::Update => self.take_update(&result),
                Job::Status => {
                    self.state.status = match &result {
                        Ok(out) if out.code == Some(0) => parse_status(&out.stdout)
                            .map_or_else(|_| Fetch::Failed(failure_of(out)), Fetch::Ready),
                        Ok(out) => Fetch::Failed(failure_of(out)),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                    self.state.settle_from_status();
                }
                Job::Download => {
                    self.state.apply = match Self::take_step(&result, "staged") {
                        Ok(v) => Apply::Ready(v),
                        Err(why) => Apply::Failed(why),
                    };
                    // Update all carries on to the install once the download is checked.
                    if self.all && matches!(self.state.apply, Apply::Ready(_)) {
                        self.run_step(cx, &Step::Install);
                    } else {
                        self.all = false;
                    }
                }
                Job::Install => {
                    self.all = false;
                    self.state.apply = match Self::take_step(&result, "installed") {
                        Ok(v) => Apply::Installed(v),
                        Err(why) => Apply::Failed(why),
                    };
                    self.read_status(cx);
                }
                Job::Rollback => {
                    self.state.apply = match Self::take_step(&result, "back_to") {
                        Ok(v) => Apply::WentBack(v),
                        Err(why) => Apply::Failed(why),
                    };
                    self.read_status(cx);
                }
            }
        }
    }
}

impl Page for Versions {
    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        if *task == Task::CheckForUpdates && self.state.can_check_updates() && !self.state.busy() {
            self.check_updates(cx);
            return true;
        }
        false
    }

    fn view(&self) -> View {
        View::Page(PageId::Versions)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_VERSIONS
    }

    fn state_line(&self) -> String {
        if self.state.busy() {
            return STATE_UPDATING.to_owned();
        }
        match &self.state.update {
            Update::Checking => STATE_CHECKING,
            Update::Checked { newer: Some(_), .. } if self.installed() => STATE_NEWEST,
            Update::Checked { newer: Some(_), .. } => STATE_NEWER,
            Update::Checked { newer: None, .. } => STATE_NEWEST,
            Update::Idle | Update::Failed(_) => STATE_IDLE,
        }
        .to_owned()
    }

    fn state_tone(&self) -> Option<widgets::Tone> {
        if self.state.busy() || self.state.update == Update::Checking {
            return Some(widgets::Tone::Accent);
        }
        match self.state.update {
            Update::Checked { newer: Some(_), .. } if self.installed() => Some(widgets::Tone::Ok),
            Update::Checked { newer: Some(_), .. } => Some(widgets::Tone::Info),
            Update::Checked { newer: None, .. } => Some(widgets::Tone::Ok),
            _ => None,
        }
    }

    fn attention(&self) -> Option<Attention> {
        None
    }

    fn nav_facts(&self) -> super::NavFacts {
        super::NavFacts {
            update_available: !self.installed()
                && matches!(self.state.update, Update::Checked { newer: Some(_), .. }),
            ..super::NavFacts::default()
        }
    }

    /// Check again is always there while nothing runs; the step that follows is the primary button, rightmost.
    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let idle = self.state.can_check_updates() && !self.state.busy();
        let again = ui
            .add_enabled_ui(idle, |ui| {
                widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Refresh), CHECK_AGAIN)
            })
            .inner
            .clicked();
        if again {
            self.check_updates(cx);
        }
        if let Some((label, _)) = self.primary() {
            let clicked =
                widgets::button_icon(ui, ButtonKind::Primary, Some(Icon::Dl), &label).clicked();
            if clicked {
                self.do_primary(cx);
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The version never changes while the window is open: it is read when the page first opens.
        if !self.loaded {
            self.loaded = true;
            if matches!(self.state.shipped, Fetch::Idle) {
                self.read_version(cx);
            }
            if matches!(self.state.status, Fetch::Idle) {
                self.read_status(cx);
            }
        }
        self.take_answers(cx);
        if matches!(self.parts, Fetch::Idle) {
            self.read_parts();
        }
        if self.state.update == Update::Failed(WAITING.what.to_owned()) {
            // The check cannot run from this window yet; it is not tried again on every frame.
            self.state.update = Update::Idle;
        }
        self.status_card(ui, cx);
        self.toolbox_card(ui, cx);
        self.parts_cards(ui, cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Versions {
    /// Whether the newer release is installed already: it needs a restart, and is no longer out.
    fn installed(&self) -> bool {
        matches!(self.state.apply, Apply::Installed(_))
    }

    /// Runs what the primary button does now. Update all starts the whole update: download, then install.
    fn do_primary(&mut self, cx: &mut PageCx<'_>) {
        match self.state.next_step() {
            Some(Step::Download(v)) => {
                self.all = true;
                self.run_step(cx, &Step::Download(v));
            }
            Some(step) => self.run_step(cx, &step),
            None => self.check_updates(cx),
        }
    }

    /// The primary button now: its label and the step it runs. None when no step is due.
    fn primary(&self) -> Option<(String, Step)> {
        let step = self.state.next_step()?;
        let failed = matches!(self.state.apply, Apply::Failed(_));
        let label = match &step {
            Step::Download(_) if failed => TRY_AGAIN,
            Step::Download(_) => UPDATE_ALL,
            Step::Install => INSTALL,
            Step::Restart => RESTART,
        };
        Some((label.to_owned(), step))
    }

    /// The banner at the top: what the update check or the update under way says now (`.banner`).
    fn status_card(&self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if self.apply_card(ui, &t) {
            return;
        }
        if let Some(reason) = self.state.not_updatable() {
            banner(
                ui,
                &t,
                Mark::Info,
                TITLE_NOT_HERE,
                Some(reason),
                false,
                |_| (),
            );
            return;
        }
        match &self.state.update {
            Update::Idle | Update::Checked { newer: None, .. } => {}
            Update::Checking => {
                banner(ui, &t, Mark::Working, TITLE_CHECKING, None, true, |_| ());
            }
            Update::Checked { newer: Some(r), .. } => {
                let note = AVAILABLE_NOTE.replace("{version}", &r.version);
                banner(
                    ui,
                    &t,
                    Mark::Info,
                    TITLE_AVAILABLE,
                    Some(&note),
                    false,
                    |_| (),
                );
            }
            Update::Failed(why) if why == WAITING.what => {
                widgets::card(ui, |ui| note(ui, &t, WAITING_NOTE));
            }
            Update::Failed(why) => {
                widgets::card(ui, |ui| error_block(ui, &t, &UPDATE_FAILED, Some(why)));
            }
        }
    }

    /// The banner for a step that runs or ended: the download, the install, the way back.
    fn apply_card(&self, ui: &mut egui::Ui, t: &Tokens) -> bool {
        let newer = self
            .state
            .newer()
            .map_or(String::new(), |r| r.version.clone());
        let previous = match &self.state.status {
            Fetch::Ready(s) => s.previous.clone(),
            _ => None,
        };
        match self.state.apply.clone() {
            Apply::Idle => return false,
            Apply::Downloading => {
                let title = UPDATING_TO.replace("{version}", &newer);
                banner(
                    ui,
                    t,
                    Mark::Info,
                    &title,
                    Some(SUB_DOWNLOADING),
                    true,
                    |_| (),
                );
            }
            Apply::Installing => {
                let title = UPDATING_TO.replace("{version}", &newer);
                banner(
                    ui,
                    t,
                    Mark::Info,
                    &title,
                    Some(SUB_INSTALLING),
                    true,
                    |_| (),
                );
            }
            Apply::RollingBack => {
                banner(ui, t, Mark::Working, ROLLING_BACK, None, true, |_| ());
            }
            Apply::Ready(v) => {
                let sub = DOWNLOADED.replace("{version}", &v);
                banner(ui, t, Mark::Ok, TITLE_READY, Some(&sub), false, |_| ());
            }
            Apply::Installed(v) => {
                let title = TITLE_UPDATED.replace("{version}", &v);
                let sub = match previous {
                    Some(p) => INSTALLED.replace("{previous}", &p),
                    None => INSTALLED_NOW.to_owned(),
                };
                banner(ui, t, Mark::Ok, &title, Some(&sub), false, |_| ());
            }
            Apply::WentBack(v) => {
                let sub = WENT_BACK.replace("{version}", &v);
                banner(ui, t, Mark::Ok, TITLE_WENT_BACK, Some(&sub), false, |_| ());
            }
            Apply::Failed(why) => {
                widgets::card(ui, |ui| error_block(ui, t, &APPLY_FAILED, Some(&why)));
            }
        }
        true
    }

    /// The page's card: the Toolbox with its version, the update beside it and the way back, the change list when
    /// it is open, and the engine when an update is out or the engine cannot be read. The parts that ship inside the
    /// Toolbox update with it, so none is listed.
    fn toolbox_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let version = self.state.raul().map(str::to_owned);
        let newer = self
            .state
            .newer()
            .filter(|_| !self.installed())
            .map(|r| r.version.clone());
        let previous = self.state.go_back_to().map(str::to_owned);
        let busy = self.state.busy();
        let engine = self.engine_line();
        let notes = match &self.parts {
            Fetch::Ready(r) => r.notes.clone(),
            _ => Vec::new(),
        };
        let open = self.expanded;
        let parts_error = self.parts_error.clone();
        let mut toggle = false;
        let mut update = false;
        let mut back = false;
        let mut engine_update: Option<String> = None;
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_TOOLBOX);
            let row = Row {
                title: TOOLBOX_LABEL,
                sub: Some(ROLE_TOOLBOX),
                selected: false,
            }
            .show(ui, |ui| {
                // Right to left: the version is the rightmost, the update and the way back sit left of it.
                match (&version, &newer) {
                    (Some(v), Some(n)) => {
                        let line = format!("{v} → {n}");
                        ui.label(RichText::new(line).monospace().color(t.muted.color()));
                    }
                    (Some(v), None) => {
                        ui.label(RichText::new(v).monospace().color(t.muted.color()));
                    }
                    (None, Some(n)) => {
                        ui.label(RichText::new(n).monospace().color(t.muted.color()));
                    }
                    (None, None) => {}
                }
                if let Some(n) = &newer
                    && !busy
                {
                    let label = UPDATE_TO.replace("{version}", n);
                    update =
                        widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Dl), &label)
                            .clicked();
                }
                if let Some(p) = &previous {
                    let label = GO_BACK.replace("{version}", p);
                    back = widgets::small_button(ui, ButtonKind::Ghost, &label).clicked();
                }
            });
            if row.clicked() && !notes.is_empty() {
                toggle = true;
            }
            if open && !notes.is_empty() {
                whats_new(ui, &t, &notes);
            }
            if let Some(e) = &engine {
                engine_update = engine_row(ui, &t, e, busy);
                if !e.notes.is_empty() {
                    note_lines(ui, &t, &e.notes);
                }
            }
            if let Some(why) = &parts_error {
                error_block(ui, &t, &PARTS_FAILED, Some(why));
            }
            if version.is_none() {
                match &self.state.shipped {
                    Fetch::Failed(why) if why == WAITING.what => note(ui, &t, WAITING_NOTE),
                    Fetch::Failed(why) => error_block(ui, &t, &VERSION_UNREADABLE, Some(why)),
                    Fetch::Idle | Fetch::Loading => {
                        waiting(ui, &t, UPDATE_READING, &version_command());
                    }
                    Fetch::Ready(_) => {}
                }
            }
        });
        if toggle {
            self.expanded = !self.expanded;
        }
        if update {
            self.do_primary(cx);
        }
        if back {
            self.go_back(cx);
        }
        if let Some(to) = engine_update {
            match self.source.0.update_engine(&to) {
                Ok(()) => self.parts_error = None,
                Err(why) => self.parts_error = Some(why),
            }
            self.read_parts();
        }
    }

    /// The engine row, when it needs a line: an update is out, or the engine cannot be read in this build.
    fn engine_line(&self) -> Option<EngineLine> {
        match &self.parts {
            Fetch::Ready(r) if r.engine.update_to.is_some() => Some(EngineLine {
                version: r.engine.version.clone(),
                update_to: r.engine.update_to.clone(),
                dev_build: r.engine.dev_build,
                unavailable: false,
                notes: r.engine.notes.clone(),
            }),
            Fetch::Failed(_) => Some(EngineLine {
                version: String::new(),
                update_to: None,
                dev_build: false,
                unavailable: true,
                notes: Vec::new(),
            }),
            _ => None,
        }
    }

    /// The engine builds and the LOOT sorting rules, each a card of its own. Either shows the reason it cannot be
    /// read when this build cannot read the parts.
    fn parts_cards(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let report = match self.parts.clone() {
            Fetch::Ready(report) => Some(report),
            _ => None,
        };
        let mut use_build: Option<String> = None;
        let mut remove_build: Option<String> = None;
        let Some(report) = report else {
            // This build cannot read the parts: the LOOT rules say so in its row, and nothing is offered.
            widgets::card(ui, |ui| {
                widgets::section_header(ui, SECTION_LOOT);
                Row {
                    title: LOOT_ROW,
                    sub: Some(ENGINE_UNAVAILABLE),
                    selected: false,
                }
                .show(ui, |_| {});
            });
            return;
        };
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_BUILDS);
            for build in &report.builds {
                Row {
                    title: &format!("{ENGINE_LABEL} {build}"),
                    sub: None,
                    selected: false,
                }
                .show(ui, |ui| {
                    if *build == report.engine.version {
                        widgets::status_text(ui, Tone::Ok, IN_USE);
                        return;
                    }
                    if widgets::small_button(ui, ButtonKind::Ghost, REMOVE_BUILD).clicked() {
                        remove_build = Some(build.clone());
                    }
                    if widgets::small_button(ui, ButtonKind::Ghost, USE_BUILD).clicked() {
                        use_build = Some(build.clone());
                    }
                });
            }
            note(ui, &t, BUILDS_NOTE);
        });
        let mut update_loot = false;
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_LOOT);
            let updated = match report.loot.updated_days_ago {
                None => LOOT_NEVER.to_owned(),
                Some(1) => LOOT_UPDATED_ONE.to_owned(),
                Some(days) => LOOT_UPDATED.replace("{days}", &days.to_string()),
            };
            let sub = if report.loot.new_messages > 0 {
                LOOT_MESSAGES.replace("{n}", &report.loot.new_messages.to_string())
            } else {
                format!("{updated} · {LOOT_USED}")
            };
            Row {
                title: LOOT_ROW,
                sub: Some(&sub),
                selected: false,
            }
            .show(ui, |ui| {
                update_loot = widgets::small_button_icon(
                    ui,
                    ButtonKind::Ghost,
                    Some(Icon::Refresh),
                    UPDATE_LOOT,
                )
                .clicked();
            });
        });
        if let Some(version) = remove_build {
            self.apply_part(|p| p.remove_build(&version));
        }
        if let Some(version) = use_build {
            self.apply_part(|p| p.use_build(&version));
        }
        if update_loot {
            self.apply_part(|p| p.update_loot());
        }
    }

    /// Runs one change to a part, then reads the parts again.
    fn apply_part(&mut self, change: impl FnOnce(&dyn Parts) -> Result<(), String>) {
        match change(self.source.0.as_ref()) {
            Ok(()) => self.parts_error = None,
            Err(why) => self.parts_error = Some(why),
        }
        self.read_parts();
    }
}

/// The engine row: its version and the update out for it, with the press that installs it.
fn engine_row(ui: &mut egui::Ui, t: &Tokens, e: &EngineLine, busy: bool) -> Option<String> {
    let mut engine_update = None;
    Row {
        title: ENGINE_LABEL,
        sub: Some(ROLE_ENGINE),
        selected: false,
    }
    .show(ui, |ui| {
        if e.unavailable {
            ui.label(RichText::new(ENGINE_UNAVAILABLE).color(t.muted.color()));
            return;
        }
        let up = e.update_to.clone().unwrap_or_default();
        let line = format!("{} → {up}", e.version);
        ui.label(RichText::new(line).monospace().color(t.muted.color()));
        if !busy && !up.is_empty() {
            let label = UPDATE_TO.replace("{version}", &up);
            let pressed =
                widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Dl), &label).clicked();
            if pressed {
                engine_update = Some(up.clone());
            }
        }
        if e.dev_build {
            widgets::tag(ui, Tone::Warn, DEV_BUILD);
        }
    });
    engine_update
}

/// The engine row's data.
struct EngineLine {
    version: String,
    update_to: Option<String>,
    dev_build: bool,
    unavailable: bool,
    notes: Vec<raul_ui_service::parts::NoteLine>,
}

/// The Toolbox's change list: each release with its version, date and chip, then its lines as features and fixes.
fn whats_new(ui: &mut egui::Ui, t: &Tokens, notes: &[raul_ui_service::parts::ReleaseNote]) {
    ui.add_space(4.0);
    ui.label(RichText::new(WHATS_NEW).color(t.muted.color()));
    for n in notes {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&n.version)
                    .monospace()
                    .strong()
                    .color(t.text.color()),
            );
            ui.label(RichText::new(&n.date).color(t.muted.color()));
            if n.with_update {
                widgets::tag(ui, Tone::Info, WITH_UPDATE);
            } else if n.installed {
                widgets::tag(ui, Tone::Ok, INSTALLED_TAG);
            }
        });
        note_lines(ui, t, &n.lines);
    }
}

/// The lines of a change list, each with its tag: a feature in accent, a fix in neutral.
fn note_lines(ui: &mut egui::Ui, t: &Tokens, lines: &[raul_ui_service::parts::NoteLine]) {
    for line in lines {
        ui.horizontal(|ui| {
            if line.feature {
                widgets::tag(ui, Tone::Accent, TAG_FEATURE);
            } else {
                widgets::tag(ui, Tone::Neutral, TAG_FIX);
            }
            ui.label(RichText::new(&line.text).color(t.text.color()));
        });
    }
}

/// A status card (`.banner`): a round mark, a semibold title with a muted line under it, an optional progress bar
/// and content at the right end.
fn banner(
    ui: &mut egui::Ui,
    t: &Tokens,
    mark: Mark,
    title: &str,
    sub: Option<&str>,
    running: bool,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    widgets::card(ui, |ui| {
        let mut full = ui.available_rect_before_wrap();
        full.max.y = full.min.y + 40.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            super::home::icon(ui, t, mark);
            ui.vertical(|ui| {
                if running {
                    ui.set_width(ui.available_width());
                }
                ui.add(
                    egui::Label::new(RichText::new(title).strong().color(t.text.color())).wrap(),
                );
                if let Some(sub) = sub {
                    note(ui, t, sub);
                }
                if running {
                    ui.add_space(6.0);
                    widgets::progress(ui, None);
                }
            });
        });
        let mut right = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(full)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        trailing(&mut right);
    });
}

/// Start raul again and close this window: the new version runs in a fresh process. When it cannot be started the
/// window stays, so nothing is lost.
fn restart(repaint: Option<&egui::Context>) {
    let program = std::env::var_os("APPIMAGE")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok());
    let (Some(program), Ok(cwd)) = (program, std::env::current_dir()) else {
        return;
    };
    let env: std::collections::BTreeMap<String, String> = std::env::vars().collect();
    let started =
        raul_runner::start_program(&program.to_string_lossy(), &[], &env, &cwd, false, None);
    if started.is_ok()
        && let Some(ctx) = repaint
    {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

/// A line of secondary text that wraps inside the page instead of reaching past its right edge (UI-RULES A5, A6).
fn note(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(t.muted.color())).wrap());
}

/// What a finished `raul update check` answered, or why there is none: the command failed, or its answer is not the
/// document. The release list is the network's, so its answer may be anything.
fn update_answer(out: &Output) -> Result<(Shipped, Option<Release>), String> {
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse_update(&out.stdout).map_err(|_| UPDATE_FAILED.detail.to_owned())
}

/// The states the tests run.
pub fn fixtures() -> Vec<Fixture> {
    let shipped = Shipped {
        raul: "0.2.0".into(),
    };
    let newer = Release {
        version: "0.3.0".into(),
        url: "https://example.invalid/rauls-trusty-toolbox/releases/tag/v0.3.0".into(),
    };
    let demo: Arc<dyn Parts> = Arc::new(FakeParts::demo());
    let checked = |newer: Option<Release>| {
        Versions::with(State {
            shipped: Fetch::Ready(shipped.clone()),
            update: Update::Checked {
                raul: "0.2.0".into(),
                newer,
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: true,
                ..UpdateStatus::default()
            }),
            ..State::default()
        })
        .with_parts(demo.clone())
    };
    vec![
        Fixture::new(
            "checking",
            Versions::with(State {
                shipped: Fetch::Loading,
                ..State::default()
            }),
        ),
        Fixture::new(
            "active",
            Versions::with(State {
                shipped: Fetch::Ready(shipped.clone()),
                ..State::default()
            }),
        ),
        Fixture::new(
            "waiting",
            Versions::with(State {
                shipped: Fetch::Failed(WAITING.what.to_owned()),
                ..State::default()
            }),
        ),
        Fixture::new(
            "error",
            Versions::with(State {
                shipped: Fetch::Failed("raul version: the version could not be read".into()),
                ..State::default()
            }),
        ),
        Fixture::new("update-checking", {
            let mut page = checked(None);
            page.state.update = Update::Checking;
            page
        }),
        Fixture::new("update-available", checked(Some(newer))),
        Fixture::new("up-to-date", checked(None)),
        Fixture::new(
            "update-failed",
            Versions::with(State {
                shipped: Fetch::Ready(shipped.clone()),
                update: Update::Failed(
                    "raul update check: the release list could not be read".into(),
                ),
                ..State::default()
            }),
        ),
    ]
    .into_iter()
    .chain(step_fixtures(&shipped))
    .collect()
}

/// The states of the update steps the tests run.
fn step_fixtures(shipped: &Shipped) -> Vec<Fixture> {
    let steps = |apply: Apply, previous: Option<&str>| {
        Versions::with(State {
            shipped: Fetch::Ready(shipped.clone()),
            update: Update::Checked {
                raul: "0.2.0".into(),
                newer: Some(Release {
                    version: "0.3.0".into(),
                    url: "https://example.invalid/rauls-trusty-toolbox/releases/tag/v0.3.0".into(),
                }),
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: true,
                reason: None,
                staged: None,
                previous: previous.map(str::to_owned),
            }),
            apply,
        })
        .with_parts(Arc::new(FakeParts::demo()))
    };
    vec![
        Fixture::new(
            "update-downloaded",
            steps(Apply::Ready("0.3.0".into()), None),
        ),
        Fixture::new("update-installing", steps(Apply::Installing, None)),
        Fixture::new(
            "update-installed",
            steps(Apply::Installed("0.3.0".into()), Some("0.2.0")),
        ),
        Fixture::new(
            "update-apply-failed",
            steps(Apply::Failed("The new version did not start.".into()), None),
        ),
        Fixture::new("update-previous-kept", {
            let mut page = steps(Apply::Idle, Some("0.1.0"));
            page.state.update = Update::Checked {
                raul: "0.2.0".into(),
                newer: None,
            };
            page
        }),
        Fixture::new(
            "update-not-here",
            Versions::with(State {
                shipped: Fetch::Ready(shipped.clone()),
                update: Update::Checked {
                    raul: "0.2.0".into(),
                    newer: Some(Release {
                        version: "0.3.0".into(),
                        url: "https://example.invalid/rauls-trusty-toolbox/releases/tag/v0.3.0"
                            .into(),
                    }),
                },
                status: Fetch::Ready(UpdateStatus {
                    updatable: false,
                    reason: Some("This copy was installed with Nix, so Nix updates it.".into()),
                    ..UpdateStatus::default()
                }),
                ..State::default()
            }),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_testkit::{covers, ids};
    use raul_ui_service::Exec;
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct Recording {
        calls: Mutex<Vec<Vec<String>>>,
        /// `update check` fails as it does on a machine without the network.
        fail_update: bool,
    }

    impl Recording {
        /// A recorder whose `update check` fails.
        fn failing() -> Recording {
            Recording {
                fail_update: true,
                ..Recording::default()
            }
        }

        /// How many times `command` ran.
        fn count(&self, command: &str) -> usize {
            self.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.join(" ").starts_with(command))
                .count()
        }
    }

    impl Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if self.fail_update && args.get(..2) == Some(&["update".to_owned(), "check".to_owned()])
            {
                return Ok(Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "raul update check: the release list could not be read".to_owned(),
                });
            }
            let stdout = match args.first().map(String::as_str) {
                Some("version") => r#"{"raul":"0.2.0"}"#.to_owned(),
                Some("update") if args.get(1).map(String::as_str) == Some("status") => {
                    r#"{"current":"0.2.0","status":{"updatable":true,"reason":null,"staged":null,"previous":null}}"#
                        .to_owned()
                }
                Some("update") if args.get(1).map(String::as_str) == Some("download") => {
                    r#"{"ok":true,"staged":{"from":"0.2.0","to":"0.3.0","files":["raul"]}}"#.to_owned()
                }
                Some("update") if args.get(1).map(String::as_str) == Some("install") => {
                    r#"{"ok":true,"installed":{"from":"0.2.0","to":"0.3.0","files":["raul"]}}"#.to_owned()
                }
                Some("update") if args.get(1).map(String::as_str) == Some("rollback") => {
                    r#"{"ok":true,"back_to":"0.2.0"}"#.to_owned()
                }
                Some("update") => {
                    r#"{"current":"0.2.0","newer":{"version":"0.3.0","url":"https://example.invalid/r"}}"#
                        .to_owned()
                }
                _ => String::new(),
            };
            Ok(Output {
                code: Some(0),
                stdout,
                stderr: String::new(),
            })
        }
    }

    /// The page in fixture `name`, with every command answered and recorded.
    fn harness(name: &str, exec: Arc<Recording>) -> Harness<'static, App> {
        let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(exec).scripted(&[
                "update-check",
                "update-status",
                "update-download",
                "update-install",
                "update-rollback",
            ]),
        );
        Harness::builder()
            .with_size([1280.0, 1100.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    /// Runs frames until `command` was started, and answers with what it was started with. The last call of it
    /// counts, since a fixture may already have run it.
    fn wait_for_call(
        h: &mut Harness<'static, App>,
        exec: &Recording,
        command: &str,
    ) -> Vec<String> {
        for _ in 0..200 {
            h.run_steps(2);
            let found = exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .rfind(|c| c.join(" ").starts_with(command))
                .cloned();
            if let Some(call) = found {
                return call;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("`raul {command}` never ran");
    }

    #[test]
    fn the_toolbox_row_pairs_the_newer_and_the_installed_version() {
        let mut h = harness("update-available", Arc::new(Recording::default()));
        h.run_steps(3);
        assert!(h.query_by_label("0.2.0 → 0.3.0").is_some());
    }

    #[test]
    fn the_update_button_sits_beside_the_version_and_checks_for_updates() {
        covers(&[ids::gui::pages::UPDATE_BUTTON]);
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run();
        h.run_steps(2);
        assert_eq!(
            exec.count("update check"),
            0,
            "nothing checks before a click"
        );
        assert!(
            h.query_all_by_label(super::TOOLBOX_LABEL).next().is_some(),
            "the version is plain text beside its label"
        );
        assert!(
            h.query_by_label("0.2.0").is_some(),
            "the Toolbox's own version is shown"
        );
        let button = h.get_by_label(CHECK_AGAIN);
        assert_eq!(
            button.accesskit_node().role(),
            eframe::egui::accesskit::Role::Button,
            "the check is a real button in the footer"
        );
        button.click();
        let call = wait_for_call(&mut h, &exec, "update check");
        assert_eq!(call, ["update", "check", "--json"], "the button checks");
        wait_for_label(&mut h, UPDATE_ALL);
        assert!(
            h.query_by_label(UPDATE_ALL).is_some(),
            "a newer release turns the primary action into Update all"
        );
        assert!(
            h.query_all_by_label_contains("0.3.0").next().is_some(),
            "the release that is out is named"
        );
    }

    #[test]
    fn update_all_downloads_installs_and_then_asks_for_a_restart_on_one_press() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-available", exec.clone());
        h.run_steps(4);
        wait_for_label(&mut h, UPDATE_ALL);
        assert_eq!(
            exec.count("update download"),
            0,
            "nothing downloads before a press"
        );
        h.get_by_label(UPDATE_ALL).click();
        let call = wait_for_call(&mut h, &exec, "update download");
        assert_eq!(call, ["update", "download", "--tag", "v0.3.0", "--json"]);
        wait_for_call(&mut h, &exec, "update install");
        wait_for_label(&mut h, RESTART);
        assert!(
            h.query_by_label(RESTART).is_some(),
            "after the install the next step is Restart"
        );
        assert!(
            h.query_by_label_contains("Updated to 0.3.0").is_some(),
            "the page says what happened"
        );
    }

    #[test]
    fn going_back_is_offered_while_a_previous_version_is_kept_and_runs_on_a_press() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-previous-kept", exec.clone());
        h.run_steps(4);
        let label = GO_BACK.replace("{version}", "0.1.0");
        assert!(h.query_by_label(&label).is_some(), "the way back is named");
        assert_eq!(exec.count("update rollback"), 0);
        h.get_by_label(&label).click();
        let call = wait_for_call(&mut h, &exec, "update rollback");
        assert_eq!(call, ["update", "rollback", "--json"]);
        wait_for_label(&mut h, RESTART);
    }

    #[test]
    fn an_install_that_cannot_update_itself_says_why_and_offers_no_download() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-not-here", exec.clone());
        h.run_steps(4);
        assert!(h.query_by_label_contains("Nix updates it").is_some());
        for label in [UPDATE_ALL, INSTALL, RESTART] {
            assert!(h.query_by_label(label).is_none(), "{label}");
        }
        assert_eq!(exec.count("update download"), 0);
    }

    #[test]
    fn no_component_version_is_shown_on_the_page() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("update-available", exec);
        h.run_steps(4);
        // The parts ship inside the Toolbox and update with it: none is listed.
        for tool in ["nvmod-rs", "lodwright-rs", "ttwright-rs", "loot-rs 0"] {
            assert!(
                h.query_by_label_contains(tool).is_none(),
                "{tool} is a Component version and is not shown"
            );
        }
        assert!(
            h.query_by_label_contains(&["known", "-good"].concat())
                .is_none(),
            "the release check's set is a build-time idea"
        );
    }

    /// Runs frames until `label` is on screen: a command's answer lands some frames after it was started.
    fn wait_for_label(h: &mut Harness<'static, App>, label: &str) {
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label(label).is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }

    #[test]
    fn a_check_that_answers_says_nothing_went_wrong() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run_steps(4);
        h.get_by_label(CHECK_AGAIN).click();
        let _ = wait_for_call(&mut h, &exec, "update check");
        wait_for_label(&mut h, UPDATE_ALL);
        assert!(
            h.query_by_label(UPDATE_FAILED.what).is_none(),
            "the check answered, so there is no failure to show"
        );
        assert!(
            h.query_by_label(UPDATE_ALL).is_some(),
            "the primary action becomes Update all once the release is known"
        );
    }

    #[test]
    fn a_failed_check_is_shown_where_it_happened() {
        let failing = Arc::new(Recording::failing());
        let mut h = harness("update-failed", failing.clone());
        h.run_steps(4);
        assert_eq!(
            failing.count("update check"),
            0,
            "nothing checks before a click"
        );
        assert!(
            h.query_by_label(UPDATE_FAILED.what).is_some(),
            "a failed check is shown where it happened"
        );
    }

    #[test]
    fn the_button_offers_the_check_again_after_a_failed_one() {
        let failing = Arc::new(Recording::failing());
        let mut h = harness("active", failing.clone());
        h.run_steps(4);
        h.get_by_label(CHECK_AGAIN).click();
        let _ = wait_for_call(&mut h, &failing, "update");
        wait_for_label(&mut h, UPDATE_FAILED.what);
        assert!(
            h.query_by_label(UPDATE_FAILED.what).is_some(),
            "the check failed where it was clicked"
        );
        assert!(
            h.query_by_label(CHECK_AGAIN).is_some(),
            "the button offers the check again"
        );
    }

    #[test]
    fn the_update_action_is_a_real_button_that_starts_the_check() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run_steps(4);
        assert_eq!(
            exec.count("update check"),
            0,
            "nothing checks before a click"
        );
        let button = h.get_by_label(CHECK_AGAIN);
        assert_eq!(
            button.accesskit_node().role(),
            eframe::egui::accesskit::Role::Button,
            "the check is a real button in the footer"
        );
        button.click();
        let call = wait_for_call(&mut h, &exec, "update check");
        assert_eq!(call, ["update", "check", "--json"], "the button checks");
    }

    #[test]
    fn nothing_on_the_page_installs_or_changes_a_component() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run_steps(4);
        h.get_by_label(CHECK_AGAIN).click();
        wait_for_label(&mut h, UPDATE_ALL);
        // Press every action the page offers, then see what ran.
        h.get_by_label(UPDATE_ALL).click();
        h.run_steps(8);
        let calls = exec.calls.lock().unwrap();
        assert!(
            calls.iter().all(|c| c[0] == "version" || c[0] == "update"),
            "the page runs only the version read and the update steps, not {calls:?}"
        );
    }

    #[test]
    fn there_is_no_details_block_and_one_update_button() {
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec);
        h.run_steps(4);
        assert!(h.query_by_label(COPY_DETAILS).is_none());
        assert!(h.query_by_label_contains("Toolbox version:").is_none());
        h.get_by_label(CHECK_AGAIN).click();
        wait_for_label(&mut h, UPDATE_ALL);
        assert_eq!(h.query_all_by_label(UPDATE_ALL).count(), 1);
    }

    #[test]
    fn once_the_update_is_installed_it_is_no_longer_out() {
        let mut page = Versions::with(State {
            update: Update::Checked {
                raul: "0.2.0".into(),
                newer: Some(Release {
                    version: "0.3.0".into(),
                    url: "u".into(),
                }),
            },
            ..State::default()
        });
        assert_eq!(page.state_line(), STATE_NEWER);
        assert!(page.nav_facts().update_available);
        page.state.apply = Apply::Installed("0.3.0".into());
        assert_eq!(page.state_line(), STATE_NEWEST);
        assert!(!page.nav_facts().update_available);
    }

    /// The page alone in a window, with `page` as its only view.
    fn page_harness(page: Versions) -> Harness<'static, App> {
        let app = App::fixture(
            Fixture::new("parts", page),
            Jobs::new(Arc::new(Recording::default())).scripted(&["update-status"]),
        );
        Harness::builder()
            .with_size([1280.0, 1100.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    /// The page after a check found 0.3.0, with `parts` as its source.
    fn checked_page(parts: Arc<dyn Parts>) -> Versions {
        Versions::with(State {
            shipped: Fetch::Ready(Shipped {
                raul: "0.2.0".into(),
            }),
            update: Update::Checked {
                raul: "0.2.0".into(),
                newer: Some(Release {
                    version: "0.3.0".into(),
                    url: "u".into(),
                }),
            },
            status: Fetch::Ready(UpdateStatus {
                updatable: true,
                ..UpdateStatus::default()
            }),
            ..State::default()
        })
        .with_parts(parts)
    }

    #[test]
    fn the_engine_update_goes_to_the_source_when_pressed() {
        let fake = Arc::new(FakeParts::demo());
        let mut h = page_harness(checked_page(fake.clone()));
        h.run_steps(4);
        assert!(
            h.query_by_label("0.24.0 → 0.25.0").is_some(),
            "the engine's update is named"
        );
        h.get_by_label("Update to 0.25.0").click();
        h.run_steps(4);
        assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
    }

    #[test]
    fn an_engine_or_loot_that_cannot_be_read_says_so_in_this_build() {
        let mut h = page_harness(checked_page(Arc::new(Unavailable)));
        h.run_steps(4);
        assert!(
            h.query_by_label(ENGINE_UNAVAILABLE).is_some(),
            "the engine row says it"
        );
        assert!(
            h.query_by_label(SECTION_LOOT).is_some(),
            "the LOOT card is still there"
        );
        assert!(
            h.query_by_label(UPDATE_LOOT).is_none(),
            "nothing is offered"
        );
    }

    #[test]
    fn the_builds_and_the_loot_rules_call_the_source() {
        let fake = Arc::new(FakeParts::demo());
        let mut h = page_harness(checked_page(fake.clone()));
        h.run_steps(4);
        h.get_by_label(USE_BUILD).click();
        h.run_steps(4);
        h.get_by_label(UPDATE_LOOT).click();
        h.run_steps(4);
        assert_eq!(fake.calls(), ["use-build 0.23.0", "update-loot"]);
    }

    #[test]
    fn the_change_list_opens_on_a_press_of_the_toolbox_row() {
        let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
        h.run_steps(4);
        assert!(h.query_by_label(WHATS_NEW).is_none(), "closed at first");
        h.get_all_by_label(TOOLBOX_LABEL).last().unwrap().click();
        h.run_steps(4);
        assert!(h.query_by_label(WHATS_NEW).is_some(), "the list opens");
        assert!(
            h.query_by_label_contains("Install a mod from an archive")
                .is_some()
        );
    }
}
