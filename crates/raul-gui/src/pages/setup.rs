// SPDX-License-Identifier: GPL-3.0-only
//! The setup wizard on the shell (UI-RULES P2, G3, G5), as the demo draws it: eight steps (Welcome, Game, Storage,
//! Engine, TTW, Profile, LOD, Done), the step bar under the header, the step's card, and Back and Next in the action
//! bar. The step and what was skipped are kept in the state file, so the wizard resumes where it was left. Nothing
//! changes in a game folder.

use super::home::{Mark, icon, mark};
use super::lod::step_text;
use super::settings::{
    Pending, Visits, WAITING, available, config_answer, error_block, failure_of, path_field,
    read_config, settle, share_config, start, start_then,
};
use super::{Fixture, Page, PageCx};
use crate::catalogue::{self as msg, ErrorText};
use crate::shell;
use crate::stepper;
use crate::theme::{self, Tokens};
use crate::widgets::{self, Tone};
use eframe::egui::{self, RichText, Stroke};
use raul_ui_model::dialog::{NAME_MAX, NameError, Named};
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobId, JobState};
use raul_ui_model::pages::lod::{Progress as LodProgress, generate_command, read_result};
use raul_ui_model::pages::settings::{Answer, Command, Config, Fetch, Field, Key, Save};
use raul_ui_model::pages::setup::{
    Choice, FIRST_PROFILE, Far, GB, InstanceStep, Missing, NEEDED_GB, Progress, State, Step,
    detect_command, init_and_profile_command, init_and_profile_commands, parse_detect,
    suggest_storage, target_command,
};
use raul_ui_model::pages::ttw::{free_bytes_of, space_command};
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    STATE_STEP = "Step {n} of 8";
    SKIP = "Skip setup";
    BACK = "Back";
    NEXT = "Next";
    START = "Start";
    NEXT_NO_TTW = "Next without TTW";
    FINISH = "Go to Home";
    RAIL_WELCOME = "Welcome";
    RAIL_GAME = "Game";
    RAIL_STORAGE = "Storage";
    RAIL_ENGINE = "Engine";
    RAIL_TTW = "TTW";
    RAIL_PROFILE = "Profile";
    RAIL_LOD = "LOD";
    RAIL_DONE = "Done";
    WELCOME_TITLE = "Let's get New Vegas ready.";
    WELCOME_LEAD = "A few steps: find the game, set up the engine, name your first profile. Nothing in your game folder changes.";
    WELCOME_TIME = "About 5 minutes, plus the LOD build if you want it now.";
    TITLE_GAME = "Find Fallout: New Vegas";
    TITLE_STORAGE = "Toolbox storage";
    TITLE_ENGINE = "Set up the engine";
    SUB_ENGINE = "The engine is built into the Toolbox, so there is nothing to download.";
    TITLE_TTW = "Tale of Two Wastelands";
    SUB_TTW = "Plays Fallout 3 inside New Vegas. You can add it later from Home.";
    TITLE_PROFILE = "Name your first profile";
    SUB_PROFILE = "A profile is a whole setup: mods, load order, settings and LOD. Switch any time from the top bar.";
    TITLE_LOD = "First LOD";
    SUB_LOD = "LOD is what you see in the distance. Build it now, or later from the LOD page.";
    TAG_OPTIONAL = "Optional";
    ROW_GAME = "Fallout: New Vegas";
    ROW_STORAGE = "Storage folder";
    ROW_SPACE = "Space";
    ROW_ENGINE = "Engine";
    ROW_FALLOUT3 = "Fallout 3";
    NO_FOLDER = "No folder yet";
    LOOKING_IN = "Looking in your Steam and GOG libraries…";
    LABEL_GAME = "Game folder";
    HINT_GAME = "Holds FalloutNV.exe";
    LABEL_STORAGE = "Storage folder";
    HINT_STORAGE = "Where the Toolbox keeps its files";
    LABEL_FALLOUT3 = "Fallout 3 folder";
    HINT_FALLOUT3 = "Needed for TTW";
    LABEL_PROFILE = "Profile name";
    FIND = "Find";
    ST_LOOKING = "Looking…";
    ST_FOUND = "Found";
    ST_NOT_CHECKED = "Not checked";
    ST_NOT_FOUND = "Not found";
    ST_WRONG = "No game in this folder";
    ST_ENGINE_READY = "Ready";
    ST_ENGINE_NOT = "Not set up";
    ST_ENGINE_WORKING = "Working";
    ST_ENGINE_FAILED = "Setup failed";
    ST_FREE = "{n} GB free";
    ST_FREE_UNKNOWN = "Free space unknown";
    ST_READING = "Reading";
    ST_BUILT = "Built";
    ST_LATER = "Later";
    ST_NOT_BUILT = "Not built";
    ST_ADDED = "Wanted";
    ST_NOT_ADDED = "Not added";
    ST_ENGINE_BUILT_IN = "Built in";
    BAN_NOT_FOUND = "Fallout: New Vegas was not found";
    BAN_WRONG = "That folder has no FalloutNV.exe";
    BAN_FIND_BODY = "Type the folder that holds FalloutNV.exe, usually in your Steam or GOG library.";
    FIND_WAITING = "Find is not in this build yet. Type the folder instead.";
    GAME_FOUND_NOTE = "Nothing in the game folder changed.";
    SPACE_NEEDED = "About 30 GB for mods, LOD and TTW";
    BAN_LOW = "Low on space";
    BAN_LOW_BODY = "You can go on; TTW and a High LOD may not fit. Type another folder above to use another drive.";
    STORAGE_NOTE = "Mods live here, never in the game folder.";
    ENGINE_SUB = "Runs the game · script extenders built in · no download";
    SET_UP_ENGINE = "Set up engine";
    TRY_AGAIN = "Try again";
    INITIALISING = "Making the Instance in the storage folder";
    TARGETING = "Pointing the Instance at the built-in engine";
    ENGINE_NOTE = "Run the setup again if the Instance ever needs a look.";
    SET_UP_WAITING = "This build cannot set up from the window yet.";
    TTW_SKIP = "Skip for now";
    TTW_ADD = "Add TTW";
    TTW_ADD_INSTEAD = "Add TTW instead";
    BAN_TTW_WANTED = "TTW is on your list";
    BAN_TTW_WANTED_BODY = "Setup keeps the Fallout 3 folder. Set TTW up from the TTW flow when setup is done.";
    BAN_TTW_SKIPPED = "Skipped";
    BAN_TTW_SKIPPED_BODY = "Home keeps TTW as an optional row. Add it any time.";
    PROFILE_CARD = "Empty";
    PROFILE_CARD_SUB = "Every mod off. Build your own setup.";
    PROFILE_CARD_TAG = "0 mods on";
    PROFILE_NAME_EMPTY = "A profile needs a name.";
    LATER = "Later";
    BUILD_NOW = "Build now";
    BUILD_NOW_INSTEAD = "Build now instead";
    STOP = "Stop";
    LOD_IDLE = "It reads your mods, so it is quicker when you have few. Quality and settings are on the LOD page.";
    LOD_LATER = "Later · shows as Not built";
    LOD_NOT_BUILT = "The far view was not built.";
    BUILD_WAITING = "This build cannot build the far view from the window yet.";
    DONE_TITLE = "You're set.";
    DONE_LEAD = "Press Play any time. Raul checks your setup first.";
    SET_UP_TTW = "Set up TTW…";
    ROW_DONE_GAME = "Fallout: New Vegas";
    ROW_DONE_STORAGE = "Toolbox storage";
    ROW_DONE_TTW = "Tale of Two Wastelands";
    ROW_DONE_PROFILE = "Profile";
    ROW_DONE_LOD = "LOD";
    MISSING_GAME = "Next needs the game folder.";
    MISSING_STORAGE = "Next needs a storage folder.";
    MISSING_SAVING = "Saving the folders.";
    MISSING_ENGINE = "Next needs the engine set up.";
    MISSING_TTW = "Add TTW or skip it to go on.";
    MISSING_PROFILE = "Next needs a name for the profile.";
    MISSING_FAR = "Build the far view now, or choose Later.";
    MISSING_BUILDING = "The far view is being built.";
    MISSING_REFUSED = "Fix the folder above, then press Next.";
    READING = "Reading the settings";
    RETRY = "Try again";
    NO_STORAGE_YET = "There is no storage folder yet; go back to the Storage step.";
});

