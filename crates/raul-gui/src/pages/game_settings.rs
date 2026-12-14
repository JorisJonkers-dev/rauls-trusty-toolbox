// SPDX-License-Identifier: GPL-3.0-only
//! The Game settings page of the Play group (demo: "Game settings", F-GAME-01 to F-GAME-08): the game's options in five
//! sections, one set for every Profile, and the game's INI files as text under "Show advanced settings". A change waits
//! in the page bar until "Save changes" writes it into every Profile's game files through `raul game set` (no toast for
//! each change).
//!
//! One controller per field (ADR 0029): an option is set by its control, or by a hand edit of its INI text, never both.
//! "Edit in the INI file instead" hands the option to its INI text (its control shows off, the value shows as read and the
//! row carries "Edited in INI"); turning it back asks first, and the INI text is replaced by the control's value.
//!
//! Three options cannot be used yet: the display choice and the Borderless window mode need INI keys that ADR 0029 does
//! not verify, so the display list is disabled with the reason and Borderless is not offered. Matching the mouse
//! sensitivity to CS2 or Valorant needs the New Vegas constant (ADR 0030), so the page offers the two numbers and no
//! result.
//!
//! The page draws through the frame's slots from a [`Snapshot`] built once a frame (`view.rs`, plain data) and acts on
//! the [`Act`]s the slots collect (`slots.rs`).

mod slots;
mod view;

use super::settings::{Pending, failure_of, settle, start, without_command_hints};
use super::{Fixture, Page, PageCx, ShellState};
use crate::catalogue::ErrorText;
use crate::pages::parts::confirm::Answer;
use eframe::egui;
use raul_core::game_settings::{File, Values};
use raul_ui_model::pages::game_settings::{self as model, parse, set_command, show_command};
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::Output;
use view::{Act, BarView, Body, CapState, ProblemView, Setting, SettingsView, Snapshot};

pub use view::OPTION_COUNT;

crate::texts!(TEXTS {
    OPTIONS_COUNT = "{count} options";
    EDITED_COUNT = "{count} options · {edited} edited in INI";
    CARD_DISPLAY = "Display";
    CARD_GRAPHICS = "Graphics";
    CARD_GAMEPLAY = "Gameplay";
    CARD_AUDIO = "Audio";
    CARD_CONTROLS = "Controls";
    ADVANCED = "Advanced";
    ADVANCED_SHOW = "Show advanced settings";
    LABEL_DISPLAY = "Display";
    LABEL_RESOLUTION = "Resolution";
    LABEL_WINDOW = "Window mode";
    LABEL_FRAME_CAP = "Frame rate limit";
    LABEL_VSYNC = "V-sync";
    LABEL_UPSCALING = "Upscaling";
    LABEL_LOOK = "Look";
    LABEL_SHADOW = "Shadow distance";
    LABEL_ANISOTROPY = "Texture filtering";
    LABEL_FOV = "Field of view";
    LABEL_SUBTITLES = "Subtitles";
    LABEL_VOLUME = "Master volume";
    LABEL_MUSIC = "Music";
    LABEL_SENSITIVITY = "Mouse sensitivity";
    LABEL_ACCEL = "Mouse acceleration";
    LABEL_VERTICAL = "Vertical = horizontal";
    LABEL_INVERT = "Invert mouse Y";
    LABEL_MATCH = "Match sensitivity from";
    HELP_UPSCALING = "Smaller render, sharper, more FPS";
    HELP_LOOK = "Original is the game’s own light";
    HELP_ANISOTROPY = "Sharper at steep angles";
    HELP_VERTICAL = "Same speed up and down";
    HELP_MATCH = "Same mouse feel as your shooter";
    HELP_UNVERIFIED = "Not verified for New Vegas yet";
    NEED_BORDERLESS = "Borderless needs engine support";
    HAND_SWITCH = "Edit in the INI file instead";
    HAND_BACK = "Back to the {kind}";
    USES_DISPLAY_SIZE = "Uses the display’s resolution";
    ON = "On";
    OFF = "Off";
    WINDOW_FULLSCREEN = "Fullscreen";
    WINDOW_BORDERLESS = "Borderless";
    WINDOW_WINDOWED = "Windowed";
    CAP_CUSTOM = "Custom…";
    CAP_OFF = "Off";
    CAP_FIELD = "Frame rate limit in fps";
    CAP_RANGE = "Use 20 to 500";
    CAP_UNIT = "fps";
    ON_OFF_OFF = "Off";
    ON_OFF_FSR = "FSR";
    LOOK_ORIGINAL = "Original";
    LOOK_MODERN = "Modern";
    MATCH_GAME_LABEL = "Game";
    MATCH_SENS_LABEL = "Its sensitivity";
    MATCH_SENS_UNIT = "sens.";
    MATCH_DPI_LABEL = "Mouse dpi";
    MATCH_DPI_UNIT = "dpi";
    MATCH_RESULT = "Result";
    MATCH_USE = "Use this";
    MATCH_NEEDS_MEASURE = "Matching needs a measured New Vegas value";
    INI_EDITED = "Edited in INI";
    INI_TAG = "Edited here";
    INI_LINK = "Set in Options → {card}";
    INI_OPEN = "Open in INI";
    INI_NONE = "No enabled mod adds an INI file.";
    INI_SEARCH = "Search {file}";
    INI_EMPTY = "This file has no lines.";
    INI_NO_MATCH = "No line in {file} matches “{q}”.";
    DIALOG_TITLE = "Go back to the {kind}?";
    DIALOG_COST = "Your INI value ({value}) will be replaced by {shown}.";
    DIALOG_ACTION = "Use {kind}";
    KIND_SLIDER = "slider";
    KIND_SWITCH = "switch";
    KIND_LIST = "list";
    KIND_BUTTONS = "buttons";
    UNSAVED = "Unsaved settings";
    DISCARD = "Discard";
    SAVE = "Save changes";
    SAVED = "Game settings saved for every profile.";
    READING = "Reading the game settings";
    NO_INSTANCE = "Choose a storage folder first; the game settings are written into its profiles.";
    READ_AGAIN = "Try again";
    SAVING = "Saving…";
});

