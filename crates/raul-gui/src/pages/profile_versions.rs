// SPDX-License-Identifier: GPL-3.0-only
//! Versions of the Profile: the saved points of the active Profile, newest first, the one it is on, its stability,
//! and what has changed since (ADR-0025). A version is made only when the person saves it; a change only marks the
//! Profile as changed, and the floating bar over the page offers to save it.
//!
//! The page reads `raul versions list` and makes each change with its own `raul versions` command, as a job.
//! Restore, Use and Delete ask first, in a dialog that says what goes.
//!
//! The page is drawn from the `ui` components in the frame's slots (`VersionsPage.vue`): this file holds what the page
//! knows and does, `view.rs` what it shows as plain data, `slots.rs` how the components draw it.

mod slots;
mod view;

use super::home::{BANNER_HIDDEN_TOAST, revert_to_stable, run_stability_test};
use super::parts::rec_snack;
use super::settings::{Pending, Visits, failure_of, start, without_command_hints};
use super::{Fixture, Page, PageCx, Untested};
use crate::catalogue::ErrorText;
use crate::changes::Unsaved;
use crate::pages::parts::confirm::Answer;
use crate::ui::types::ListState;
use eframe::egui;
use raul_ui_model::changes::Snapshot as Contents;
use raul_ui_model::pages::profile_versions::{
    ContentsDoc, Listed, delete_command, header_line, list_command, parse_list, revert_command,
};
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::Output;
use view::{Act, BarView, Body, Kind, ProblemView, Snapshot};

crate::texts!(TEXTS {
    PAGE_TITLE = "Versions";
    NO_INSTANCE = "No Instance is set up yet, so there are no versions to show.";
    LOADING = "Reading the versions";
    GROUP = "Versions";
    COL_VERSION = "Version";
    COL_STATUS = "Status";
    COL_SIZE = "Size";
    SEARCH = "Search versions";
    STATUS_LABEL = "Status";
    STATUS_ALL = "Any status";
    EMPTY_NONE = "No version is saved yet.";
    EMPTY_MATCH = "No version matches.";
    CURRENT = "Current";
    REVERT_LABEL = "Restore";
    USE_LABEL = "Use this version";
    COMPARE = "Compare";
    DELETE_VERSION = "Delete version…";
    MORE_ROW = "More: {name}";
    REVERT_TITLE = "Restore {name}?";
    REVERT_OK = "Restore";
    USE_TITLE = "Go to {name}?";
    USE_OK = "Use this version";
    DELETE_TITLE = "Delete “{name}”?";
    DELETE_OK = "Delete version";
    DELETE_ROWS = "What deleting the version removes";
    THIS_VERSION = "This version";
    DELETED = "Deleted";
    STABLE = "Stable";
    NOT_TESTED = "Not tested";
    TESTED_CHIP = "Tested stable";
    NOT_TESTED_CHIP = "Not tested yet";
    CREATE_VERSION = "Create version…";
    CREATE_VERSION_HOVER = "Saves the profile as it is now as a new version, under a name.";
});

crate::errors!(ERRORS {
    LIST_FAILED = (
        "The versions could not be read",
        "The Profile is unchanged. Check that the Instance folder is readable."
    );
    CHANGE_FAILED = (
        "The change did not go through",
        "The Profile and its versions are unchanged."
    );
});

/// The change a job makes, so its answer is read the right way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    List,
    Change,
}

/// Where the page is: nothing read yet, the versions, or why they could not be read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum Load {
    /// Not read yet.
    #[default]
    Waiting,
    /// No Instance is set up.
    NoInstance,
    /// The Profile and its versions.
    Read(Box<Listed>),
    /// The list could not be read, with the reason.
    Failed(String),
}

/// The question the page has open: what it asks about which version.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Ask {
    kind: Kind,
    id: String,
}

/// The Versions page of the active Profile.
pub struct ProfileVersions {
    load: Load,
    pending: Pending<Job>,
    /// The search, the status filter and the sort of the list.
    list: ListState,
    /// The page of the list that shows (from 0), and how many rows a page holds.
    page: usize,
    size: usize,
    /// The open question.
    ask: Option<Ask>,
    /// What the last change said, or why it failed.
    problem: Option<(ErrorText, String)>,
    /// Whether the first read has been asked for.
    asked: bool,
    /// Notices the page being shown again after another one, so it reads the Profile again: a version made, a test
    /// passed or a change saved elsewhere leaves the rows and their "Not tested" tags behind.
    visits: Visits,
    /// The Instance and the Profile the list was read for; another one is read again, so a Profile switch never shows
    /// the versions of the one before it.
    read_for: Option<(Option<String>, String)>,
    /// The change events the page follows (ADR-0032): a version saved, deleted or made current by the changes bar,
    /// another page or a job is read in as soon as it ends.
    live: crate::live::Live,
    /// The ids of the versions of the last list read, with its Profile: a version not among them is one just saved.
    known: Option<(String, Vec<String>)>,
    /// What this frame draws, built once a frame.
    frame: Option<Snapshot>,
}