crate::errors!(ERRORS {
    SET_UP_FAILED = (
        "The Instance was not set up",
        "Your game folder did not change."
    );
    LOD_FAILED = (
        "The far view was not built",
        "Nothing in your game folder changed. You can build it later from the LOD page."
    );
    UNREADABLE = (
        "The settings could not be read",
        "Nothing changed. The detail below says why."
    );
});

/// The setup wizard.
#[derive(Debug, Default)]
pub struct Setup {
    /// Its toolkit-free state.
    pub state: State,
    /// What the state file held when the window opened, and what the wizard keeps while it is not open.
    restored: Progress,
    pending: Pending<Job>,
    visits: Visits,
    generate: Option<JobId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Config,
    Save(Key),
    Find(Key, Step),
    Space,
    Init,
    Target,
    Generate,
}

impl Setup {
    /// The wizard in `state`, as a fixture shows it.
    pub fn with(state: State) -> Setup {
        Setup {
            state,
            ..Setup::default()
        }
    }

    fn load(&mut self, cx: &mut PageCx<'_>, first: bool) {
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::Config, id);
                self.state.config = Fetch::Loading;
                if first {
                    settle(cx.jobs);
                }
            }
            Err(e) => self.state.config = Fetch::Failed(e.what.to_owned()),
        }
    }

    fn save(&mut self, cx: &mut PageCx<'_>, key: Key) {
        let Some(field) = self.state.field_mut(key) else {
            return;
        };
        match start(cx, &field.command()) {
            Ok(id) => {
                field.save = Save::Saving;
                self.pending.add(Job::Save(key), id);
            }
            Err(e) => {
                field.save = Save::Failed(e.what.to_owned());
                self.state.advancing = false;
                self.state.adding = false;
            }
        }
    }

    fn find(&mut self, cx: &mut PageCx<'_>, key: Key) {
        match start(cx, &detect_command()) {
            Ok(id) => {
                self.pending.add(Job::Find(key, self.state.step), id);
                self.state.finding = Some(key);
                self.state.found = None;
                self.state.find_failed = None;
            }
            Err(e) => self.state.find_failed = Some(e.what.to_owned()),
        }
    }

    /// Reads the free space where the storage folder is, or would be made.
    fn read_space(&mut self, cx: &mut PageCx<'_>) {
        let path =
            self.state.storage.saved.clone().or_else(|| {
                Some(self.state.storage.draft.trim().to_owned()).filter(|p| !p.is_empty())
            });
        let Some(path) = path else {
            return;
        };
        match start(cx, &space_command(&path)) {
            Ok(id) => {
                self.pending.add(Job::Space, id);
                self.state.space = Fetch::Loading;
            }
            Err(e) => self.state.space = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Set up: `raul init` first when there is no Instance yet, then the default profile, then `raul target nv-rs`,
    /// which points the Instance at the engine built into the Toolbox (nothing is installed). `made` says the init of
    /// this run already succeeded, so it is not run again whatever the folder looks like. The profile is made by the
    /// wizard itself, so no step ever asks for one.
    fn set_up(&mut self, cx: &mut PageCx<'_>, made: bool) {
        let (Some(instance), Some(game)) = (self.state.instance(), self.state.game.saved.clone())
        else {
            return;
        };
        let has_instance = made || std::path::Path::new(&instance).exists();
        let (job, started, step) = if has_instance {
            (
                Job::Target,
                start(cx, &target_command(&instance)),
                InstanceStep::Targeting,
            )
        } else {
            let [init, profile] = init_and_profile_commands(&game, &instance);
            (
                Job::Init,
                start_then(cx, &init, Some(&profile)),
                InstanceStep::Initialising,
            )
        };
        match started {
            Ok(id) => {
                self.pending.add(job, id);
                self.state.instance_step = step;
            }
            Err(e) => self.state.instance_step = InstanceStep::Failed(e.what.to_owned()),
        }
    }

    /// The first far-view build: the LOD page's own job, `raul lod generate` on the Instance.
    fn build_far(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        match start(cx, &generate_command(&instance)) {
            Ok(id) => {
                self.pending.add(Job::Generate, id);
                self.generate = Some(id);
                self.state.far = Far::Building;
                self.state.far_percent = None;
                self.state.far_phase.clear();
            }
            Err(e) => self.state.far = Far::Failed(e.what.to_owned()),
        }
    }

    fn stop_far(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.generate {
            let _ = cx.jobs.cancel(id);
        }
    }

    fn track_far(&mut self, cx: &PageCx<'_>) {
        let Some(job) = self.generate.and_then(|id| cx.jobs.table().get(id)) else {
            return;
        };
        if matches!(job.state, JobState::Running | JobState::Cancelling) {
            let progress = LodProgress {
                phase: job.phase.clone(),
                done: job.done,
                total: job.total,
                minutes_left: job.minutes_left,
            };
            self.state.far_percent = progress.percent();
            self.state.far_phase = progress.phase;
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Config => match read_config(&result) {
                    Ok(config) => {
                        let env = |k: &str| std::env::var(k).ok();
                        let suggestion = suggest_storage(
                            env("XDG_DATA_HOME").as_deref(),
                            env("HOME").as_deref(),
                            env("LOCALAPPDATA").as_deref(),
                        );
                        share_config(cx, &config);
                        let mut state = State::opened(config, suggestion.as_deref());
                        // An Instance that runs on the engine already is a step done.
                        if state.instance().is_some_and(|i| runs_on_engine(&i)) {
                            state.instance_step = InstanceStep::Made;
                        }
                        state.resume(&self.restored);
                        self.state = state;
                        self.entered_step(cx);
                    }
                    Err(why) => self.state.config = Fetch::Failed(why),
                },
                Job::Save(key) => {
                    let answer = config_answer(&result);
                    if let Some(f) = self.state.field_mut(key) {
                        match &answer {
                            Ok(a) => f.saved_as(a),
                            Err(why) => f.save = Save::Failed(why.clone()),
                        }
                    }
                    if !matches!(answer, Ok(Answer::Entries(_))) {
                        self.state.advancing = false;
                        self.state.adding = false;
                    }
                    if key == Key::NewVegas
                        && let Ok(Answer::Entries(c)) = &answer
                    {
                        cx.shell.new_vegas = c.get(Key::NewVegas).map(str::to_owned);
                    }
                    if key == Key::StorageRoot && matches!(answer, Ok(Answer::Entries(_))) {
                        self.read_space(cx);
                    }
                }
                Job::Find(key, step) => {
                    if self.state.finding == Some(key) {
                        self.state.finding = None;
                    }
                    // An answer for a step the person has left is dropped.
                    if step != self.state.step {
                        continue;
                    }
                    let game = if key == Key::Fallout3 {
                        "fallout3"
                    } else {
                        "new-vegas"
                    };
                    match &result {
                        Ok(out) => match parse_detect(&out.stdout, game) {
                            Ok(found) => {
                                // Find fills the field only while it holds nothing typed; Next or leaving the
                                // field saves it.
                                if let (Some(path), Some(f)) = (&found, self.state.field_mut(key))
                                    && !f.changed()
                                    && f.save != Save::Saving
                                {
                                    f.draft.clone_from(path);
                                    f.save = Save::Idle;
                                }
                                self.state.found = Some(found);
                            }
                            Err(_) => self.state.find_failed = Some(failure_of(out)),
                        },
                        Err(why) => self.state.find_failed = Some(why.clone()),
                    }
                }
                Job::Space => {
                    self.state.space = match result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|o| free_bytes_of(&o.stdout))
                    {
                        Ok(free) => Fetch::Ready(free),
                        Err(why) => Fetch::Failed(why),
                    };
                }
                Job::Init => match &result {
                    Ok(out) if out.code == Some(0) => self.set_up(cx, true),
                    Ok(out) => self.state.instance_step = InstanceStep::Failed(failure_of(out)),
                    Err(why) => self.state.instance_step = InstanceStep::Failed(why.clone()),
                },
                Job::Target => {
                    self.state.instance_step = match &result {
                        Ok(out) if out.code == Some(0) => InstanceStep::Made,
                        Ok(out) => InstanceStep::Failed(failure_of(out)),
                        Err(why) => InstanceStep::Failed(why.clone()),
                    };
                }
                Job::Generate => {
                    self.generate = None;
                    self.state.far = far_outcome(&result);
                }
            }
        }
    }

    /// Next: saves what the step holds, one path at a time, then moves on. Add TTW saves the Fallout 3 folder and
    /// stays.
    fn drive_next(&mut self, cx: &mut PageCx<'_>) {
        if !(self.state.advancing || self.state.adding) || self.state.saving() {
            return;
        }
        if let Some(key) = self.state.next_save() {
            self.save(cx, key);
            return;
        }
        if self.state.adding {
            self.state.adding = false;
            let blocked = self.state.fallout3.changed()
                || matches!(self.state.fallout3.save, Save::Refused(_) | Save::Failed(_));
            if !blocked {
                self.state.ttw = Choice::Chosen;
            }
            return;
        }
        let from = self.state.step;
        if self.state.advance() {
            if from == Step::Profile {
                // The profile the wizard names is the active one; the shell renames it and keeps it in the store.
                cx.shell.rename_profile = self.state.profile_name().ok();
            }
        } else {
            self.state.advancing = false;
        }
        self.entered_step(cx);
    }

    /// What a step does when it is shown: Game and TTW look for the game on their own, Storage reads the free space,
    /// and Engine notices an Instance that already runs on the engine (its capabilities are written when the target
    /// is set).
    fn entered_step(&mut self, cx: &mut PageCx<'_>) {
        let s = &self.state;
        let idle = s.finding.is_none() && s.found.is_none() && s.find_failed.is_none();
        match s.step {
            Step::Game if idle && s.game.saved.is_none() && s.game.draft.is_empty() => {
                self.find(cx, Key::NewVegas);
            }
            Step::Storage if s.space == Fetch::Idle => self.read_space(cx),
            Step::Engine if s.instance_step == InstanceStep::Idle => {
                if s.instance().is_some_and(|i| runs_on_engine(&i)) {
                    self.state.instance_step = InstanceStep::Made;
                }
            }
            Step::Ttw
                if idle
                    && s.ttw == Choice::Undecided
                    && s.fallout3.saved.is_none()
                    && s.fallout3.draft.is_empty() =>
            {
                self.find(cx, Key::Fallout3);
            }
            _ => {}
        }
    }

    fn busy(&self) -> bool {
        self.state.saving()
            || matches!(
                self.state.instance_step,
                InstanceStep::Initialising | InstanceStep::Targeting
            )
            || self.state.far == Far::Building
    }

    fn pending_is_empty(&mut self) -> bool {
        self.pending.is_empty() && !self.busy()
    }
}

