// SPDX-License-Identifier: GPL-3.0-only
//! The Game settings page of the Play group (demo: "Game settings", F-GAME-01 to F-GAME-08): the game's options in five
//! cards, one set for every Profile, and the game's INI files as text. A change waits in the unsaved bar until "Save
//! changes" writes it into every Profile's game files through `raul game set` (no toast for each change).
//!
//! One controller per field (ADR 0029): an option is set by its control, or by a hand edit of its INI text, never both.
//! "Edit in the INI file instead" hands the option to its INI text (its control shows off, the value shows as read and the
//! row carries "Edited in INI"); turning it back asks first, and the INI text is replaced by the control's value.
//!
//! Three options cannot be used yet: the display choice and the Borderless window mode need INI keys that ADR 0029 does
//! not verify, so their controls show disabled with the reason. Matching the mouse sensitivity to CS2 or Valorant needs
//! the New Vegas constant (ADR 0030), so the page offers the two numbers and no result.

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::settings::{Pending, error_block, failure_of, section, settle, start};
use super::{Fixture, Page, PageCx, ShellState};
use crate::catalogue::ErrorText;
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui::{self, RichText};
use raul_core::game_settings::{File, Look, OPTIONS, OTHER_LINES, Values, Window, other_id};
use raul_ui_model::pages::game_settings::{
    self as model, ANISOTROPY, FRAME_CAPS, MATCH_GAMES, SENSITIVITY_RANGE, SHADOW_STEPS, parse,
    set_command, show_command,
};
use raul_ui_model::pages::settings::Fetch;
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    OPTIONS_COUNT = "{count} options";
    EDITED_COUNT = "{count} options · {edited} edited in INI";
    TAB_OPTIONS = "Options";
    TAB_INI = "INI files";
    CARD_DISPLAY = "Display";
    CARD_GRAPHICS = "Graphics";
    CARD_GAMEPLAY = "Gameplay";
    CARD_AUDIO = "Audio";
    CARD_CONTROLS = "Controls";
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
    HAND_SWITCH = "Edit in the INI file instead";
    USES_DISPLAY_SIZE = "Uses the display’s resolution";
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
    MATCH_GAME = "Game";
    MATCH_SENSITIVITY = "Sensitivity";
    MATCH_DPI = "Mouse DPI";
    MATCH_NEEDS_MEASURE = "Matching needs a measured New Vegas value";
    INI_GAME_FILES = "Game files";
    INI_EDITED = "Edited in INI";
    INI_SET = "Set in Options";
    INI_OTHER = "Other lines";
    INI_OPEN = "Open in INI";
    INI_OPEN_OPTION = "Open option";
    INI_LOCKED = "Set in Options";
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

/// The dialog that asks before an option goes back from its INI text to its control.
const HAND_DIALOG: &str = "game-settings-hand-off";

/// Reading again after a read failed.
const READ_AGAIN: &str = "Try again";

/// A save on its way.
const SAVING: &str = "Saving…";

/// What a running job is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    /// Reading the settings; the tag pairs the answer with the `load` that asked for it, so a read of an
    /// Instance that has since changed is not applied (B47).
    Read(u64),
    Save,
}

/// The two views of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Options,
    Ini,
}

/// The Game settings page: the saved set, the changes that wait, and the jobs that read or write.
#[derive(Debug, Default)]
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
    /// The view showing: the Options cards or the INI files.
    tab: Tab,
    /// The game file the INI files view shows; `None` is Fallout.ini.
    ini_file: Option<File>,
    /// The option rows that are folded open.
    open: BTreeSet<&'static str>,
    /// The option whose "Edit in the INI file instead" was switched off, until the person answers the dialog.
    hand_off: Option<&'static str>,
    /// "Custom…" was chosen in the frame rate list.
    cap_custom: bool,
    /// What the frame rate field shows while it is being typed in.
    cap_text: String,
    /// The typed frame rate cap is not from 20 to 500.
    cap_error: bool,
    /// Whether the match sensitivity row is open.
    match_open: bool,
    match_game: usize,
    match_sensitivity: String,
    match_dpi: String,
    /// The Instance the options were read from.
    instance: Option<String>,
    /// The tag of the read on its way: the count of the `load` that started it.
    read_tag: u64,
}