impl Default for ProfileVersions {
    fn default() -> Self {
        ProfileVersions {
            load: Load::default(),
            pending: Pending::default(),
            list: view::fresh_list(),
            page: 0,
            size: view::DEFAULT_SIZE,
            ask: None,
            problem: None,
            asked: false,
            visits: Visits::default(),
            read_for: None,
            live: crate::live::Live::default(),
            known: None,
            frame: None,
        }
    }
}

impl ProfileVersions {
    /// The page holding `listed` (a fixture or a test).
    pub fn with(listed: Listed) -> ProfileVersions {
        ProfileVersions {
            load: Load::Read(Box::new(listed)),
            asked: true,
            ..ProfileVersions::default()
        }
    }

    /// The page in the state `load` (a fixture).
    fn in_state(load: Load) -> ProfileVersions {
        ProfileVersions {
            load,
            asked: true,
            ..ProfileVersions::default()
        }
    }

    /// The Profile the page reads, from the shell: its Instance and its active Profile.
    fn read(&mut self, cx: &mut PageCx<'_>) {
        self.asked = true;
        self.live.catch_up(cx.jobs.bus());
        self.read_for = Some((cx.shell.instance.clone(), cx.shell.active_profile.clone()));
        let Some(instance) = cx.shell.instance.clone() else {
            self.load = Load::NoInstance;
            return;
        };
        self.load = Load::Waiting;
        self.run(cx, Job::List, &list_command(&instance));
    }

    /// Whether the list the page holds was read for another Instance or another Profile than the ones the shell shows.
    fn out_of_date(&self, cx: &PageCx<'_>) -> bool {
        self.read_for.as_ref().is_some_and(|(instance, profile)| {
            *instance != cx.shell.instance || *profile != cx.shell.active_profile
        })
    }

    fn run(
        &mut self,
        cx: &mut PageCx<'_>,
        job: Job,
        command: &raul_ui_model::pages::settings::Command,
    ) {
        match start(cx, command) {
            Ok(id) => self.pending.add(job, id),
            Err(e) => {
                self.problem = Some((e, command.shown()));
            }
        }
    }

