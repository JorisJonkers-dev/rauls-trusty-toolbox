// SPDX-License-Identifier: GPL-3.0-only
//! The old shell's helpers the pages still draw with: the error widget and its copied text, the About dialog, Raul's
//! line, section labels and a few buttons. They go as the pages that use them move to `crate::ui`.

use crate::catalogue as msg;
use crate::dialog::Dialog;
use crate::theme::{self, Tokens};
use eframe::egui::{self, Color32, RichText, Stroke};
use raul_ui_model::pages::Severity;
use std::path::PathBuf;

/// The About dialog: what the Toolbox is, its own version, and every bundled asset with its licence (UI-RULES L1).
pub fn about() -> Dialog {
    let mut body = vec![
        msg::ABOUT_BODY.to_owned(),
        format!("{} {}", msg::ABOUT_VERSION, raul_core::build_info::label()),
        msg::ABOUT_ASSETS.to_owned(),
    ];
    body.extend(
        crate::fonts::NOTICES
            .iter()
            .map(|n| format!("{}, {}, {}", n.name, n.license, n.source)),
    );
    Dialog::info("about", msg::ABOUT_TITLE, body)
}

/// The colour of a severity (UI-RULES C3).
pub fn severity_colour(t: &Tokens, s: Severity) -> Color32 {
    match s {
        Severity::Info => t.info.color(),
        Severity::Warning => t.warn.color(),
        Severity::Problem => t.err.color(),
    }
}

/// A hairline across the available width (UI-RULES A2).
pub fn hairline(ui: &mut egui::Ui, t: &Tokens) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, t.line.color());
}

/// A section label: small uppercase text with the amber bracket tick (UI-RULES A4). The text is stored as written;
/// the uppercase is applied here.
pub fn section_label(ui: &mut egui::Ui, t: &Tokens, text: &str, tick: bool) {
    ui.horizontal(|ui| {
        if tick {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(9.0, 8.0), egui::Sense::hover());
            let stroke = Stroke::new(2.0, t.brand.color());
            let p = ui.painter();
            p.line_segment([rect.left_bottom(), rect.left_top()], stroke);
            p.line_segment(
                [rect.left_top(), rect.left_top() + egui::vec2(9.0, 0.0)],
                stroke,
            );
        }
        ui.label(
            RichText::new(text.to_uppercase())
                .text_style(theme::section_style())
                .color(t.muted.color())
                .extra_letter_spacing(1.2),
        );
    });
}

/// A primary button: accent fill (UI-RULES T3).
pub fn primary_button<'a>(t: &Tokens, text: &'a str) -> egui::Button<'a> {
    egui::Button::new(
        RichText::new(text)
            .color(t.on_accent.color())
            .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
    )
    .fill(t.accent.color())
    .stroke(Stroke::new(1.0, t.accent.color()))
}

/// A danger button: red text and border (UI-RULES T3).
pub fn danger_button<'a>(t: &Tokens, text: &'a str) -> egui::Button<'a> {
    egui::Button::new(RichText::new(text).color(t.err.color()))
        .fill(t.raise.color())
        .stroke(Stroke::new(1.0, t.err.color()))
}

/// The `raul` command an action runs, in monospace, so it can be typed in a terminal (UI-RULES G6).
pub fn command_line(ui: &mut egui::Ui, t: &Tokens, command: &str) {
    egui::Frame::new()
        .fill(t.bg.color())
        .stroke(Stroke::new(1.0, t.line.color()))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(RichText::new(command).monospace().color(t.text.color())).wrap(),
            );
        });
}

/// The text an error's "Copy details" button puts on the clipboard: the shared shape of
/// [`raul_ui_model::copy_details`], with this build's version and the system it runs on.
pub fn copy_text(doing: &str, title: &str, detail: &str) -> String {
    let system = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    raul_ui_model::copy_details(
        doing,
        title,
        detail,
        &raul_core::build_info::label(),
        &system,
        home().as_deref(),
    )
}

/// The user's home folder; `None` when the system does not say. Copied details write it as `~`, and the real window
/// looks for downloads in it ([`crate::pages::ShellState::home`]).
pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|h| !h.as_os_str().is_empty())
}

/// `line` without the command a tool names at its start (`raul update check: the list could not be read` shows as
/// `the list could not be read`); the copied details keep the whole line.
pub(crate) fn without_command(line: &str) -> &str {
    let mut words = line.split_whitespace();
    if matches!(words.next(), Some("raul" | "nvmod"))
        && let Some((_, rest)) = line.split_once(": ")
    {
        return rest;
    }
    line
}

/// An error anywhere in the window (UI-RULES W3, G4): what was being done, what went wrong, its detail lines as
/// selectable text, and a "Copy details" button that puts the plain, complete text on the clipboard.
///
/// A short error block, a dialog, the status line and a failed job all draw through here, so every one of them can
/// be read with the mouse and the keyboard and copied the same way. `what` is what was being done, `title` what
/// went wrong, and `detail` its lines.
pub fn error_widget(ui: &mut egui::Ui, t: &Tokens, what: &str, title: &str, detail: &str) {
    error_widget_copying(ui, t, what, title, detail, detail);
}

/// [`error_widget`] where the text on the clipboard (`copied`) is not the text on screen (`detail`): for a raw
/// line that is useful in a bug report but means nothing to the player.
pub fn error_widget_copying(
    ui: &mut egui::Ui,
    t: &Tokens,
    what: &str,
    title: &str,
    detail: &str,
    copied: &str,
) {
    crate::blocks::error_card(ui, t, what, title, detail, copied);
}

/// Raul's one short line, only in calm places: the wizard, the Home launch panel and all-clear states (UI-RULES G5).
/// `line` is one of the catalogue's `RAUL_*` strings.
pub fn raul_line(ui: &mut egui::Ui, t: &Tokens, line: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(msg::RAUL.to_uppercase())
                .text_style(theme::section_style())
                .color(t.brand.color())
                .extra_letter_spacing(1.2),
        );
        ui.label(RichText::new(line).color(t.muted.color()));
    });
}