impl GameSettings {
    /// The page with `saved` as its saved set and `draft` as changes waiting for Save, as a fixture shows it.
    pub fn with(saved: Values, draft: Option<Values>) -> GameSettings {
        GameSettings {
            saved: Some(saved),
            draft,
            match_sensitivity: "1".to_owned(),
            match_dpi: "800".to_owned(),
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

    /// An editor of `values` that is not the page's own: the Options cards over a set the caller keeps (the Benchmarks
    /// page edits its custom settings with the same controls). Nothing is read or written; see [`GameSettings::edit_cards`].
    pub fn editor(values: Values) -> GameSettings {
        GameSettings::with(values, None)
    }

    /// Draws the Options cards of the editor and returns the set they show after this frame's edits.
    pub fn edit_cards(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) -> Values {
        self.take_hand_off(cx);
        let t = *cx.tokens;
        let current = self.current();
        self.cards(ui, cx, &t, &current, false);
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

    /// The answer to the hand-off dialog: "Use slider" gives the option back to its control.
    fn take_hand_off(&mut self, cx: &mut PageCx<'_>) {
        if let Some(answer) = cx.dialogs.take_answer(HAND_DIALOG)
            && let Some(id) = self.hand_off.take()
            && answer == Answer::Confirmed
        {
            self.edit(|d| set_hand(d, id, false));
        }
    }

    /// Opens the dialog that asks before an option goes back to its control.
    fn ask_hand_off(&mut self, cx: &mut PageCx<'_>, setting: Setting) {
        let current = self.current();
        let id = setting.id();
        let kind = setting.kind_word();
        let value = option_texts(&current, id).join(" / ");
        let shown = setting.shown(&current);
        cx.dialogs.open(Dialog::confirm(
            HAND_DIALOG,
            DIALOG_TITLE.replace("{kind}", kind),
            DIALOG_COST
                .replace("{value}", &value)
                .replace("{shown}", &shown),
            DIALOG_ACTION.replace("{kind}", kind),
        ));
        self.hand_off = Some(id);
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
        let edited = self.current().hand.len();
        if edited == 0 {
            OPTIONS_COUNT.replace("{count}", &OPTION_COUNT.to_string())
        } else {
            EDITED_COUNT
                .replace("{count}", &OPTION_COUNT.to_string())
                .replace("{edited}", &edited.to_string())
        }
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

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if !self.unsaved() {
            return;
        }
        // Right to left: Save changes is the primary button, Discard beside it, the words at the left. The save
        // waits while a job runs, and is not offered without an Instance to write into (B46).
        let idle = self.pending.is_empty();
        let can_save = idle && cx.shell.instance.is_some();
        if widgets::bar_button(ui, can_save, ButtonKind::Primary, Some(Icon::Check), SAVE).clicked()
            && let Some(instance) = cx.shell.instance.clone()
        {
            self.save(cx, &instance);
        }
        if widgets::bar_button(ui, idle, ButtonKind::Quiet, None, DISCARD).clicked() {
            self.draft = None;
            self.cap_custom = false;
            self.cap_error = false;
        }
        // The save says it is on its way; a save without an Instance is not offered (nothing would run).
        let saving = self.saving.is_some();
        let line = if saving { SAVING } else { UNSAVED };
        ui.label(RichText::new(line).color(theme::display(ui.ctx()).tokens().muted.color()));
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if let Some(instance) = cx.shell.instance.clone() {
            self.load(cx, &instance);
        }
        self.take_answers(cx);
        self.take_hand_off(cx);
        let t = *cx.tokens;
        let busy = !self.pending.is_empty();
        let read_failed = match &self.read {
            Fetch::Failed(why) => Some(why.clone()),
            _ => None,
        };
        let mut read_again = false;
        match (&self.read, cx.shell.instance.is_some()) {
            (Fetch::Failed(_), _) => {
                // The failure is said whatever the page has, and Try again reads the settings once more (B29).
                error_block(ui, &t, &UNREADABLE, read_failed.as_deref());
                if widgets::small_button(ui, ButtonKind::Ghost, READ_AGAIN).clicked() {
                    read_again = true;
                }
            }
            (_, false) if self.saved.is_none() => {
                ui.label(RichText::new(NO_INSTANCE).color(t.muted.color()));
                return;
            }
            (Fetch::Loading | Fetch::Idle, _) if self.saved.is_none() => {
                ui.label(RichText::new(READING).color(t.muted.color()));
                return;
            }
            _ => {}
        }
        if read_again {
            self.read_again(cx);
        }
        if let Some(why) = self.failed.clone() {
            error_block(ui, &t, &NOT_SAVED, Some(&why));
        }
        let tabs = [TAB_OPTIONS, TAB_INI].map(str::to_owned);
        let selected = usize::from(self.tab == Tab::Ini);
        if let Some(i) = crate::blocks::tab_strip(ui, &tabs, selected) {
            self.tab = if i == 1 { Tab::Ini } else { Tab::Options };
        }
        let current = self.current();
        if self.tab == Tab::Ini {
            self.ini_tab(ui, &t, &current);
        } else {
            self.cards(ui, cx, &t, &current, busy);
        }
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl GameSettings {
    /// The five cards of the Options tab, each row drawn by its option.
    fn cards(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        current: &Values,
        busy: bool,
    ) {
        for card in CARDS {
            section(ui, card.id, card.title, |ui| {
                ui.add_enabled_ui(!busy, |ui| {
                    for option in card.options {
                        option.show(self, ui, t, current, cx);
                    }
                });
            });
        }
    }

    /// The INI files view: the game file chosen, its lines in three groups, and the lines edited as text.
    fn ini_tab(&mut self, ui: &mut egui::Ui, t: &Tokens, v: &Values) {
        let file = self.ini_file.unwrap_or(File::Fallout);
        let names = File::ALL.map(|f| f.name().to_owned());
        let selected = File::ALL.iter().position(|f| *f == file).unwrap_or(0);
        plain_row(ui, INI_GAME_FILES, None, |ui| {
            if let Some(i) = widgets::segmented(ui, &names, selected) {
                self.ini_file = Some(File::ALL[i]);
            }
        });
        ui.add_space(8.0);
        let lines = file_lines(v, file);
        let edited: Vec<&IniLine> = lines
            .iter()
            .filter(|l| matches!(l.owner, Owner::Hand(_)))
            .collect();
        let set: Vec<&IniLine> = lines
            .iter()
            .filter(|l| matches!(l.owner, Owner::Option(_)))
            .collect();
        let other: Vec<&IniLine> = lines
            .iter()
            .filter(|l| matches!(l.owner, Owner::Other))
            .collect();
        for (title, group) in [(INI_EDITED, edited), (INI_SET, set), (INI_OTHER, other)] {
            if group.is_empty() {
                continue;
            }
            section(ui, title, title, |ui| {
                for line in group {
                    self.ini_line(ui, t, line);
                }
            });
        }
    }

    /// One line of a game file: an editable text for a hand edit or a line with no option, a locked line for a line the
    /// Options tab sets.
    fn ini_line(&mut self, ui: &mut egui::Ui, t: &Tokens, line: &IniLine) {
        let head = format!("[{}]", line.section);
        let key = format!("{}=", line.key);
        match line.owner {
            Owner::Option(id) => {
                let shown = format!("{head}  {}={}", line.key, line.text);
                Row {
                    title: &shown,
                    sub: None,
                    selected: false,
                }
                .show(ui, |ui| {
                    if widgets::small_button(ui, ButtonKind::Ghost, OPEN_OPTION_LABEL).clicked() {
                        self.tab = Tab::Options;
                        self.open.insert(id);
                    }
                    widgets::tag_icon(ui, Tone::Neutral, Some(Icon::Lock), INI_LOCKED);
                });
            }
            Owner::Hand(_) | Owner::Other => {
                let mut text = line.text.clone();
                let hand = matches!(line.owner, Owner::Hand(_));
                let mut edited = false;
                // The demo's order: the section, the key, the field, then the tag at the right end. A narrow window
                // moves what does not fit to the next line.
                widgets::row_frame(ui, false, |ui| {
                    let wide = ui.available_width() >= INI_COLUMNS_WIDE;
                    ui.horizontal_wrapped(|ui| {
                        let section = RichText::new(head).monospace().color(t.muted.color());
                        ini_column(ui, section, wide.then_some(INI_SECTION_WIDTH));
                        let name = RichText::new(key).monospace().color(t.text.color());
                        ini_column(ui, name, wide.then_some(INI_KEY_WIDTH));
                        let field = crate::widgets::TextField::new(&mut text, "")
                            .monospace()
                            .width(INI_FIELD_WIDTH.min(ui.max_rect().width()))
                            .show(ui);
                        field.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::TextInput, true, line.key)
                        });
                        edited = field.changed();
                        if hand && wide {
                            let end = egui::Layout::right_to_left(egui::Align::Center);
                            ui.with_layout(end, |ui| widgets::tag(ui, Tone::Warn, INI_EDITED));
                        } else if hand {
                            widgets::tag(ui, Tone::Warn, INI_EDITED);
                        }
                    });
                });
                if edited {
                    let line = line.clone();
                    self.edit(|d| set_line(d, &line, text));
                }
            }
        }
    }
}

/// The columns of an editable INI line (the demo's `min-width` of the section and the key, and its field).
const INI_SECTION_WIDTH: f32 = 76.0;
const INI_KEY_WIDTH: f32 = 150.0;
const INI_FIELD_WIDTH: f32 = 240.0;
/// The least row width at which an INI line stands in columns on one line.
const INI_COLUMNS_WIDE: f32 = 620.0;

/// One word of an INI line, kept whole, in a column at least `width` wide.
fn ini_column(ui: &mut egui::Ui, text: RichText, width: Option<f32>) {
    let used = ui.add(egui::Label::new(text).extend()).rect.width();
    if let Some(width) = width {
        ui.add_space((width - used).max(0.0));
    }
}

/// The text of "Open option" beside a locked INI line.
const OPEN_OPTION_LABEL: &str = "Open option";

/// The options in the window's order: the card and the rows, as the demo lists them (17 in all).
pub const OPTION_COUNT: usize = 17;

/// One card of the page.
struct Card {
    id: &'static str,
    title: &'static str,
    options: &'static [Setting],
}

/// One row of the page, by what it changes.
#[derive(Clone, Copy)]
enum Setting {
    Display,
    Resolution,
    Window,
    FrameCap,
    Vsync,
    Upscaling,
    Look,
    Shadow,
    Anisotropy,
    Fov,
    Subtitles,
    Volume,
    Music,
    Sensitivity,
    Accel,
    Vertical,
    Invert,
    Match,
}

const CARDS: &[Card] = &[
    Card {
        id: "display",
        title: CARD_DISPLAY,
        options: &[
            Setting::Display,
            Setting::Resolution,
            Setting::Window,
            Setting::FrameCap,
            Setting::Vsync,
        ],
    },
    Card {
        id: "graphics",
        title: CARD_GRAPHICS,
        options: &[
            Setting::Upscaling,
            Setting::Look,
            Setting::Shadow,
            Setting::Anisotropy,
        ],
    },
    Card {
        id: "gameplay",
        title: CARD_GAMEPLAY,
        options: &[Setting::Fov, Setting::Subtitles],
    },
    Card {
        id: "audio",
        title: CARD_AUDIO,
        options: &[Setting::Volume, Setting::Music],
    },
    Card {
        id: "controls",
        title: CARD_CONTROLS,
        options: &[
            Setting::Sensitivity,
            Setting::Accel,
            Setting::Vertical,
            Setting::Invert,
            Setting::Match,
        ],
    },
];

impl Setting {
    /// The option's id in the model (`raul_core::game_settings::OPTIONS`); the match row has none.
    fn id(self) -> &'static str {
        match self {
            Setting::Display => "display",
            Setting::Resolution => "res",
            Setting::Window => "win",
            Setting::FrameCap => "cap",
            Setting::Vsync => "vsync",
            Setting::Upscaling => "up",
            Setting::Look => "look",
            Setting::Shadow => "shadow",
            Setting::Anisotropy => "aniso",
            Setting::Fov => "fov",
            Setting::Subtitles => "subs",
            Setting::Volume => "vol",
            Setting::Music => "music",
            Setting::Sensitivity => "sens",
            Setting::Accel => "accel",
            Setting::Vertical => "vsame",
            Setting::Invert => "invy",
            Setting::Match => "match",
        }
    }

    /// The word the dialog uses for the control: slider, switch, list or buttons.
    fn kind_word(self) -> &'static str {
        match self {
            Setting::Resolution | Setting::FrameCap | Setting::Display => KIND_LIST,
            Setting::Window | Setting::Upscaling | Setting::Look | Setting::Anisotropy => {
                KIND_BUTTONS
            }
            Setting::Vsync
            | Setting::Subtitles
            | Setting::Music
            | Setting::Accel
            | Setting::Vertical
            | Setting::Invert => KIND_SWITCH,
            _ => KIND_SLIDER,
        }
    }