    /// Takes the answers of the jobs that ended since the last frame.
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match (job, result) {
                (Job::List, Ok(out)) => match parse_list(&out.stdout) {
                    Ok(listed) => {
                        set_bar(cx, &listed);
                        // A version that was not there before was just saved: the list goes to the first page, where
                        // the newest one is.
                        if let Some((profile, ids)) = &self.known
                            && *profile == listed.profile
                            && listed.versions.iter().any(|v| !ids.contains(&v.id))
                        {
                            self.page = 0;
                        }
                        self.known = Some((
                            listed.profile.clone(),
                            listed.versions.iter().map(|v| v.id.clone()).collect(),
                        ));
                        self.load = Load::Read(Box::new(listed));
                    }
                    Err(why) => self.load = Load::Failed(why),
                },
                (Job::List, Err(why)) => self.load = Load::Failed(why),
                (Job::Change, Ok(out)) => self.changed(cx, &out),
                (Job::Change, Err(why)) => {
                    self.problem = Some((CHANGE_FAILED, why));
                    self.read(cx);
                }
            }
        }
    }

    /// A change that ran: its summary, then the page reads the Profile again.
    fn changed(&mut self, cx: &mut PageCx<'_>, out: &Output) {
        let doc: serde_json::Value = serde_json::from_str(out.stdout.trim()).unwrap_or_default();
        if doc["ok"].as_bool() == Some(true) {
            self.problem = None;
            if let Some(said) = doc["summary"].as_str() {
                cx.shell.toast(said.to_owned());
            }
        } else {
            let said = doc["summary"]
                .as_str()
                .map_or_else(|| failure_of(out), str::to_owned);
            self.problem = Some((CHANGE_FAILED, said));
        }
        self.read(cx);
    }

    /// The version `id` of the list read.
    fn version(
        &self,
        id: &str,
    ) -> Option<(&Listed, &raul_ui_model::pages::profile_versions::Saved)> {
        let Load::Read(listed) = &self.load else {
            return None;
        };
        listed
            .versions
            .iter()
            .find(|v| v.id == id)
            .map(|v| (&**listed, v))
    }

    /// What the page does before it draws: reads again when it should and takes in the answers of the jobs.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        let back = self.visits.returned(ctx);
        // The versions belong to the active Profile, and a version's stability changes with each test: the page reads
        // again when it starts, when the person comes back to it, when a change asked for it, and when the Profile or
        // the Instance is not the one the list was read for.
        let came_back = back && self.read_for.is_some();
        let heard = self
            .live
            .poll(
                cx,
                &[raul_ui_service::Topic::Versions],
                self.pending.is_empty(),
            )
            .is_some();
        if self.pending.is_empty()
            && (!self.asked || came_back || heard || cx.shell.versions_due || self.out_of_date(cx))
        {
            cx.shell.versions_due = false;
            self.read(cx);
        }
        self.take_answers(cx);
        self.frame = Some(self.snapshot(cx));
    }

    /// The "Not tested yet" bar of the page: shown while the shell says the setup is untested and nobody has said "Not
    /// now" and no test runs; its flag says there is a stable version to go back to.
    fn snack(cx: &PageCx<'_>) -> Option<bool> {
        (cx.shell.untested == Untested::Shown && cx.shell.stability_running.is_none())
            .then_some(cx.shell.can_revert_stable)
    }

    /// What this frame draws.
    fn snapshot(&self, cx: &PageCx<'_>) -> Snapshot {
        let listed = match &self.load {
            Load::Read(listed) => Some(&**listed),
            _ => None,
        };
        let shown = listed.map(|l| view::ordered(l, &self.list).len());
        let bar = BarView {
            title: view::title_of(listed.map(|l| l.profile.as_str())),
            count: listed.zip(shown).map(|(l, n)| view::count_text(l, n)),
            stable: listed
                .and_then(|l| l.current.as_ref())
                .map(|current| current.stable),
            can_create: listed.is_some(),
            searchable: listed.is_some_and(|l| !l.versions.is_empty()) || !self.list.q.is_empty(),
            query: self.list.q.clone(),
            status: view::status_of(&self.list).to_owned(),
        };
        let body = match &self.load {
            Load::Waiting => Body::Reading,
            Load::NoInstance => Body::NoInstance,
            Load::Failed(why) => Body::Failed(ProblemView {
                what: LIST_FAILED.what.to_owned(),
                detail: LIST_FAILED.detail.to_owned(),
                cause: without_command_hints(why),
            }),
            Load::Read(listed) => {
                Body::List(view::list_view(listed, &self.list, self.page, self.size))
            }
        };
        let ask = self.ask.as_ref().and_then(|ask| {
            let (listed, version) = self.version(&ask.id)?;
            Some(view::confirm_of(ask.kind, listed, version))
        });
        Snapshot {
            bar,
            body,
            ask,
            busy: !self.pending.is_empty(),
            problem: self.problem.as_ref().map(|(error, said)| ProblemView {
                what: error.what.to_owned(),
                detail: error.detail.to_owned(),
                cause: without_command_hints(said),
            }),
            snack: Self::snack(cx),
        }
    }

    /// Does what the person did.
    fn apply(&mut self, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Create => {
                    if let Load::Read(listed) = &self.load {
                        let mut unsaved = offer(listed);
                        unsaved.open_name("");
                        cx.shell.unsaved = Some(unsaved);
                    }
                }
                Act::Search(q) => {
                    self.list.q = q;
                    self.page = 0;
                }
                Act::Status(value) => {
                    self.list.x.insert(view::FILTER_KEY.to_owned(), value);
                    self.page = 0;
                }
                Act::Sort(list) => {
                    self.list = list;
                    self.page = 0;
                }
                Act::Page(page, size) => {
                    self.page = page;
                    self.size = size;
                }
                Act::Ask(kind, id) => {
                    if self.pending.is_empty() && self.version(&id).is_some() {
                        self.ask = Some(Ask { kind, id });
                    }
                }
                Act::Answer(answer) => self.answered(cx, answer),
                Act::Compare => cx.shell.go_to = Some(View::Page(PageId::SideBySide)),
                Act::Snack(answer) => match answer {
                    rec_snack::Answer::NotNow => {
                        cx.shell.untested = Untested::Dismissed;
                        cx.shell.toast(BANNER_HIDDEN_TOAST);
                    }
                    rec_snack::Answer::Revert => revert_to_stable(cx),
                    rec_snack::Answer::Run => run_stability_test(cx),
                },
            }
        }
    }

    /// What the open question was answered: a confirmed one runs its command on the version it named.
    fn answered(&mut self, cx: &mut PageCx<'_>, answer: Answer) {
        let Some(ask) = self.ask.take() else {
            return;
        };
        if answer != Answer::Ok {
            return;
        }
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        let command = match ask.kind {
            Kind::Delete => delete_command(&instance, &ask.id),
            Kind::Revert | Kind::Use => revert_command(&instance, &ask.id),
        };
        self.run(cx, Job::Change, &command);
    }

    /// Draws the page in the frame's slots: what happened since the last frame is taken in, the snapshot is built once,
    /// and the slots draw it and act on what the person pressed.
    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(ui.ctx(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut ProfileVersions,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::bar(ui, &snap.bar, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::body(ui, &snap, &acts);
        if self
            .cx
            .shell
            .unsaved
            .as_ref()
            .is_some_and(|u| !u.changes().is_empty() && !u.is_dismissed())
        {
            ui.add_space(slots::BAR_ROOM);
        }
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::over(ui, &snap, &acts);
        let t = *self.cx.tokens;
        let full = ui.max_rect();
        crate::changes::bar(
            ui,
            full,
            &t,
            None,
            self.cx.shell.unsaved.as_mut(),
            View::Page(PageId::ProfileVersions),
        );
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }
}

/// Sets the changes bar and its dialog from what the Profile holds against its current version. An open dialog is
/// never replaced under the person, as the shell's own read of the versions does not replace it either.
fn set_bar(cx: &mut PageCx<'_>, listed: &Listed) {
    if cx.shell.unsaved.as_ref().is_some_and(Unsaved::dialog_open) {
        return;
    }
    cx.shell.unsaved = Unsaved::keep_dismissal(bar_of(listed), cx.shell.unsaved.as_ref());
}

/// The changes bar's state for a Profile read from `raul versions`: the changes against the current version, mod by
/// mod. A Profile with no version yet that holds anything is offered its first version (no "Save to", no "Discard").
/// No bar when nothing has changed.
pub fn bar_of(listed: &Listed) -> Option<Unsaved> {
    let live = listed.live.as_ref()?;
    match listed.current.as_ref() {
        Some(_)
            if listed.changed != Some(true) || listed.changes().is_none_or(|c| c.is_empty()) =>
        {
            None
        }
        None if live.snapshot() == Contents::default() => None,
        _ => Some(offer(listed)),
    }
}

/// The changes dialog's state for `listed`, changed or not: the bar's, or the Versions page's "Create version…".
pub fn offer(listed: &Listed) -> Unsaved {
    let current_snapshot = listed
        .current_contents
        .as_ref()
        .map_or_else(Contents::default, ContentsDoc::snapshot);
    let mut unsaved = Unsaved::new(
        listed.profile.clone(),
        listed
            .current
            .as_ref()
            .map_or_else(String::new, |c| c.name.clone()),
        listed.versions.iter().map(|v| v.name.clone()).collect(),
        current_snapshot,
        listed
            .live
            .as_ref()
            .map_or_else(Contents::default, ContentsDoc::snapshot),
    );
    unsaved.real = true;
    unsaved
}

impl Page for ProfileVersions {
    fn view(&self) -> View {
        View::Page(PageId::ProfileVersions)
    }

    fn title(&self) -> &'static str {
        PAGE_TITLE
    }

    fn state_line(&self) -> String {
        match &self.load {
            Load::Read(listed) => header_line(listed.versions.len(), listed.total_bytes()),
            Load::NoInstance => NO_INSTANCE.to_owned(),
            Load::Waiting => LOADING.to_owned(),
            Load::Failed(_) => LIST_FAILED.what.to_owned(),
        }
    }

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        Some(self.draw(ui, shell, cx))
    }
}