impl Page for Setup {
    fn view(&self) -> View {
        View::Flow(Flow::Setup)
    }

    fn title(&self) -> &'static str {
        msg::FLOW_SETUP
    }

    fn state_line(&self) -> String {
        STATE_STEP.replace("{n}", &self.state.step.number().to_string())
    }

    fn restore(&mut self, state: &crate::store::AppState) {
        self.restored.clone_from(&state.shared.setup);
    }

    fn capture(&self, state: &mut crate::store::AppState) {
        state.shared.setup = if self.state.config.ready().is_some() {
            self.state.progress()
        } else {
            self.restored.clone()
        };
    }

    fn pinned(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The step bar stays under the header while the step scrolls.
        if self.state.config.ready().is_some() {
            let names = Step::ALL.map(rail_name);
            stepper::stepper(ui, cx.tokens, &names, self.state.step.number() - 1, false);
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.state.config.ready().is_none() {
            return;
        }
        self.buttons(ui, cx);
        if ui.button(SKIP).clicked() {
            cx.shell.go_to = Some(View::Page(PageId::Home));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if std::mem::take(&mut cx.shell.restart_setup) {
            // Run setup again forgets what the wizard remembered and starts at Welcome.
            self.restored = Progress::default();
            self.state = State::default();
        } else if self.visits.returned(ui.ctx()) && self.pending_is_empty() {
            // Opened again: start from what is saved, at the step it was left on unless it ran to its end.
            if self.state.config.ready().is_some() {
                self.restored = self.state.progress();
            }
            self.state = State::default();
        }
        if self.state.config == Fetch::Idle {
            let first = !self.visits.loaded;
            self.visits.loaded = true;
            self.load(cx, first);
        }
        // The other profiles' names only grow while the wizard is open, so a name taken stays taken.
        for name in &cx.shell.profile_names {
            if *name != cx.shell.active_profile && !self.state.other_profiles.contains(name) {
                self.state.other_profiles.push(name.clone());
            }
        }
        self.take_answers(cx);
        self.track_far(cx);
        self.drive_next(cx);
        let t = *cx.tokens;
        match &self.state.config {
            Fetch::Idle | Fetch::Loading => {
                let _ = widgets::card(ui, |ui| mark(ui, &t, Mark::Info, READING));
                return;
            }
            Fetch::Failed(why) => {
                error_block(ui, &t, &UNREADABLE, Some(why));
                if ui.button(RETRY).clicked() {
                    self.state.config = Fetch::Idle;
                }
                return;
            }
            Fetch::Ready(_) => {}
        }
        // The page never asks for more than the window has, so a long line wraps instead of widening it.
        let room = (ui.ctx().content_rect().width() - 48.0).max(200.0);
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width().min(room).min(900.0));
            self.step_page(ui, cx);
        });
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// How a finished `raul lod generate` left the far view.
fn far_outcome(result: &Result<Output, String>) -> Far {
    let outcome = match result {
        Ok(out) => read_result(&out.stdout).map_err(|why| {
            if out.code == Some(0) {
                why
            } else {
                failure_of(out)
            }
        }),
        Err(why) => Err(why.clone()),
    };
    match outcome {
        Ok(o) if o.status == Status::Success => Far::Built,
        Ok(o) => Far::Failed(
            o.error
                .map_or_else(|| LOD_NOT_BUILT.to_owned(), |(_, message)| message),
        ),
        Err(why) => Far::Failed(why),
    }
}