    /// The value the control would write, as the dialog names it.
    fn shown(self, v: &Values) -> String {
        match self {
            Setting::Resolution => model::size_text(v.width, v.height),
            Setting::Window => match v.window {
                Window::Fullscreen => WINDOW_FULLSCREEN,
                Window::Borderless => WINDOW_BORDERLESS,
                Window::Windowed => WINDOW_WINDOWED,
            }
            .to_owned(),
            Setting::FrameCap => model::cap_text(v.frame_cap),
            Setting::Vsync => on_off(v.vsync),
            Setting::Upscaling => on_off(v.upscaling),
            Setting::Subtitles => on_off(v.subtitles),
            Setting::Music => on_off(v.music),
            Setting::Accel => on_off(v.accel),
            Setting::Vertical => on_off(v.vertical_match),
            Setting::Invert => on_off(v.invert_y),
            Setting::Shadow => model::shadow_name(v.shadow).to_owned(),
            Setting::Fov => format!("{}°", v.fov),
            Setting::Volume => format!("{} %", v.volume),
            Setting::Sensitivity => format!("{:.1}", v.sensitivity),
            Setting::Anisotropy => option_texts(v, "aniso").join(" / "),
            Setting::Look => option_texts(v, "look").join(" / "),
            Setting::Display | Setting::Match => model::PRIMARY.to_owned(),
        }
    }