/// A Profile of two saved versions, the second one current, as `raul versions list` reports it.
fn sample(changed: bool) -> Listed {
    let contents = r#"{"mods":[{"name":"Wasteland Flora Overhaul","enabled":true},{"name":"Tougher Traders","enabled":false}],
        "groups":[{"id":"ug","name":"Ungrouped"}],"membership":[],"plugins":[["Fallout3.esm",true]],"tale":false}"#;
    let live = if changed {
        r#"{"mods":[{"name":"Wasteland Flora Overhaul","enabled":false},{"name":"Tougher Traders","enabled":true}],
        "groups":[{"id":"ug","name":"Ungrouped"}],"membership":[],"plugins":[["Fallout3.esm",true]],"tale":true}"#
    } else {
        contents
    };
    let text = format!(
        r#"{{"ok":true,"profile":"Beautiful",
        "current":{{"id":"b","name":"Wasteland Flora Overhaul enabled","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":true,"mods":2,"enabled":1,"plugins":14,"tale":false}},
        "changed":{changed},"differences":[{{"path":"modlist.txt","kind":"changed"}}],
        "versions":[
          {{"id":"a","name":"First version","saved_at":1794657600,"signature":"s1","bytes":5000,"stable":false,"mods":2,"enabled":2,"plugins":14,"tale":false}},
          {{"id":"b","name":"Wasteland Flora Overhaul enabled","saved_at":1794657700,"signature":"s2","bytes":300000000,"stable":true,"mods":2,"enabled":1,"plugins":14,"tale":false}}],
        "current_contents":{contents},"live":{live},
        "summary":"x"}}"#
    );
    parse_list(&text).unwrap_or_else(|e| panic!("the sample is a list: {e}"))
}

