// SPDX-License-Identifier: GPL-3.0-only
//! The LOD settings view: how distant land is built for the Instance's Profile, reached from the LOD page (own
//! route, no sidebar entry).
//!
//! The Fine-tune card holds the settings the quality presets stand for; the
//! per-level terrain settings and the git folder switch sit behind an "Advanced settings" disclosure that is closed
//! on every visit, repeats the warning, and unlocks only after a one-time "I understand" (kept in the app's own
//! preferences, not in the LOD settings). Each field saves when it is left (UI-RULES T6) through
//! `raul lod settings set` or `unset`; Restore defaults asks once (T4) and keeps a restore point that Undo restore
//! puts back until the next change.

use super::home::{Mark, mark};
use super::settings::{
    NO_ANSWER, Pending, READ_TIMEOUT, Visits, error_block, failure_of, read_timed_out, start,
    waiting,
};
use super::{Fixture, Page, PageCx};
use crate::catalogue::ErrorText;
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::shell;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind};
use eframe::egui::{self, RichText};
use raul_drivers::lod::settings::{catalogue as opt, descriptor};
use raul_ui_model::pages::lod_quality::{
    TEXTURE_SIZES, TREE_DENSITIES, TREE_DENSITY_KEY, density_choice, preset_of, size_text,
    texture_commands, texture_size, tree_density,
};
use raul_ui_model::pages::lod_settings::{
    Busy, Doc, Field, Kind, OptionRow, State, Warning, parse, reset_command, show_command, text_of,
    undo_command,
};
use raul_ui_model::pages::settings::{Command, Fetch, Save};
use raul_ui_model::pages::{Flow, PageId, Severity, View};
use raul_ui_service::Output;
use serde_json::{Value, json};

crate::texts!(TEXTS {
    TITLE = "LOD settings";
    STATE_SAVES = "Changes save when you leave a field";
    STATE_USED_NEXT = "{quality} · used by the next build";
    SECTION_FINE_TUNE = "Fine-tune";
    TEXTURE_TITLE = "Texture size";
    TEXTURE_SUB = "Bigger looks sharper and uses more video memory.";
    CUSTOM = "Custom";
    TREES_TITLE = "Tree density";
    TREES_SUB = "Trees and big shrubs in the distance.";
    DONE = "Done";
    TEXTURE_SET = "Texture size set to {value}.";
    TEXTURE_NOT_SET = "The texture size was not changed";
    STATE_READING = "Reading the LOD settings";
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_UNREADABLE = "The LOD settings could not be read";
    STATE_SAVING = "Saving";
    NO_INSTANCE = "Choose a storage folder in Settings first; the LOD settings belong to its Instance.";
    OPEN_SETTINGS = "Open Settings";
    WARNING_WORD = "Warning";
    BANNER = "These settings change how distant land is built. The defaults match the game's own LOD. Change them only if you know what each one does. Wrong values can leave LOD missing, slow or broken in the game. Restore defaults undoes every change on this page.";
    RUN_NOTE = "A run is in progress. Changes apply to the next run.";
    SECTION_ADVANCED = "Advanced settings";
    UNDERSTAND = "I understand that wrong values can leave distant land missing, slow or broken.";
    LOCKED = "Tick the box above to change these settings.";
    LEVEL = "Terrain level {n}";
    DEFAULT_IS = "Default: {value}";
    DEFAULT_RUN_TIME = "Default: decided at run time";
    DEFAULT_EMPTY = "Default: none";
    LIST_HINT = "Separate names with commas";
    SCALES_HINT = "Record id and number, like 0012AB34=2, with commas between";
    MARK_SET = "Changed";
    MARK_SAVING = "Saving";
    MARK_NOT_SAVED = "Not saved";
    PREFS_NOT_SAVED = "The preference was not saved. The box is ticked for this visit only.";
    TEXTURE_RUNNING = "The texture size is already being changed.";
    SAVED = "Setting saved.";
    RESTORE = "Restore defaults";
    RESTORE_TITLE = "Restore the default LOD settings?";
    RESTORE_COST = "Every changed LOD setting goes back to its default, also one you set to the default value. Allow output in a git folder stays as it is. The next generation builds the LOD again. Undo restore brings the settings back.";
    RESTORE_COST_AGAIN = "Every changed LOD setting goes back to its default, also one you set to the default value. Allow output in a git folder stays as it is. The next generation builds the LOD again. The settings the last restore kept are replaced by these.";
    RESTORE_CHANGES = "These change:";
    RESTORED = "Default LOD settings restored.";
    UNDO = "Undo restore";
    UNDONE = "LOD settings put back.";
    BACK_TO_LOD = "Back to LOD";
    RETRY = "Try again";
    WARN_UNKNOWN_WORLD = "No plugin defines this world, so nothing is built for it.";
    WARN_WORLDS_UNCHECKED = "The worlds could not be checked against the plugins.";
    WARN_PLUGIN_NOT_ACTIVE = "This plugin is not active, so building LOD stops with an error.";
    WARN_NO_OBJECT_LEFT = "Every plugin in Only these plugins is also left out, so no object enters object LOD.";
    WARN_UNKNOWN = "This setting requires attention.";
    LABEL_WORLDS = opt::WORLDS;
    HELP_WORLDS = opt::WORLDS_HELP;
    LABEL_EXCLUDE_PLUGINS = opt::EXCLUDE_PLUGINS;
    HELP_EXCLUDE_PLUGINS = opt::EXCLUDE_PLUGINS_HELP;
    LABEL_ONLY_PLUGINS = opt::ONLY_PLUGINS;
    HELP_ONLY_PLUGINS = opt::ONLY_PLUGINS_HELP;
    LABEL_EXCLUDE_RECORDS = opt::EXCLUDE_RECORDS;
    HELP_EXCLUDE_RECORDS = opt::EXCLUDE_RECORDS_HELP;
    LABEL_EXCLUDE_MODELS = opt::EXCLUDE_MODELS;
    HELP_EXCLUDE_MODELS = opt::EXCLUDE_MODELS_HELP;
    LABEL_TERRAIN = opt::TERRAIN;
    HELP_TERRAIN = opt::TERRAIN_HELP;
    LABEL_LAND_TEXTURES = opt::LAND_TEXTURES;
    HELP_LAND_TEXTURES = opt::LAND_TEXTURES_HELP;
    LABEL_WATER = opt::WATER;
    HELP_WATER = opt::WATER_HELP;
    LABEL_OBJECTS = opt::OBJECTS;
    HELP_OBJECTS = opt::OBJECTS_HELP;
    LABEL_TREES = opt::TREES;
    HELP_TREES = opt::TREES_HELP;
    LABEL_THREADS = opt::THREADS;
    HELP_THREADS = opt::THREADS_HELP;
    LABEL_MEMORY = opt::MEMORY;
    HELP_MEMORY = opt::MEMORY_HELP;
    LABEL_ALLOW_IN_REPO = opt::ALLOW_IN_REPO;
    HELP_ALLOW_IN_REPO = opt::ALLOW_IN_REPO_HELP;
    LABEL_QUALITY = opt::QUALITY;
    HELP_QUALITY = opt::QUALITY_HELP;
    LABEL_MAX_VERTICES = opt::MAX_VERTICES;
    HELP_MAX_VERTICES = opt::MAX_VERTICES_HELP;
    LABEL_DIFFUSE_SIZE = opt::DIFFUSE_SIZE;
    HELP_DIFFUSE_SIZE = opt::DIFFUSE_SIZE_HELP;
    LABEL_NORMAL_SIZE = opt::NORMAL_SIZE;
    HELP_NORMAL_SIZE = opt::NORMAL_SIZE_HELP;
    LABEL_DROP_UNDER_TERRAIN = opt::DROP_UNDER_TERRAIN;
    HELP_DROP_UNDER_TERRAIN = opt::DROP_UNDER_TERRAIN_HELP;
    LABEL_DROP_UNDER_WATER = opt::DROP_UNDER_WATER;
    HELP_DROP_UNDER_WATER = opt::DROP_UNDER_WATER_HELP;
});