crate::errors!(ERRORS {
    NOT_SAVED = (
        "The game settings were not saved",
        "Nothing changed. The line below says why."
    );
    UNREADABLE = (
        "The game settings could not be read",
        "The line below says why. The page shows the saved settings."
    );
});

/// The width of the page under which the bar leaves its state line out and the advanced toggle is an icon.
const NARROW_BAR: f32 = 760.0;

/// What a running job is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    /// Reading the settings; the tag pairs the answer with the `load` that asked for it, so a read of an
    /// Instance that has since changed is not applied (B47).
    Read(u64),
    Save,
}

/// The Game settings page: the saved set, the changes that wait, and the jobs that read or write.
#[derive(Debug)]
pub struct GameSettings {
    /// The saved set, one for every Profile, as the window keeps it. `None` until it is known.
    saved: Option<Values>,
    /// The changes that wait for "Save changes"; `None` when there are none.
    draft: Option<Values>,
    /// The set being written, while a save runs.
    saving: Option<Values>,
    /// The options the active Profile's files hold, read once when there is no saved set.
    read: Fetch<Values>,
    pending: Pending<Job>,
    failed: Option<String>,
    /// The INI files show, under the options.
    advanced: bool,
    /// The game file the INI files show; `None` is Fallout.ini.
    ini_file: Option<File>,
    /// The search text of the INI lines.
    ini_q: String,
    /// The option whose INI lines the person was sent to.
    hl: Option<&'static str>,
    /// The section the page scrolls to once it is drawn.
    scroll: Option<String>,
    /// The option whose "Back to the control" waits for the person's answer.
    hand_off: Option<Setting>,
    /// What the frame rate field keeps.
    cap: CapState,
    /// The game the match row names.
    match_game: String,
    /// The Instance the options were read from.
    instance: Option<String>,
    /// The tag of the read on its way: the count of the `load` that started it.
    read_tag: u64,
    /// What this frame draws, built once a frame.
    frame: Option<Snapshot>,
}

impl Default for GameSettings {
    fn default() -> Self {
        GameSettings {
            saved: None,
            draft: None,
            saving: None,
            read: Fetch::Idle,
            pending: Pending::default(),
            failed: None,
            advanced: false,
            ini_file: None,
            ini_q: String::new(),
            hl: None,
            scroll: None,
            hand_off: None,
            cap: CapState::default(),
            match_game: model::MATCH_GAMES[0].1.to_owned(),
            instance: None,
            read_tag: 0,
            frame: None,
        }
    }
}

impl GameSettings {
    /// The page with `saved` as its saved set and `draft` as changes waiting for Save, as a fixture shows it.
    pub fn with(saved: Values, draft: Option<Values>) -> GameSettings {
        GameSettings {
            saved: Some(saved),
            draft,
            ..GameSettings::default()
        }
    }

    /// The set the controls show: the draft, else the saved set, else the defaults.
    pub fn current(&self) -> Values {
        self.draft
            .clone()
            .or_else(|| self.saved.clone())
            .unwrap_or_default()
    }

    /// An editor of `values` that is not the page's own: the options over a set the caller keeps (the Benchmarks page
    /// edits its custom settings with the same controls). Nothing is read or written; see [`GameSettings::edit_cards`].
    pub fn editor(values: Values) -> GameSettings {
        GameSettings::with(values, None)
    }

    /// Draws the sections of the editor and returns the set they show after this frame's edits.
    pub fn edit_cards(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) -> Values {
        let current = self.current();
        let sections = view::sections(&current, &self.cap, &self.match_game, false, false);
        let ask = self.hand_off.map(|s| view::hand_question(s, &current));
        let acts = slots::Acts::default();
        crate::ui::settings::Settings::new().show(ui, |ui| {
            slots::sections(ui, &sections, None, &acts);
        });
        if let Some(ask) = ask
            && let Some(answer) = crate::pages::parts::confirm::show(ui, &ask)
        {
            acts.push(Act::Answer(answer));
        }
        self.apply(cx, acts.take());
        self.current()
    }

    /// Whether changes wait for "Save changes".
    pub fn unsaved(&self) -> bool {
        model::unsaved(self.draft.as_ref())
    }

    /// Changes the set in the draft; the bar goes when the draft is the saved set again.
    fn edit(&mut self, change: impl FnOnce(&mut Values)) {
        let mut draft = self.current();
        change(&mut draft);
        self.draft = model::settle(&self.saved.clone().unwrap_or_default(), Some(draft));
    }

