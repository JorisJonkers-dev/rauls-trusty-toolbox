// SPDX-License-Identifier: GPL-3.0-only
//! The bug report of Settings (the demo's "Make a bug report"): what goes in and what stays out, a switch that hides
//! mod and plugin names, and "Save the zip", which asks where to save and runs `raul report bug -o <file>`. Nothing is
//! sent: the player attaches the file to an issue. The dialog is drawn over the page, like the shell's dialogs.

use super::PageCx;
use super::shared::{Pending, start};
use crate::icons::Icon;
use crate::picker::{Ask, Reply};
use crate::ui::bar::{Bar, Tone as BarTone};
use crate::ui::button::{Button, Kind};
use crate::ui::dialog::{Dialog, Size};
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::switch::Switch;
use crate::ui::tag::Tag;
use eframe::egui;
use raul_ui_model::pages::settings::Command;
use std::fmt::Write as _;
use std::path::PathBuf;

/// The id the picker answers under.
const PICK_TAG: &str = "settings.bug-report";
/// The file the dialog proposes.
const FILE_NAME: &str = "raul-bug-report.zip";

crate::texts!(TEXTS {
    TITLE = "Make a bug report";
    WHAT_IN = "What goes in";
    WHAT_OUT = "What stays out";
    IN_VERSIONS = "Versions";
    IN_SYSTEM = "System";
    IN_MODS = "Mods and plugins";
    IN_DOCTOR = "Doctor report";
    IN_LOGS = "Last logs";
    OUT_GAME = "Game files";
    OUT_KEY = "Your Nexus key";
    HIDE = "Hide mod and plugin names";
    HIDE_NOTE = "They are replaced by codes. Your home folder is always written as ~.";
    CANCEL = "Cancel";
    SAVE_ZIP = "Save the zip";
    SAVE_TITLE = "Save the bug report";
    BUSY_TITLE = "Making the bug report";
    BUSY_NOTE = "Collecting the files";
    SAVED_TITLE = "Saved";
    SAVED_NOTE = "Nothing was sent. Attach it to your report.";
    SHOW_FOLDER = "Show in folder";
    DONE = "Done";
    FAILED_TITLE = "The bug report was not saved";
    CLOSE = "Close";
    NO_DIALOG_HERE = "No file dialog can open here. The zip was not saved.";
});

/// What the dialog is doing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum Phase {
    /// The choices, waiting for Save.
    #[default]
    Form,
    /// The save dialog is open.
    Asking,
    /// `raul report bug` is running into the chosen file.
    Making(PathBuf),
    /// The zip is written to this file.
    Saved(PathBuf),
    /// It was not written; the words say why.
    Failed(String),
}

/// The bug report dialog and what it has done so far.
#[derive(Debug, Default)]
pub struct BugReport {
    /// Whether the dialog is shown.
    open: bool,
    /// Whether mod and plugin names are replaced by codes.
    hide: bool,
    phase: Phase,
    job: Pending<()>,
    /// The height of the choices as last drawn. The later views keep at least this height, so the centred dialog
    /// does not move when the view changes and a press on Cancel lands where the button was seen.
    form_height: f32,
}

impl BugReport {
    /// Opens the dialog at its choices.
    pub fn open(&mut self) {
        self.open = true;
        self.phase = Phase::Form;
    }