    /// Whether the row has an "Edit in the INI file instead" switch: the options with a line Raul writes.
    fn hand_switch(self) -> bool {
        !matches!(self, Setting::Display | Setting::Match)
    }

    /// Draws the row; a control that changes the set edits the page's draft.
    fn show(
        self,
        page: &mut GameSettings,
        ui: &mut egui::Ui,
        t: &Tokens,
        v: &Values,
        cx: &mut PageCx<'_>,
    ) {
        match self {
            Setting::Match => match_row(page, ui, t),
            Setting::Display => {
                // The display is not verified for New Vegas yet (ADR 0029): the list shows the primary display, disabled.
                plain_row(ui, LABEL_DISPLAY, Some(HELP_UNVERIFIED), |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        egui::ComboBox::from_id_salt("game-display")
                            .selected_text(model::PRIMARY)
                            .show_ui(ui, |_| {})
                            .response
                            .accessible_name(LABEL_DISPLAY);
                    });
                });
            }
            _ => self.folded_row(page, ui, t, v, cx),
        }
    }

    /// An option row with its control, its "Edited in INI" tag when a hand edit holds it, its chevron, and the fold with
    /// the "Edit in the INI file instead" switch.
    fn folded_row(
        self,
        page: &mut GameSettings,
        ui: &mut egui::Ui,
        t: &Tokens,
        v: &Values,
        cx: &mut PageCx<'_>,
    ) {
        let id = self.id();
        let hand = v.hand.contains_key(id);
        let open = page.open.contains(id);
        let label = self.label();
        let help = self.help();
        // The header and the fold both want the page: the changes they ask for wait here until both have drawn.
        let next: RefCell<Option<Values>> = RefCell::new(None);
        let open_ini: RefCell<bool> = RefCell::new(false);
        let toggle: RefCell<Option<bool>> = RefCell::new(None);
        let hand_now = RefCell::new(None::<bool>);
        let response = widgets::fold_row(
            ui,
            label,
            open,
            |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).color(t.text.color()));
                        if let Some(help) = help {
                            ui.label(RichText::new(help).color(t.muted.color()));
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    crate::icons::show(
                        ui,
                        if open { Icon::Chevd } else { Icon::Chev },
                        16.0,
                        t.muted.color(),
                    );
                    if hand {
                        widgets::tag(ui, Tone::Warn, INI_EDITED);
                        if widgets::small_button(ui, ButtonKind::Ghost, INI_OPEN).clicked() {
                            *open_ini.borrow_mut() = true;
                        }
                        let texts = option_texts(v, id).join(" / ");
                        crate::widgets::copyable(
                            ui,
                            RichText::new(texts).monospace().color(t.muted.color()),
                        );
                    } else {
                        let mut next_value = v.clone();
                        let changed = self.control(ui, t, &mut next_value, page);
                        if changed {
                            *next.borrow_mut() = Some(next_value);
                        }
                    }
                });
            },
            |ui| {
                if !self.hand_switch() {
                    return;
                }
                let mut on = hand;
                Row {
                    title: HAND_SWITCH,
                    sub: None,
                    selected: false,
                }
                .show(ui, |ui| {
                    if widgets::switch(ui, &mut on, HAND_SWITCH).changed() {
                        *hand_now.borrow_mut() = Some(on);
                    }
                });
            },
        );
        if response.clicked() {
            *toggle.borrow_mut() = Some(!open);
        }
        if let Some(on) = hand_now.into_inner() {
            if on {
                page.edit(|d| set_hand(d, id, true));
            } else {
                page.ask_hand_off(cx, self);
            }
        }
        if let Some(next) = next.into_inner() {
            page.draft = model::settle(&page.saved.clone().unwrap_or_default(), Some(next));
        }
        if open_ini.into_inner() {
            page.tab = Tab::Ini;
            page.ini_file = option_file(id);
        }
        if let Some(open) = toggle.into_inner() {
            if open {
                page.open.insert(id);
            } else {
                page.open.remove(id);
            }
        }
    }

    /// The control of an option, drawn at the row's right end. Returns whether it changed `next`.
    fn control(
        self,
        ui: &mut egui::Ui,
        t: &Tokens,
        next: &mut Values,
        page: &mut GameSettings,
    ) -> bool {
        match self {
            Setting::Shadow
            | Setting::Anisotropy
            | Setting::Fov
            | Setting::Subtitles
            | Setting::Volume
            | Setting::Music
            | Setting::Sensitivity
            | Setting::Accel
            | Setting::Vertical
            | Setting::Invert
            | Setting::Display
            | Setting::Match => self.value_control(ui, t, next),
            _ => self.choice_control(ui, t, next, page),
        }
    }

    /// The controls of the choices and the frame rate cap: lists, segmented buttons and switches.
    fn choice_control(
        self,
        ui: &mut egui::Ui,
        t: &Tokens,
        next: &mut Values,
        page: &mut GameSettings,
    ) -> bool {
        match self {
            Setting::Resolution => {
                if next.window == Window::Borderless {
                    ui.label(RichText::new(USES_DISPLAY_SIZE).color(t.muted.color()));
                    return false;
                }
                let current = (next.width, next.height);
                let mut picked = None;
                egui::ComboBox::from_id_salt("game-resolution")
                    .selected_text(model::size_text(current.0, current.1))
                    .show_ui(ui, |ui| {
                        for (w, h) in model::sizes_for(model::PRIMARY) {
                            if ui
                                .selectable_label((w, h) == current, model::size_text(w, h))
                                .clicked()
                            {
                                picked = Some((w, h));
                            }
                        }
                    })
                    .response
                    .accessible_name(LABEL_RESOLUTION);
                match picked {
                    Some((w, h)) => {
                        next.width = w;
                        next.height = h;
                        true
                    }
                    None => false,
                }
            }
            Setting::Window => {
                let labels =
                    [WINDOW_FULLSCREEN, WINDOW_BORDERLESS, WINDOW_WINDOWED].map(str::to_owned);
                let modes = [Window::Fullscreen, Window::Borderless, Window::Windowed];
                let selected = modes.iter().position(|m| *m == next.window).unwrap_or(0);
                let disabled = modes.map(|m| m == Window::Borderless);
                match widgets::segmented_with(ui, &labels, selected, &disabled) {
                    Some(i) => {
                        next.window = modes[i];
                        true
                    }
                    None => false,
                }
            }
            Setting::FrameCap => frame_cap_control(page, ui, t, next),
            Setting::Vsync => switch_control(ui, LABEL_VSYNC, &mut next.vsync),
            Setting::Upscaling => {
                let labels = [ON_OFF_OFF, ON_OFF_FSR].map(str::to_owned);
                match widgets::segmented(ui, &labels, usize::from(next.upscaling)) {
                    Some(i) => {
                        next.upscaling = i == 1;
                        true
                    }
                    None => false,
                }
            }
            Setting::Look => {
                let labels = [LOOK_ORIGINAL, LOOK_MODERN].map(str::to_owned);
                match widgets::segmented(ui, &labels, usize::from(next.look == Look::Modern)) {
                    Some(i) => {
                        next.look = if i == 1 { Look::Modern } else { Look::Original };
                        true
                    }
                    None => false,
                }
            }
            _ => false,
        }
    }

    /// The sliders and the switches of the page's options.
    fn value_control(self, ui: &mut egui::Ui, t: &Tokens, next: &mut Values) -> bool {
        match self {
            Setting::Shadow => {
                let mut step = f64::from(next.shadow);
                let range = f64::from(*SHADOW_STEPS.start())..=f64::from(*SHADOW_STEPS.end());
                ui.label(RichText::new(model::shadow_name(next.shadow)).color(t.muted.color()));
                let response = ui.add(
                    egui::Slider::new(&mut step, range)
                        .step_by(1.0)
                        .show_value(false),
                );
                response.widget_info(|| egui::WidgetInfo::slider(true, step, LABEL_SHADOW));
                let changed = response.changed();
                next.shadow = u8::try_from(whole(step.round())).unwrap_or(next.shadow);
                changed
            }
            Setting::Anisotropy => {
                let labels: Vec<String> = ANISOTROPY
                    .map(|a| {
                        if a == 1 {
                            CAP_OFF.to_owned()
                        } else {
                            format!("{a}x")
                        }
                    })
                    .to_vec();
                let selected = ANISOTROPY
                    .iter()
                    .position(|a| *a == next.anisotropy)
                    .unwrap_or(2);
                match widgets::segmented(ui, &labels, selected) {
                    Some(i) => {
                        next.anisotropy = ANISOTROPY[i];
                        true
                    }
                    None => false,
                }
            }
            Setting::Fov => {
                let mut fov = f64::from(next.fov);
                let text = format!("{}°", next.fov);
                let changed = slider_control(ui, t, LABEL_FOV, &mut fov, 60.0..=110.0, 1.0, &text);
                next.fov = whole(fov.round());
                changed
            }
            Setting::Subtitles => switch_control(ui, LABEL_SUBTITLES, &mut next.subtitles),
            Setting::Volume => {
                let mut volume = f64::from(next.volume);
                let text = format!("{} %", next.volume);
                let changed =
                    slider_control(ui, t, LABEL_VOLUME, &mut volume, 0.0..=100.0, 1.0, &text);
                next.volume = whole(volume.round());
                changed
            }
            Setting::Music => switch_control(ui, LABEL_MUSIC, &mut next.music),
            Setting::Sensitivity => {
                let mut sensitivity = next.sensitivity;
                let text = format!("{sensitivity:.1}");
                let changed = slider_control(
                    ui,
                    t,
                    LABEL_SENSITIVITY,
                    &mut sensitivity,
                    SENSITIVITY_RANGE,
                    0.1,
                    &text,
                );
                if changed {
                    next.sensitivity = (sensitivity * 10.0).round() / 10.0;
                }
                changed
            }
            Setting::Accel => switch_control(ui, LABEL_ACCEL, &mut next.accel),
            Setting::Vertical => switch_control(ui, LABEL_VERTICAL, &mut next.vertical_match),
            Setting::Invert => switch_control(ui, LABEL_INVERT, &mut next.invert_y),
            _ => false,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Setting::Display => LABEL_DISPLAY,
            Setting::Resolution => LABEL_RESOLUTION,
            Setting::Window => LABEL_WINDOW,
            Setting::FrameCap => LABEL_FRAME_CAP,
            Setting::Vsync => LABEL_VSYNC,
            Setting::Upscaling => LABEL_UPSCALING,
            Setting::Look => LABEL_LOOK,
            Setting::Shadow => LABEL_SHADOW,
            Setting::Anisotropy => LABEL_ANISOTROPY,
            Setting::Fov => LABEL_FOV,
            Setting::Subtitles => LABEL_SUBTITLES,
            Setting::Volume => LABEL_VOLUME,
            Setting::Music => LABEL_MUSIC,
            Setting::Sensitivity => LABEL_SENSITIVITY,
            Setting::Accel => LABEL_ACCEL,
            Setting::Vertical => LABEL_VERTICAL,
            Setting::Invert => LABEL_INVERT,
            Setting::Match => LABEL_MATCH,
        }
    }

    fn help(self) -> Option<&'static str> {
        match self {
            Setting::Upscaling => Some(HELP_UPSCALING),
            Setting::Look => Some(HELP_LOOK),
            Setting::Anisotropy => Some(HELP_ANISOTROPY),
            Setting::Vertical => Some(HELP_VERTICAL),
            Setting::Match => Some(HELP_MATCH),
            _ => None,
        }
    }
}