crate::errors!(ERRORS {
    UNREADABLE = (
        "The LOD settings could not be read",
        "Nothing changed. The line below says why."
    );
    NOT_SAVED = (
        "That setting was not saved",
        "Nothing changed. The line below says why."
    );
    TEXTURE_FAILED = (
        "The texture size was not changed",
        "Some levels may have changed. The line below says why."
    );
    NOT_RESTORED = (
        "The settings were not changed",
        "Nothing changed. The line below says why."
    );
});

const RESTORE_DIALOG: &str = "lod-settings-restore";

/// The LOD settings view.
#[derive(Debug, Default)]
pub struct LodSettings {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    /// The "I understand" preference was read (fixtures set it themselves).
    prefs_read: bool,
    /// The texture settings still to write, in order, and the size they set.
    queue: std::collections::VecDeque<Command>,
    texture: Option<u32>,
    /// Why the last texture size change did not work.
    texture_problem: Option<String>,
    /// Set when the "I understand" preference could not be written; the box stays ticked for this visit only.
    prefs_note: bool,
    /// When the wait for the read of the settings started, so a read that never answers becomes the error state
    /// instead of an endless spinner.
    waiting_since: Option<std::time::Instant>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Show,
    Save(usize),
    Restore,
    Undo,
    Texture,
}

impl LodSettings {
    /// The view in `state`, as a fixture shows it.
    pub fn with(state: State) -> LodSettings {
        LodSettings {
            state,
            prefs_read: true,
            ..LodSettings::default()
        }
    }

    fn run(&mut self, cx: &mut PageCx<'_>, job: Job, command: &Command) -> bool {
        match start(cx, command) {
            Ok(id) => {
                self.pending.add(job, id);
                true
            }
            Err(e) => {
                let why = e.what.to_owned();
                match job {
                    Job::Show => self.state.doc = Fetch::Failed(why),
                    Job::Save(i) => {
                        if let Some(f) = self.state.fields.get_mut(i) {
                            f.save = Save::Failed(why);
                        }
                    }
                    Job::Restore | Job::Undo => self.state.problem = Some(why),
                    Job::Texture => {
                        self.queue.clear();
                        self.texture = None;
                        self.texture_problem = Some(why);
                    }
                }
                false
            }
        }
    }

    fn load(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        // No settle: the first frame shows the waiting card and the read lands a frame later, instead of holding
        // the UI thread for up to 200 ms.
        if self.run(cx, Job::Show, &show_command(instance)) {
            self.state.doc = Fetch::Loading;
        }
    }

    /// A read that outlives [`READ_TIMEOUT`] becomes the error state, whose Try again starts a new read; a late
    /// answer still lands and mends the page. Reports whether the timeout fired just now.
    fn read_timeout(&mut self, now: std::time::Instant) -> bool {
        let Some(started) = self.waiting_since else {
            return false;
        };
        if !read_timed_out(started, now) {
            return false;
        }
        self.waiting_since = None;
        self.state.doc = Fetch::Failed(NO_ANSWER.to_owned());
        true
    }

    fn save(&mut self, cx: &mut PageCx<'_>, i: usize, instance: &str) {
        // The shell moved to another Instance: the save would land in the old one, so it does not happen.
        if cx.shell.instance.as_deref() != Some(instance) {
            return;
        }
        let Some(command) = self.state.fields.get(i).map(|f| f.command(instance)) else {
            return;
        };
        if self.run(cx, Job::Save(i), &command)
            && let Some(f) = self.state.fields.get_mut(i)
        {
            f.save = Save::Saving;
        }
    }

    /// Writes the texture size of every level, one command after the other.
    fn set_texture(&mut self, cx: &mut PageCx<'_>, instance: &str, size: u32) {
        if self.texture.is_some() {
            // Said, not dropped: a change is already running (a click can slip through in the frame it starts).
            cx.shell.status = Some(TEXTURE_RUNNING.to_owned());
            // The status bar shows the running job instead while one runs: the toast is what is read then.
            cx.shell.toast(TEXTURE_RUNNING);
            return;
        }
        if cx.shell.instance.as_deref() != Some(instance) {
            return;
        }
        // A new attempt starts without the last one's error.
        self.texture_problem = None;
        self.queue = texture_commands(instance, size).into();
        self.texture = Some(size);
        self.next_texture(cx);
    }