    /// Reads the options of the active Profile, once, when the window has no saved set yet.
    fn load(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        if self.saved.is_some() || self.instance.as_deref() == Some(instance) {
            return;
        }
        self.instance = Some(instance.to_owned());
        let first = self.pending.is_empty();
        match start(cx, &show_command(instance)) {
            Ok(id) => {
                self.read_tag += 1;
                self.pending.add(Job::Read(self.read_tag), id);
                self.read = Fetch::Loading;
                if first {
                    settle(cx.jobs);
                }
            }
            Err(e) => self.read = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Asks for the settings once more after a read failed: the read runs again, as a fresh one (B29).
    fn read_again(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        self.instance = None;
        self.load(cx, &instance);
    }

    /// Writes the draft into every Profile.
    fn save(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        let Some(values) = self.draft.clone() else {
            return;
        };
        let json = serde_json::to_string(&values).unwrap_or_default();
        match start(cx, &set_command(instance, &json)) {
            Ok(id) => {
                self.pending.add(Job::Save, id);
                self.saving = Some(values);
                self.failed = None;
            }
            Err(e) => self.failed = Some(e.what.to_owned()),
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            match (job, answer(&result)) {
                // A read only applies while it is the latest one: an answer that arrives after the Instance
                // changed belongs to the read of the Instance that is gone (B47).
                (Job::Read(tag), Ok(values)) if tag == self.read_tag => {
                    if self.saved.is_none() {
                        self.saved = Some(values.clone());
                    }
                    self.read = Fetch::Ready(values);
                }
                (Job::Read(tag), Err(why)) if tag == self.read_tag => {
                    self.read = Fetch::Failed(why);
                }
                (Job::Read(_), _) => {}
                (Job::Save, Ok(_)) => {
                    self.saved = self.saving.take();
                    self.draft =
                        model::settle(&self.saved.clone().unwrap_or_default(), self.draft.take());
                    cx.shell.status = Some(SAVED.to_owned());
                }
                (Job::Save, Err(why)) => {
                    self.saving = None;
                    self.failed = Some(why);
                }
            }
        }
    }

    /// Takes in what happened since the last frame, then builds the snapshot the slots draw.
    fn update(&mut self, cx: &mut PageCx<'_>) {
        if let Some(instance) = cx.shell.instance.clone() {
            self.load(cx, &instance);
        }
        self.take_answers(cx);
        self.frame = Some(self.snapshot(cx.shell.instance.is_some()));
    }

    /// What this frame draws.
    fn snapshot(&self, has_instance: bool) -> Snapshot {
        let current = self.current();
        let busy = !self.pending.is_empty();
        let unsaved = self.unsaved().then_some(if self.saving.is_some() {
            SAVING
        } else {
            UNSAVED
        });
        Snapshot {
            bar: BarView {
                state: view::state_line(&current),
                unsaved,
                can_save: !busy && has_instance,
                can_discard: !busy,
                advanced: self.advanced,
            },
            body: self.body(&current, busy, has_instance),
            ask: self.hand_off.map(|s| view::hand_question(s, &current)),
        }
    }

    fn body(&self, current: &Values, busy: bool, has_instance: bool) -> Body {
        let mut problems = Vec::new();
        match (&self.read, has_instance) {
            // The failure is said whatever the page has, and Try again reads the settings once more (B29).
            (Fetch::Failed(why), _) => problems.push(problem(&UNREADABLE, why, true)),
            (_, false) if self.saved.is_none() => return Body::NoInstance,
            (Fetch::Loading | Fetch::Idle, _) if self.saved.is_none() => return Body::Reading,
            _ => {}
        }
        if let Some(why) = &self.failed {
            problems.push(problem(&NOT_SAVED, why, false));
        }
        let file = self.ini_file.unwrap_or(File::Fallout);
        Body::Settings(Box::new(SettingsView {
            problems,
            sections: view::sections(current, &self.cap, &self.match_game, busy, true),
            ini: self
                .advanced
                .then(|| view::ini(current, file, &self.ini_q, self.hl)),
            scroll: self.scroll.clone(),
        }))
    }

    /// Does what the person did.
    fn apply(&mut self, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            self.apply_one(cx, act);
        }
    }

    fn apply_one(&mut self, cx: &mut PageCx<'_>, act: Act) {
        let idle = self.pending.is_empty();
        match act {
            Act::Save => {
                if idle && let Some(instance) = cx.shell.instance.clone() {
                    self.save(cx, &instance);
                }
            }
            Act::Discard => {
                if idle {
                    self.draft = None;
                    self.cap = CapState::default();
                }
            }
            Act::Advanced => self.advanced = !self.advanced,
            Act::TryAgain => self.read_again(cx),
            Act::Set(setting, choice) => self.edit(|d| {
                view::apply(d, setting, &choice);
            }),
            Act::CapPick(words) => self.pick_cap(&words),
            Act::CapText(text) => {
                self.cap.text = text;
                self.cap.error = false;
            }
            Act::CapCommit(text) => self.commit_cap(&text),
            Act::Hand(setting) => self.edit(|d| view::set_hand(d, setting.id(), true)),
            Act::Back(setting) => self.hand_off = Some(setting),
            Act::OpenIni(setting) => {
                self.advanced = true;
                self.ini_file = view::option_file(setting.id());
                self.ini_q.clear();
                self.hl = Some(setting.id());
                self.scroll = Some(ADVANCED.to_owned());
            }
            Act::Go(id) => {
                if let Some(setting) = Setting::of(&id) {
                    self.scroll = Some(setting.card().id.to_owned());
                }
            }
            Act::IniFile(name) => self.ini_file = Some(view::file_named(&name)),
            Act::IniQuery(q) => self.ini_q = q,
            Act::IniEdit(id, text) => {
                let file = self.ini_file.unwrap_or(File::Fallout);
                self.edit(|d| {
                    view::set_line(d, file, &id, &text);
                });
            }
            Act::MatchGame(name) => self.match_game = name,
            Act::Answer(answer) => {
                // "Use slider" gives the option back to its control; Cancel keeps the INI text.
                if let Some(setting) = self.hand_off.take()
                    && answer == Answer::Ok
                {
                    self.edit(|d| view::set_hand(d, setting.id(), false));
                }
            }
        }
    }

    /// A pick in the frame rate list: a cap, Off, or the number field of Custom….
    fn pick_cap(&mut self, words: &str) {
        match view::cap_of(words) {
            Some(cap) => {
                self.cap = CapState::default();
                self.edit(|d| d.frame_cap = cap);
            }
            None => {
                self.cap = CapState {
                    custom: true,
                    text: self.current().frame_cap.to_string(),
                    error: false,
                };
            }
        }
    }

    /// The typed frame rate was committed: a cap from 20 to 500 is the draft's, anything else is refused inline.
    fn commit_cap(&mut self, text: &str) {
        match model::parse_cap(text) {
            Ok(cap) => {
                self.cap = CapState::default();
                self.edit(|d| d.frame_cap = cap);
            }
            Err(_) => self.cap.error = true,
        }
    }

    /// Draws the page in the frame's slots: what happened since the last frame is taken in, the snapshot is built once,
    /// and the slots draw it and act on what the person pressed.
    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }
}

