// SPDX-License-Identifier: GPL-3.0-only
//! Versions of the Profile: the saved points of the active Profile on a timeline, the one it is on, its stability,
//! and what has changed since (ADR-0025). A version is made only when the person saves it; a change only marks the
//! Profile as changed.
//!
//! The page reads `raul versions list` and makes each change with its own `raul versions` command, as a job.
//! Revert, Use and Delete ask first, in a dialog that says what goes.

use super::settings::{Pending, Visits, error_block, failure_of, start};
use super::{Fixture, Page, PageCx};
use crate::catalogue::ErrorText;
use crate::changes::Unsaved;
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::changes::Snapshot;
use raul_ui_model::pages::profile_versions::{
    ContentsDoc, Listed, Saved, delete_command, delete_cost, header_line, list_command, mods_line,
    parse_list, plugins_line, revert_body, revert_command, saved_on, version_size,
};
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    PAGE_TITLE = "Versions";
    INTRO = "Saved points of this profile. Go back to any of them.";
    UNSAVED = "You have unsaved changes";
    VIEW_CHANGES = "View changes";
    NO_INSTANCE = "No Instance is set up yet, so there are no versions to show.";
    LOADING = "Reading the versions";
    LIST_HEAD = "Versions";
    NEWEST_FIRST = "newest first";
    CURRENT = "Current";
    REVERT = "Revert…";
    USE = "Use this version…";
    DELETE_VERSION = "Delete version…";
    REVERT_TITLE = "Revert to {name}?";
    REVERT_OK = "Revert";
    USE_TITLE = "Go to {name}?";
    USE_OK = "Use this version";
    DELETE_TITLE = "Delete “{name}”?";
    DELETE_OK = "Delete version";
    THIS_VERSION = "This version";
    DELETED = "Deleted";
    MODS = "Mods";
    PLUGINS = "Plugins";
    STABILITY = "Stability";
    PASSED = "Passed a stability test";
    NO_TEST = "No test";
    STABLE = "Stable";
    NOT_TESTED = "Not tested";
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

/// The timeline's gutter: the dot and the line that join the versions (the demo's `.tl`), and the space the details
/// are indented by.
const GUTTER: f32 = 30.0;
/// The dot's radius.
const DOT_RADIUS: f32 = 7.0;
/// The space between two versions on the timeline.
const ITEM_GAP: f32 = 6.0;

/// The change a job makes, so its answer is read the right way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    List,
    Change,
}

/// The page's dialogs.
const REVERT_DIALOG: &str = "versions-revert";
const USE_DIALOG: &str = "versions-use";
const DELETE_DIALOG: &str = "versions-delete";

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

/// The Versions page of the active Profile.
#[derive(Default)]
pub struct ProfileVersions {
    load: Load,
    pending: Pending<Job>,
    /// The version whose details are open.
    expanded: Option<String>,
    /// The version a dialog names: the id it changes.
    target: Option<String>,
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