    /// Draws the dialog while it is open (`BundleDialog`), and runs what it asks for.
    pub fn show(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        self.take_answers(cx);
        if !self.open {
            return;
        }
        let ctx = ui.ctx().clone();
        let mut save = false;
        let mut close = false;
        let mut show_folder = None;
        let asking = self.phase == Phase::Asking;
        let (title, actions) = match &self.phase {
            Phase::Form | Phase::Asking => (TITLE, Actions::Form),
            Phase::Making(_) => (BUSY_TITLE, Actions::Cancel),
            Phase::Saved(_) => (SAVED_TITLE, Actions::Saved),
            Phase::Failed(_) => (FAILED_TITLE, Actions::Close),
        };
        let phase = self.phase.clone();
        let mut hide = self.hide;
        let form_height = self.form_height;
        let mut seen_height = form_height;
        let out = Dialog::new(title)
            .size(Size::Wide)
            .actions(|ui| match actions {
                Actions::Form => {
                    if Button::new()
                        .kind(Kind::Ghost)
                        .label(CANCEL)
                        .dis(asking)
                        .show(ui)
                        .clicked()
                    {
                        close = true;
                    }
                    if Button::new()
                        .kind(Kind::Primary)
                        .icon(Icon::Archive)
                        .label(SAVE_ZIP)
                        .dis(asking)
                        .show(ui)
                        .clicked()
                    {
                        save = true;
                    }
                }
                // A save that takes a while can be left: Cancel closes the dialog, the save goes on unseen (B31).
                Actions::Cancel => {
                    close |= Button::new()
                        .kind(Kind::Ghost)
                        .label(CANCEL)
                        .show(ui)
                        .clicked();
                }
                Actions::Saved => {
                    if Button::new()
                        .kind(Kind::Ghost)
                        .icon(Icon::Folder)
                        .label(SHOW_FOLDER)
                        .show(ui)
                        .clicked()
                        && let Phase::Saved(path) = &phase
                    {
                        show_folder = path.parent().map(std::path::Path::to_path_buf);
                    }
                    close |= Button::new()
                        .kind(Kind::Primary)
                        .label(DONE)
                        .show(ui)
                        .clicked();
                }
                Actions::Close => {
                    close |= Button::new()
                        .kind(Kind::Primary)
                        .label(CLOSE)
                        .show(ui)
                        .clicked();
                }
            })
            .show(ui, |ui| {
                // The later views keep at least the height of the choices, so the centred dialog does not move when
                // the view changes and a press on Cancel lands where the button was seen.
                if !matches!(phase, Phase::Form | Phase::Asking) {
                    ui.set_min_height(form_height);
                }
                match &phase {
                    Phase::Form | Phase::Asking => {
                        form(ui, &mut hide, asking);
                        seen_height = ui.min_rect().height();
                    }
                    Phase::Making(_) => busy(ui),
                    Phase::Saved(path) => saved(ui, path),
                    Phase::Failed(why) => failed(ui, why),
                }
            });
        self.hide = hide;
        self.form_height = seen_height;
        // Closing works at every point of the dialog: a Making that is closed leaves its job to finish in the
        // background, and an Asking that is closed drops the answer with it (B31).
        if close || out.close {
            self.open = false;
        }
        if save {
            self.ask(cx, &ctx);
        }
        if let Some(folder) = show_folder {
            open_folder(&ctx, &folder);
        }
    }

    /// Opens the save dialog at the file name the dialog proposes.
    fn ask(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context) {
        let ask = Ask::save(SAVE_TITLE, FILE_NAME, &["zip"], None);
        cx.shell.picker.ask(PICK_TAG, ask, Some(ctx.clone()));
        self.phase = Phase::Asking;
    }

    /// The save dialog's answer starts the report; a cancel goes back to the choices.
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        if self.phase == Phase::Asking {
            match cx.shell.picker.take(PICK_TAG) {
                Some(Reply::Chosen(path)) => self.make(cx, path),
                Some(Reply::Unavailable) => {
                    // The dialog's own words: the report is not written, not a pointer to a field (B32).
                    self.phase = Phase::Failed(NO_DIALOG_HERE.to_owned());
                }
                Some(Reply::Cancelled) => self.phase = Phase::Form,
                None => {}
            }
        }
        for ((), result) in self.job.finished(cx.jobs) {
            let Phase::Making(path) = self.phase.clone() else {
                continue;
            };
            self.phase = match result {
                Ok(out) if out.code == Some(0) => Phase::Saved(path),
                Ok(out) => Phase::Failed(super::shared::failure_of(&out)),
                Err(why) => Phase::Failed(why),
            };
        }
    }

    /// Starts `raul report bug -o <path>`, with `--hide-names` when the switch is on.
    fn make(&mut self, cx: &mut PageCx<'_>, path: PathBuf) {
        let mut words = vec!["report", "bug", "-o"];
        let shown = path.to_string_lossy().into_owned();
        words.push(&shown);
        if self.hide {
            words.push("--hide-names");
        }
        let command = Command::read("report-bug", 2, &words);
        match start(cx, &command) {
            Ok(id) => {
                self.job.add((), id);
                self.phase = Phase::Making(path);
            }
            Err(e) => self.phase = Phase::Failed(e.what.to_owned()),
        }
    }
}