impl Setup {
    fn step_page(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        match self.state.step {
            Step::Welcome => welcome(ui, &t),
            Step::Game => self.game(ui, cx),
            Step::Storage => self.storage(ui, cx),
            Step::Engine => self.engine(ui, cx),
            Step::Ttw => self.ttw(ui, cx),
            Step::Profile => self.profile(ui, cx),
            Step::Lod => self.lod(ui, &t),
            Step::Done => self.done(ui, &t),
        }
        // What Next waits for gets a line of its own under the step (UI-RULES A6).
        if let Some(why) = self.waits() {
            ui.add(egui::Label::new(RichText::new(why).color(t.muted.color())).wrap());
        }
    }

    fn field(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, key: Key) {
        let t = *cx.tokens;
        let (label, hint) = match key {
            Key::NewVegas => (LABEL_GAME, HINT_GAME),
            Key::Fallout3 => (LABEL_FALLOUT3, HINT_FALLOUT3),
            _ => (LABEL_STORAGE, HINT_STORAGE),
        };
        let busy = self.state.saving();
        let left = self
            .state
            .field_mut(key)
            .is_some_and(|f| path_field(ui, &t, f, label, hint, key != Key::Fallout3));
        if left && !busy {
            self.save(cx, key);
        }
    }

    /// The Find button of a folder row, drawn right to left.
    fn find_button(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, key: Key) {
        let can = available(&detect_command()) && self.state.finding.is_none();
        if ui
            .add_enabled(can, egui::Button::new(FIND))
            .on_disabled_hover_text(FIND_WAITING)
            .clicked()
        {
            self.find(cx, key);
        }
    }

