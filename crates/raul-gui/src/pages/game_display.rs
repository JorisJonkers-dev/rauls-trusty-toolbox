// SPDX-License-Identifier: GPL-3.0-only
//! The "Game settings for <profile>" card of Settings: the Profile's window size, V-sync and frame rate cap.
//!
//! Each control saves when it is changed (UI-RULES T6), through `raul display set`; the card reads the settings with
//! `raul display show` and shows what the game files have. The status line says what was saved, since the shell draws
//! no toasts yet. The history model (`raul_core::history`) keeps the Profile's mod and plugin files in its journal and
//! has no place for the game's ini files, so a display change is not a version of its own.

use super::PageCx;
use super::settings::{Pending, error_block, failure_of, section, settle, start, switch_row};
use crate::theme::Tokens;
use crate::widgets::{self, Row};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::display::{
    Doc, Settings, frame_rate_arg, frame_rate_choices, frame_rate_text, parse, resolution_choices,
    set_command, show_command, size_text,
};
use raul_ui_model::pages::settings::Fetch;
use raul_ui_service::Output;

crate::texts!(TEXTS {
    TITLE = "Game settings for {profile}";
    TITLE_NO_PROFILE = "Game settings";
    LABEL_RESOLUTION = "Resolution";
    HINT_RESOLUTION = "The size of the game window";
    LABEL_VSYNC = "V-sync";
    HINT_VSYNC = "Waits for the screen's refresh. Stops tearing, adds a little delay.";
    LABEL_FRAME_RATE = "Frame rate";
    HINT_FRAME_RATE = "Frames a second at most";
    NOT_SET = "Not set";
    READING = "Reading the game settings";
    NO_INSTANCE = "Choose a storage folder first; the game settings belong to its Profile.";
    SAVING = "Saving";
    SAVED_RESOLUTION = "Resolution set to {value}.";
    SAVED_VSYNC_ON = "V-sync turned on.";
    SAVED_VSYNC_OFF = "V-sync turned off.";
    SAVED_FRAME_RATE = "Frame rate set to {value}.";
    RETRY = "Try again";
});

crate::errors!(ERRORS {
    UNREADABLE = (
        "The game settings could not be read",
        "Nothing changed. The line below says why."
    );
    NOT_SAVED = (
        "The game setting was not saved",
        "Nothing changed. The line below says why."
    );
});

/// What a running job is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Read,
    Resolution(u32, u32),
    Vsync(bool),
    FrameRate(u32),
}

/// The card's state: what the files have, and the save that is running.
#[derive(Debug, Default)]
pub struct GameDisplay {
    doc: Fetch<Doc>,
    pending: Pending<Job>,
    failed: Option<String>,
    loaded: bool,
}

impl GameDisplay {
    /// The card with `doc` already read, as a fixture shows it.
    pub fn with(doc: Doc) -> Self {
        Self {
            doc: Fetch::Ready(doc),
            loaded: true,
            ..Self::default()
        }
    }

    /// Whether a change is being saved.
    pub fn saving(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Reads the settings again the next time the card is drawn (the Profile or the Instance may have changed).
    pub fn refresh(&mut self) {
        if !self.saving() && !self.doc.is_pending() {
            self.doc = Fetch::Idle;
        }
    }

    fn load(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        match start(cx, &show_command(instance)) {
            Ok(id) => {
                self.pending.add(Job::Read, id);
                self.doc = Fetch::Loading;
                if !self.loaded {
                    self.loaded = true;
                    settle(cx.jobs);
                }
            }
            Err(e) => self.doc = Fetch::Failed(e.what.to_owned()),
        }
    }

    fn save(&mut self, cx: &mut PageCx<'_>, instance: &str, job: Job) {
        let (flag, value) = match job {
            Job::Resolution(w, h) => ("--resolution", format!("{w}x{h}")),
            Job::Vsync(on) => ("--vsync", if on { "on" } else { "off" }.to_owned()),
            Job::FrameRate(cap) => ("--frame-rate", frame_rate_arg(cap)),
            Job::Read => return,
        };
        match start(cx, &set_command(instance, flag, &value)) {
            Ok(id) => {
                self.pending.add(job, id);
                self.failed = None;
            }
            Err(e) => self.failed = Some(e.what.to_owned()),
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match (job, answer(&result)) {
                (Job::Read, Ok(doc)) => self.doc = Fetch::Ready(doc),
                (Job::Read, Err(why)) => self.doc = Fetch::Failed(why),
                (job, Ok(doc)) => {
                    cx.shell.status = Some(saved_text(job));
                    self.failed = None;
                    self.doc = Fetch::Ready(doc);
                }
                (_, Err(why)) => self.failed = Some(why),
            }
        }
    }

    /// Draws the card. `instance` is the Instance folder, when it is known.
    pub fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, instance: Option<&str>) {
        if self.doc == Fetch::Idle
            && let Some(instance) = instance
        {
            self.load(cx, instance);
        }
        self.take_answers(cx);
        let t = *cx.tokens;
        let profile = self.doc.ready().and_then(|d| d.profile.clone());
        let title = profile.map_or_else(
            || TITLE_NO_PROFILE.to_owned(),
            |p| TITLE.replace("{profile}", &p),
        );
        let mut change = None;
        section(ui, "display", &title, |ui| match (&self.doc, instance) {
            (_, None) => {
                ui.label(RichText::new(NO_INSTANCE).color(t.muted.color()));
            }
            (Fetch::Idle | Fetch::Loading, _) => {
                ui.label(RichText::new(READING).color(t.muted.color()));
            }
            (Fetch::Failed(why), _) => {
                error_block(ui, &t, &UNREADABLE, Some(why));
                if ui.button(RETRY).clicked() {
                    change = Some(None);
                }
            }
            (Fetch::Ready(doc), _) => {
                if let Some(e) = &doc.error {
                    error_block(ui, &t, &UNREADABLE, Some(&e.message));
                    return;
                }
                let s = doc.settings.unwrap_or_default();
                let busy = !self.pending.is_empty();
                change = rows(ui, &t, &s, busy).map(Some);
                if let Some(why) = &self.failed {
                    error_block(ui, &t, &NOT_SAVED, Some(why));
                }
            }
        });
        match (change, instance) {
            (Some(Some(job)), Some(instance)) => self.save(cx, instance, job),
            (Some(None), _) => self.doc = Fetch::Idle,
            _ => {}
        }
    }
}