    /// Takes the answers of the jobs that ended and the dialogs confirmed since the last frame.
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match (job, result) {
                (Job::List, Ok(out)) => match parse_list(&out.stdout) {
                    Ok(listed) => {
                        set_bar(cx, &listed);
                        // A version that was not there before was just saved: it is the one opened.
                        if let Some((profile, ids)) = &self.known
                            && *profile == listed.profile
                            && let Some(new) =
                                listed.versions.iter().rev().find(|v| !ids.contains(&v.id))
                        {
                            self.expanded = Some(new.id.clone());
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
        if let Some(answer) = cx.dialogs.take_answer(REVERT_DIALOG) {
            if answer == Answer::Confirmed {
                self.change_target(cx, revert_command);
            }
            self.target = None;
        }
        if let Some(answer) = cx.dialogs.take_answer(USE_DIALOG) {
            if answer == Answer::Confirmed {
                self.change_target(cx, revert_command);
            }
            self.target = None;
        }
        if let Some(answer) = cx.dialogs.take_answer(DELETE_DIALOG) {
            if answer == Answer::Confirmed {
                self.change_target(cx, delete_command);
            }
            self.target = None;
        }
    }

    fn change_target(
        &mut self,
        cx: &mut PageCx<'_>,
        command: fn(&str, &str) -> raul_ui_model::pages::settings::Command,
    ) {
        let (Some(instance), Some(id)) = (cx.shell.instance.clone(), self.target.clone()) else {
            return;
        };
        self.run(cx, Job::Change, &command(&instance, &id));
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

    /// One version on the timeline: its dot, its row (name, date and what it holds; its stability, its size and its
    /// buttons) and, when opened, its details.
    fn version_item(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        listed: &Listed,
        version: &Saved,
        first: bool,
        last: bool,
    ) {
        let t = *cx.tokens;
        let current = listed.is_current(&version.id);
        let later = listed
            .current
            .as_ref()
            .is_some_and(|c| version.saved_at > c.saved_at);
        let open = self.expanded.as_deref() == Some(version.id.as_str());
        let sub = format!("{} · {}", saved_on(version.saved_at), mods_line(version));
        let title = version.name.clone();
        let busy = self.pending.is_empty();
        let mut ask: Option<&str> = None;
        let row = ui
            .horizontal(|ui| {
                ui.add_space(GUTTER);
                Row {
                    title: &title,
                    sub: Some(&sub),
                    selected: open,
                }
                .show(ui, |ui| {
                    ui.label(RichText::new(version_size(version.bytes)).color(t.muted.color()));
                    if !current {
                        ui.add_enabled_ui(busy, |ui| {
                            if widgets::small_button_icon(
                                ui,
                                ButtonKind::Ghost,
                                Some(Icon::Trash),
                                DELETE_VERSION,
                            )
                            .clicked()
                            {
                                ask = Some(DELETE_DIALOG);
                            }
                            let (label, id) = if later {
                                (USE, USE_DIALOG)
                            } else {
                                (REVERT, REVERT_DIALOG)
                            };
                            if widgets::small_button_icon(ui, ButtonKind::Ghost, None, label)
                                .clicked()
                            {
                                ask = Some(id);
                            }
                        });
                    }
                    if version.stable {
                        widgets::tag_icon(ui, Tone::Ok, Some(Icon::Shield), STABLE);
                    } else {
                        widgets::tag(ui, Tone::Neutral, NOT_TESTED);
                    }
                    if current {
                        widgets::tag(ui, Tone::Accent, CURRENT);
                    }
                })
            })
            .inner;
        if row.clicked() {
            self.expanded = if open { None } else { Some(version.id.clone()) };
        }
        let rect = row.rect;
        if current {
            ui.painter().rect_stroke(
                rect,
                widgets::sizes::ROW_RADIUS,
                egui::Stroke::new(2.0, t.accent.color()),
                egui::StrokeKind::Inside,
            );
        }
        if open {
            details(ui, &t, version);
        }
        paint_timeline(ui, &t, rect, first, last, version.stable);
        ui.add_space(ITEM_GAP);
        if let Some(id) = ask {
            self.target = Some(version.id.clone());
            let dialog = match id {
                DELETE_DIALOG => Dialog::confirm(
                    DELETE_DIALOG,
                    DELETE_TITLE.replace("{name}", &version.name),
                    delete_cost(version.bytes),
                    DELETE_OK,
                )
                .danger()
                .with_tag_row(THIS_VERSION, DELETED),
                USE_DIALOG => Dialog::confirm(
                    USE_DIALOG,
                    USE_TITLE.replace("{name}", &version.name),
                    revert_body(&version.name, listed.changed == Some(true)),
                    USE_OK,
                ),
                _ => Dialog::confirm(
                    REVERT_DIALOG,
                    REVERT_TITLE.replace("{name}", &version.name),
                    revert_body(&version.name, listed.changed == Some(true)),
                    REVERT_OK,
                ),
            };
            cx.dialogs.open(dialog);
        }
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
        None if live.snapshot() == Snapshot::default() => None,
        _ => Some(offer(listed)),
    }
}

/// The changes dialog's state for `listed`, changed or not: the bar's, or the Versions page's "Create version…".
pub fn offer(listed: &Listed) -> Unsaved {
    let current_snapshot = listed
        .current_contents
        .as_ref()
        .map_or_else(Snapshot::default, ContentsDoc::snapshot);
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
            .map_or_else(Snapshot::default, ContentsDoc::snapshot),
    );
    unsaved.real = true;
    unsaved
}

/// The details of an opened version: what it lists and whether it passed a test (the demo's `.mdet`).
fn details(ui: &mut egui::Ui, t: &crate::theme::Tokens, version: &Saved) {
    ui.horizontal(|ui| {
        ui.add_space(GUTTER + 16.0);
        egui::Grid::new(("version-details", version.id.as_str()))
            .num_columns(2)
            .spacing([28.0, 6.0])
            .show(ui, |ui| {
                ui.label(RichText::new(MODS).color(t.muted.color()));
                crate::widgets::copyable(ui, mods_line(version));
                ui.end_row();
                ui.label(RichText::new(PLUGINS).color(t.muted.color()));
                crate::widgets::copyable(ui, plugins_line(version));
                ui.end_row();
                ui.label(RichText::new(STABILITY).color(t.muted.color()));
                ui.label(if version.stable { PASSED } else { NO_TEST });
                ui.end_row();
            });
    });
}

/// The timeline beside a version: the line that joins it to its neighbours, and its dot, filled when it passed a
/// test (the demo's `.tl`).
fn paint_timeline(
    ui: &mut egui::Ui,
    t: &crate::theme::Tokens,
    rect: egui::Rect,
    first: bool,
    last: bool,
    stable: bool,
) {
    let line_x = rect.left() - GUTTER + 10.0;
    let end = ui.cursor().top();
    let from = if first {
        rect.center().y
    } else {
        rect.top() - ITEM_GAP
    };
    let to = if last {
        rect.center().y
    } else {
        end + ITEM_GAP
    };
    let painter = ui.painter();
    painter.line_segment(
        [egui::pos2(line_x, from), egui::pos2(line_x, to)],
        egui::Stroke::new(2.0, t.line.color()),
    );
    let dot = egui::pos2(line_x, rect.center().y);
    let fill = if stable { t.ok.color() } else { t.ctl.color() };
    painter.circle_filled(dot, DOT_RADIUS, fill);
    painter.circle_stroke(
        dot,
        DOT_RADIUS - 2.0,
        egui::Stroke::new(1.0, t.raise.color()),
    );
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

    /// "Create version…": the name step of the changes dialog, whether or not anything changed (the demo's
    /// `vCreateNew`). Busy while the versions are read.
    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Load::Read(listed) = &self.load else {
            widgets::bar_button(
                ui,
                false,
                ButtonKind::Ghost,
                Some(Icon::Plus),
                CREATE_VERSION,
            );
            return;
        };
        if widgets::bar_button(
            ui,
            true,
            ButtonKind::Ghost,
            Some(Icon::Plus),
            CREATE_VERSION,
        )
        .on_hover_text(CREATE_VERSION_HOVER)
        .clicked()
        {
            let mut unsaved = offer(listed);
            unsaved.open_name("");
            cx.shell.unsaved = Some(unsaved);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let back = self.visits.returned(ui.ctx());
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
        ui.add(egui::Label::new(RichText::new(INTRO).color(t.muted.color())).wrap());
        ui.add_space(12.0);
        if cx.shell.unsaved.as_ref().is_some_and(|u| u.pending() > 0) {
            let open = crate::blocks::notice_card(
                ui,
                &t,
                crate::pages::home::Mark::Warning,
                UNSAVED,
                "",
                |ui| widgets::button_icon(ui, ButtonKind::Secondary, None, VIEW_CHANGES).clicked(),
            );
            if open && let Some(u) = cx.shell.unsaved.as_mut() {
                u.open_list();
            }
            ui.add_space(12.0);
        }
        if let Some((error, said)) = self.problem.clone() {
            error_block(ui, &t, &error, Some(&said));
            ui.add_space(12.0);
        }
        match self.load.clone() {
            Load::Waiting => {
                ui.label(RichText::new(LOADING).color(t.muted.color()));
            }
            Load::NoInstance => {
                ui.label(RichText::new(NO_INSTANCE).color(t.muted.color()));
            }
            Load::Failed(why) => {
                error_block(ui, &t, &LIST_FAILED, Some(&why));
            }
            Load::Read(listed) => {
                widgets::section_header(ui, &format!("{LIST_HEAD} · {NEWEST_FIRST}"));
                let rows = listed.newest_first();
                let count = rows.len();
                for (index, version) in rows.into_iter().enumerate() {
                    self.version_item(ui, cx, &listed, version, index == 0, index + 1 == count);
                }
            }
        }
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

/// The page of the Profile in its states, for the window's pictures.
pub fn fixtures() -> Vec<Fixture> {
    let mut changed = Fixture::new("changed", ProfileVersions::with(sample(true)));
    changed.shell.unsaved = bar_of(&sample(true));
    vec![
        Fixture::new("versions", ProfileVersions::with(sample(false))),
        changed,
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
        let fixture = fixtures().pop().expect("the changed fixture");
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

    #[test]
    fn the_page_warns_of_unsaved_changes_and_opens_the_list() {
        let mut h = changed_app();
        // The bar and the page's notice both say it.
        assert_eq!(h.query_all_by_label(UNSAVED).count(), 2);
        h.get_all_by_label(VIEW_CHANGES)
            .next()
            .expect("a button")
            .click();
        h.run_steps(3);
        assert!(h.state().shell_unsaved_dialog_open());
    }

    #[test]
    fn the_page_has_no_notice_without_changes() {
        let fixture = fixtures().remove(0);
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
        assert_eq!(h.query_all_by_label(UNSAVED).count(), 0);
    }

    #[test]
    fn dismissing_the_bar_keeps_the_notice_on_the_page() {
        let mut h = changed_app();
        h.get_by_label("\u{d7}").click();
        h.run_steps(3);
        assert_eq!(h.query_all_by_label(UNSAVED).count(), 1, "only the notice");
        assert!(h.state().unsaved_changes() > 0);
    }
}