    fn game(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_GAME, None);
        let s = &self.state;
        let refused = matches!(s.game.save, Save::Refused(_) | Save::Failed(_));
        let looking = s.finding == Some(Key::NewVegas);
        let nothing = s.found == Some(None) && s.game.saved.is_none();
        let ok = s.game.saved.is_some() && !s.game.changed() && !refused;
        let (m, word) = if looking {
            (Mark::Info, ST_LOOKING)
        } else if ok {
            (Mark::Ok, ST_FOUND)
        } else if refused {
            (Mark::Problem, ST_WRONG)
        } else if nothing {
            (Mark::Problem, ST_NOT_FOUND)
        } else {
            (Mark::Unset, ST_NOT_CHECKED)
        };
        let sub = if looking {
            LOOKING_IN.to_owned()
        } else {
            path_or(&s.game, NO_FOLDER)
        };
        let find_failed = s.find_failed.clone();
        wrow(ui, &t, ROW_GAME, Some(&sub), |ui| {
            self.find_button(ui, cx, Key::NewVegas);
            mark(ui, &t, m, word);
        });
        self.field(ui, cx, Key::NewVegas);
        if let Some(why) = find_failed.filter(|w| w != WAITING.what) {
            ui.label(RichText::new(why).monospace().color(t.muted.color()));
        }
        let s = &self.state;
        let refused = matches!(s.game.save, Save::Refused(_) | Save::Failed(_));
        if refused {
            banner(ui, &t, Mark::Problem, BAN_WRONG, BAN_FIND_BODY);
        } else if s.found == Some(None) && s.game.saved.is_none() && !s.game.changed() {
            banner(ui, &t, Mark::Problem, BAN_NOT_FOUND, BAN_FIND_BODY);
        } else if s.game.saved.is_some() && !s.game.changed() {
            note(ui, &t, GAME_FOUND_NOTE);
        }
    }

    fn storage(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_STORAGE, None);
        let s = &self.state;
        let low = s.low_space();
        let free = s.free_gb();
        let (m, word) = match (&s.space, free) {
            (Fetch::Loading, _) => (Mark::Info, ST_READING.to_owned()),
            (_, Some(g)) if low => (Mark::Warning, ST_FREE.replace("{n}", &g.to_string())),
            (_, Some(g)) => (Mark::Ok, ST_FREE.replace("{n}", &g.to_string())),
            _ => (Mark::Unset, ST_FREE_UNKNOWN.to_owned()),
        };
        let sub = path_or(&s.storage, NO_FOLDER);
        wrow(ui, &t, ROW_STORAGE, Some(&sub), |ui| mark(ui, &t, m, &word));
        self.field(ui, cx, Key::StorageRoot);
        let fraction = free.map(|g| {
            #[allow(clippy::cast_precision_loss)]
            let f = NEEDED_GB as f32 / g.max(1) as f32;
            f.min(1.0)
        });
        widgets::row_frame(ui, false, |ui| {
            let needed = RichText::new(SPACE_NEEDED).color(t.muted.color());
            if ui.available_width() < 520.0 {
                ui.vertical(|ui| {
                    ui.label(ROW_SPACE);
                    widgets::progress(ui, fraction);
                    ui.add(egui::Label::new(needed).wrap());
                });
            } else {
                ui.horizontal(|ui| {
                    ui.label(ROW_SPACE);
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.set_width((ui.available_width() - 260.0).max(60.0));
                        widgets::progress(ui, fraction);
                    });
                    ui.label(needed);
                });
            }
        });
        if low {
            banner(ui, &t, Mark::Warning, BAN_LOW, BAN_LOW_BODY);
        }
        note(ui, &t, STORAGE_NOTE);
    }

    fn engine(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_ENGINE, Some(SUB_ENGINE));
        let title = cx
            .shell
            .engine_version
            .as_ref()
            .map_or_else(|| ROW_ENGINE.to_owned(), |v| format!("{ROW_ENGINE} {v}"));
        let (m, word) = match &self.state.instance_step {
            InstanceStep::Idle => (Mark::Unset, ST_ENGINE_NOT),
            InstanceStep::Initialising | InstanceStep::Targeting => (Mark::Info, ST_ENGINE_WORKING),
            InstanceStep::Made => (Mark::Ok, ST_ENGINE_READY),
            InstanceStep::Failed(_) => (Mark::Problem, ST_ENGINE_FAILED),
        };
        wrow(ui, &t, &title, Some(ENGINE_SUB), |ui| mark(ui, &t, m, word));
        match &self.state.instance_step {
            InstanceStep::Initialising | InstanceStep::Targeting => {
                let what = if self.state.instance_step == InstanceStep::Initialising {
                    INITIALISING
                } else {
                    TARGETING
                };
                widgets::card(ui, |ui| {
                    ui.label(RichText::new(what).strong());
                    ui.add_space(8.0);
                    widgets::progress(ui, None);
                });
            }
            InstanceStep::Failed(why) => error_block(ui, &t, &SET_UP_FAILED, Some(why)),
            InstanceStep::Idle | InstanceStep::Made => {}
        }
        let (target, init) = self.engine_commands();
        if self.state.instance_step == InstanceStep::Idle
            && !(available(&target) && available(&init))
        {
            note(ui, &t, SET_UP_WAITING);
        }
        note(ui, &t, ENGINE_NOTE);
    }

    /// The two commands the Engine step can run: pointing at the engine, and making the Instance first.
    fn engine_commands(&self) -> (Command, Command) {
        let instance = self.state.instance().unwrap_or_default();
        let game = self.state.game.saved.clone().unwrap_or_default();
        (
            target_command(&instance),
            init_and_profile_command(&game, &instance),
        )
    }

    fn ttw(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_TTW, Some(SUB_TTW));
        let s = &self.state;
        let looking = s.finding == Some(Key::Fallout3);
        let ok = s.fallout3.saved.is_some() && !s.fallout3.changed();
        let (m, word) = if looking {
            (Mark::Info, ST_LOOKING)
        } else if ok {
            (Mark::Ok, ST_FOUND)
        } else if s.found == Some(None) {
            (Mark::Problem, ST_NOT_FOUND)
        } else {
            (Mark::Unset, ST_NOT_CHECKED)
        };
        let sub = if looking {
            ST_LOOKING.to_owned()
        } else {
            path_or(&s.fallout3, NO_FOLDER)
        };
        wrow(ui, &t, ROW_FALLOUT3, Some(&sub), |ui| {
            self.find_button(ui, cx, Key::Fallout3);
            mark(ui, &t, m, word);
        });
        self.field(ui, cx, Key::Fallout3);
        match self.state.ttw {
            Choice::Chosen => banner(ui, &t, Mark::Ok, BAN_TTW_WANTED, BAN_TTW_WANTED_BODY),
            Choice::Skipped => banner(ui, &t, Mark::Info, BAN_TTW_SKIPPED, BAN_TTW_SKIPPED_BODY),
            Choice::Undecided => {}
        }
    }

    fn profile(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_PROFILE, Some(SUB_PROFILE));
        let check = self.state.profile_name();
        egui::Frame::new()
            .fill(t.sel.color())
            .stroke(Stroke::new(1.0, t.accent.color()))
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(14, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(PROFILE_CARD)
                        .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                );
                ui.label(RichText::new(PROFILE_CARD_SUB).color(t.muted.color()));
                let _ = widgets::tag(ui, Tone::Neutral, PROFILE_CARD_TAG);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let label = ui.label(LABEL_PROFILE).id;
                    ui.add(
                        egui::TextEdit::singleline(&mut self.state.profile)
                            .char_limit(NAME_MAX)
                            .hint_text(FIRST_PROFILE)
                            .desired_width(280.0),
                    )
                    .labelled_by(label);
                });
                match check {
                    Err(NameError::Duplicate) => {
                        if let Some(text) = NameError::Duplicate.text(Named::Profile) {
                            ui.label(RichText::new(text).color(t.err.color()));
                        }
                    }
                    Err(_) => {
                        ui.label(RichText::new(PROFILE_NAME_EMPTY).color(t.muted.color()));
                    }
                    Ok(_) => {}
                }
            });
    }

    fn lod(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        heading(ui, t, TITLE_LOD, Some(SUB_LOD));
        widgets::card(ui, |ui| match &self.state.far {
            Far::Building => {
                let what = if self.state.far_phase.is_empty() {
                    ST_ENGINE_WORKING
                } else {
                    step_text(&self.state.far_phase)
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(what).strong());
                    if let Some(p) = self.state.far_percent {
                        ui.label(RichText::new(format!("{p} %")).color(t.muted.color()));
                    }
                });
                ui.add_space(8.0);
                widgets::progress(ui, self.state.far_percent.map(|p| f32::from(p) / 100.0));
            }
            Far::Built => mark(ui, t, Mark::Ok, ST_BUILT),
            Far::Later => mark(ui, t, Mark::Unset, LOD_LATER),
            Far::Failed(why) => error_block(ui, t, &LOD_FAILED, Some(why)),
            Far::Undecided => {
                ui.add(egui::Label::new(RichText::new(LOD_IDLE).color(t.muted.color())).wrap());
            }
        });
        if self.state.far == Far::Undecided
            && !available(&generate_command(
                &self.state.instance().unwrap_or_default(),
            ))
        {
            note(ui, t, BUILD_WAITING);
        }
    }

    fn done(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let s = &self.state;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 18.0;
                icon(ui, t, Mark::Ok);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(DONE_TITLE)
                            .text_style(theme::title_style())
                            .size(theme::base(ui.ctx()) * 1.25),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(DONE_LEAD).color(t.muted.color())).wrap(),
                    );
                });
            });
        });
        wrow(ui, t, ROW_DONE_GAME, None, |ui| {
            mark(ui, t, Mark::Ok, ST_FOUND);
        });
        let (m, word) = match (s.free_gb(), s.low_space()) {
            (Some(g), true) => (Mark::Warning, ST_FREE.replace("{n}", &g.to_string())),
            (Some(g), false) => (Mark::Ok, ST_FREE.replace("{n}", &g.to_string())),
            _ => (Mark::Ok, ST_FOUND.to_owned()),
        };
        wrow(ui, t, ROW_DONE_STORAGE, None, |ui| mark(ui, t, m, &word));
        wrow(ui, t, ROW_ENGINE, None, |ui| {
            mark(ui, t, Mark::Ok, ST_ENGINE_BUILT_IN);
        });
        let (m, word) = if s.want_ttw() {
            (Mark::Info, ST_ADDED)
        } else {
            (Mark::Unset, ST_NOT_ADDED)
        };
        wrow(ui, t, ROW_DONE_TTW, None, |ui| mark(ui, t, m, word));
        let name = s
            .profile_name()
            .unwrap_or_else(|_| FIRST_PROFILE.to_owned());
        wrow(ui, t, ROW_DONE_PROFILE, None, |ui| {
            let _ = widgets::tag(ui, Tone::Neutral, &name);
        });
        let (m, word) = if s.far == Far::Built {
            (Mark::Ok, ST_BUILT)
        } else {
            (Mark::Unset, ST_NOT_BUILT)
        };
        wrow(ui, t, ROW_DONE_LOD, None, |ui| mark(ui, t, m, word));
    }

    /// What a disabled Next waits for, in one line.
    fn waits(&self) -> Option<&'static str> {
        let refused = self.state.step_fields().iter().any(|k| {
            self.state
                .field(*k)
                .is_some_and(|f| matches!(f.save, Save::Refused(_) | Save::Failed(_)))
        });
        match self.state.missing() {
            Some(Missing::Game) => Some(MISSING_GAME),
            Some(Missing::Storage) => Some(MISSING_STORAGE),
            Some(Missing::Saving) => Some(MISSING_SAVING),
            Some(Missing::Instance) => Some(MISSING_ENGINE),
            Some(Missing::Ttw) => Some(MISSING_TTW),
            Some(Missing::ProfileName) => Some(MISSING_PROFILE),
            Some(Missing::Far) => Some(MISSING_FAR),
            Some(Missing::Building) => Some(MISSING_BUILDING),
            None if refused => Some(MISSING_REFUSED),
            None => None,
        }
    }

    /// Next and Back with the step's own buttons between them, for the floating action bar; drawn right to left.
    fn buttons(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let step = self.state.step;
        let why = self.waits();
        let label = match step {
            Step::Welcome => START,
            Step::Done => FINISH,
            Step::Ttw if self.state.ttw == Choice::Skipped => NEXT_NO_TTW,
            _ => NEXT,
        };
        let go = ui.add_enabled(
            why.is_none() && !self.state.advancing && !self.state.adding,
            shell::primary_button(&t, label),
        );
        if go.clicked() {
            if step == Step::Done {
                self.state.finished = true;
                cx.shell.go_to = Some(View::Page(PageId::Home));
            } else {
                self.state.advancing = true;
            }
        }
        match step {
            Step::Engine => {
                let failed = matches!(self.state.instance_step, InstanceStep::Failed(_));
                if failed || self.state.instance_step == InstanceStep::Idle {
                    let (target, init) = self.engine_commands();
                    let has =
                        std::path::Path::new(&self.state.instance().unwrap_or_default()).exists();
                    let can = available(&target) && (has || available(&init));
                    let label = if failed { TRY_AGAIN } else { SET_UP_ENGINE };
                    if ui.add_enabled(can, egui::Button::new(label)).clicked() {
                        self.set_up(cx, false);
                    }
                }
            }
            Step::Ttw => match self.state.ttw {
                Choice::Undecided => {
                    let can = !self.state.fallout3.draft.trim().is_empty() && !self.state.adding;
                    if ui.add_enabled(can, egui::Button::new(TTW_ADD)).clicked() {
                        self.state.adding = true;
                    }
                    if ui.button(TTW_SKIP).clicked() {
                        self.state.ttw = Choice::Skipped;
                    }
                }
                Choice::Skipped => {
                    if ui.button(TTW_ADD_INSTEAD).clicked() {
                        self.state.ask_ttw_again();
                    }
                }
                Choice::Chosen => {}
            },
            Step::Lod => match self.state.far {
                Far::Undecided | Far::Failed(_) => {
                    let can = available(&generate_command(
                        &self.state.instance().unwrap_or_default(),
                    ));
                    if ui.add_enabled(can, egui::Button::new(BUILD_NOW)).clicked() {
                        self.build_far(cx);
                    }
                    if ui.button(LATER).clicked() {
                        self.state.far = Far::Later;
                    }
                }
                Far::Later => {
                    if ui.button(BUILD_NOW_INSTEAD).clicked() {
                        self.state.far = Far::Undecided;
                        self.build_far(cx);
                    }
                }
                Far::Building => {
                    if ui.button(STOP).clicked() {
                        self.stop_far(cx);
                    }
                }
                Far::Built => {}
            },
            Step::Done if self.state.want_ttw() && ui.button(SET_UP_TTW).clicked() => {
                self.state.finished = true;
                cx.shell.go_to = Some(View::Flow(Flow::Ttw));
            }
            _ => {}
        }
        // Back waits for a running install, save or build, so it never runs against a changed folder.
        if step != Step::Welcome
            && ui
                .add_enabled(!self.busy(), egui::Button::new(BACK))
                .clicked()
        {
            self.state.back();
            self.entered_step(cx);
        }
    }
}