/// The three rows. Returns the change made this frame.
fn rows(ui: &mut egui::Ui, t: &Tokens, s: &Settings, busy: bool) -> Option<Job> {
    let mut change = None;
    ui.add_enabled_ui(!busy, |ui| {
        let current = s.width.zip(s.height);
        Row {
            title: LABEL_RESOLUTION,
            sub: Some(HINT_RESOLUTION),
            selected: false,
        }
        .show(ui, |ui| {
            let shown = current.map_or_else(|| NOT_SET.to_owned(), |(w, h)| size_text(w, h));
            egui::ComboBox::from_id_salt("display-resolution")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    for (w, h) in resolution_choices(current) {
                        let picked = current == Some((w, h));
                        if ui.selectable_label(picked, size_text(w, h)).clicked() && !picked {
                            change = Some(Job::Resolution(w, h));
                        }
                    }
                })
                .response
                .accessible_name(LABEL_RESOLUTION);
        });
        ui.add_space(widgets::sizes::ROWS_GAP);

        let mut on = s.vsync.unwrap_or(false);
        let before = on;
        switch_row(ui, LABEL_VSYNC, HINT_VSYNC, &mut on);
        if on != before {
            change = Some(Job::Vsync(on));
        }

        Row {
            title: LABEL_FRAME_RATE,
            sub: Some(HINT_FRAME_RATE),
            selected: false,
        }
        .show(ui, |ui| {
            let choices = frame_rate_choices(s.frame_rate_cap);
            let labels: Vec<String> = choices.iter().map(|c| frame_rate_text(*c)).collect();
            let selected = s
                .frame_rate_cap
                .and_then(|c| choices.iter().position(|x| *x == c))
                .unwrap_or(usize::MAX);
            if let Some(i) = widgets::segmented(ui, &labels, selected)
                && Some(choices[i]) != s.frame_rate_cap
            {
                change = Some(Job::FrameRate(choices[i]));
            }
        });
        ui.add_space(widgets::sizes::ROWS_GAP);
    });
    let _ = t;
    change
}

fn saved_text(job: Job) -> String {
    match job {
        Job::Resolution(w, h) => SAVED_RESOLUTION.replace("{value}", &size_text(w, h)),
        Job::Vsync(true) => SAVED_VSYNC_ON.to_owned(),
        Job::Vsync(false) => SAVED_VSYNC_OFF.to_owned(),
        Job::FrameRate(c) => SAVED_FRAME_RATE.replace("{value}", &frame_rate_text(c)),
        Job::Read => String::new(),
    }
}

/// The document a finished job printed, or why it has none.
fn answer(result: &Result<Output, String>) -> Result<Doc, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    let doc = parse(&out.stdout).map_err(|_| failure_of(out))?;
    match doc.error {
        Some(e) => Err(e.message),
        None => Ok(doc),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::unnecessary_wraps)]
    fn out(stdout: &str, code: i64) -> Result<Output, String> {
        Ok(Output {
            code: Some(code),
            stdout: stdout.to_owned(),
            stderr: String::new(),
        })
    }

    #[test]
    fn a_refusal_is_the_card_error_and_a_document_its_settings() {
        let ok = r#"{"contract":"raul-display","profile":"Default","settings":{"width":1920,"height":1080,"fullscreen":null,"vsync":true,"frame_rate_cap":null},"changed":true,"error":null}"#;
        assert_eq!(
            answer(&out(ok, 0)).unwrap().settings.unwrap().width,
            Some(1920)
        );
        let refused = r#"{"contract":"raul-display","profile":"Default","settings":null,"changed":false,"error":{"code":"no-file","message":"start the game once"}}"#;
        assert_eq!(answer(&out(refused, 2)), Err("start the game once".into()));
        assert!(answer(&out("nope", 1)).is_err());
    }

    #[test]
    fn the_status_line_says_what_was_saved() {
        assert_eq!(
            saved_text(Job::Resolution(2560, 1440)),
            "Resolution set to 2560 x 1440."
        );
        assert_eq!(
            saved_text(Job::FrameRate(0)),
            "Frame rate set to Unlimited."
        );
        assert_eq!(saved_text(Job::Vsync(true)), "V-sync turned on.");
    }
}
