// SPDX-License-Identifier: GPL-3.0-only
//! The LOD settings, the Settings tab of the LOD page: how distant land is built for the Instance's Profile.
//!
//! The Fine-tune section holds the settings the quality presets stand for; the per-level terrain settings and the
//! git folder switch sit in the Advanced section that the bar shows, which is closed on every visit, repeats the
//! warning, and unlocks only after a one-time "I understand" (kept in the app's own preferences, not in the LOD
//! settings). Each field saves when it is left (UI-RULES T6) through `raul lod settings set` or `unset`; Restore
//! defaults asks once (T4) and keeps a restore point that Undo restore puts back until the next change.
//!
//! This is the controller of the tab: the LOD page owns it, calls [`LodSettings::update`] while the tab is shown and
//! [`LodSettings::view`] for what to draw; [`ui`] draws it and [`LodSettings::apply`] does what the person did.

use super::settings::{
    NO_ANSWER, Pending, READ_TIMEOUT, Visits, failure_of, read_timed_out, start,
};
use super::{Fixture, PageCx};
use crate::dialog::{Answer, Dialog};
use eframe::egui;
use raul_drivers::lod::settings::{catalogue as opt, descriptor};
use raul_ui_model::pages::lod_quality::{
    TREE_DENSITIES, TREE_DENSITY_KEY, density_choice, size_text, texture_commands, texture_size,
    tree_density,
};
use raul_ui_model::pages::lod_settings::{
    Busy, Doc, Kind, OptionRow, State, Warning, parse, reset_command, show_command, text_of,
    undo_command,
};
use raul_ui_model::pages::settings::{Command, Fetch, Save};
use raul_ui_service::Output;
use serde_json::{Value, json};