/// Whether the Instance in `instance` is set to run on the engine. An Instance file that cannot be read says no.
fn runs_on_engine(instance: &str) -> bool {
    std::fs::read_to_string(std::path::Path::new(instance).join("nvmod-instance.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .is_some_and(|record| record["target"] == "nv-rs")
}

/// The name of a step in the step bar.
fn rail_name(step: Step) -> &'static str {
    match step {
        Step::Welcome => RAIL_WELCOME,
        Step::Game => RAIL_GAME,
        Step::Storage => RAIL_STORAGE,
        Step::Engine => RAIL_ENGINE,
        Step::Ttw => RAIL_TTW,
        Step::Profile => RAIL_PROFILE,
        Step::Lod => RAIL_LOD,
        Step::Done => RAIL_DONE,
    }
}

/// The saved path of a field, else what is typed, else `none`.
fn path_or(f: &Field, none: &str) -> String {
    f.saved
        .clone()
        .filter(|_| !f.changed())
        .or_else(|| Some(f.draft.trim().to_owned()).filter(|d| !d.is_empty()))
        .unwrap_or_else(|| none.to_owned())
}

/// A step's heading (`h2`), with a muted line under it when the step has one.
fn heading(ui: &mut egui::Ui, t: &Tokens, title: &str, sub: Option<&str>) {
    ui.label(
        RichText::new(title)
            .text_style(theme::title_style())
            .size(theme::base(ui.ctx()) * 1.25),
    );
    if let Some(sub) = sub {
        ui.add(egui::Label::new(RichText::new(sub).color(t.muted.color())).wrap());
    }
    ui.add_space(8.0);
}

/// A muted line under a step's content.
fn note(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add_space(4.0);
    ui.add(egui::Label::new(RichText::new(text).color(t.muted.color())).wrap());
}

/// A row of the step (`.r`): a name with its path under it, and what the step says about it at the right end,
/// drawn right to left. In a narrow window the status goes under the name.
fn wrow(
    ui: &mut egui::Ui,
    t: &Tokens,
    name: &str,
    sub: Option<&str>,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    widgets::row_frame(ui, false, |ui| {
        let narrow = ui.available_width() < 520.0;
        let left = |ui: &mut egui::Ui| {
            ui.label(name);
            if let Some(sub) = sub {
                ui.add(
                    egui::Label::new(RichText::new(sub).monospace().color(t.muted.color()))
                        .truncate(),
                )
                .on_hover_text(sub);
            }
        };
        if narrow {
            ui.vertical(|ui| {
                left(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
            });
        } else {
            ui.horizontal(|ui| {
                let room = (ui.available_width() - 270.0).max(120.0);
                ui.vertical(|ui| {
                    ui.set_max_width(room);
                    left(ui);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), trailing);
            });
        }
    });
}

/// A status card (`.banner`): a mark, a semibold title and a muted line under it.
fn banner(ui: &mut egui::Ui, t: &Tokens, m: Mark, title: &str, body: &str) {
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(t.raise2.color())
        .corner_radius(12)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                icon(ui, t, m);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                    ui.add(egui::Label::new(RichText::new(body).color(t.muted.color())).wrap());
                });
            });
        });
}