/// A value the page's ranges have already made a whole number in range: its `u32`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole(v: f64) -> u32 {
    v as u32
}

fn on_off(on: bool) -> String {
    if on { "enabled" } else { "disabled" }.to_owned()
}

fn switch_control(ui: &mut egui::Ui, label: &str, on: &mut bool) -> bool {
    let before = *on;
    widgets::switch(ui, on, label);
    *on != before
}

fn slider_control(
    ui: &mut egui::Ui,
    t: &Tokens,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    text: &str,
) -> bool {
    ui.label(RichText::new(text).color(t.muted.color()));
    let response = ui.add(
        egui::Slider::new(value, range)
            .step_by(step)
            .show_value(false),
    );
    response.widget_info(|| egui::WidgetInfo::slider(true, *value, label));
    response.changed()
}

/// The frame rate cap: the list of caps with Off and Custom…, and the number field when the cap is custom.
fn frame_cap_control(
    page: &mut GameSettings,
    ui: &mut egui::Ui,
    t: &Tokens,
    next: &mut Values,
) -> bool {
    let custom = page.cap_custom || model::is_custom_cap(next.frame_cap);
    let mut labels: Vec<String> = FRAME_CAPS.iter().map(ToString::to_string).collect();
    labels.push(CAP_OFF.to_owned());
    labels.push(CAP_CUSTOM.to_owned());
    let selected = if custom {
        labels.len() - 1
    } else if next.frame_cap == 0 {
        labels.len() - 2
    } else {
        FRAME_CAPS
            .iter()
            .position(|c| *c == next.frame_cap)
            .unwrap_or(0)
    };
    let mut changed = false;
    let mut picked = None;
    egui::ComboBox::from_id_salt("game-frame-cap")
        .selected_text(labels[selected].clone())
        .show_ui(ui, |ui| {
            for (i, label) in labels.iter().enumerate() {
                if ui.selectable_label(i == selected, label).clicked() {
                    picked = Some(i);
                }
            }
        })
        .response
        .accessible_name(LABEL_FRAME_CAP);
    match picked {
        Some(i) if i == labels.len() - 1 => {
            page.cap_custom = true;
            page.cap_text = next.frame_cap.to_string();
            page.cap_error = false;
        }
        Some(i) if i == labels.len() - 2 => {
            page.cap_custom = false;
            next.frame_cap = 0;
            changed = true;
        }
        Some(i) => {
            page.cap_custom = false;
            next.frame_cap = FRAME_CAPS[i];
            changed = true;
        }
        None => {}
    }
    if custom {
        let mut typed = if page.cap_text.is_empty() {
            next.frame_cap.to_string()
        } else {
            page.cap_text.clone()
        };
        let field = crate::widgets::TextField::new(&mut typed, "")
            .width(84.0)
            .show(ui);
        field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, CAP_FIELD));
        if field.changed() {
            page.cap_text.clone_from(&typed);
        }
        // Enter commits the cap only while the field itself is focused: Enter elsewhere (a dialog, another
        // control) must not raise "Use 20 to 500" for a cap the person never left half-typed (B41).
        if field.lost_focus()
            || (ui.input(|i| i.key_pressed(egui::Key::Enter)) && field.has_focus())
        {
            match model::parse_cap(&typed) {
                Ok(cap) => {
                    page.cap_error = false;
                    page.cap_custom = false;
                    page.cap_text.clear();
                    next.frame_cap = cap;
                    changed = true;
                }
                Err(_) => page.cap_error = true,
            }
        }
        ui.label(RichText::new(CAP_UNIT).color(t.muted.color()));
        if page.cap_error {
            ui.label(RichText::new(CAP_RANGE).color(t.err.color()));
        }
    }
    changed
}