    fn next_texture(&mut self, cx: &mut PageCx<'_>) {
        if let Some(command) = self.queue.pop_front() {
            self.run(cx, Job::Texture, &command);
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            if job == Job::Texture {
                match answer(&result) {
                    Ok(d) if d.error.is_none() && self.queue.is_empty() => {
                        self.texture_problem = None;
                        self.state.take(d);
                        if let Some(size) = self.texture.take() {
                            cx.shell.status =
                                Some(TEXTURE_SET.replace("{value}", &size_text(size)));
                        }
                    }
                    Ok(d) if d.error.is_none() => self.next_texture(cx),
                    other => {
                        self.queue.clear();
                        self.texture = None;
                        self.texture_problem = Some(match other {
                            Ok(d) => d.error.map_or_else(String::new, |e| e.said()),
                            Err(why) => why,
                        });
                        self.state.doc = Fetch::Idle;
                    }
                }
                continue;
            }
            let doc = answer(&result);
            match job {
                Job::Show => match doc {
                    Ok(d) if d.error.is_none() => {
                        self.state.take(d);
                        // A read that works retires the last texture error: what is on screen is the file again.
                        self.texture_problem = None;
                    }
                    Ok(d) => {
                        self.state.doc =
                            Fetch::Failed(d.error.map_or_else(String::new, |e| e.said()));
                    }
                    Err(why) => self.state.doc = Fetch::Failed(why),
                },
                Job::Save(i) => match doc {
                    Ok(d) if d.error.is_none() => {
                        // Only the saved field takes the fresh value: a half-typed draft in another field
                        // survives the save.
                        self.state.take_saved(d, i);
                        self.texture_problem = None;
                        cx.shell.status = Some(SAVED.to_owned());
                    }
                    Ok(d) => {
                        if let Some(f) = self.state.fields.get_mut(i) {
                            f.save = Save::Refused(d.error.map_or_else(String::new, |e| e.said()));
                        }
                    }
                    Err(why) => {
                        if let Some(f) = self.state.fields.get_mut(i) {
                            f.save = Save::Failed(why);
                        }
                    }
                },
                Job::Texture => {}
                Job::Restore | Job::Undo => {
                    self.state.busy = Busy::Idle;
                    match doc {
                        Ok(d) if d.error.is_none() => {
                            self.state.take(d);
                            self.state.problem = None;
                            cx.shell.status = Some(
                                if job == Job::Restore {
                                    RESTORED
                                } else {
                                    UNDONE
                                }
                                .to_owned(),
                            );
                        }
                        Ok(d) => {
                            self.state.problem =
                                Some(d.error.map_or_else(String::new, |e| e.said()));
                        }
                        Err(why) => self.state.problem = Some(why),
                    }
                }
            }
        }
    }

    /// Restore defaults asks once, listing what changes (UI-RULES T4).
    fn ask_restore(&mut self, cx: &mut PageCx<'_>) {
        let names: Vec<String> = self
            .state
            .restorable()
            .iter()
            .map(|k| shown_name(k))
            .collect();
        let cost = if self.state.can_undo() {
            RESTORE_COST_AGAIN
        } else {
            RESTORE_COST
        };
        let mut dialog = Dialog::confirm(RESTORE_DIALOG, RESTORE_TITLE, cost, RESTORE);
        dialog.body.push(RESTORE_CHANGES.to_owned());
        dialog.body.push(names.join(", "));
        if let Some(instance) = &self.state.instance {
            dialog = dialog.with_command(reset_command(instance).shown());
        }
        cx.dialogs.open(dialog);
    }

    fn read_prefs(&mut self, cx: &PageCx<'_>) {
        if self.prefs_read {
            return;
        }
        self.prefs_read = true;
        if let Some(path) = cx.jobs.context().settings_file() {
            self.state.understood |=
                raul_core::update::Settings::load(&path).lod_advanced_understood;
        }
    }

    fn understood_now(&mut self, cx: &PageCx<'_>) {
        self.state.understood = true;
        if let Some(path) = cx.jobs.context().settings_file() {
            let mut prefs = raul_core::update::Settings::load(&path);
            prefs.lod_advanced_understood = true;
            // The box stays ticked for this visit even when the preference cannot be written; the note says so.
            self.prefs_note = prefs.save(&path).is_err();
        }
    }
}

/// The document a finished `raul lod settings` command printed; a refusal is a document too.
fn answer(result: &Result<Output, String>) -> Result<Doc, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    parse(&out.stdout).map_err(|_| failure_of(out))
}

/// The name a view shows for `key`: its label, with the level for a per-level option.
fn shown_name(key: &str) -> String {
    let label = descriptor(key).map_or(key, |d| d.label);
    match level_of(key) {
        Some(n) => format!("{} ({})", LEVEL.replace("{n}", &n.to_string()), label),
        None => label.to_owned(),
    }
}

fn level_of(key: &str) -> Option<u32> {
    key.strip_prefix("levels.")?.split('.').next()?.parse().ok()
}

fn default_text(row: &OptionRow) -> String {
    match &row.default {
        // A number that is empty by default (the water depth) is not set, which keeps everything: "none". The worker
        // count and the memory budget are whole numbers the program decides when unset.
        Value::Null if row.kind == Kind::Number => DEFAULT_EMPTY.to_owned(),
        Value::Null => DEFAULT_RUN_TIME.to_owned(),
        Value::Array(a) if a.is_empty() => DEFAULT_EMPTY.to_owned(),
        Value::Bool(_) => String::new(),
        other => DEFAULT_IS.replace("{value}", &text_of(other)),
    }
}

fn warning_text(w: &Warning) -> String {
    match w.code.as_str() {
        "unknown_world" => WARN_UNKNOWN_WORLD.to_owned(),
        "worlds_unchecked" => WARN_WORLDS_UNCHECKED.to_owned(),
        "plugin_not_active" => WARN_PLUGIN_NOT_ACTIVE.to_owned(),
        "no_object_left" => WARN_NO_OBJECT_LEFT.to_owned(),
        // A code this build does not know: what the command said about it, never another warning's words.
        _ if w.what.is_empty() => WARN_UNKNOWN.to_owned(),
        _ => w.what.clone(),
    }
}

impl Page for LodSettings {
    fn view(&self) -> View {
        View::Flow(Flow::LodSettings)
    }