/// The Welcome card (`.hero`): the mark of the Toolbox, then the greeting and how long the setup takes.
fn welcome(ui: &mut egui::Ui, t: &Tokens) {
    widgets::card(ui, |ui| {
        let narrow = ui.available_width() < 560.0;
        let mark_size = if narrow { 96.0 } else { 160.0 };
        let text = |ui: &mut egui::Ui| {
            ui.label(
                RichText::new(WELCOME_TITLE)
                    .text_style(theme::title_style())
                    .size(theme::base(ui.ctx()) * 1.9),
            );
            ui.add(egui::Label::new(RichText::new(WELCOME_LEAD).color(t.muted.color())).wrap());
            ui.add_space(6.0);
            ui.add(
                egui::Label::new(
                    RichText::new(WELCOME_TIME)
                        .text_style(theme::secondary_style())
                        .color(t.muted.color()),
                )
                .wrap(),
            );
        };
        if narrow {
            ui.vertical(|ui| {
                welcome_mark(ui, t, mark_size);
                ui.add_space(8.0);
                text(ui);
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 28.0;
                welcome_mark(ui, t, mark_size);
                ui.vertical(text);
            });
        }
    });
}

/// The round mark on the Welcome card: a gear in the brand colour on a raised disc.
fn welcome_mark(ui: &mut egui::Ui, tokens: &Tokens, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    let centre = rect.center();
    painter.circle_filled(centre, size / 2.0, tokens.raise2.color());
    let brand = Stroke::new(size / 22.0, tokens.brand.color());
    painter.circle_stroke(centre, size * 0.2, brand);
    painter.circle_stroke(centre, size * 0.07, brand);
    for tooth in 0..8_u8 {
        let angle = f32::from(tooth) * std::f32::consts::FRAC_PI_4;
        let (sin, cos) = angle.sin_cos();
        painter.line_segment(
            [
                centre + egui::vec2(cos, sin) * (size * 0.2),
                centre + egui::vec2(cos, sin) * (size * 0.28),
            ],
            brand,
        );
    }
}