/// The match sensitivity row: the games and the two numbers, with no result until the New Vegas constant is measured.
fn match_row(page: &mut GameSettings, ui: &mut egui::Ui, t: &Tokens) {
    let open = page.match_open;
    let response = Row {
        title: LABEL_MATCH,
        sub: Some(HELP_MATCH),
        selected: false,
    }
    .show(ui, |ui| {
        crate::icons::show(
            ui,
            if open { Icon::Chevd } else { Icon::Chev },
            16.0,
            t.muted.color(),
        );
    });
    if response.clicked() {
        page.match_open = !open;
    }
    if !page.match_open {
        return;
    }
    let labels: Vec<String> = MATCH_GAMES
        .iter()
        .map(|(_, name)| (*name).to_owned())
        .collect();
    widgets::row_frame(ui, false, |ui| {
        ui.vertical(|ui| {
            if let Some(i) = widgets::segmented(ui, &labels, page.match_game) {
                page.match_game = i;
            }
            ui.horizontal(|ui| {
                // The two numbers are shown, but no control writes them yet (ADR 0030): they are read-only.
                ui.label(RichText::new(MATCH_SENSITIVITY).color(t.muted.color()));
                crate::widgets::copyable(
                    ui,
                    RichText::new(page.match_sensitivity.as_str()).color(t.text.color()),
                );
                ui.label(RichText::new(MATCH_DPI).color(t.muted.color()));
                crate::widgets::copyable(
                    ui,
                    RichText::new(page.match_dpi.as_str()).color(t.text.color()),
                );
            });
            ui.label(RichText::new(MATCH_NEEDS_MEASURE).color(t.muted.color()));
        });
    });
}