    fn title(&self) -> &'static str {
        TITLE
    }

    fn state_line(&self) -> String {
        match &self.state.doc {
            Fetch::Idle | Fetch::Loading => {
                // Without an Instance the body shows the no-Instance card: the header says the same.
                if self.state.instance.is_none() {
                    STATE_NO_INSTANCE
                } else {
                    STATE_READING
                }
            }
            Fetch::Failed(_) => STATE_UNREADABLE,
            Fetch::Ready(_) if self.state.saving() || self.texture.is_some() => STATE_SAVING,
            Fetch::Ready(doc) => {
                let quality = preset_of(doc).map_or(CUSTOM, |p| p.name());
                return STATE_USED_NEXT.replace("{quality}", quality);
            }
        }
        .to_owned()
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The layout runs right to left: Done is the primary button, Restore defaults beside it.
        if widgets::bar_button(ui, true, ButtonKind::Primary, None, DONE)
            .on_hover_text(BACK_TO_LOD)
            .clicked()
        {
            cx.shell.go_to = Some(View::Page(PageId::Lod));
        }
        let restorable = !self.state.restorable().is_empty();
        let idle = !self.state.saving() && self.texture.is_none();
        if widgets::bar_button(
            ui,
            restorable && idle,
            ButtonKind::Quiet,
            Some(Icon::Undo),
            RESTORE,
        )
        .clicked()
        {
            self.ask_restore(cx);
        }
        // Undo restore puts back the settings the last restore kept; it is the only undo the generator offers.
        if self.state.can_undo()
            && widgets::bar_button(ui, idle, ButtonKind::Quiet, Some(Icon::Undo), UNDO).clicked()
            && let Some(instance) = self.state.instance.clone()
            // The shell moved to another Instance: the undo would land in the old one.
            && cx.shell.instance.as_deref() == Some(instance.as_str())
            && self.run(cx, Job::Undo, &undo_command(&instance))
        {
            self.state.busy = Busy::Undoing;
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        self.read_prefs(cx);
        // The disclosure is closed on every visit, and the options are read again.
        if self.visits.returned(ui.ctx()) {
            self.state.advanced_open = false;
            if !self.state.saving() && !self.state.doc.is_pending() {
                self.state.doc = Fetch::Idle;
            }
        }
        if cx.shell.instance != self.state.instance && !self.state.saving() {
            self.state = State {
                instance: cx.shell.instance.clone(),
                understood: self.state.understood,
                ..State::default()
            };
            self.waiting_since = None;
        }
        let Some(instance) = self.state.instance.clone() else {
            crate::blocks::notice_card(ui, &t, Mark::Info, TITLE, NO_INSTANCE, |ui| {
                if widgets::button(ui, ButtonKind::Ghost, OPEN_SETTINGS).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::Settings));
                }
            });
            return;
        };
        if self.state.doc == Fetch::Idle {
            self.load(cx, &instance);
        }
        self.take_answers(cx);
        if self.state.doc.is_pending() {
            if self.waiting_since.is_none() {
                self.waiting_since = Some(std::time::Instant::now());
            }
            if self.read_timeout(std::time::Instant::now()) {
                ui.ctx().request_repaint();
            } else if let Some(started) = self.waiting_since {
                ui.ctx()
                    .request_repaint_after(READ_TIMEOUT.saturating_sub(started.elapsed()));
            }
        } else {
            self.waiting_since = None;
        }
        if cx.dialogs.take_answer(RESTORE_DIALOG) == Some(Answer::Confirmed)
            && self.state.busy == Busy::Idle
            // The shell moved to another Instance: the reset would land in the old one.
            && cx.shell.instance.as_deref() == Some(instance.as_str())
            && self.run(cx, Job::Restore, &reset_command(&instance))
        {
            self.state.busy = Busy::Restoring;
        }
        if self.state.run_in_progress() {
            crate::blocks::working_card(ui, &t, RUN_NOTE, None);
        }
        match self.state.doc.clone() {
            Fetch::Idle | Fetch::Loading => {
                waiting(ui, &t, STATE_READING, &show_command(&instance));
            }
            Fetch::Failed(why) => {
                error_block(ui, &t, &UNREADABLE, Some(&why));
                if widgets::button(ui, ButtonKind::Ghost, RETRY).clicked() {
                    self.state.doc = Fetch::Idle;
                }
            }
            Fetch::Ready(doc) => self.form(ui, cx, &t, &instance, &doc),
        }
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl LodSettings {
    fn form(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
        doc: &Doc,
    ) {
        self.fine_tune(ui, cx, t, instance, doc);
        if let Some(why) = &self.state.problem {
            error_block(ui, t, &NOT_RESTORED, Some(why));
        }
        if let Some(i) = self.advanced(ui, cx, t, doc) {
            self.save(cx, i, instance);
        }
    }

    /// The Advanced settings card: folded on every visit. Opened, it holds the warning, the "I understand" box that
    /// unlocks the per-level and other risky settings, then every setting that is not a Fine-tune row. Returns the
    /// field to save, when one was left changed.
    #[allow(clippy::too_many_lines)] // one card of groups, in the order they are drawn
    fn advanced(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        doc: &Doc,
    ) -> Option<usize> {
        let mut leave = None;
        let busy = self.state.saving();
        let open = self.state.advanced_open;
        let mut toggled = false;
        let tier1 = |k: &str| descriptor(k).is_some_and(|d| d.tier == 1);
        widgets::card(ui, |ui| {
            let head = widgets::section_header_open(ui, SECTION_ADVANCED, Some(open));
            toggled = head.clicked();
            if !open {
                return;
            }
            widgets::row_frame(ui, false, |ui| {
                ui.horizontal_wrapped(|ui| {
                    mark(ui, t, Mark::Warning, WARNING_WORD);
                    ui.label(BANNER);
                });
            });
            let mut understood = self.state.understood;
            widgets::row_frame(ui, false, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled_ui(!understood, |ui| {
                            widgets::checkbox(ui, &mut understood, UNDERSTAND)
                        })
                        .inner
                        .changed()
                        && understood
                    {
                        self.understood_now(cx);
                    }
                    ui.add(egui::Label::new(UNDERSTAND).wrap());
                });
                if !self.state.understood {
                    ui.label(
                        RichText::new(LOCKED)
                            .text_style(theme::secondary_style())
                            .color(t.muted.color()),
                    );
                }
                if self.prefs_note {
                    // The preference could not be written: said, not dropped (the box is ticked for this visit).
                    ui.label(
                        RichText::new(PREFS_NOT_SAVED)
                            .text_style(theme::secondary_style())
                            .color(t.muted.color()),
                    );
                }
            });
            let unlocked = self.state.understood;
            // The settings that only choose what is built are never locked; the risky ones below are.
            for key in [
                "worlds",
                "output.terrain",
                "output.land_textures",
                "output.water",
                "output.objects",
                "output.trees",
                "inclusion.exclude_plugins",
                "inclusion.only_plugins",
                "inclusion.exclude_records",
                "inclusion.exclude_models",
                "threads",
                "memory_mib",
            ]
            .into_iter()
            .filter(|k| tier1(k))
            {
                if let Some(i) = self.index(key)
                    && field(ui, t, &mut self.state.fields[i], true, busy)
                {
                    leave = Some(i);
                }
                for w in doc.warnings.iter().filter(|w| w.key == key) {
                    warning_line(ui, t, w);
                }
            }
            for key in [
                "allow_in_repo",
                "objects.drop_under_terrain",
                "objects.drop_under_water",
                "objects.far_glow",
                "terrain.drop_under_water",
                "terrain.water_walls",
                "terrain.water_shared_vertices",
                "terrain.water_polygons",
                "terrain.texture_scales",
                "output.pack",
            ] {
                if let Some(i) = self.index(key)
                    && field(ui, t, &mut self.state.fields[i], unlocked, busy)
                {
                    leave = Some(i);
                }
            }
            for n in raul_drivers::lod::settings::LEVELS {
                for field_name in [
                    "quality",
                    "max_vertices",
                    "diffuse_size",
                    "normal_size",
                    "specular_alpha",
                    "skirts",
                ] {
                    let key = format!("levels.{n}.{field_name}");
                    if let Some(i) = self.index(&key)
                        && field(ui, t, &mut self.state.fields[i], unlocked, busy)
                    {
                        leave = Some(i);
                    }
                }
            }
        });
        if toggled {
            self.state.advanced_open = !open;
        }
        leave
    }

    /// The Fine-tune card (`FINE-TUNE`): the settings the quality presets stand for, each a row with what it does.
    /// lodwright builds the texture size and the tree density. How far LOD reaches and the far desert plants are
    /// reserved in lodwright (they change no file), so they are not offered.
    fn fine_tune(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
        doc: &Doc,
    ) {
        let now = texture_size(doc);
        let density = tree_density(doc);
        let busy = self.state.saving() || self.texture.is_some();
        let mut picked = None;
        let mut picked_density = None;
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_FINE_TUNE);
            tall_row(ui, TEXTURE_TITLE, TEXTURE_SUB, |ui| {
                let labels: Vec<String> = TEXTURE_SIZES.iter().map(u32::to_string).collect();
                let at = now
                    .and_then(|n| TEXTURE_SIZES.iter().position(|s| *s == n))
                    .unwrap_or(usize::MAX);
                ui.add_enabled_ui(!busy, |ui| {
                    picked = widgets::segmented(ui, &labels, at);
                });
            });
            // Hidden when the generator does not list the option.
            if let Some(now) = density {
                tall_row(ui, TREES_TITLE, TREES_SUB, |ui| {
                    let labels: Vec<String> = TREE_DENSITIES
                        .iter()
                        .map(|(n, _)| (*n).to_owned())
                        .collect();
                    ui.add_enabled_ui(!busy, |ui| {
                        picked_density = widgets::segmented(
                            ui,
                            &labels,
                            density_choice(now).unwrap_or(usize::MAX),
                        );
                    });
                });
            }
        });
        if let Some(why) = &self.texture_problem {
            error_block(ui, t, &TEXTURE_FAILED, Some(why));
        }
        if let Some(i) = picked
            && let Some(size) = TEXTURE_SIZES.get(i)
            && now != Some(*size)
        {
            self.set_texture(cx, instance, *size);
        }
        if let Some(i) = picked_density
            && let Some(now) = density
            && density_choice(now) != Some(i)
            && let Some((_, share)) = TREE_DENSITIES.get(i)
            && let Some(at) = self.index(TREE_DENSITY_KEY)
        {
            self.state.fields[at].draft = share.to_string();
            self.save(cx, at, instance);
        }
    }

    fn index(&self, key: &str) -> Option<usize> {
        self.state.fields.iter().position(|f| f.row.key == key)
    }
}