pub(crate) mod ui;
pub(crate) mod view;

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
    STATE_UNREADABLE = "The LOD settings could not be read";
    STATE_SAVING = "Saving";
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
    /// A change was written since the LOD page last asked.
    changed: bool,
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

    pub(super) fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            if job == Job::Texture {
                match answer(&result) {
                    Ok(d) if d.error.is_none() && self.queue.is_empty() => {
                        self.texture_problem = None;
                        self.changed = true;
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
                        self.changed = true;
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
                            self.changed = true;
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

impl LodSettings {
    /// Takes in what happened since the last frame: the preference read once, the options read again on a return,
    /// the Instance followed, the answers of the commands, the timeout of a read that never answers and the answer
    /// of the Restore defaults dialog. It draws nothing; [`super::lod_settings::view`] builds what is drawn.
    pub(super) fn update(&mut self, cx: &mut PageCx<'_>, ctx: &egui::Context) {
        self.read_prefs(cx);
        // The disclosure is closed on every visit, and the options are read again.
        if self.visits.returned(ctx) {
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
                ctx.request_repaint();
            } else if let Some(started) = self.waiting_since {
                ctx.request_repaint_after(READ_TIMEOUT.saturating_sub(started.elapsed()));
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
    }

    /// Whether a change was written since the last ask, and forgets it: what the LOD page reads of the settings is
    /// out of date then.
    pub(super) fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// The settings are read again, now or as soon as nothing is being saved: the LOD page changed them.
    pub(super) fn reread(&mut self) {
        if !self.state.saving() && !self.state.doc.is_pending() {
            self.state.doc = Fetch::Idle;
        }
    }

    /// Does what the person did in the settings.
    pub(super) fn apply(&mut self, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            self.apply_one(cx, act);
        }
    }

    fn apply_one(&mut self, cx: &mut PageCx<'_>, act: Act) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        match act {
            Act::Texture(size) => {
                if self.state.doc.ready().and_then(texture_size) != Some(size) {
                    self.set_texture(cx, &instance, size);
                }
            }
            Act::Trees(i) => {
                let Some(doc) = self.state.doc.ready() else {
                    return;
                };
                if let Some(now) = tree_density(doc)
                    && density_choice(now) != Some(i)
                    && let Some((_, share)) = TREE_DENSITIES.get(i)
                    && let Some(at) = self.index(TREE_DENSITY_KEY)
                {
                    self.state.fields[at].draft = share.to_string();
                    self.save(cx, at, &instance);
                }
            }
            Act::Retry => self.state.doc = Fetch::Idle,
            Act::Restore => self.ask_restore(cx),
            Act::Undo => {
                // The shell moved to another Instance: the undo would land in the old one.
                if cx.shell.instance.as_deref() == Some(instance.as_str())
                    && self.run(cx, Job::Undo, &undo_command(&instance))
                {
                    self.state.busy = Busy::Undoing;
                }
            }
            Act::Advanced => self.state.advanced_open = !self.state.advanced_open,
            Act::Understand => self.understood_now(cx),
            Act::Leave(i) => {
                if self
                    .state
                    .fields
                    .get(i)
                    .is_some_and(raul_ui_model::pages::lod_settings::Field::changed)
                    && !self.state.saving()
                {
                    self.save(cx, i, &instance);
                }
            }
            Act::Switch(i, on) => {
                if let Some(f) = self.state.fields.get_mut(i) {
                    f.draft = on.to_string();
                    self.save(cx, i, &instance);
                }
            }
        }
    }

    pub(super) fn index(&self, key: &str) -> Option<usize> {
        self.state.fields.iter().position(|f| f.row.key == key)
    }
}

/// What the person did in the settings of the LOD page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Act {
    /// A texture size was chosen.
    Texture(u32),
    /// A tree density (the index in the table of densities) was chosen.
    Trees(usize),
    /// Try again after a read that failed.
    Retry,
    /// Restore defaults.
    Restore,
    /// Undo restore.
    Undo,
    /// Show or hide the advanced settings.
    Advanced,
    /// The "I understand" box was ticked.
    Understand,
    /// The text field of the setting at this index was left.
    Leave(usize),
    /// The switch of the setting at this index was turned.
    Switch(usize, bool),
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
    super::lod::settings_fixture(name, LodSettings::with(state))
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
            "settings-loading",
            State {
                instance: Some(INSTANCE.to_owned()),
                doc: Fetch::Loading,
                ..State::default()
            },
        ),
        fixture("settings-defaults", State::loaded(INSTANCE, doc(&[]))),
        fixture("settings-changed", State::loaded(INSTANCE, changed)),
        fixture("settings-advanced-locked", locked),
        fixture("settings-advanced-open", open),
        fixture("settings-saving", saving),
        fixture("settings-refused", refused),
        fixture("settings-restored", State::loaded(INSTANCE, restored_doc)),
        fixture("settings-run-in-progress", State::loaded(INSTANCE, running)),
        fixture("settings-restore-failed", failed),
        fixture(
            "settings-error",
            State {
                instance: Some(INSTANCE.to_owned()),
                doc: Fetch::Failed(
                    "The LOD settings hold a setting this version does not know. (colour) Nothing changed.".into(),
                ),
                ..State::default()
            },
        ),
        fixture(
            "settings-long-text",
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
            .find(|f| f.name == "settings-advanced-locked")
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
        h.get_by_role_and_label(egui::accesskit::Role::TextInput, LABEL_THREADS)
            .click();
        h.run_steps(2);
        h.get_by_role_and_label(egui::accesskit::Role::TextInput, LABEL_THREADS)
            .type_text("4");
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
            .find(|f| f.name == "settings-restored")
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
            "settings-density",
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
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::ComboBox, TREES_TITLE)
                .is_some()
        );
        h.get_by_role_and_label(egui::accesskit::Role::ComboBox, TREES_TITLE)
            .click();
        h.run_steps(3);
        h.get_by_role_and_label(egui::accesskit::Role::ListBoxOption, "Sparse")
            .click();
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
            .find(|f| f.name == "settings-advanced-open")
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
            .find(|f| f.name == "settings-advanced-open")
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
        assert_eq!(
            h.query_all_by_role_and_label(
                egui::accesskit::Role::TextInput,
                c::TERRAIN_DROP_UNDER_WATER
            )
            .count(),
            1
        );
        for label in [c::WATER_WALLS, c::WATER_SHARED_VERTICES, c::WATER_POLYGONS] {
            assert_eq!(
                h.query_all_by_role_and_label(egui::accesskit::Role::Switch, label)
                    .count(),
                1,
                "{label}"
            );
        }
        assert_eq!(
            h.query_all_by_role_and_label(egui::accesskit::Role::TextInput, c::TEXTURE_SCALES)
                .count(),
            1
        );
        assert_eq!(
            h.query_all_by_role_and_label(egui::accesskit::Role::Switch, c::PACK)
                .count(),
            1
        );
    }

    #[test]
    fn the_view_follows_the_state_of_the_read() {
        use super::view::TuneBody;
        let reading = |doc| {
            LodSettings::with(State {
                instance: Some(INSTANCE.to_owned()),
                doc,
                ..State::default()
            })
            .view()
        };
        assert_eq!(reading(Fetch::Idle).body, TuneBody::Reading);
        assert_eq!(reading(Fetch::Loading).body, TuneBody::Reading);
        match reading(Fetch::Failed("It broke.".into())).body {
            TuneBody::Failed(p) => {
                assert_eq!(p.what, UNREADABLE.what);
                assert!(p.details.ends_with("It broke."));
            }
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            reading(Fetch::Ready(doc(&[]))).body,
            TuneBody::Ready(_)
        ));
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
        let f = crate::pages::lod::settings_fixture("texture-error", with_texture_error(true));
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
        let f =
            crate::pages::lod::settings_fixture("texture-error-cleared", with_texture_error(false));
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
            if h.query_by_role_and_label(egui::accesskit::Role::ComboBox, TEXTURE_TITLE)
                .is_some()
            {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::ComboBox, TEXTURE_TITLE)
                .is_some(),
            "the settings were read"
        );
        assert!(
            h.query_by_label(TEXTURE_FAILED.what).is_none(),
            "a read that works clears the last texture error"
        );
    }

    #[test]
    fn a_preference_that_could_not_be_saved_says_so() {
        let f = crate::pages::lod::settings_fixture(
            "prefs-note",
            LodSettings {
                prefs_note: true,
                ..LodSettings::with(State {
                    advanced_open: true,
                    understood: true,
                    ..State::loaded(INSTANCE, doc(&[]))
                })
            },
        );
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
                let ctx = ui.ctx().clone();
                page.update(
                    &mut PageCx {
                        tokens: &crate::theme::DARK,
                        shell: &mut shell,
                        dialogs: &mut dialogs,
                        jobs: &mut jobs,
                        repaint: None,
                    },
                    &ctx,
                );
                let view = page.view();
                seen.borrow_mut().get_or_insert_with(|| view.body.clone());
                super::ui::show(
                    ui,
                    &view,
                    &mut page.state.fields,
                    &super::ui::Acts::default(),
                );
            });
        h.run_steps(2);
        assert_eq!(first.borrow().clone(), Some(super::view::TuneBody::Reading));
        assert!(h.query_by_label(STATE_READING).is_some());
    }

    #[test]
    fn a_fine_tune_text_field_fills_its_row_at_900_points() {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "settings-advanced-locked")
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
        assert!(field.width() > 180.0, "{field:?}");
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