/// A row with a title, an optional sub line and a control at its right end.
fn plain_row(
    ui: &mut egui::Ui,
    title: &str,
    sub: Option<&str>,
    control: impl FnOnce(&mut egui::Ui),
) {
    Row {
        title,
        sub,
        selected: false,
    }
    .show(ui, control);
}

/// Reads the options a finished `raul game` command printed, or why it did not.
fn answer(result: &Result<Output, String>) -> Result<Values, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    let settings =
        parse(&out.stdout).and_then(|doc| doc.settings.ok_or_else(|| failure_of(out)))?;
    serde_json::from_value(settings).map_err(|e| format!("the options are not readable: {e}"))
}

/// Where an INI line's value comes from: a hand edit, the Options tab, or no option at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Owner {
    /// The option is under a hand edit: its INI text is the value, and its control is off.
    Hand(&'static str),
    /// The Options tab sets the line.
    Option(&'static str),
    /// A line with no option.
    Other,
}

/// One line of a game file as the INI files view lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct IniLine {
    /// Who controls the line.
    owner: Owner,
    /// The line's place among the lines of its option (0 for a line with no option).
    index: usize,
    /// The section, without brackets.
    section: &'static str,
    /// The key.
    key: &'static str,
    /// The value text the line holds.
    text: String,
    /// The edit key of the line: `file|section|key`, as `other_id` names it.
    id: String,
}

/// The lines of `file` in the order of the INI files view's groups: the option lines and the lines with no option.
fn file_lines(values: &Values, file: File) -> Vec<IniLine> {
    let mut out = Vec::new();
    for (id, lines) in OPTIONS {
        let texts = option_texts(values, id);
        for (i, line) in lines.iter().enumerate().filter(|(_, l)| l.file == file) {
            let owner = if values.hand.contains_key(id) {
                Owner::Hand(id)
            } else {
                Owner::Option(id)
            };
            out.push(IniLine {
                owner,
                index: i,
                section: line.section,
                key: line.key,
                text: texts.get(i).cloned().unwrap_or_default(),
                id: other_id(file, line.section, line.key),
            });
        }
    }
    for (f, section, key, default) in OTHER_LINES.iter().filter(|l| l.0 == file) {
        out.push(IniLine {
            owner: Owner::Other,
            index: 0,
            section,
            key,
            text: values
                .other
                .get(&other_id(*f, section, key))
                .cloned()
                .unwrap_or_else(|| (*default).to_owned()),
            id: other_id(*f, section, key),
        });
    }
    out
}

/// The INI text of the lines of option `id`: the hand text when a hand edit holds it, else the page's value.
fn option_texts(values: &Values, id: &str) -> Vec<String> {
    values
        .hand
        .get(id)
        .cloned()
        .unwrap_or_else(|| values.texts(id))
}

/// The file an option's first line is in: where "Open in INI" goes.
fn option_file(id: &str) -> Option<File> {
    OPTIONS
        .iter()
        .find(|(o, _)| *o == id)
        .and_then(|(_, lines)| lines.first())
        .map(|l| l.file)
}

/// Gives option `id` back to the page (`hand` false) or to a hand edit of its INI text (`hand` true).
fn set_hand(values: &mut Values, id: &str, hand: bool) {
    if hand {
        let texts = values.texts(id);
        values.hand.insert(id.to_owned(), texts);
    } else {
        values.hand.remove(id);
    }
}