fn warning_line(ui: &mut egui::Ui, t: &Tokens, w: &Warning) {
    widgets::row_frame(ui, false, |ui| {
        ui.horizontal_wrapped(|ui| {
            mark(ui, t, Mark::Warning, WARNING_WORD);
            let text = match &w.value {
                Some(v) => format!("{v}: {}", warning_text(w)),
                None => warning_text(w),
            };
            ui.label(RichText::new(text).color(shell::severity_colour(t, Severity::Warning)));
        });
    });
}

/// A tall row (`min-height:64px`): a title with its help under it and the control at the right.
fn tall_row(ui: &mut egui::Ui, title: &str, help: &str, control: impl FnOnce(&mut egui::Ui)) {
    widgets::row_frame(ui, false, |ui| {
        ui.set_min_height(
            crate::layout::ROW_TALL_HEIGHT - 2.0 * widgets::sizes::ROW_FRAME_PADDING_Y,
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().interact_size.y = 0.0;
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = widgets::sizes::ROW_SUB_GAP;
                ui.label(title);
                ui.label(
                    RichText::new(help)
                        .size(widgets::sizes::ROW_SUB_SIZE)
                        .color(theme::display(ui.ctx()).tokens().muted.color()),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
        });
    });
}

/// One option as a row: its name and help at the left, then a switch (it saves when clicked) or a text field (saves
/// when left) under them, its default, and its mark. Returns true when it has a change to save.
#[allow(clippy::too_many_lines)] // the switch row and the text row of one option
fn field(ui: &mut egui::Ui, t: &Tokens, f: &mut Field, enabled: bool, busy: bool) -> bool {
    let mut leave = false;
    let d = descriptor(&f.row.key);
    let label = d.map_or_else(|| f.row.key.clone(), |d| d.label.to_owned());
    let label = label.as_str();
    // The four terrain levels share their labels: the level comes first in what is drawn.
    let shown = level_of(&f.row.key).map_or_else(
        || label.to_owned(),
        |n| format!("{} · {label}", LEVEL.replace("{n}", &n.to_string())),
    );
    let help = d.map_or("", |d| d.help);
    let saving = f.save == Save::Saving;
    let editable = enabled && !busy;
    let state_mark = |ui: &mut egui::Ui, f: &Field| match &f.save {
        Save::Saving => mark(ui, t, Mark::Working, MARK_SAVING),
        Save::Refused(_) | Save::Failed(_) => mark(ui, t, Mark::Problem, MARK_NOT_SAVED),
        Save::Idle if f.row.overridden => mark(ui, t, Mark::Info, MARK_SET),
        Save::Idle => {}
    };
    let help_line = |ui: &mut egui::Ui| {
        ui.add(
            egui::Label::new(
                RichText::new(help)
                    .text_style(theme::secondary_style())
                    .color(t.muted.color()),
            )
            .wrap(),
        );
    };
    widgets::row_frame(ui, false, |ui| {
        if f.row.kind == Kind::Switch {
            // The name and help take what the switch leaves, so a long help never runs under it.
            let text_width =
                (ui.available_width() - widgets::sizes::SWITCH_WIDTH - widgets::sizes::ROW_GAP)
                    .max(120.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = widgets::sizes::ROW_GAP;
                let text = ui.allocate_ui_with_layout(
                    egui::vec2(text_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_width(text_width);
                        ui.spacing_mut().item_spacing.y = widgets::sizes::ROW_SUB_GAP;
                        ui.spacing_mut().interact_size.y = 0.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.label(&shown);
                            state_mark(ui, f);
                        });
                        help_line(ui);
                    },
                );
                // The switch sits at the right end, centred on the text beside it.
                let mut on = f.draft == "true";
                ui.vertical(|ui| {
                    ui.add_space(
                        ((text.response.rect.height() - widgets::sizes::SWITCH_HEIGHT) / 2.0)
                            .max(0.0),
                    );
                    if ui
                        .add_enabled_ui(editable, |ui| widgets::switch(ui, &mut on, label))
                        .inner
                        .changed()
                    {
                        f.draft = on.to_string();
                        leave = true;
                    }
                });
            });
        } else {
            let mut label_id = None;
            ui.spacing_mut().item_spacing.y = widgets::sizes::ROW_SUB_GAP;
            ui.scope(|ui| {
                // The name line is as high as its text, not as a button.
                ui.spacing_mut().interact_size.y = 0.0;
                ui.horizontal_wrapped(|ui| {
                    label_id = Some(ui.label(&shown).id);
                    state_mark(ui, f);
                });
            });
            help_line(ui);
            let hint = if f.row.kind == Kind::Scales {
                SCALES_HINT
            } else if matches!(f.row.kind, Kind::Names | Kind::Records) {
                LIST_HINT
            } else {
                ""
            };
            // The field fills the row.
            let mut response = crate::widgets::TextField::new(&mut f.draft, hint)
                .enabled(editable && !saving)
                .show(ui);
            if let Some(id) = label_id {
                response = response.labelled_by(id);
            }
            if response.lost_focus() && f.changed() && !saving {
                leave = true;
            }
            let default = default_text(&f.row);
            if !default.is_empty() {
                ui.label(
                    RichText::new(default)
                        .text_style(theme::secondary_style())
                        .color(t.muted.color()),
                );
            }
        }
    });
    if let Save::Refused(why) | Save::Failed(why) = &f.save {
        error_block(ui, t, &NOT_SAVED, Some(why));
    }
    leave
}