/// The states the snapshot tests render.
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<Fixture> {
    let nv = "/games/steamapps/common/Fallout New Vegas";
    let fo3 = "/games/steamapps/common/Fallout 3 goty";
    let storage = "/users/player/raul-storage";
    let file = "/users/player/.config/raul/config.toml";
    let config = Config::with(
        file,
        &[
            (Key::NewVegas, nv),
            (Key::StorageRoot, storage),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    );
    let empty = || {
        State::opened(
            Config::with(file, &[]),
            Some("/users/player/.local/share/raul"),
        )
    };
    let base = State::opened(config, None);
    let made = State {
        instance_step: InstanceStep::Made,
        space: Fetch::Ready(180 * GB),
        ..base.clone()
    };
    let at = |step: Step, s: &State| Setup::with(State { step, ..s.clone() });
    let with_fo3 = {
        let mut s = made.clone();
        s.fallout3 = Field::new(Key::Fallout3, Some(fo3));
        s
    };
    let mut wrong = empty();
    wrong.step = Step::Game;
    wrong.game = Field::typed(
        Key::NewVegas,
        None,
        "/users/player/Downloads",
        Save::Refused(
            "/users/player/Downloads is not a Fallout: New Vegas folder: no FalloutNV.exe in it"
                .into(),
        ),
    );
    let mut missing = empty();
    missing.step = Step::Game;
    missing.found = Some(None);
    let mut looking = empty();
    looking.step = Step::Game;
    looking.finding = Some(Key::NewVegas);
    let mut taken = made.clone();
    taken.step = Step::Profile;
    taken.profile = "Hardcore".into();
    taken.other_profiles = vec!["Hardcore".into()];
    let mut no_fo3 = made.clone();
    no_fo3.step = Step::Ttw;
    no_fo3.found = Some(None);
    let done = State {
        step: Step::Done,
        ttw: Choice::Chosen,
        far: Far::Built,
        profile: "Beautiful".into(),
        ..made.clone()
    };
    vec![
        Fixture::new(
            "reading",
            Setup::with(State {
                config: Fetch::Loading,
                ..State::default()
            }),
        ),
        Fixture::new("welcome", Setup::with(base.clone())),
        Fixture::new("game-looking", Setup::with(looking)),
        Fixture::new("game-found", at(Step::Game, &base)),
        Fixture::new("game-not-found", Setup::with(missing)),
        Fixture::new("game-wrong-folder", Setup::with(wrong)),
        Fixture::new("storage", at(Step::Storage, &made)),
        Fixture::new(
            "storage-low",
            at(
                Step::Storage,
                &State {
                    space: Fetch::Ready(12 * GB),
                    ..made.clone()
                },
            ),
        ),
        Fixture::new("engine", at(Step::Engine, &base)),
        Fixture::new(
            "engine-working",
            at(
                Step::Engine,
                &State {
                    instance_step: InstanceStep::Targeting,
                    ..base.clone()
                },
            ),
        ),
        Fixture::new(
            "engine-failed",
            at(
                Step::Engine,
                &State {
                    instance_step: InstanceStep::Failed(
                        "The Instance folder could not be written: permission denied.".into(),
                    ),
                    ..base.clone()
                },
            ),
        ),
        Fixture::new("engine-made", at(Step::Engine, &made)),
        Fixture::new("ttw", Setup::with(no_fo3)),
        Fixture::new("ttw-found", at(Step::Ttw, &with_fo3)),
        Fixture::new(
            "ttw-wanted",
            at(
                Step::Ttw,
                &State {
                    ttw: Choice::Chosen,
                    ..with_fo3.clone()
                },
            ),
        ),
        Fixture::new(
            "ttw-skipped",
            at(
                Step::Ttw,
                &State {
                    ttw: Choice::Skipped,
                    ..made.clone()
                },
            ),
        ),
        Fixture::new("profile", at(Step::Profile, &made)),
        Fixture::new("profile-taken", Setup::with(taken)),
        Fixture::new("lod", at(Step::Lod, &made)),
        Fixture::new(
            "lod-building",
            at(
                Step::Lod,
                &State {
                    far: Far::Building,
                    far_percent: Some(40),
                    far_phase: "terrain".into(),
                    ..made.clone()
                },
            ),
        ),
        Fixture::new(
            "lod-failed",
            at(
                Step::Lod,
                &State {
                    far: Far::Failed(
                        "Could not read a terrain record of a synthetic plugin".into(),
                    ),
                    ..made.clone()
                },
            ),
        ),
        Fixture::new(
            "lod-built",
            at(
                Step::Lod,
                &State {
                    far: Far::Built,
                    ..made.clone()
                },
            ),
        ),
        Fixture::new(
            "lod-later",
            at(
                Step::Lod,
                &State {
                    far: Far::Later,
                    ..made.clone()
                },
            ),
        ),
        Fixture::new("done", Setup::with(done)),
        Fixture::new(
            "done-skipped",
            at(
                Step::Done,
                &State {
                    ttw: Choice::Skipped,
                    far: Far::Later,
                    space: Fetch::Ready(12 * GB),
                    ..made
                },
            ),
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
    use std::time::Duration;

    /// Answers each command as `raul` does on success and records them.
    #[derive(Default)]
    struct Script {
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl Exec for Script {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            let stdout = match args.first().map(String::as_str) {
                // `raul profile create` prints its profile as JSON.
                Some("profile") => {
                    r#"{"schema_version":1,"name":"Default","instance":"/i","created":true}"#
                }
                Some("detect") => "[]",
                Some("space") => {
                    r#"{"folder":"/s","free_bytes":150000000000,"total_bytes":500000000000}"#
                }
                _ => "",
            };
            Ok(Output {
                code: Some(0),
                stdout: stdout.into(),
                stderr: String::new(),
            })
        }
    }

    const SCRIPTED: &[&str] = &[
        "init",
        "target-nv-rs",
        "config-list",
        "config-get",
        "config-set",
        "config-unset",
        "detect",
        "space",
    ];

    fn harness(state: State, exec: &Arc<Script>) -> Harness<'static, App> {
        let app = App::fixture(
            Fixture::new("flow", Setup::with(state)),
            Jobs::new(exec.clone()).scripted(SCRIPTED),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run();
        h
    }

    /// Runs frames until the jobs have ended and the page has taken their answers.
    fn settle(h: &mut Harness<'static, App>) {
        for _ in 0..4 {
            h.run_steps(4);
            assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
        }
        h.run_steps(4);
    }

    /// Presses `label` and lets what it started finish.
    fn press(h: &mut Harness<'static, App>, label: &str) {
        h.run_steps(2);
        h.get_by_label(label).click();
        settle(h);
    }

    fn configured(storage: &str) -> State {
        State::opened(
            Config::with(
                "/c",
                &[(Key::NewVegas, "/games/nv"), (Key::StorageRoot, storage)],
            ),
            None,
        )
    }

    #[test]
    fn a_failed_build_says_why_and_a_missing_result_is_not_a_success() {
        let failed = far_outcome(&Ok(Output {
            code: Some(1),
            stdout: String::new(),
            stderr: "lodwright stopped\n".into(),
        }));
        assert_eq!(failed, Far::Failed("lodwright stopped".into()));
        assert_eq!(
            far_outcome(&Err("not started".into())),
            Far::Failed("not started".into())
        );
        assert!(matches!(
            far_outcome(&Ok(Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })),
            Far::Failed(_)
        ));
    }

    #[test]
    fn what_the_wizard_remembers_goes_to_the_state_file_and_comes_back() {
        let mut stored = crate::store::AppState::default();
        stored.shared.setup = Progress {
            step: Step::Lod,
            ttw: Choice::Skipped,
            lod: Choice::Undecided,
            profile: Some("Mine".into()),
            finished: false,
        };
        let mut page = Setup::default();
        page.restore(&stored);
        // Before the settings are read the wizard keeps what it was given, so a save never wipes it.
        let mut out = crate::store::AppState::default();
        page.capture(&mut out);
        assert_eq!(out.shared.setup, stored.shared.setup);
        // Once it runs it saves where it stands.
        page.state = State {
            step: Step::Done,
            ttw: Choice::Skipped,
            far: Far::Later,
            ..configured("/s")
        };
        page.capture(&mut out);
        assert_eq!(out.shared.setup.step, Step::Done);
        assert_eq!(out.shared.setup.ttw, Choice::Skipped);
        assert_eq!(out.shared.setup.lod, Choice::Skipped);
        let json = serde_json::to_string(&out).unwrap();
        let read: crate::store::AppState = serde_json::from_str(&json).unwrap();
        assert_eq!(read.shared.setup, out.shared.setup);
    }

    #[test]
    fn the_wizard_walks_its_eight_steps_names_the_profile_and_opens_home() {
        let storage = std::env::temp_dir().join("raul-setup-test-does-not-exist");
        let storage = storage.to_string_lossy().into_owned();
        let exec = Arc::new(Script::default());
        let mut h = harness(configured(&storage), &exec);
        press(&mut h, START);
        assert!(h.query_by_label_contains("Step 2 of 8").is_some());
        press(&mut h, NEXT);
        // Storage: the free space was read, and the step goes on.
        press(&mut h, NEXT);
        press(&mut h, SET_UP_ENGINE);
        for _ in 0..200 {
            if exec.calls.lock().unwrap().len() >= 5 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            h.run_steps(2);
        }
        settle(&mut h);
        press(&mut h, NEXT);
        // TTW: skip it, and Next without it.
        press(&mut h, TTW_SKIP);
        press(&mut h, NEXT_NO_TTW);
        // Profile: the default name is fine.
        press(&mut h, NEXT);
        assert_eq!(h.state().profiles().active().name, FIRST_PROFILE);
        // LOD: later, then the summary.
        press(&mut h, LATER);
        press(&mut h, NEXT);
        press(&mut h, FINISH);
        assert_eq!(h.state().view(), View::Page(PageId::Home));
        let calls = exec.calls.lock().unwrap();
        let instance = format!("{storage}/instance");
        let ran: Vec<&Vec<String>> = calls
            .iter()
            .filter(|c| matches!(c[0].as_str(), "init" | "profile" | "target"))
            .collect();
        assert_eq!(
            ran[0],
            &[
                "init",
                "--base",
                "/games/nv",
                "--instance",
                instance.as_str()
            ]
        );
        assert_eq!(
            ran[1],
            &[
                "profile",
                "create",
                "--name",
                "Default",
                "--instance",
                instance.as_str()
            ]
        );
        assert_eq!(
            ran[2],
            &["target", "nv-rs", "--instance", instance.as_str()]
        );
        assert!(
            calls.iter().any(|c| c[0] == "space"),
            "the Storage step read the free space: {calls:?}"
        );
        assert!(
            calls.iter().any(|c| c[0] == "detect"),
            "the TTW step looked for Fallout 3: {calls:?}"
        );
    }

    #[test]
    fn a_taken_profile_name_holds_next_and_says_so() {
        let exec = Arc::new(Script::default());
        let mut taken = State {
            step: Step::Profile,
            instance_step: InstanceStep::Made,
            profile: "Hardcore".into(),
            ..configured("/s")
        };
        taken.other_profiles = vec!["Hardcore".into()];
        let mut h = harness(taken, &exec);
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("A profile with that name exists.")
                .is_some()
        );
        assert!(h.query_by_label(MISSING_PROFILE).is_some());
    }

    #[test]
    fn an_instance_left_on_the_games_own_extender_is_pointed_at_the_engine() {
        // A storage folder whose Instance exists but never had its target set.
        let storage = nvmod_testkit::TempDir::new("gui-setup-vanilla-engine");
        let instance = storage.path().join("instance");
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(
            instance.join("nvmod-instance.json"),
            r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"vanilla"}"#,
        )
        .unwrap();
        let storage = storage.path().to_string_lossy().into_owned();
        let exec = Arc::new(Script::default());
        let mut h = harness(configured(&storage), &exec);
        for label in [START, NEXT, NEXT] {
            press(&mut h, label);
        }
        h.get_by_label(SET_UP_ENGINE).click();
        for _ in 0..200 {
            let done = exec.calls.lock().unwrap().iter().any(|c| c[0] == "target");
            if done {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            h.run_steps(2);
        }
        let calls = exec.calls.lock().unwrap();
        let writes: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c[0].as_str(), "init" | "profile" | "target"))
            .collect();
        assert_eq!(
            writes,
            [&vec![
                "target".to_owned(),
                "nv-rs".into(),
                "--instance".into(),
                format!("{storage}/instance")
            ]],
            "only the target is set: the Instance exists already"
        );
    }
}
