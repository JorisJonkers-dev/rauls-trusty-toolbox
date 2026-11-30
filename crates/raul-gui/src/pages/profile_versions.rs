// SPDX-License-Identifier: GPL-3.0-only
//! Versions of the Profile: the saved points of the active Profile, the one it is on and what has changed since
//! (ADR-0025). A version is made only when the person saves it; a change only marks the Profile as changed.
//!
//! The page reads `raul versions list` and makes each change with its own `raul versions` command, as a job.
//! Revert and Delete ask first, in a dialog that says what goes.

use super::settings::{Pending, error_block, failure_of, start};
use super::{Fixture, Page, PageCx};
use crate::catalogue::ErrorText;
use crate::dialog::{Answer, Dialog, NameField};
use crate::icons::Icon;
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::dialog::Named;
use raul_ui_model::pages::profile_versions::{
    Listed, Saved, create_body, delete_command, delete_cost, discard_command, header_line,
    list_command, parse_list, revert_body, revert_command, save_command, saved_on, update_command,
    version_size,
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
    CHANGED = "You have unsaved changes";
    CHANGED_NOTE = "Nothing is a version until you save it.";
    DISCARD_ALL = "Discard all";
    CREATE_NEW = "Create new version…";
    SAVE_TO = "Save to {name}";
    CREATE_TITLE = "Create new version";
    CREATE_OK = "Create";
    NAME_LABEL = "Name";
    REVERT_TITLE = "Revert to {name}?";
    REVERT_OK = "Revert";
    USE_TITLE = "Go to {name}?";
    USE_OK = "Use this version";
    DELETE_TITLE = "Delete “{name}”?";
    DELETE_OK = "Delete version";
    THIS_VERSION = "This version";
    DELETED = "Deleted";
    UNSAVED_DONE = "Saved";
    NO_CHANGES = "Nothing has changed since the current version.";
    FILE_MODS = "Mods and order";
    FILE_PLUGINS = "Plugins";
    FILE_LOAD = "Load order";
    FILE_PROFILE = "Profile settings";
    FILE_OTHER = "Other files";
    FILE_ADDED = "added";
    FILE_CHANGED = "changed";
    FILE_REMOVED = "removed";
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

/// The page's dialogs.
const REVERT_DIALOG: &str = "versions-revert";
const USE_DIALOG: &str = "versions-use";
const DELETE_DIALOG: &str = "versions-delete";
const CREATE_DIALOG: &str = "versions-create";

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
                    Ok(listed) => self.load = Load::Read(Box::new(listed)),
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
        if let Some(name) = cx.dialogs.take_name(CREATE_DIALOG)
            && let Some(instance) = cx.shell.instance.clone()
        {
            self.run(cx, Job::Change, &save_command(&instance, &name));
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

    /// The row of one version: its name and date, the Current tag or its buttons, and its size.
    fn version_row(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        listed: &Listed,
        version: &Saved,
    ) {
        let t = *cx.tokens;
        let current = listed.is_current(&version.id);
        let later = listed
            .current
            .as_ref()
            .is_some_and(|c| version.saved_at > c.saved_at);
        let sub = saved_on(version.saved_at);
        let title = version.name.clone();
        let busy = self.pending.is_empty();
        let mut ask: Option<&str> = None;
        Row {
            title: &title,
            sub: Some(&sub),
            selected: current,
        }
        .show(ui, |ui| {
            ui.label(RichText::new(version_size(version.bytes)).color(t.muted.color()));
            if current {
                widgets::tag(ui, Tone::Accent, CURRENT);
            } else {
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
                    if widgets::small_button_icon(ui, ButtonKind::Ghost, None, label).clicked() {
                        ask = Some(id);
                    }
                });
            }
        });
        if let Some(id) = ask {
            self.target = Some(version.id.clone());
            let dialog = match id {
                DELETE_DIALOG => Dialog::confirm(
                    DELETE_DIALOG,
                    DELETE_TITLE.replace("{name}", &version.name),
                    delete_cost(version.bytes),
                    DELETE_OK,
                )
                .danger(),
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
        ui.add_space(6.0);
    }

    /// The changes since the current version, in plain words, with what to do about them.
    fn changes(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, listed: &Listed) {
        let t = *cx.tokens;
        let current = listed.current.as_ref().map(|c| c.name.clone());
        widgets::card(ui, |ui| {
            ui.label(RichText::new(CHANGED).strong());
            ui.label(RichText::new(CHANGED_NOTE).color(t.muted.color()));
            for d in &listed.differences {
                let what = file_label(&d.path);
                let how = match d.kind.as_str() {
                    "added" => FILE_ADDED,
                    "removed" => FILE_REMOVED,
                    _ => FILE_CHANGED,
                };
                ui.label(format!("{what}: {how}"));
            }
            ui.add_space(6.0);
            let busy = self.pending.is_empty();
            ui.horizontal(|ui| {
                ui.add_enabled_ui(busy, |ui| {
                    if widgets::small_button(ui, ButtonKind::Quiet, DISCARD_ALL).clicked()
                        && let Some(instance) = cx.shell.instance.clone()
                    {
                        self.run(cx, Job::Change, &discard_command(&instance));
                    }
                    if widgets::small_button(ui, ButtonKind::Ghost, CREATE_NEW).clicked() {
                        cx.dialogs.open(create_dialog(listed));
                    }
                    if let Some(name) = &current
                        && widgets::small_button(
                            ui,
                            ButtonKind::Primary,
                            &SAVE_TO.replace("{name}", name),
                        )
                        .clicked()
                        && let Some(instance) = cx.shell.instance.clone()
                    {
                        self.run(cx, Job::Change, &update_command(&instance));
                    }
                });
            });
        });
        ui.add_space(12.0);
    }
}

/// The name dialog that makes a new version.
fn create_dialog(listed: &Listed) -> Dialog {
    let current = listed
        .current
        .as_ref()
        .map_or_else(String::new, |c| c.name.clone());
    Dialog::name(
        CREATE_DIALOG,
        CREATE_TITLE,
        Some(&create_body(&current)),
        CREATE_OK,
        NameField {
            label: NAME_LABEL.to_owned(),
            value: String::new(),
            existing: listed.versions.iter().map(|v| v.name.clone()).collect(),
            current: None,
            named: Named::Version,
        },
    )
}

/// What a changed file is, in the words of the Profile page.
fn file_label(path: &str) -> &str {
    match path {
        "modlist.txt" => FILE_MODS,
        "plugins.txt" => FILE_PLUGINS,
        "loadorder.txt" => FILE_LOAD,
        "profile.json" => FILE_PROFILE,
        other if other.to_ascii_lowercase().ends_with(".ini") => other,
        _ => FILE_OTHER,
    }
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

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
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
                if listed.changed == Some(true) {
                    self.changes(ui, cx, &listed);
                }
                widgets::section_header(ui, LIST_HEAD);
                let mut rows = listed.newest_first();
                for version in rows.drain(..) {
                    self.version_row(ui, cx, &listed, version);
                }
            }
        }
    }
}

/// A Profile of two saved versions, the second one current, as `raul versions list` reports it.
fn sample(changed: bool) -> Listed {
    let text = format!(
        r#"{{"ok":true,"profile":"Beautiful",
        "current":{{"id":"b","name":"Wasteland Flora Overhaul enabled","saved_at":1794657700,"signature":"s2","bytes":300000000}},
        "changed":{changed},"differences":[{{"path":"modlist.txt","kind":"changed"}}],
        "versions":[
          {{"id":"a","name":"First version","saved_at":1794657600,"signature":"s1","bytes":5000}},
          {{"id":"b","name":"Wasteland Flora Overhaul enabled","saved_at":1794657700,"signature":"s2","bytes":300000000}}],
        "summary":"x"}}"#
    );
    parse_list(&text).unwrap_or_else(|e| panic!("the sample is a list: {e}"))
}

/// The page of the Profile in its states, for the window's pictures.
pub fn fixtures() -> Vec<Fixture> {
    vec![
        Fixture::new("versions", ProfileVersions::with(sample(false))),
        Fixture::new("changed", ProfileVersions::with(sample(true))),
    ]
}