/// The buttons a view of the dialog ends in.
#[derive(Clone, Copy)]
enum Actions {
    Form,
    Cancel,
    Saved,
    Close,
}

/// The choices: what goes in the zip, what stays out and whether names are hidden. While the save dialog is open, the
/// form is read-only, so a second ask cannot start (B49).
fn form(ui: &mut egui::Ui, hide: &mut bool, asking: bool) {
    Rows::new().spaced(true).show(ui, |ui| {
        Row::new()
            .name(WHAT_IN)
            .tags(true)
            .tags_slot(|ui| {
                ui.horizontal_wrapped(|ui| {
                    for label in [IN_VERSIONS, IN_SYSTEM, IN_MODS, IN_DOCTOR, IN_LOGS] {
                        Tag::new(label).show(ui);
                    }
                });
            })
            .show(ui);
        Row::new()
            .name(WHAT_OUT)
            .tags(true)
            .tags_slot(|ui| {
                for label in [OUT_GAME, OUT_KEY] {
                    Status::new().kind(StatusKind::Ok).label(label).show(ui);
                }
            })
            .show(ui);
        let toggled = Row::new()
            .name(HIDE)
            .sub(HIDE_NOTE)
            .click(!asking)
            .sw(true)
            .sw_slot(|ui| {
                Switch::new(hide, HIDE).dis(asking).show(ui);
            })
            .show(ui)
            .open;
        if toggled && !asking {
            *hide = !*hide;
        }
    });
}

fn busy(ui: &mut egui::Ui) {
    Status::new()
        .kind(StatusKind::Run)
        .label(BUSY_NOTE)
        .show(ui);
    Bar::new().tone(BarTone::Ind).show(ui);
}

fn saved(ui: &mut egui::Ui, path: &std::path::Path) {
    let name = path.file_name().map_or_else(
        || FILE_NAME.to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    Notice::new(NoticeKind::Ok, name)
        .inline(true)
        .details(SAVED_NOTE)
        .show(ui);
}

fn failed(ui: &mut egui::Ui, why: &str) {
    let said = super::shared::without_command_hints(why);
    Notice::new(NoticeKind::Err, said).inline(true).show(ui);
}

/// Opens `folder` in the file manager, through the system's opener for addresses. Every "open this folder" button
/// goes through here, so a path is always encoded the same way.
pub(super) fn open_folder(ctx: &egui::Context, folder: &std::path::Path) {
    ctx.open_url(egui::OpenUrl::new_tab(folder_url(folder)));
}

/// The address of a folder as the browser or file manager opens it: each part of the path percent-encoded, so a
/// space or a `#` in a folder name survives; a Windows drive keeps its colon and becomes `file:///C:/…` (B44).
fn folder_url(folder: &std::path::Path) -> String {
    let text = folder.to_string_lossy().replace('\\', "/");
    let mut url = String::from("file://");
    if !text.starts_with('/') {
        url.push('/');
    }
    for ch in text.chars() {
        match ch {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' | '/' | ':' | '(' | ')' => {
                url.push(ch);
            }
            _ => {
                let mut part = [0_u8; 4];
                for byte in ch.encode_utf8(&mut part).as_bytes() {
                    let _ = write!(url, "%{byte:02X}");
                }
            }
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A path the person chose can hold anything: what the browser would misread is encoded (B44).
    #[test]
    fn the_folder_address_encodes_the_marks_a_browser_misreads() {
        assert_eq!(
            folder_url(std::path::Path::new("/users/a b/raul")),
            "file:///users/a%20b/raul"
        );
        assert_eq!(
            folder_url(std::path::Path::new("/users/x#y/folder (1)")),
            "file:///users/x%23y/folder%20(1)"
        );
        assert_eq!(
            folder_url(std::path::Path::new("C:\\Users\\Player")),
            "file:///C:/Users/Player"
        );
        assert_eq!(
            folder_url(std::path::Path::new("/users/pla\u{e9}yer")),
            "file:///users/pla%C3%A9yer"
        );
    }
}