const INSTANCE: &str = "/users/player/raul-storage/instance";

fn row(key: &str, value: Value, overridden: bool) -> OptionRow {
    let d = descriptor(key).expect("a known option");
    let kind = match d.kind {
        raul_drivers::lod::settings::Kind::Switch => Kind::Switch,
        raul_drivers::lod::settings::Kind::Count => Kind::Count,
        raul_drivers::lod::settings::Kind::Number => Kind::Number,
        raul_drivers::lod::settings::Kind::TextureSize => Kind::TextureSize,
        raul_drivers::lod::settings::Kind::Names => Kind::Names,
        raul_drivers::lod::settings::Kind::Records => Kind::Records,
        raul_drivers::lod::settings::Kind::Scales => Kind::Scales,
    };
    let default = raul_drivers::lod::settings::default_value(key).unwrap_or(Value::Null);
    OptionRow {
        key: key.to_owned(),
        tier: d.tier,
        kind,
        value: if overridden { value } else { default.clone() },
        default,
        overridden,
        restores: d.restores,
    }
}

/// A document with every option at its default, then `set` applied.
fn doc(set: &[(&str, Value)]) -> Doc {
    Doc {
        options: raul_drivers::lod::settings::OPTIONS
            .iter()
            .map(|d| {
                let value = set
                    .iter()
                    .find(|(k, _)| *k == d.key)
                    .map(|(_, v)| v.clone());
                row(d.key, value.clone().unwrap_or(Value::Null), value.is_some())
            })
            .collect(),
        restore_point: None,
        warnings: Vec::new(),
        run_in_progress: false,
        change: None,
        error: None,
    }
}

fn fixture(name: &'static str, state: State) -> Fixture {
    let mut f = Fixture::new(name, LodSettings::with(state));
    f.shell.instance = Some(INSTANCE.to_owned());
    f.shell.new_vegas = Some("/games/steamapps/common/Fallout New Vegas".to_owned());
    f
}