/// The page in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut GameSettings,
    cx: &'a mut PageCx<'b>,
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::bar(ui, &snap.bar, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::body(ui, &snap, &acts);
        if self
            .cx
            .shell
            .unsaved
            .as_ref()
            .is_some_and(|u| !u.changes().is_empty() && !u.is_dismissed())
        {
            ui.add_space(slots::BAR_ROOM);
        }
        // A scroll to a section happens once, in the frame that drew it.
        self.page.scroll = None;
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        slots::over(ui, &snap, &acts);
        self.page.frame = Some(snap);
        self.page.apply(self.cx, acts.take());
        let full = ui.max_rect();
        let t = *self.cx.tokens;
        crate::changes::bar(
            ui,
            full,
            &t,
            None,
            self.cx.shell.unsaved.as_mut(),
            View::Page(PageId::GameSettings),
        );
    }
}

/// What a failed read or save says: the headline, and under it what the command said.
fn problem(e: &ErrorText, said: &str, retry: bool) -> ProblemView {
    let said = without_command_hints(said);
    ProblemView {
        what: e.what.to_owned(),
        detail: [e.detail, said.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" "),
        retry,
    }
}

impl Page for GameSettings {
    fn view(&self) -> View {
        View::Page(PageId::GameSettings)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_GAME_SETTINGS
    }

    fn state_line(&self) -> String {
        view::state_line(&self.current())
    }

    fn restore(&mut self, state: &crate::store::AppState) {
        self.saved.clone_from(&state.shared.game);
    }

    fn capture(&self, state: &mut crate::store::AppState) {
        state.shared.game.clone_from(&self.saved);
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        // The saved set, for the pages that say what a run used (the Benchmarks page).
        cx.shell.game_settings.clone_from(&self.saved);
    }

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        Some(self.draw(ui, shell, cx))
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// Reads the options a finished `raul game` command printed, or why it did not.
fn answer(result: &Result<Output, String>) -> Result<Values, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    let settings =
        parse(&out.stdout).and_then(|doc| doc.settings.ok_or_else(|| failure_of(out)))?;
    serde_json::from_value(settings).map_err(|e| format!("the options are not readable: {e}"))
}

/// The page as a fixture shows it: the saved set, with the changes waiting when the state has them.
fn fixture(name: &'static str, page: GameSettings) -> Fixture {
    Fixture {
        name,
        page: Box::new(page),
        // A storage folder is chosen, so Save changes has an Instance to write into.
        shell: ShellState {
            instance: Some(FIXTURE_INSTANCE.to_owned()),
            ..ShellState::default()
        },
    }
}

/// The Instance the fixtures pretend the window has.
pub const FIXTURE_INSTANCE: &str = "/fixtures/instance";