/// A Profile of fourteen saved versions, the newest one current: enough for a second page of the list.
fn long_sample() -> Listed {
    let versions: Vec<String> = (0..14)
        .map(|n| {
            format!(
                r#"{{"id":"v{n}","name":"Version {n}","saved_at":{},"signature":"s{n}","bytes":{},"stable":{},"mods":6,"enabled":{},"plugins":14,"tale":false}}"#,
                1_794_657_600 + n * 86_400,
                5_000_000 * (n + 1),
                n % 3 == 0,
                n % 5 + 1,
            )
        })
        .collect();
    let text = format!(
        r#"{{"ok":true,"profile":"Beautiful","current":{},"changed":false,"differences":[],"versions":[{}],"summary":"x"}}"#,
        versions[13],
        versions.join(",")
    );
    parse_list(&text).unwrap_or_else(|e| panic!("the sample is a list: {e}"))
}

/// A Profile without a version.
fn empty_sample() -> Listed {
    parse_list(r#"{"ok":true,"profile":"Beautiful","current":null,"versions":[]}"#)
        .unwrap_or_else(|e| panic!("the sample is a list: {e}"))
}

/// The page of the Profile in its states, for the window's pictures: its versions, with changes since the current
/// one, a long list, none yet, the read running and the read that failed.
pub fn fixtures() -> Vec<Fixture> {
    let mut changed = Fixture::new("changed", ProfileVersions::with(sample(true)));
    changed.shell.unsaved = bar_of(&sample(true));
    vec![
        Fixture::new("versions", ProfileVersions::with(sample(false))),
        changed,
        Fixture::new("long", ProfileVersions::with(long_sample())),
        Fixture::new("empty", ProfileVersions::with(empty_sample())),
        Fixture::new("reading", ProfileVersions::in_state(Load::Waiting)),
        Fixture::new(
            "failed",
            ProfileVersions::in_state(Load::Failed(
                "The versions folder cannot be read.".to_owned(),
            )),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::pages::ShellState;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    const INSTANCE: &str = "/synthetic/instance";

    /// Two versions of the Profile "Default", the second one current, as `raul versions list --json` prints them.
    const LIST: &str = r#"{"ok":true,"profile":"Default",
        "current":{"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":3000,"stable":false,"mods":2,"enabled":1,"plugins":14,"tale":false},
        "changed":false,"differences":[],
        "versions":[
          {"id":"a","name":"First","saved_at":1794657600,"signature":"s1","bytes":5000,"stable":false,"mods":2,"enabled":2,"plugins":14,"tale":false},
          {"id":"b","name":"Second","saved_at":1794657700,"signature":"s2","bytes":3000,"stable":false,"mods":2,"enabled":1,"plugins":14,"tale":false}]}"#;

    /// Answers `raul versions list` with [`LIST`] and records every command.
    #[derive(Default)]
    struct Recorder {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl Recorder {
        /// How many times the page read the versions.
        fn lists(&self) -> usize {
            self.calls
                .lock()
                .expect("the recorder is not poisoned")
                .iter()
                .filter(|call| call.first().map(String::as_str) == Some("versions"))
                .filter(|call| call.get(1).map(String::as_str) == Some("list"))
                .count()
        }
    }

    impl raul_ui_service::Exec for Recorder {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls
                .lock()
                .expect("the recorder is not poisoned")
                .push(args.to_vec());
            Ok(Output {
                code: Some(0),
                stdout: LIST.to_owned(),
                stderr: String::new(),
            })
        }
    }

    #[test]
    fn a_profile_that_becomes_active_is_read_again() {
        let exec = Arc::new(Recorder::default());
        let behind = Arc::clone(&exec);
        let fixture = Fixture {
            name: "reads",
            page: Box::new(ProfileVersions::default()),
            shell: ShellState {
                instance: Some(INSTANCE.to_owned()),
                ..ShellState::default()
            },
        };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_accessibility_check(false)
            .build_eframe(move |cc| {
                crate::set_up(&cc.egui_ctx);
                App::fixture(fixture, Jobs::new(behind).scripted(&["versions-list"]))
            });
        h.run_steps(4);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(10)));
        h.run_steps(4);
        assert_eq!(
            exec.lists(),
            1,
            "the page reads the versions of its Profile"
        );
        // The person switches profile: the rows must not stay the ones of the Profile before it.
        h.state_mut()
            .profiles_mut()
            .create("Hardcore", "hardcore".to_owned())
            .expect("a new name");
        h.run_steps(4);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(10)));
        h.run_steps(4);
        assert_eq!(exec.lists(), 2, "the versions of the new Profile are read");
    }

    #[test]
    fn a_page_read_for_another_profile_or_instance_is_out_of_date() {
        let t = crate::theme::DARK;
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            active_profile: "Hardcore".to_owned(),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(Arc::new(Recorder::default())).scripted(&[]);
        let cx = PageCx {
            tokens: &t,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        let mut page = ProfileVersions::with(sample(false));
        assert!(!page.out_of_date(&cx), "a fixture reads nothing");
        page.read_for = Some((Some(INSTANCE.to_owned()), "Default".to_owned()));
        assert!(page.out_of_date(&cx), "another Profile is read again");
        page.read_for = Some((Some("/synthetic/other".to_owned()), "Hardcore".to_owned()));
        assert!(page.out_of_date(&cx), "another Instance is read again");
        page.read_for = Some((Some(INSTANCE.to_owned()), "Hardcore".to_owned()));
        assert!(
            !page.out_of_date(&cx),
            "the same Instance and Profile are current"
        );
    }

    /// The page of the changed Profile in a window.
    fn changed_app() -> Harness<'static, App> {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "changed")
            .expect("the changed fixture");
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_accessibility_check(false)
            .build_eframe(move |cc| {
                crate::set_up(&cc.egui_ctx);
                App::fixture(
                    fixture,
                    Jobs::new(Arc::new(Recorder::default())).scripted(&[]),
                )
            });
        h.run_steps(4);
        h
    }

    /// A window of `size` with the page's fixture `name` and the recorder behind its jobs.
    fn app_of(name: &str, size: [f32; 2]) -> Harness<'static, App> {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == name)
            .expect("the fixture");
        let mut h = Harness::builder()
            .with_size(size)
            .with_accessibility_check(false)
            .build_eframe(move |cc| {
                crate::set_up(&cc.egui_ctx);
                App::fixture(
                    fixture,
                    Jobs::new(Arc::new(Recorder::default())).scripted(&[]),
                )
            });
        h.run_steps(4);
        h
    }

    #[test]
    fn the_floating_bar_warns_of_unsaved_changes_once_and_opens_the_list() {
        let mut h = changed_app();
        // The bar over the page says it, and the page has no notice of its own.
        assert_eq!(h.query_all_by_label(crate::changes::NOTE).count(), 1);
        h.get_by_label(crate::changes::VIEW).click();
        h.run_steps(3);
        assert!(h.state().shell_unsaved_dialog_open());
    }

    #[test]
    fn the_page_has_no_bar_without_changes() {
        let h = app_of("versions", [1280.0, 900.0]);
        assert_eq!(h.query_all_by_label(crate::changes::NOTE).count(), 0);
    }

    #[test]
    fn dismissing_the_bar_leaves_the_page_without_a_notice() {
        let mut h = changed_app();
        h.get_by_label("\u{d7}").click();
        h.run_steps(3);
        assert_eq!(h.query_all_by_label(crate::changes::NOTE).count(), 0);
        assert!(h.state().unsaved_changes() > 0);
    }

    #[test]
    fn the_bar_names_the_profile_the_count_and_whether_the_current_version_is_tested() {
        let h = app_of("versions", [1280.0, 900.0]);
        h.get_by_label("Versions of Beautiful");
        h.get_by_label(CREATE_VERSION);
        h.get_by_label(TESTED_CHIP);
        h.get_by_label(SEARCH);
        h.get_by_role_and_label(egui::accesskit::Role::ComboBox, STATUS_LABEL);
        h.get_by_label("Wasteland Flora Overhaul enabled");
        h.get_by_label("First version");
    }

    #[test]
    fn the_current_version_has_no_restore_and_an_older_one_offers_it() {
        let h = app_of("versions", [1280.0, 900.0]);
        assert_eq!(h.query_all_by_label(REVERT_LABEL).count(), 1, "only First");
        assert_eq!(h.query_all_by_label(COMPARE).count(), 2, "every row");
        assert_eq!(h.query_all_by_label(CURRENT).count(), 1);
    }

    #[test]
    fn a_long_list_is_paged_and_a_search_narrows_it() {
        let mut h = app_of("long", [1280.0, 900.0]);
        assert_eq!(h.query_all_by_label(COMPARE).count(), 10, "one page");
        h.get_by_label("Next").click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_label(COMPARE).count(), 4, "the rest");
        h.get_by_label("Version 3");
        // A search goes back to the first page and keeps what matches.
        h.get_by_label(SEARCH).focus();
        h.get_by_label(SEARCH).type_text("Version 13");
        h.run_steps(4);
        assert_eq!(h.query_all_by_label(COMPARE).count(), 1);
        h.get_by_label("1 of 14");
        h.get_by_label("Version 13");
    }

    #[test]
    fn a_column_header_sorts_and_the_filter_narrows() {
        let mut h = app_of("long", [1280.0, 900.0]);
        h.get_by_role_and_label(egui::accesskit::Role::Button, COL_SIZE)
            .click();
        h.run_steps(4);
        // Smallest first: Version 0 is the 5 MB one.
        h.get_by_label("Version 0");
        h.get_by_role_and_label(egui::accesskit::Role::ComboBox, STATUS_LABEL)
            .click();
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::ListBoxOption, STABLE)
            .click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_label(COMPARE).count(), 5, "5 of 14 passed");
    }

    #[test]
    fn an_empty_list_and_a_failed_read_say_so() {
        let h = app_of("empty", [1280.0, 900.0]);
        h.get_by_label(EMPTY_NONE);
        assert!(h.query_by_label(SEARCH).is_none(), "nothing to search");
        h.get_by_label(CREATE_VERSION);
        let h = app_of("failed", [1280.0, 900.0]);
        h.get_by_label(LIST_FAILED.what);
        let h = app_of("reading", [1280.0, 900.0]);
        h.get_by_label(LOADING);
    }

    #[test]
    fn a_narrow_window_keeps_the_rows_inside_it_and_moves_compare_into_the_menu() {
        let mut h = app_of("versions", [402.0, 700.0]);
        assert_eq!(h.query_all_by_label(COMPARE).count(), 0, "in the menu");
        h.get_by_label("More: Wasteland Flora Overhaul enabled")
            .click();
        h.run_steps(3);
        h.get_by_label(COMPARE);
        // Nothing reaches past the right edge of the window.
        for node in h.root().query_all(egui_kittest::kittest::By::new()) {
            if let Some(rect) = egui_kittest::kittest::NodeT::accesskit_node(&node).bounding_box() {
                assert!(rect.x1 <= 403.0, "{:?} reaches x {}", node, rect.x1);
            }
        }
    }

    /// Runs `check` on a page holding `listed` and a shell cx for the Instance.
    fn with_cx(listed: Listed, check: impl FnOnce(&mut ProfileVersions, &mut PageCx<'_>)) {
        let t = crate::theme::DARK;
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(Arc::new(Recorder::default())).scripted(&[]);
        let mut cx = PageCx {
            tokens: &t,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        let mut page = ProfileVersions::with(listed);
        check(&mut page, &mut cx);
    }

    #[test]
    fn what_the_person_did_in_the_bar_and_the_list_changes_what_shows() {
        with_cx(long_sample(), |page, cx| {
            page.page = 1;
            page.apply(cx, vec![Act::Search("Version 1".to_owned())]);
            assert_eq!((page.list.q.as_str(), page.page), ("Version 1", 0));
            page.page = 1;
            page.apply(cx, vec![Act::Status(view::PASS.to_owned())]);
            assert_eq!(view::status_of(&page.list), view::PASS);
            assert_eq!(page.page, 0);
            let mut sorted = page.list.clone();
            sorted.s = view::SORT_SIZE.to_owned();
            page.apply(cx, vec![Act::Sort(sorted.clone())]);
            assert_eq!(page.list, sorted);
            page.apply(cx, vec![Act::Page(2, 25)]);
            assert_eq!((page.page, page.size), (2, 25));
            page.apply(cx, vec![Act::Compare]);
            assert_eq!(cx.shell.go_to, Some(View::Page(PageId::SideBySide)));
        });
    }

    #[test]
    fn create_version_opens_the_name_step_only_for_a_list_that_was_read() {
        with_cx(sample(false), |page, cx| {
            page.apply(cx, vec![Act::Create]);
            assert!(cx.shell.unsaved.as_ref().is_some_and(Unsaved::dialog_open));
        });
        with_cx(sample(false), |page, cx| {
            page.load = Load::Waiting;
            page.apply(cx, vec![Act::Create]);
            assert!(cx.shell.unsaved.is_none());
        });
    }

    #[test]
    fn a_question_is_asked_for_a_known_version_and_cancelled_runs_nothing() {
        with_cx(sample(false), |page, cx| {
            page.apply(cx, vec![Act::Ask(Kind::Delete, "nothing".to_owned())]);
            assert!(page.ask.is_none(), "no such version");
            page.apply(cx, vec![Act::Ask(Kind::Delete, "a".to_owned())]);
            let snapshot = page.snapshot(cx);
            let ask = snapshot.ask.expect("the question");
            assert!(ask.danger && ask.title.contains("First version"));
            page.apply(cx, vec![Act::Answer(Answer::Cancel)]);
            assert!(page.ask.is_none());
            assert!(page.pending.is_empty(), "nothing started");
            // An answer without a question does nothing either.
            page.apply(cx, vec![Act::Answer(Answer::Ok)]);
            assert!(page.pending.is_empty());
        });
    }

    #[test]
    fn a_question_is_not_asked_while_a_change_runs_and_an_answer_needs_an_instance() {
        with_cx(sample(false), |page, cx| {
            page.apply(cx, vec![Act::Ask(Kind::Revert, "a".to_owned())]);
            cx.shell.instance = None;
            page.apply(cx, vec![Act::Answer(Answer::Ok)]);
            assert!(page.pending.is_empty(), "no Instance, no command");
            cx.shell.instance = Some(INSTANCE.to_owned());
            page.apply(cx, vec![Act::Ask(Kind::Use, "a".to_owned())]);
            page.apply(cx, vec![Act::Answer(Answer::Ok)]);
            assert!(!page.pending.is_empty(), "the change runs");
            assert!(page.snapshot(cx).busy);
            page.apply(cx, vec![Act::Ask(Kind::Delete, "a".to_owned())]);
            assert!(page.ask.is_none(), "not while a change runs");
        });
    }

    #[test]
    fn the_snapshot_says_what_a_change_that_failed_could_not_do() {
        with_cx(sample(false), |page, cx| {
            page.problem = Some((CHANGE_FAILED, "no space; run `raul sort`".to_owned()));
            let problem = page.snapshot(cx).problem.expect("the problem");
            assert_eq!(problem.what, CHANGE_FAILED.what);
            assert_eq!(problem.detail, CHANGE_FAILED.detail);
            assert!(problem.cause.starts_with("no space"));
        });
    }

    #[test]
    fn the_snapshot_follows_the_state_of_the_read() {
        with_cx(sample(false), |page, cx| {
            assert!(matches!(page.snapshot(cx).body, Body::List(_)));
            page.load = Load::Waiting;
            let waiting = page.snapshot(cx);
            assert_eq!(waiting.body, Body::Reading);
            assert!(!waiting.bar.can_create);
            assert_eq!(waiting.bar.title, PAGE_TITLE);
            page.load = Load::NoInstance;
            assert_eq!(page.snapshot(cx).body, Body::NoInstance);
            page.load = Load::Failed("gone".to_owned());
            let Body::Failed(problem) = page.snapshot(cx).body else {
                panic!("the read failed");
            };
            assert_eq!(problem.what, LIST_FAILED.what);
            assert_eq!(problem.cause, "gone");
        });
    }

    #[test]
    fn the_untested_bar_shows_only_while_the_shell_says_so_and_its_answers_act() {
        with_cx(sample(false), |page, cx| {
            assert_eq!(page.snapshot(cx).snack, None);
            cx.shell.untested = Untested::Shown;
            cx.shell.can_revert_stable = true;
            assert_eq!(page.snapshot(cx).snack, Some(true));
            cx.shell.stability_running = Some(0.5);
            assert_eq!(page.snapshot(cx).snack, None, "a test runs");
            cx.shell.stability_running = None;
            page.apply(cx, vec![Act::Snack(rec_snack::Answer::NotNow)]);
            assert_eq!(cx.shell.untested, Untested::Dismissed);
            assert_eq!(page.snapshot(cx).snack, None);
        });
    }

    /// The page of `listed`, its Instance set, drawn in a window with the recorder behind its jobs.
    fn page_app(
        page: ProfileVersions,
        shell: ShellState,
    ) -> (Harness<'static, App>, Arc<Recorder>) {
        let exec = Arc::new(Recorder::default());
        let behind = Arc::clone(&exec);
        let fixture = Fixture {
            name: "own",
            page: Box::new(page),
            shell: ShellState {
                instance: Some(INSTANCE.to_owned()),
                ..shell
            },
        };
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .with_accessibility_check(false)
            .build_eframe(move |cc| {
                crate::set_up(&cc.egui_ctx);
                App::fixture(fixture, Jobs::new(behind).scripted(&["versions-revert"]))
            });
        h.run_steps(4);
        (h, exec)
    }

    #[test]
    fn a_version_after_the_current_one_is_used_not_restored() {
        // The Profile is on the first version: the second came after it.
        let mut listed = sample(false);
        listed.current = listed.versions.first().cloned();
        let (mut h, _) = page_app(ProfileVersions::with(listed), ShellState::default());
        assert!(h.query_by_label(REVERT_LABEL).is_none(), "nothing older");
        h.get_by_label(USE_LABEL).click();
        h.run_steps(4);
        // The dialog names where it goes and says what it does.
        h.get_by_role_and_label(
            egui::accesskit::Role::Dialog,
            "Go to Wasteland Flora Overhaul enabled?",
        );
        assert_eq!(h.query_all_by_label(USE_OK).count(), 2, "row and dialog");
    }

    #[test]
    fn a_failed_change_is_shown_above_the_list() {
        let mut page = ProfileVersions::with(sample(false));
        page.problem = Some((CHANGE_FAILED, "disk full".to_owned()));
        let (h, _) = page_app(page, ShellState::default());
        h.get_by_label(CHANGE_FAILED.what);
        h.get_by_label("First version");
    }

    #[test]
    fn the_untested_bar_is_on_the_page_and_not_now_hides_it() {
        let shell = ShellState {
            untested: Untested::Shown,
            ..ShellState::default()
        };
        let (mut h, _) = page_app(ProfileVersions::with(sample(false)), shell);
        h.get_by_label(rec_snack::NOT_NOW).click();
        h.run_steps(4);
        assert!(h.query_by_label(rec_snack::NOT_NOW).is_none());
    }

    #[test]
    fn compare_goes_to_the_pictures() {
        let (mut h, _) = page_app(ProfileVersions::with(sample(false)), ShellState::default());
        h.get_all_by_label(COMPARE)
            .next()
            .expect("a Compare button")
            .click();
        h.run_steps(4);
        assert!(h.query_by_label("Versions of Beautiful").is_none(), "left");
    }
}