/// The states the tests run.
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<Fixture> {
    let changed_set = [
        ("worlds", json!(["SampleWorld", "Nowhere"])),
        ("output.trees", json!(false)),
        ("threads", json!(2)),
        ("allow_in_repo", json!(true)),
    ];
    let mut changed = doc(&changed_set);
    changed.warnings.push(Warning {
        code: "unknown_world".into(),
        key: "worlds".into(),
        value: Some("Nowhere".into()),
        what: String::new(),
    });
    let mut locked = State::loaded(INSTANCE, doc(&[]));
    locked.advanced_open = true;
    let mut open = State::loaded(
        INSTANCE,
        doc(&[
            ("levels.16.quality", json!(18.0)),
            ("levels.4.diffuse_size", json!(512)),
        ]),
    );
    open.advanced_open = true;
    open.understood = true;
    let mut saving = State::loaded(INSTANCE, doc(&changed_set));
    if let Some(f) = saving.field_mut("threads") {
        "3".clone_into(&mut f.draft);
        f.save = Save::Saving;
    }
    let mut refused = State::loaded(INSTANCE, doc(&changed_set));
    if let Some(f) = refused.field_mut("inclusion.exclude_records") {
        "0001".clone_into(&mut f.draft);
        f.save = Save::Refused(
            "A record to leave out must be eight hex digits. Nothing changed.".into(),
        );
    }
    let mut restored_doc = doc(&[("allow_in_repo", json!(true))]);
    restored_doc.restore_point = Some(format!(
        "{INSTANCE}/profiles/Default/raul-lod.toml.previous"
    ));
    let mut running = doc(&changed_set);
    running.run_in_progress = true;
    let long_worlds: Vec<String> = (0..24)
        .map(|i| format!("SampleWorldWithALongEditorId{i:02}"))
        .collect();
    let mut failed = State::loaded(INSTANCE, doc(&changed_set));
    failed.problem = Some(
        "The LOD settings could not be saved. Permission denied (os error 13) Nothing changed."
            .into(),
    );
    vec![
        fixture(
            "loading",
            State {
                instance: Some(INSTANCE.to_owned()),
                doc: Fetch::Loading,
                ..State::default()
            },
        ),
        fixture("defaults", State::loaded(INSTANCE, doc(&[]))),
        fixture("changed", State::loaded(INSTANCE, changed)),
        fixture("advanced-locked", locked),
        fixture("advanced-open", open),
        fixture("saving", saving),
        fixture("refused", refused),
        fixture("restored", State::loaded(INSTANCE, restored_doc)),
        fixture("run-in-progress", State::loaded(INSTANCE, running)),
        fixture("restore-failed", failed),
        fixture(
            "error",
            State {
                instance: Some(INSTANCE.to_owned()),
                doc: Fetch::Failed(
                    "The LOD settings hold a setting this version does not know. (colour) Nothing changed.".into(),
                ),
                ..State::default()
            },
        ),
        fixture(
            "long-text",
            State::loaded(INSTANCE, doc(&[("worlds", json!(long_worlds))])),
        ),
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
    use std::sync::{Arc, Mutex};

    /// Answers `raul lod settings` with a document where `threads` is 4 and records every command.
    #[derive(Default)]
    struct Recording {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl Exec for Recording {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            let d = doc(&[("threads", json!(4))]);
            let options: Vec<Value> = d
                .options
                .iter()
                .map(|o| {
                    json!({"key": o.key, "tier": o.tier, "kind": kind_name(o.kind), "value": o.value,
                           "default": o.default, "overridden": o.overridden, "restores": o.restores})
                })
                .collect();
            Ok(Output {
                code: Some(0),
                stdout: json!({"contract": "raul-lod-settings", "options": options, "warnings": [],
                               "restore_point": null, "change": {"keys": ["threads"], "changed": true}, "error": null})
                .to_string(),
                stderr: String::new(),
            })
        }
    }

    fn kind_name(k: Kind) -> &'static str {
        match k {
            Kind::Switch => "switch",
            Kind::Count => "count",
            Kind::Number => "number",
            Kind::TextureSize => "texture_size",
            Kind::Names => "names",
            Kind::Records => "records",
            Kind::Scales => "scales",
        }
    }

    #[test]
    fn leaving_a_changed_field_saves_it_through_raul_lod_settings_set() {
        let exec = Arc::new(Recording::default());
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "advanced-locked")
            .unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(exec.clone()).scripted(&[
                "lod-settings-show",
                "lod-settings-set",
                "lod-settings-unset",
                "lod-settings-reset",
                "lod-settings-undo",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 3200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.get_by_label(LABEL_THREADS).click();
        h.run_steps(2);
        h.get_by_label(LABEL_THREADS).type_text("4");
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        for _ in 0..50 {
            h.run_steps(2);
            let calls = exec.calls.lock().unwrap();
            if calls.iter().any(|c| c.get(2).is_some_and(|w| w == "set")) {
                break;
            }
            drop(calls);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let calls = exec.calls.lock().unwrap().clone();
        let set = calls
            .iter()
            .find(|c| c.get(2).is_some_and(|w| w == "set"))
            .unwrap_or_else(|| panic!("no set in {calls:?}"));
        assert_eq!(set[3], "threads");
        assert_eq!(set[4], "4");
    }

    #[test]
    fn undo_restore_in_the_action_bar_runs_raul_lod_settings_undo() {
        let exec = Arc::new(Recording::default());
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "restored")
            .unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(exec.clone()).scripted(&[
                "lod-settings-show",
                "lod-settings-set",
                "lod-settings-unset",
                "lod-settings-reset",
                "lod-settings-undo",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.get_by_label(UNDO).click();
        for _ in 0..50 {
            h.run_steps(2);
            if exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(2).is_some_and(|w| w == "undo"))
            {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("no undo in {:?}", exec.calls.lock().unwrap());
    }

    #[test]
    fn choosing_a_tree_density_saves_trees_density() {
        let exec = Arc::new(Recording::default());
        let shown = fixture(
            "density",
            State::loaded(INSTANCE, doc(&[("trees.density", json!(1.0))])),
        );
        let app = App::fixture(
            shown,
            Jobs::new(exec.clone()).scripted(&[
                "lod-settings-show",
                "lod-settings-set",
                "lod-settings-unset",
                "lod-settings-reset",
                "lod-settings-undo",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 3200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(h.query_by_label(TREES_TITLE).is_some());
        h.get_by_label("Sparse").click();
        for _ in 0..50 {
            h.run_steps(2);
            if exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(2).is_some_and(|w| w == "set"))
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let calls = exec.calls.lock().unwrap().clone();
        let set = calls
            .iter()
            .find(|c| c.get(2).is_some_and(|w| w == "set"))
            .unwrap_or_else(|| panic!("no set in {calls:?}"));
        assert_eq!(
            (set[3].as_str(), set[4].as_str()),
            ("trees.density", "0.35")
        );
    }

    #[test]
    fn restore_defaults_lists_every_changed_generation_setting_and_keeps_the_git_folder_switch() {
        let s = State::loaded(
            INSTANCE,
            doc(&[
                ("threads", json!(2)),
                ("allow_in_repo", json!(true)),
                ("levels.8.quality", json!(15.0)),
            ]),
        );
        assert_eq!(s.restorable(), ["threads", "levels.8.quality"]);
        assert_eq!(
            shown_name("levels.8.quality"),
            format!("{} ({})", LEVEL.replace("{n}", "8"), opt::QUALITY)
        );
    }

    #[test]
    fn every_terrain_level_has_the_shine_row_in_the_advanced_settings() {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "advanced-open")
            .unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Recording::default())).scripted(&[
                "lod-settings-show",
                "lod-settings-set",
                "lod-settings-unset",
                "lod-settings-reset",
                "lod-settings-undo",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 3600.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        let shown = h
            .query_all_by_role_and_label(
                egui::accesskit::Role::Switch,
                raul_drivers::lod::settings::catalogue::SPECULAR_ALPHA,
            )
            .count();
        assert_eq!(shown, 4, "one row for each of the four levels");
        assert_eq!(
            shown_name("levels.16.specular_alpha"),
            format!(
                "{} ({})",
                LEVEL.replace("{n}", "16"),
                raul_drivers::lod::settings::catalogue::SPECULAR_ALPHA
            )
        );
    }

    #[test]
    fn the_skirts_and_water_depth_rows_are_in_the_advanced_settings() {
        use raul_drivers::lod::settings::catalogue as c;
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "advanced-open")
            .unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Recording::default())).scripted(&[
                "lod-settings-show",
                "lod-settings-set",
                "lod-settings-unset",
                "lod-settings-reset",
                "lod-settings-undo",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 4200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert_eq!(
            h.query_all_by_role_and_label(egui::accesskit::Role::Switch, c::SKIRTS)
                .count(),
            4,
            "one for each level"
        );
        assert_eq!(h.query_all_by_label(c::TERRAIN_DROP_UNDER_WATER).count(), 1);
        for label in [c::WATER_WALLS, c::WATER_SHARED_VERTICES, c::WATER_POLYGONS] {
            assert_eq!(
                h.query_all_by_role_and_label(egui::accesskit::Role::Switch, label)
                    .count(),
                1,
                "{label}"
            );
        }
        assert_eq!(h.query_all_by_label(c::TEXTURE_SCALES).count(), 1);
        assert_eq!(
            h.query_all_by_role_and_label(egui::accesskit::Role::Switch, c::PACK)
                .count(),
            1
        );
    }

    #[test]
    fn the_header_says_no_instance_when_there_is_none_even_before_the_read() {
        assert_eq!(
            LodSettings::with(State::default()).state_line(),
            STATE_NO_INSTANCE
        );
        assert_eq!(
            LodSettings::with(State {
                instance: Some(INSTANCE.to_owned()),
                ..State::default()
            })
            .state_line(),
            STATE_READING
        );
    }

    #[test]
    fn an_unknown_warning_code_says_what_the_command_said() {
        let w = |code: &str, what: &str| Warning {
            code: code.to_owned(),
            key: "worlds".to_owned(),
            value: None,
            what: what.to_owned(),
        };
        assert_eq!(warning_text(&w("unknown_world", "x")), WARN_UNKNOWN_WORLD);
        assert_eq!(
            warning_text(&w("worlds_unchecked", "x")),
            WARN_WORLDS_UNCHECKED
        );
        assert_eq!(
            warning_text(&w("plugin_not_active", "x")),
            WARN_PLUGIN_NOT_ACTIVE
        );
        assert_eq!(
            warning_text(&w("no_object_left", "x")),
            WARN_NO_OBJECT_LEFT,
            "the known code keeps its own words"
        );
        assert_eq!(
            warning_text(&w("something_new", "The moon is in the way.")),
            "The moon is in the way.",
            "an unknown code says what the command said"
        );
        assert_eq!(
            warning_text(&w("something_new", "")),
            WARN_UNKNOWN,
            "an unknown code that said nothing gets the plain words"
        );
    }

    /// The page of the test, with a texture error and the document state `ready`.
    fn with_texture_error(ready: bool) -> LodSettings {
        LodSettings {
            texture_problem: Some("The command could not be started.".to_owned()),
            ..LodSettings::with(State {
                instance: Some(INSTANCE.to_owned()),
                doc: if ready {
                    Fetch::Ready(doc(&[]))
                } else {
                    Fetch::Idle
                },
                ..State::default()
            })
        }
    }

    #[test]
    fn the_texture_error_stays_until_something_reads_or_saves() {
        let scripted = [
            "lod-settings-show",
            "lod-settings-set",
            "lod-settings-unset",
            "lod-settings-reset",
            "lod-settings-undo",
        ];
        // While nothing new succeeds, the error stays.
        let mut f = Fixture::new("lod-settings-texture-error", with_texture_error(true));
        f.shell.instance = Some(INSTANCE.to_owned());
        let app = App::fixture(
            f,
            Jobs::new(Arc::new(Recording::default())).scripted(&scripted),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(
            h.query_by_label(TEXTURE_FAILED.what).is_some(),
            "the error stays while nothing succeeds"
        );

        // A read that works clears it.
        let mut f = Fixture::new(
            "lod-settings-texture-error-cleared",
            with_texture_error(false),
        );
        f.shell.instance = Some(INSTANCE.to_owned());
        let app = App::fixture(
            f,
            Jobs::new(Arc::new(Recording::default())).scripted(&scripted),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        for _ in 0..50 {
            h.run_steps(2);
            if h.query_by_label(TEXTURE_TITLE).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            h.query_by_label(TEXTURE_TITLE).is_some(),
            "the settings were read"
        );
        assert!(
            h.query_by_label(TEXTURE_FAILED.what).is_none(),
            "a read that works clears the last texture error"
        );
    }

    #[test]
    fn a_preference_that_could_not_be_saved_says_so() {
        let mut f = Fixture::new(
            "lod-settings-prefs-note",
            LodSettings {
                prefs_note: true,
                ..LodSettings::with(State {
                    advanced_open: true,
                    understood: true,
                    ..State::loaded(INSTANCE, doc(&[]))
                })
            },
        );
        f.shell.instance = Some(INSTANCE.to_owned());
        let app = App::fixture(
            f,
            Jobs::new(Arc::new(Recording::default())).scripted(&[
                "lod-settings-show",
                "lod-settings-set",
                "lod-settings-unset",
                "lod-settings-reset",
                "lod-settings-undo",
            ]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 3200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(
            h.query_by_label(PREFS_NOT_SAVED).is_some(),
            "the preference that could not be saved is noted"
        );
    }

    #[test]
    fn a_save_does_not_start_while_the_shell_moved_to_another_instance() {
        let exec = Arc::new(Recording::default());
        let mut page = LodSettings::with(State::loaded(INSTANCE, doc(&[])));
        if let Some(f) = page.state.field_mut("threads") {
            "4".clone_into(&mut f.draft);
        }
        let mut shell = crate::pages::ShellState {
            instance: Some("/users/player/raul-storage/other".to_owned()),
            ..crate::pages::ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(exec.clone());
        let mut cx = PageCx {
            tokens: &crate::theme::DARK,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.save(&mut cx, 0, INSTANCE);
        assert!(
            exec.calls.lock().unwrap().is_empty(),
            "the save would land in the old Instance, so it did not start"
        );
    }

    #[test]
    fn a_texture_size_picked_while_one_is_being_written_says_so() {
        let mut page = LodSettings {
            texture: Some(512),
            ..LodSettings::default()
        };
        let mut shell = crate::pages::ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(Arc::new(Recording::default()));
        let mut cx = PageCx {
            tokens: &crate::theme::DARK,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.set_texture(&mut cx, INSTANCE, 1024);
        assert_eq!(cx.shell.status.as_deref(), Some(TEXTURE_RUNNING));
        assert!(!cx.shell.toasts.visible().is_empty(), "and a toast says it");
        assert_eq!(page.texture, Some(512), "the running change is left alone");
    }

    #[test]
    fn the_first_visit_draws_the_reading_state_on_the_first_frame_without_waiting() {
        let mut page = LodSettings::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..State::default()
        });
        let mut shell = crate::pages::ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..crate::pages::ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        // The answer is there at once, and nothing here polls the jobs: only a page that waits for it in the frame
        // could show it.
        let mut jobs = Jobs::new(Arc::new(Recording::default())).scripted(&["lod-settings-show"]);
        let first = std::rc::Rc::new(std::cell::RefCell::new(None));
        let seen = first.clone();
        let mut h = Harness::builder()
            .with_size([900.0, 900.0])
            .build_ui(move |ui| {
                if !crate::is_set_up(ui.ctx()) {
                    crate::set_up(ui.ctx());
                    ui.ctx().request_repaint();
                    return;
                }
                page.ui(
                    ui,
                    &mut PageCx {
                        tokens: &crate::theme::DARK,
                        shell: &mut shell,
                        dialogs: &mut dialogs,
                        jobs: &mut jobs,
                        repaint: None,
                    },
                );
                seen.borrow_mut().get_or_insert_with(|| page.state_line());
            });
        h.run_steps(2);
        assert_eq!(first.borrow().as_deref(), Some(STATE_READING));
        assert!(h.query_by_label(STATE_READING).is_some());
    }

    #[test]
    fn a_fine_tune_text_field_fills_its_row_at_900_points() {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "advanced-locked")
            .unwrap();
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Recording::default())).scripted(&["lod-settings-show"]),
        );
        let mut h = Harness::builder()
            .with_size([900.0, 3200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        let field = h
            .get_by_role_and_label(egui::accesskit::Role::TextInput, LABEL_THREADS)
            .rect();
        // A switch sits at the right end of its row.
        let switch = h
            .get_by_role_and_label(egui::accesskit::Role::Switch, LABEL_ALLOW_IN_REPO)
            .rect();
        assert!(field.width() > 420.0, "{field:?}");
        assert!(
            (switch.right() - field.right()).abs() <= 24.0,
            "the field ends where the row does: {field:?} {switch:?}"
        );
    }

    #[test]
    fn a_read_that_never_answers_becomes_the_error_state_after_the_timeout() {
        let mut page = LodSettings::with(State {
            instance: Some(INSTANCE.to_owned()),
            doc: Fetch::Loading,
            ..State::default()
        });
        let now = std::time::Instant::now();
        // A fresh wait keeps the page reading.
        page.waiting_since = Some(now);
        assert!(!page.read_timeout(now));
        assert_eq!(page.state.doc, Fetch::Loading);
        // A read that outlives the timeout becomes the error state, whose Try again starts a new read.
        page.waiting_since = Some(
            now.checked_sub(READ_TIMEOUT)
                .expect("an instant half a minute back"),
        );
        assert!(page.read_timeout(now));
        assert_eq!(page.state.doc, Fetch::Failed(NO_ANSWER.to_owned()));
        assert!(page.waiting_since.is_none());
    }
}