/// The page's states, as the demo's pictures show them.
pub fn fixtures() -> Vec<Fixture> {
    let saved = Values::default();
    let changed = Values {
        vsync: false,
        frame_cap: 144,
        ..saved.clone()
    };
    let custom = Values {
        frame_cap: 120,
        ..saved.clone()
    };
    let mut edited = saved.clone();
    edited.shadow = 5;
    edited
        .hand
        .insert("shadow".to_owned(), vec!["4500".to_owned()]);
    let read_failed = GameSettings {
        read: Fetch::Failed("the settings file is locked".to_owned()),
        instance: Some(FIXTURE_INSTANCE.to_owned()),
        ..GameSettings::default()
    };
    let reading = GameSettings {
        read: Fetch::Loading,
        instance: Some(FIXTURE_INSTANCE.to_owned()),
        ..GameSettings::default()
    };
    vec![
        fixture("options", GameSettings::with(saved.clone(), None)),
        fixture("reading", reading),
        Fixture::new("no-instance", GameSettings::default()),
        fixture("read-failed", read_failed),
        fixture(
            "unsaved-bar",
            GameSettings::with(saved.clone(), Some(changed.clone())),
        ),
        fixture(
            "saving",
            GameSettings {
                saving: Some(changed.clone()),
                ..GameSettings::with(saved.clone(), Some(changed.clone()))
            },
        ),
        fixture(
            "save-failed",
            GameSettings {
                failed: Some("the game files are read only".to_owned()),
                ..GameSettings::with(saved.clone(), Some(changed))
            },
        ),
        fixture(
            "custom-frame-cap",
            GameSettings {
                cap: CapState {
                    custom: true,
                    text: "120".to_owned(),
                    error: false,
                },
                ..GameSettings::with(custom, None)
            },
        ),
        fixture(
            "match-sensitivity",
            GameSettings {
                match_game: model::MATCH_GAMES[1].1.to_owned(),
                ..GameSettings::with(saved.clone(), None)
            },
        ),
        fixture(
            "ini-files",
            GameSettings {
                advanced: true,
                ..GameSettings::with(saved.clone(), None)
            },
        ),
        fixture(
            "edit-in-ini",
            GameSettings::with(edited.clone(), Some(edited.clone())),
        ),
        fixture(
            "ini-line",
            GameSettings {
                advanced: true,
                ini_file: Some(File::Fallout),
                hl: Some("shadow"),
                ..GameSettings::with(edited.clone(), Some(edited))
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::parts::confirm::Answer;
    use raul_core::game_settings::Window;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use view::Choice;

    #[allow(clippy::unnecessary_wraps)]
    fn out(stdout: &str, code: i64) -> Result<Output, String> {
        Ok(Output {
            code: Some(code),
            stdout: stdout.to_owned(),
            stderr: String::new(),
        })
    }

    /// Runs `f` with a page context that has `instance` as its Instance.
    fn with_cx<R>(instance: Option<&str>, f: impl FnOnce(&mut PageCx<'_>) -> R) -> R {
        let mut jobs = crate::jobs::Jobs::new(Arc::new(raul_ui_service::InProcessExec::new()));
        let mut shell = ShellState {
            instance: instance.map(str::to_owned),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        f(&mut cx)
    }

    /// The page after `acts`, with no Instance.
    fn after(mut page: GameSettings, acts: Vec<Act>) -> GameSettings {
        with_cx(None, |cx| page.apply(cx, acts));
        page
    }

    #[test]
    fn a_refusal_is_the_page_error_and_a_document_its_options() {
        let ok = r#"{"contract":"raul-game","settings":{"width":1280,"height":720},"changed":false,"error":null}"#;
        assert_eq!(answer(&out(ok, 0)).unwrap().width, 1280);
        let refused = r#"{"contract":"raul-game","settings":null,"changed":false,"error":{"code":"no-file","message":"start the game once"}}"#;
        assert_eq!(answer(&out(refused, 2)), Err("start the game once".into()));
        let odd =
            r#"{"contract":"raul-game","settings":{"width":"wide"},"changed":false,"error":null}"#;
        assert!(answer(&out(odd, 0)).unwrap_err().contains("not readable"));
        assert_eq!(answer(&Err("gone".to_owned())), Err("gone".to_owned()));
    }

    #[test]
    fn an_edit_that_returns_to_the_saved_set_leaves_no_draft() {
        let mut page = GameSettings::with(Values::default(), None);
        page.edit(|d| d.vsync = false);
        assert!(page.unsaved());
        page.edit(|d| d.vsync = true);
        assert!(!page.unsaved());
        assert_eq!(page.current(), Values::default());
    }

    #[test]
    fn the_fixtures_name_each_state_once() {
        let names: Vec<&str> = fixtures().iter().map(|f| f.name).collect();
        assert_eq!(
            names,
            [
                "options",
                "reading",
                "no-instance",
                "read-failed",
                "unsaved-bar",
                "saving",
                "save-failed",
                "custom-frame-cap",
                "match-sensitivity",
                "ini-files",
                "edit-in-ini",
                "ini-line",
            ]
        );
    }

    #[test]
    fn the_snapshot_says_what_the_page_has() {
        let page = GameSettings::with(Values::default(), None);
        let snap = page.snapshot(true);
        assert_eq!(snap.bar.state, "17 options");
        assert_eq!(snap.bar.unsaved, None);
        assert!(snap.bar.can_save && snap.bar.can_discard && !snap.bar.advanced);
        assert!(snap.ask.is_none());
        let Body::Settings(settings) = snap.body else {
            panic!("the settings show");
        };
        assert_eq!(settings.sections.len(), 5);
        assert!(
            settings.problems.is_empty() && settings.ini.is_none() && settings.scroll.is_none()
        );

        let changed = Values {
            vsync: false,
            ..Values::default()
        };
        let mut waiting = GameSettings::with(Values::default(), Some(changed.clone()));
        assert_eq!(waiting.snapshot(true).bar.unsaved, Some(UNSAVED));
        assert!(
            !waiting.snapshot(false).bar.can_save,
            "no Instance to write into"
        );
        waiting.saving = Some(changed);
        assert_eq!(waiting.snapshot(true).bar.unsaved, Some(SAVING));

        assert_eq!(
            GameSettings::default().snapshot(false).body,
            Body::NoInstance
        );
        let reading = GameSettings {
            read: Fetch::Loading,
            ..GameSettings::default()
        };
        assert_eq!(reading.snapshot(true).body, Body::Reading);
        let failed = GameSettings {
            read: Fetch::Failed("locked".to_owned()),
            failed: Some("read only".to_owned()),
            ..GameSettings::default()
        };
        let Body::Settings(settings) = failed.snapshot(false).body else {
            panic!("a failed read still shows the page");
        };
        let whats: Vec<&str> = settings.problems.iter().map(|p| p.what.as_str()).collect();
        assert_eq!(whats, [UNREADABLE.what, NOT_SAVED.what]);
        assert!(settings.problems[0].retry && !settings.problems[1].retry);
        assert!(settings.problems[0].detail.ends_with("locked"));
    }

    #[test]
    fn the_acts_of_the_controls_edit_the_draft() {
        let page = after(
            GameSettings::with(Values::default(), None),
            vec![
                Act::Set(Setting::Vsync, Choice::On(false)),
                Act::Set(Setting::Window, Choice::Pick(WINDOW_WINDOWED.to_owned())),
            ],
        );
        let draft = page.current();
        assert!(!draft.vsync);
        assert_eq!(draft.window, Window::Windowed);
        assert!(page.unsaved());
        let page = after(page, vec![Act::Discard]);
        assert!(!page.unsaved());
    }

    #[test]
    fn the_frame_rate_list_and_its_field_keep_what_is_typed_and_refuse_what_is_out_of_range() {
        let page = GameSettings::with(Values::default(), None);
        let page = after(page, vec![Act::CapPick(CAP_CUSTOM.to_owned())]);
        assert!(page.cap.custom);
        assert_eq!(page.cap.text, "60");
        let page = after(
            page,
            vec![Act::CapText("5".to_owned()), Act::CapCommit("5".to_owned())],
        );
        assert!(page.cap.error, "5 is not from 20 to 500");
        assert!(!page.unsaved());
        let page = after(page, vec![Act::CapText("100".to_owned())]);
        assert!(!page.cap.error, "typing clears the refusal");
        let page = after(page, vec![Act::CapCommit("100".to_owned())]);
        assert_eq!(page.current().frame_cap, 100);
        assert_eq!(page.cap, CapState::default());
        let page = after(page, vec![Act::CapPick("144".to_owned())]);
        assert_eq!(page.current().frame_cap, 144);
        let page = after(page, vec![Act::CapPick(CAP_OFF.to_owned())]);
        assert_eq!(page.current().frame_cap, 0);
    }

    #[test]
    fn a_hand_edit_is_asked_about_before_it_goes_back_to_the_control() {
        let page = after(
            GameSettings::with(Values::default(), None),
            vec![Act::Hand(Setting::Shadow)],
        );
        assert!(page.current().hand.contains_key("shadow"));
        assert!(page.unsaved());
        let asking = after(page, vec![Act::Back(Setting::Shadow)]);
        assert_eq!(asking.hand_off, Some(Setting::Shadow));
        assert!(asking.snapshot(true).ask.is_some());
        let kept = after(asking, vec![Act::Answer(Answer::Cancel)]);
        assert!(kept.hand_off.is_none());
        assert!(
            kept.current().hand.contains_key("shadow"),
            "Cancel keeps the INI text"
        );
        let asking = after(kept, vec![Act::Back(Setting::Shadow)]);
        let given = after(asking, vec![Act::Answer(Answer::Ok)]);
        assert!(
            given.current().hand.is_empty(),
            "Use slider gives the option back"
        );
        assert!(!given.unsaved());
        let nothing = after(given, vec![Act::Answer(Answer::Ok)]);
        assert!(
            !nothing.unsaved(),
            "an answer with no question changes nothing"
        );
    }

    #[test]
    fn the_ini_files_follow_the_acts_that_open_search_and_edit_them() {
        let mut edited = Values::default();
        view::set_hand(&mut edited, "shadow", true);
        let page = after(
            GameSettings::with(edited.clone(), Some(edited)),
            vec![Act::Advanced, Act::IniQuery("shadow".to_owned())],
        );
        assert!(page.advanced);
        assert_eq!(page.ini_q, "shadow");
        let page = after(page, vec![Act::OpenIni(Setting::Resolution)]);
        assert_eq!(page.ini_file, Some(File::Prefs));
        assert_eq!(page.ini_q, "");
        assert_eq!(page.hl, Some("res"));
        assert_eq!(page.scroll.as_deref(), Some(ADVANCED));
        let page = after(page, vec![Act::IniFile("Fallout.ini".to_owned())]);
        assert_eq!(page.ini_file, Some(File::Fallout));
        let id = raul_core::game_settings::other_id(File::Fallout, "Display", "fShadowDistance");
        let other = raul_core::game_settings::other_id(File::Fallout, "General", "uGridsToLoad");
        let page = after(
            page,
            vec![
                Act::IniEdit(id, "9000".to_owned()),
                Act::IniEdit(other.clone(), "7".to_owned()),
            ],
        );
        let now = page.current();
        assert_eq!(now.hand.get("shadow"), Some(&vec!["9000".to_owned()]));
        assert_eq!(now.other.get(&other).map(String::as_str), Some("7"));
        let page = after(page, vec![Act::Go("vsync".to_owned())]);
        assert_eq!(page.scroll.as_deref(), Some("display"));
        let page = after(
            page,
            vec![
                Act::Go("nope".to_owned()),
                Act::MatchGame("Valorant".to_owned()),
            ],
        );
        assert_eq!(page.scroll.as_deref(), Some("display"));
        assert_eq!(page.match_game, "Valorant");
        let page = after(page, vec![Act::Advanced]);
        assert!(!page.advanced);
        let Body::Settings(settings) = page.snapshot(true).body else {
            panic!("the settings show");
        };
        assert!(settings.ini.is_none());
    }

    #[test]
    fn without_an_instance_a_save_and_a_new_read_start_nothing() {
        let changed = Values {
            vsync: false,
            ..Values::default()
        };
        let page = after(
            GameSettings::with(Values::default(), Some(changed)),
            vec![Act::Save, Act::TryAgain],
        );
        assert!(page.saving.is_none() && page.pending.is_empty());
        assert!(page.unsaved());
    }

    #[test]
    fn a_save_and_a_read_start_jobs_and_a_busy_page_ignores_more() {
        let changed = Values {
            vsync: false,
            ..Values::default()
        };
        let mut page = GameSettings::with(Values::default(), Some(changed.clone()));
        with_cx(Some("/instance"), |cx| {
            page.apply(cx, vec![Act::Save]);
            assert_eq!(page.saving.as_ref(), Some(&changed));
            assert!(!page.pending.is_empty());
            // While the save runs, a second Save and a Discard do nothing.
            page.apply(cx, vec![Act::Save, Act::Discard]);
        });
        assert!(page.unsaved(), "Discard waits while a job runs");
        assert!(!page.snapshot(true).bar.can_save);
        let mut failing = GameSettings {
            read: Fetch::Failed("locked".to_owned()),
            ..GameSettings::default()
        };
        with_cx(Some("/instance"), |cx| {
            failing.apply(cx, vec![Act::TryAgain]);
        });
        assert!(matches!(failing.read, Fetch::Loading | Fetch::Failed(_)));
        assert_eq!(failing.instance.as_deref(), Some("/instance"));
    }

    // ---- Window tests for the read, the save and the controls. ----

    /// The window of `fixture`, with the game commands scripted as command lines through `exec`.
    fn harness(
        fixture: Fixture,
        exec: Arc<dyn raul_ui_service::Exec + Send + Sync>,
    ) -> egui_kittest::Harness<'static, crate::shell::App> {
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(exec).scripted(&["game-show", "game-set"]),
        );
        egui_kittest::Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            })
    }

    /// Records every command; the `game show` read fails the first time it runs with a line of its own, then
    /// answers the settings document.
    #[derive(Default)]
    struct FlakyShow {
        shows: AtomicUsize,
        calls: Mutex<Vec<Vec<String>>>,
    }

    impl raul_ui_service::Exec for FlakyShow {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            if args.first().map(String::as_str) == Some("game")
                && args.get(1).map(String::as_str) == Some("show")
                && self.shows.fetch_add(1, Ordering::SeqCst) == 0
            {
                return Ok(Output {
                    code: Some(1),
                    stdout: String::new(),
                    stderr: "the settings file is locked".to_owned(),
                });
            }
            Ok(game_answer())
        }
    }

    /// The answer of a `game` command that went through: the defaults.
    fn game_answer() -> Output {
        Output {
            code: Some(0),
            stdout: r#"{"contract":"raul-game","settings":{},"changed":true,"error":null}"#
                .to_owned(),
            stderr: String::new(),
        }
    }

    /// A page state by name, from the page's fixtures.
    fn state(name: &str) -> Fixture {
        fixtures()
            .into_iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("the {name} fixture"))
    }

    /// Steps the window until `done` holds, for up to about ten seconds.
    fn until(
        h: &mut egui_kittest::Harness<'static, crate::shell::App>,
        done: impl Fn(&egui_kittest::Harness<'static, crate::shell::App>) -> bool,
    ) {
        for _ in 0..1000 {
            h.run_steps(2);
            if done(h) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("the window never got there");
    }

    /// A read that fails is said, and the page asks for the settings again on "Try again" (B29).
    #[test]
    fn a_read_that_failed_is_said_and_can_be_asked_again() {
        use egui_kittest::kittest::Queryable;
        let exec = Arc::new(FlakyShow::default());
        let mut h = harness(
            fixture("game-read-failed", GameSettings::default()),
            exec.clone(),
        );
        until(&mut h, |h| {
            exec.shows.load(Ordering::SeqCst) >= 1 && h.query_by_label(UNREADABLE.what).is_some()
        });
        assert!(
            h.query_by_label(READ_AGAIN).is_some(),
            "the page offers to read again"
        );
        h.get_by_label(READ_AGAIN).click();
        until(&mut h, |_h| exec.shows.load(Ordering::SeqCst) >= 2);
        until(&mut h, |h| h.query_by_label(UNREADABLE.what).is_none());
    }

    /// Enter elsewhere does not commit the custom frame-rate cap of a field nobody typed in (B41).
    #[test]
    fn enter_elsewhere_does_not_commit_the_frame_rate_cap() {
        use egui_kittest::kittest::Queryable;
        let mut h = harness(state("custom-frame-cap"), Arc::new(FlakyShow::default()));
        h.run();
        assert!(
            h.query_by_label(CAP_FIELD).is_some(),
            "the custom cap field shows"
        );
        h.key_press(eframe::egui::Key::Enter);
        h.run_steps(4);
        assert!(
            h.query_by_label(CAP_FIELD).is_some(),
            "Enter elsewhere did not commit the cap: the field is still there"
        );
        assert!(
            h.query_by_role(eframe::egui::accesskit::Role::Alert)
                .is_none(),
            "and nothing was refused"
        );
    }

    /// The match-sensitivity numbers are read-only (B39): no field takes input, the row explains itself.
    #[test]
    fn the_match_sensitivity_numbers_take_no_input() {
        use egui_kittest::kittest::{NodeT, Queryable};
        let mut h = harness(state("match-sensitivity"), Arc::new(FlakyShow::default()));
        h.run();
        assert!(h.query_by_label(MATCH_SENS_LABEL).is_some());
        assert!(h.query_by_label(MATCH_DPI_LABEL).is_some());
        assert!(
            h.query_by_label(MATCH_NEEDS_MEASURE).is_some(),
            "the row says why there is no result"
        );
        assert!(
            h.get_by_label(MATCH_USE).accesskit_node().is_disabled(),
            "there is nothing to use yet"
        );
    }

    /// A save on its way says so in the page bar (B34).
    #[test]
    fn a_save_on_its_way_says_so_in_the_page_bar() {
        use egui_kittest::kittest::Queryable;
        let draft = Values {
            vsync: false,
            ..Values::default()
        };
        let mut h = harness(
            fixture(
                "game-saving",
                GameSettings::with(Values::default(), Some(draft)),
            ),
            Arc::new(SlowSet),
        );
        h.run();
        assert!(h.query_by_label(UNSAVED).is_some());
        h.get_by_label(SAVE).click();
        h.run_steps(2);
        assert!(
            h.query_by_label(SAVING).is_some(),
            "the bar says the save runs"
        );
    }

    /// Answers the save slowly, so a save on its way can be seen; the read is quick.
    struct SlowSet;

    impl raul_ui_service::Exec for SlowSet {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args.get(1).map(String::as_str) == Some("set") {
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
            Ok(game_answer())
        }
    }

    /// A save without an Instance is not offered: the button waits and nothing runs (B46).
    #[test]
    fn a_save_without_an_instance_waits_and_starts_nothing() {
        use egui_kittest::kittest::NodeT;
        use egui_kittest::kittest::Queryable;
        let exec = Arc::new(FlakyShow::default());
        let draft = Values {
            vsync: false,
            ..Values::default()
        };
        let mut h = harness(
            Fixture::new(
                "game-no-instance",
                GameSettings::with(Values::default(), Some(draft)),
            ),
            exec.clone(),
        );
        h.run();
        assert!(
            h.get_by_label(SAVE).accesskit_node().is_disabled(),
            "the save waits for an Instance"
        );
        h.get_by_label(SAVE).click();
        h.run_steps(4);
        assert!(
            !exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.get(1).map(String::as_str) == Some("set")),
            "no save was started"
        );
    }

    /// A read of an Instance that changed while it ran is not applied: the answer of the read that is gone is
    /// dropped, and the one of the read that runs now is kept (B47).
    #[test]
    fn a_read_answer_of_an_instance_that_changed_is_not_applied() {
        /// Answers each read with its own number in the frame cap, so the two reads differ.
        struct Counting {
            reads: AtomicUsize,
        }

        impl raul_ui_service::Exec for Counting {
            fn run(&self, args: &[String]) -> Result<Output, String> {
                if args.first().map(String::as_str) == Some("game") {
                    let n = self.reads.fetch_add(1, Ordering::SeqCst) + 1;
                    return Ok(Output {
                        code: Some(0),
                        stdout: format!(
                            r#"{{"contract":"raul-game","settings":{{"frame_cap":{n}}},"changed":false,"error":null}}"#
                        ),
                        stderr: String::new(),
                    });
                }
                Ok(Output {
                    code: Some(0),
                    stdout: String::new(),
                    stderr: String::new(),
                })
            }
        }
        let mut jobs = crate::jobs::Jobs::new(Arc::new(Counting {
            reads: AtomicUsize::new(0),
        }))
        .scripted(&["game-show"]);
        let mut page = GameSettings::default();
        let mut shell = ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            page.load(&mut cx, "instance-a");
        }
        assert!(jobs.wait_all(std::time::Duration::from_millis(500)));
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            // The Instance changed while the first read was on its way; the page reads the new one too.
            page.load(&mut cx, "instance-b");
        }
        assert!(jobs.wait_all(std::time::Duration::from_millis(500)));
        {
            let mut cx = PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            page.take_answers(&mut cx);
        }
        assert_eq!(
            page.saved.as_ref().map(|v| v.frame_cap),
            Some(2),
            "the answer of the read that is gone is not applied"
        );
    }

    #[test]
    fn the_saved_set_is_published_for_the_pages_that_say_what_a_run_used() {
        let mut jobs = crate::jobs::Jobs::new(Arc::new(raul_ui_service::InProcessExec::new()));
        let mut shell = ShellState::default();
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        let mut page = GameSettings::default();
        page.background(&mut cx);
        assert_eq!(
            cx.shell.game_settings, None,
            "nothing is known before the read"
        );
        let saved = Values {
            width: 2560,
            ..Values::default()
        };
        let mut page = GameSettings::with(saved.clone(), None);
        page.edit(|d| d.width = 800);
        page.background(&mut cx);
        assert_eq!(
            cx.shell.game_settings,
            Some(saved),
            "the draft is not the saved set"
        );
    }

    #[test]
    fn an_editor_holds_its_own_set_and_the_page_keeps_nothing_of_it() {
        let editor = GameSettings::editor(Values {
            height: 720,
            ..Values::default()
        });
        assert_eq!(editor.current().height, 720);
        assert!(!editor.unsaved());
    }
}
