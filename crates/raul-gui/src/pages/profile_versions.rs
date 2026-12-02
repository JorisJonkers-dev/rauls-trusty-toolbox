// SPDX-License-Identifier: GPL-3.0-only
//! Versions of the Profile: the saved points of the active Profile on a timeline, the one it is on, its stability,
//! and what has changed since (ADR-0025). A version is made only when the person saves it; a change only marks the
//! Profile as changed.
//!
//! The page reads `raul versions list` and makes each change with its own `raul versions` command, as a job.
//! Revert, Use and Delete ask first, in a dialog that says what goes.

use super::settings::{Pending, error_block, failure_of, start};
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
        let Some(instance) = cx.shell.instance.clone() else {
            self.load = Load::NoInstance;
            return;
        };
        self.load = Load::Waiting;
        self.run(cx, Job::List, &list_command(&instance));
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

/// Sets the changes bar and its dialog from what the Profile holds against its current version.
fn set_bar(cx: &mut PageCx<'_>, listed: &Listed) {
    cx.shell.unsaved = bar_of(listed);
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
            .map(|c| c.name.clone())
            .unwrap_or_default(),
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
                ui.label(mods_line(version));
                ui.end_row();
                ui.label(RichText::new(PLUGINS).color(t.muted.color()));
                ui.label(plugins_line(version));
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
        if cx.shell.versions_due {
            cx.shell.versions_due = false;
            self.read(cx);
        }
        if !self.asked {
            self.read(cx);
        }
        self.take_answers(cx);
        ui.add(egui::Label::new(RichText::new(INTRO).color(t.muted.color())).wrap());
        ui.add_space(12.0);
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
