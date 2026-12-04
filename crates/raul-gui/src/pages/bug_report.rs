// SPDX-License-Identifier: GPL-3.0-only
//! The bug report of Settings (the demo's "Make a bug report"): what goes in and what stays out, a switch that hides
//! mod and plugin names, and "Save the zip", which asks where to save and runs `raul report bug -o <file>`. Nothing is
//! sent: the player attaches the file to an issue. The dialog is drawn over the page, like the shell's dialogs.

use super::PageCx;
use super::settings::{NOT_SAVED, Pending, error_block, start};
use crate::icons::Icon;
use crate::picker::{Ask, Reply};
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Row, Tone};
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

    /// Draws the dialog while it is open, and runs what it asks for.
    pub fn show(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        self.take_answers(cx);
        if !self.open {
            return;
        }
        let t = theme::display(ctx).tokens();
        let frame = egui::Frame::new()
            .fill(t.raise.color())
            .corner_radius(20)
            .inner_margin(egui::Margin::symmetric(22, 20));
        let mut save = false;
        let mut close = false;
        let mut show_folder = None;
        let modal = egui::Modal::new(egui::Id::unique(("settings", "bug-report")))
            .frame(frame)
            .backdrop_color(egui::Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_width(760.0_f32.min(ui.ctx().content_rect().width() - 70.0));
                let asking = self.phase == Phase::Asking;
                if !matches!(self.phase, Phase::Form | Phase::Asking) {
                    ui.set_min_height(self.form_height);
                }
                match self.phase.clone() {
                    Phase::Form | Phase::Asking => {
                        self.form(ui, &mut save, &mut close, asking);
                        self.form_height = ui.min_rect().height();
                    }
                    Phase::Making(_) => {
                        busy(ui, &t, &mut close);
                    }
                    Phase::Saved(path) => {
                        saved(ui, &t, &path, &mut show_folder, &mut close);
                    }
                    Phase::Failed(why) => {
                        failed(ui, &t, &why, &mut close);
                    }
                }
            });
        if modal.should_close() {
            close = true;
        }
        // Closing works at every point of the dialog: a Making that is closed leaves its job to finish in the
        // background, and an Asking that is closed drops the answer with it (B31).
        if close {
            self.open = false;
        }
        if save {
            self.ask(cx, ctx);
        }
        if let Some(folder) = show_folder {
            open_folder(ctx, &folder);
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
                Ok(out) => Phase::Failed(super::settings::failure_of(&out)),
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

    /// The choices. While the save dialog is open, the form is read-only, so a second ask cannot start (B49).
    fn form(&mut self, ui: &mut egui::Ui, save: &mut bool, close: &mut bool, asking: bool) {
        ui.add(
            egui::Label::new(
                egui::RichText::new(TITLE)
                    .text_style(crate::theme::title_style())
                    .size(crate::theme::base(ui.ctx()) * 1.25),
            )
            .selectable(true),
        );
        ui.add_space(12.0);
        let mut hide = self.hide;
        Row {
            title: WHAT_IN,
            sub: None,
            selected: false,
        }
        .show(ui, |ui| {
            for label in [IN_LOGS, IN_DOCTOR, IN_MODS, IN_SYSTEM, IN_VERSIONS] {
                widgets::tag(ui, Tone::Neutral, label);
            }
        });
        Row {
            title: WHAT_OUT,
            sub: None,
            selected: false,
        }
        .show(ui, |ui| {
            widgets::tag_icon(ui, Tone::Ok, Some(Icon::Lock), OUT_KEY);
            widgets::tag_icon(ui, Tone::Ok, Some(Icon::Lock), OUT_GAME);
        });
        Row {
            title: HIDE,
            sub: Some(HIDE_NOTE),
            selected: false,
        }
        .show(ui, |ui| {
            // Read-only while the save dialog is open, so the form cannot change under the answer (B49).
            ui.add_enabled_ui(!asking, |ui| {
                widgets::switch(ui, &mut hide, HIDE);
            });
        });
        self.hide = hide;
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_enabled_ui(!asking, |ui| {
                    if widgets::button_icon(ui, ButtonKind::Primary, Some(Icon::Archive), SAVE_ZIP)
                        .clicked()
                    {
                        *save = true;
                    }
                    if widgets::button(ui, ButtonKind::Quiet, CANCEL).clicked() {
                        *close = true;
                    }
                });
            });
        });
    }
}

fn busy(ui: &mut egui::Ui, t: &Tokens, close: &mut bool) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(BUSY_TITLE)
                .text_style(crate::theme::title_style())
                .size(crate::theme::base(ui.ctx()) * 1.25),
        )
        .selectable(true),
    );
    ui.add_space(12.0);
    // The working card's turning mark shows the save is on its way, not frozen (B31).
    crate::blocks::working_card(ui, t, BUSY_NOTE, None);
    // A save that takes a while can be left: Cancel closes the dialog, the save goes on unseen (B31).
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, ButtonKind::Quiet, CANCEL).clicked() {
                *close = true;
            }
        });
    });
}

fn saved(
    ui: &mut egui::Ui,
    t: &Tokens,
    path: &std::path::Path,
    show_folder: &mut Option<PathBuf>,
    close: &mut bool,
) {
    let name = path.file_name().map_or_else(
        || FILE_NAME.to_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    ui.add(
        egui::Label::new(
            egui::RichText::new(SAVED_TITLE)
                .text_style(crate::theme::title_style())
                .size(crate::theme::base(ui.ctx()) * 1.25),
        )
        .selectable(true),
    );
    ui.add_space(12.0);
    ui.label(egui::RichText::new(name).strong().color(t.text.color()));
    ui.label(egui::RichText::new(SAVED_NOTE).color(t.muted.color()));
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, ButtonKind::Primary, DONE).clicked() {
                *close = true;
            }
            if widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Folder), SHOW_FOLDER)
                .clicked()
            {
                *show_folder = path.parent().map(std::path::Path::to_path_buf);
            }
        });
    });
}

fn failed(ui: &mut egui::Ui, t: &Tokens, why: &str, close: &mut bool) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(FAILED_TITLE)
                .text_style(crate::theme::title_style())
                .size(crate::theme::base(ui.ctx()) * 1.25),
        )
        .selectable(true),
    );
    ui.add_space(12.0);
    error_block(ui, t, &NOT_SAVED, Some(why));
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, ButtonKind::Primary, CLOSE).clicked() {
                *close = true;
            }
        });
    });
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