/// Writes `text` into a line of the set: a hand line of its option (at its index), or a line with no option (by its
/// edit key). A line the Options tab sets is not written here.
fn set_line(values: &mut Values, line: &IniLine, text: String) {
    match line.owner {
        Owner::Hand(id) => {
            if let Some(texts) = values.hand.get_mut(id)
                && let Some(slot) = texts.get_mut(line.index)
            {
                *slot = text;
            }
        }
        Owner::Other => {
            values.other.insert(line.id.clone(), text);
        }
        Owner::Option(_) => {}
    }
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

/// The page's states, as the demo's pictures 141 to 148 show them.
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
    vec![
        fixture("options", GameSettings::with(saved.clone(), None)),
        fixture(
            "option-open",
            GameSettings {
                open: BTreeSet::from(["win"]),
                ..GameSettings::with(saved.clone(), None)
            },
        ),
        fixture(
            "unsaved-bar",
            GameSettings::with(saved.clone(), Some(changed)),
        ),
        fixture(
            "custom-frame-cap",
            GameSettings {
                cap_custom: true,
                cap_text: "120".to_owned(),
                open: BTreeSet::from(["cap"]),
                ..GameSettings::with(custom, None)
            },
        ),
        fixture(
            "match-sensitivity",
            GameSettings {
                match_open: true,
                ..GameSettings::with(saved.clone(), None)
            },
        ),
        fixture(
            "ini-files",
            GameSettings {
                tab: Tab::Ini,
                ..GameSettings::with(saved.clone(), None)
            },
        ),
        fixture(
            "edit-in-ini",
            GameSettings {
                open: BTreeSet::from(["shadow"]),
                ..GameSettings::with(edited.clone(), Some(edited.clone()))
            },
        ),
        fixture(
            "ini-line",
            GameSettings {
                tab: Tab::Ini,
                ini_file: Some(File::Fallout),
                ..GameSettings::with(edited.clone(), Some(edited))
            },
        ),
    ]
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
    fn a_refusal_is_the_page_error_and_a_document_its_options() {
        let ok = r#"{"contract":"raul-game","settings":{"width":1280,"height":720},"changed":false,"error":null}"#;
        assert_eq!(answer(&out(ok, 0)).unwrap().width, 1280);
        let refused = r#"{"contract":"raul-game","settings":null,"changed":false,"error":{"code":"no-file","message":"start the game once"}}"#;
        assert_eq!(answer(&out(refused, 2)), Err("start the game once".into()));
    }

    #[test]
    fn the_page_has_the_demos_seventeen_options_in_five_cards() {
        // The match row is a tool, not one of the options the page counts.
        let rows = CARDS
            .iter()
            .flat_map(|c| c.options)
            .filter(|s| !matches!(s, Setting::Match))
            .count();
        assert_eq!(rows, OPTION_COUNT);
        assert_eq!(CARDS.len(), 5);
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
                "option-open",
                "unsaved-bar",
                "custom-frame-cap",
                "match-sensitivity",
                "ini-files",
                "edit-in-ini",
                "ini-line",
            ]
        );
    }

    // ---- Window tests for the read, the save and the controls. ----

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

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

    /// An editable INI line reads as the demo's: the section, the key, the field and then the tag (B42).
    #[test]
    fn an_ini_line_reads_section_key_field_tag() {
        use egui_kittest::kittest::{NodeT, Queryable};
        let mut h = harness(state("ini-line"), Arc::new(FlakyShow::default()));
        h.run_steps(8);
        let field = h
            .get_by_role_and_label(eframe::egui::accesskit::Role::TextInput, "fShadowDistance")
            .rect();
        let key = h.get_by_label("fShadowDistance=").rect();
        let on_the_line = |r: &eframe::egui::Rect| r.y_range().contains(key.center().y);
        let section = h
            .query_all_by_label("[Display]")
            .map(|n| n.rect())
            .find(on_the_line)
            .expect("the section of the line");
        let tag = h
            .query_all_by_label(INI_EDITED)
            .filter(|n| n.accesskit_node().role() != eframe::egui::accesskit::Role::Button)
            .map(|n| n.rect())
            .find(on_the_line)
            .expect("the tag of the line");
        assert!(on_the_line(&field), "{field:?} {key:?}");
        assert!(section.right() <= key.left(), "{section:?} {key:?}");
        assert!(key.right() <= field.left(), "{key:?} {field:?}");
        assert!(field.right() <= tag.left(), "{field:?} {tag:?}");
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
        assert!(
            h.query_by_label(UNREADABLE.what).is_none(),
            "the failure is gone once the read went through"
        );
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
    }

    /// The match-sensitivity numbers are read-only (B39): no field takes input, the row explains itself.
    #[test]
    fn the_match_sensitivity_numbers_take_no_input() {
        use egui_kittest::kittest::Queryable;
        let mut h = harness(state("match-sensitivity"), Arc::new(FlakyShow::default()));
        h.run();
        assert!(h.query_by_label(MATCH_SENSITIVITY).is_some());
        assert!(h.query_by_label(MATCH_DPI).is_some());
        assert!(
            h.query_by_label(MATCH_NEEDS_MEASURE).is_some(),
            "the row says why there is no result"
        );
        assert!(
            h.query_by_role(eframe::egui::accesskit::Role::TextInput)
                .is_none(),
            "the two numbers take no input"
        );
    }

    /// A save on its way says so in the unsaved bar (B34).
    #[test]
    fn a_save_on_its_way_says_so_in_the_unsaved_bar() {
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
