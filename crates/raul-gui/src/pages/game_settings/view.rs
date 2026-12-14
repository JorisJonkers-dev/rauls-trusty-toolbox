// SPDX-License-Identifier: GPL-3.0-only
//! What the Game settings page shows, as plain data: built from the page's state once a frame, drawn by `slots.rs`,
//! which answers with [`Act`]s. Nothing here draws, so which rows a card has, what each control shows, which INI lines
//! are listed and what a pick changes in the set are tested without a window (`GamePage.vue`, `GameRow.vue`).

use super::{
    CAP_CUSTOM, CAP_OFF, CARD_AUDIO, CARD_CONTROLS, CARD_DISPLAY, CARD_GAMEPLAY, CARD_GRAPHICS,
    DIALOG_ACTION, DIALOG_COST, DIALOG_TITLE, EDITED_COUNT, HELP_ANISOTROPY, HELP_LOOK,
    HELP_UNVERIFIED, HELP_UPSCALING, HELP_VERTICAL, INI_EDITED, INI_LINK, INI_TAG, KIND_BUTTONS,
    KIND_LIST, KIND_SLIDER, KIND_SWITCH, LABEL_ACCEL, LABEL_ANISOTROPY, LABEL_DISPLAY, LABEL_FOV,
    LABEL_FRAME_CAP, LABEL_INVERT, LABEL_LOOK, LABEL_MUSIC, LABEL_RESOLUTION, LABEL_SENSITIVITY,
    LABEL_SHADOW, LABEL_SUBTITLES, LABEL_UPSCALING, LABEL_VERTICAL, LABEL_VOLUME, LABEL_VSYNC,
    LABEL_WINDOW, LOOK_MODERN, LOOK_ORIGINAL, MATCH_NEEDS_MEASURE, NEED_BORDERLESS, ON_OFF_FSR,
    ON_OFF_OFF, OPTIONS_COUNT, USES_DISPLAY_SIZE, WINDOW_BORDERLESS, WINDOW_FULLSCREEN,
    WINDOW_WINDOWED,
};
use crate::pages::parts::confirm::{Answer, Confirm};
use crate::ui::ini::{IniLine as UiLine, IniSection};
use raul_core::game_settings::{File, Look, OPTIONS, OTHER_LINES, Values, Window, other_id};
use raul_ui_model::pages::game_settings::{
    self as model, ANISOTROPY, FRAME_CAPS, MATCH_GAMES, SENSITIVITY_RANGE, SHADOW_STEPS,
};

/// The options in the page's order: the card and the rows, as the demo lists them (17 in all).
pub const OPTION_COUNT: usize = 17;

/// One row of the page, by what it changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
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
}

/// One card of the page: a section of rows.
#[derive(Debug, Clone, Copy)]
pub struct Card {
    /// The id the section is scrolled to by.
    pub id: &'static str,
    /// The heading.
    pub title: &'static str,
    /// The rows.
    pub options: &'static [Setting],
}

/// The cards in the demo's order (`CATS`).
pub const CARDS: [Card; 5] = [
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
        ],
    },
    Card {
        id: "gameplay",
        title: CARD_GAMEPLAY,
        options: &[Setting::Fov, Setting::Subtitles],
    },
];

impl Setting {
    /// The option's id in the model (`raul_core::game_settings::OPTIONS`).
    pub fn id(self) -> &'static str {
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
        }
    }

    /// The setting of the option `id`, if the page has a row for it.
    pub fn of(id: &str) -> Option<Setting> {
        CARDS
            .iter()
            .flat_map(|c| c.options)
            .copied()
            .find(|s| s.id() == id)
    }

    /// The card the option's row is in.
    pub fn card(self) -> &'static Card {
        CARDS
            .iter()
            .find(|c| c.options.contains(&self))
            .unwrap_or(&CARDS[0])
    }

    /// The label of the row.
    pub fn label(self) -> &'static str {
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
        }
    }

    /// The line under the label, what the option is for.
    pub fn help(self) -> Option<&'static str> {
        match self {
            Setting::Upscaling => Some(HELP_UPSCALING),
            Setting::Look => Some(HELP_LOOK),
            Setting::Anisotropy => Some(HELP_ANISOTROPY),
            Setting::Vertical => Some(HELP_VERTICAL),
            _ => None,
        }
    }

    /// The muted status after the label: what the option cannot do yet.
    pub fn need(self) -> Option<&'static str> {
        match self {
            Setting::Display => Some(HELP_UNVERIFIED),
            Setting::Window => Some(NEED_BORDERLESS),
            _ => None,
        }
    }

    /// The word the dialog uses for the control: slider, switch, list or buttons.
    pub fn kind_word(self) -> &'static str {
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
            Setting::Shadow | Setting::Fov | Setting::Volume | Setting::Sensitivity => KIND_SLIDER,
        }
    }

    /// The value the control would write, as the dialog names it.
    pub fn shown(self, v: &Values) -> String {
        match self {
            Setting::Resolution => model::size_text(v.width, v.height),
            Setting::Window => window_words(v.window).to_owned(),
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
            Setting::Display => model::PRIMARY.to_owned(),
        }
    }

    /// Whether the row has the way to "Edit in the INI file instead": the options with a line Raul writes.
    pub fn hand_switch(self) -> bool {
        self != Setting::Display
    }
}

/// The words of a window mode.
pub fn window_words(window: Window) -> &'static str {
    match window {
        Window::Fullscreen => WINDOW_FULLSCREEN,
        Window::Borderless => WINDOW_BORDERLESS,
        Window::Windowed => WINDOW_WINDOWED,
    }
}

fn on_off(on: bool) -> String {
    if on { "enabled" } else { "disabled" }.to_owned()
}

/// What a control hands back.
#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    /// A switch.
    On(bool),
    /// A slider's value.
    Number(f64),
    /// A list's option, by its words.
    Pick(String),
}

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Save changes.
    Save,
    /// Discard the changes.
    Discard,
    /// Show or hide the advanced settings (the INI files).
    Advanced,
    /// Read the settings once more.
    TryAgain,
    /// A control changed the option.
    Set(Setting, Choice),
    /// The frame rate list's option, by its words.
    CapPick(String),
    /// The custom frame rate's text, as it is typed.
    CapText(String),
    /// The custom frame rate was committed (Enter or blur).
    CapCommit(String),
    /// Hand the option to its INI text.
    Hand(Setting),
    /// Ask before the option goes back to its control.
    Back(Setting),
    /// Show the option's lines in the INI files.
    OpenIni(Setting),
    /// Go to the option an INI line links to.
    Go(String),
    /// Another INI file.
    IniFile(String),
    /// The search of the INI lines.
    IniQuery(String),
    /// A line's new text, by its id.
    IniEdit(String, String),
    /// The game the match row names.
    MatchGame(String),
    /// The answer to the question.
    Answer(Answer),
}

/// The control of an option's row (`GameRow.vue`).
#[derive(Debug, Clone, PartialEq)]
pub enum Control {
    /// A switch.
    Switch(bool),
    /// A slider.
    Slider {
        value: f64,
        min: f64,
        max: f64,
        step: f64,
        unit: &'static str,
        names: Vec<String>,
    },
    /// A drop-down; `dis` shows it as it is.
    Choice {
        value: String,
        opts: Vec<String>,
        dis: bool,
    },
    /// The frame rate: the list, and the number field after "Custom…".
    Cap {
        value: String,
        opts: Vec<String>,
        field: Option<CapField>,
    },
    /// A hand edit holds the option: its INI text, read only.
    Hand { text: String },
}

/// The number field of a custom frame rate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapField {
    /// What it shows.
    pub text: String,
    /// The typed cap is not from 20 to 500.
    pub error: bool,
}

/// One option of a card.
#[derive(Debug, Clone, PartialEq)]
pub struct RowView {
    /// What the row changes.
    pub setting: Setting,
    /// The control.
    pub control: Control,
    /// The row says how a switch stands (On, Off).
    pub state: Option<&'static str>,
    /// The row offers "Edit in the INI file instead".
    pub hand: bool,
    /// The row offers "Open in INI".
    pub open_ini: bool,
    /// The row is disabled while a job runs.
    pub dis: bool,
    /// The line under the label.
    pub help: Option<&'static str>,
    /// The muted status after the label.
    pub need: Option<&'static str>,
}

/// The match sensitivity rows of the Controls card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchView {
    /// The game chosen.
    pub game: String,
    /// The games.
    pub games: Vec<String>,
    /// Its sensitivity.
    pub sens: String,
    /// The mouse's dpi.
    pub dpi: String,
    /// What the result says.
    pub result: &'static str,
}

/// What a card holds.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    /// An option.
    Row(Box<RowView>),
    /// The little space between two groups.
    Gap,
    /// The match rows.
    Match(MatchView),
}

/// One section of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionView {
    /// Its anchor.
    pub id: &'static str,
    /// Its heading.
    pub title: &'static str,
    /// Its rows.
    pub items: Vec<Item>,
}

/// The INI files of the Advanced section.
#[derive(Debug, Clone, PartialEq)]
pub struct IniView {
    /// The file names.
    pub files: Vec<String>,
    /// The open file.
    pub file: String,
    /// The search text.
    pub q: String,
    /// The lines of the open file by `[Section]`.
    pub sections: Vec<IniSection>,
    /// What stands where no line is found.
    pub empty: String,
}

/// What the page asks of the custom frame rate field, as the page keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CapState {
    /// "Custom…" was chosen.
    pub custom: bool,
    /// What the field shows while it is typed in.
    pub text: String,
    /// The typed cap is not from 20 to 500.
    pub error: bool,
}

/// The sections of the options for `values`: what the page and the benchmark editor both draw.
pub fn sections(
    values: &Values,
    cap: &CapState,
    game: &str,
    busy: bool,
    ini: bool,
) -> Vec<SectionView> {
    CARDS
        .iter()
        .map(|card| {
            let mut items: Vec<Item> = card
                .options
                .iter()
                .map(|s| Item::Row(Box::new(row(*s, values, cap, busy, ini))))
                .collect();
            if card.id == "controls" {
                items.push(Item::Gap);
                items.push(Item::Match(matching(game)));
            }
            SectionView {
                id: card.id,
                title: card.title,
                items,
            }
        })
        .collect()
}

/// The match rows: the game, the two numbers and the result, which waits for the measured New Vegas value (ADR 0030).
pub fn matching(game: &str) -> MatchView {
    MatchView {
        game: if MATCH_GAMES.iter().any(|(_, name)| *name == game) {
            game.to_owned()
        } else {
            MATCH_GAMES[0].1.to_owned()
        },
        games: MATCH_GAMES
            .iter()
            .map(|(_, name)| (*name).to_owned())
            .collect(),
        sens: "1".to_owned(),
        dpi: "800".to_owned(),
        result: MATCH_NEEDS_MEASURE,
    }
}

/// The words of the frame rates the list offers, with Off and Custom….
pub fn cap_options() -> Vec<String> {
    let mut opts: Vec<String> = FRAME_CAPS.iter().map(ToString::to_string).collect();
    opts.push(CAP_OFF.to_owned());
    opts.push(CAP_CUSTOM.to_owned());
    opts
}

/// The row of `setting`.
pub fn row(setting: Setting, v: &Values, cap: &CapState, busy: bool, ini: bool) -> RowView {
    let hand_held = v.hand.contains_key(setting.id());
    let control = if hand_held {
        Control::Hand {
            text: option_texts(v, setting.id()).join(" / "),
        }
    } else {
        control(setting, v, cap)
    };
    let state = match (&control, setting) {
        (Control::Switch(on), _) => Some(if *on { super::ON } else { super::OFF }),
        _ => None,
    };
    RowView {
        setting,
        control,
        state,
        hand: setting.hand_switch() && !hand_held,
        open_ini: hand_held && ini,
        dis: busy,
        help: if setting == Setting::Resolution && v.window == Window::Borderless {
            Some(USES_DISPLAY_SIZE)
        } else {
            setting.help()
        },
        need: if hand_held {
            Some(INI_EDITED)
        } else {
            setting.need()
        },
    }
}

fn names(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn control(setting: Setting, v: &Values, cap: &CapState) -> Control {
    match setting {
        Setting::Display => Control::Choice {
            value: model::PRIMARY.to_owned(),
            opts: vec![model::PRIMARY.to_owned()],
            dis: true,
        },
        Setting::Resolution => Control::Choice {
            value: model::size_text(v.width, v.height),
            opts: model::sizes_for(model::PRIMARY)
                .into_iter()
                .map(|(w, h)| model::size_text(w, h))
                .collect(),
            // A borderless window takes the display's size.
            dis: v.window == Window::Borderless,
        },
        Setting::Window => {
            // Borderless needs INI keys that ADR 0029 does not verify: it is not offered, and shown while it is set.
            let mut opts = vec![WINDOW_FULLSCREEN.to_owned(), WINDOW_WINDOWED.to_owned()];
            if v.window == Window::Borderless {
                opts.insert(1, WINDOW_BORDERLESS.to_owned());
            }
            Control::Choice {
                value: window_words(v.window).to_owned(),
                opts,
                dis: false,
            }
        }
        Setting::FrameCap => {
            let custom = cap.custom || model::is_custom_cap(v.frame_cap);
            let value = if custom {
                CAP_CUSTOM.to_owned()
            } else {
                model::cap_text(v.frame_cap)
            };
            let field = custom.then(|| CapField {
                text: if cap.text.is_empty() {
                    v.frame_cap.to_string()
                } else {
                    cap.text.clone()
                },
                error: cap.error,
            });
            Control::Cap {
                value,
                opts: cap_options(),
                field,
            }
        }
        Setting::Vsync => Control::Switch(v.vsync),
        Setting::Upscaling => Control::Choice {
            value: if v.upscaling { ON_OFF_FSR } else { ON_OFF_OFF }.to_owned(),
            opts: names(&[ON_OFF_OFF, ON_OFF_FSR]),
            dis: false,
        },
        Setting::Look => Control::Choice {
            value: if v.look == Look::Modern {
                LOOK_MODERN
            } else {
                LOOK_ORIGINAL
            }
            .to_owned(),
            opts: names(&[LOOK_ORIGINAL, LOOK_MODERN]),
            dis: false,
        },
        Setting::Shadow => Control::Slider {
            value: f64::from(v.shadow),
            min: f64::from(*SHADOW_STEPS.start()),
            max: f64::from(*SHADOW_STEPS.end()),
            step: 1.0,
            unit: "",
            names: std::iter::once(String::new())
                .chain(SHADOW_STEPS.map(|s| model::shadow_name(s).to_owned()))
                .collect(),
        },
        Setting::Anisotropy => Control::Choice {
            value: aniso_words(v.anisotropy),
            opts: ANISOTROPY.iter().map(|a| aniso_words(*a)).collect(),
            dis: false,
        },
        Setting::Fov => slider(f64::from(v.fov), 60.0, 110.0, 1.0, "°"),
        Setting::Subtitles => Control::Switch(v.subtitles),
        Setting::Volume => slider(f64::from(v.volume), 0.0, 100.0, 1.0, " %"),
        Setting::Music => Control::Switch(v.music),
        Setting::Sensitivity => slider(
            v.sensitivity,
            *SENSITIVITY_RANGE.start(),
            *SENSITIVITY_RANGE.end(),
            0.1,
            "",
        ),
        Setting::Accel => Control::Switch(v.accel),
        Setting::Vertical => Control::Switch(v.vertical_match),
        Setting::Invert => Control::Switch(v.invert_y),
    }
}

fn slider(value: f64, min: f64, max: f64, step: f64, unit: &'static str) -> Control {
    Control::Slider {
        value,
        min,
        max,
        step,
        unit,
        names: Vec::new(),
    }
}

/// The words of a texture filtering: `Off` or `8x`.
pub fn aniso_words(a: u32) -> String {
    if a == 1 {
        CAP_OFF.to_owned()
    } else {
        format!("{a}x")
    }
}

/// A value the page's ranges have already made a whole number in range: its `u32`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole(v: f64) -> u32 {
    v.round() as u32
}

/// What a control handed back, written into `values`; whether it changed anything the page knows.
pub fn apply(values: &mut Values, setting: Setting, choice: &Choice) -> bool {
    match (setting, choice) {
        (Setting::Vsync, Choice::On(on)) => values.vsync = *on,
        (Setting::Subtitles, Choice::On(on)) => values.subtitles = *on,
        (Setting::Music, Choice::On(on)) => values.music = *on,
        (Setting::Accel, Choice::On(on)) => values.accel = *on,
        (Setting::Vertical, Choice::On(on)) => values.vertical_match = *on,
        (Setting::Invert, Choice::On(on)) => values.invert_y = *on,
        (Setting::Shadow, Choice::Number(n)) => {
            values.shadow = u8::try_from(whole(*n)).unwrap_or(values.shadow);
        }
        (Setting::Fov, Choice::Number(n)) => values.fov = whole(*n),
        (Setting::Volume, Choice::Number(n)) => values.volume = whole(*n),
        (Setting::Sensitivity, Choice::Number(n)) => values.sensitivity = (n * 10.0).round() / 10.0,
        (Setting::Resolution, Choice::Pick(words)) => {
            let Some((w, h)) = model::sizes_for(model::PRIMARY)
                .into_iter()
                .find(|(w, h)| model::size_text(*w, *h) == *words)
            else {
                return false;
            };
            values.width = w;
            values.height = h;
        }
        (Setting::Window, Choice::Pick(words)) => {
            values.window = match words.as_str() {
                WINDOW_FULLSCREEN => Window::Fullscreen,
                WINDOW_WINDOWED => Window::Windowed,
                _ => return false,
            };
        }
        (Setting::Upscaling, Choice::Pick(words)) => values.upscaling = words == ON_OFF_FSR,
        (Setting::Look, Choice::Pick(words)) => {
            values.look = if words == LOOK_MODERN {
                Look::Modern
            } else {
                Look::Original
            };
        }
        (Setting::Anisotropy, Choice::Pick(words)) => {
            let Some(a) = ANISOTROPY.iter().find(|a| aniso_words(**a) == *words) else {
                return false;
            };
            values.anisotropy = *a;
        }
        _ => return false,
    }
    true
}

/// The frame rate the list's option stands for: `Some(cap)` for a cap and Off, `None` for Custom….
pub fn cap_of(words: &str) -> Option<u32> {
    if words == CAP_CUSTOM {
        None
    } else if words == CAP_OFF {
        Some(0)
    } else {
        words.parse().ok()
    }
}

/// The state line of the page: how many options it has, and how many a hand edit holds.
pub fn state_line(values: &Values) -> String {
    let edited = values.hand.len();
    if edited == 0 {
        OPTIONS_COUNT.replace("{count}", &OPTION_COUNT.to_string())
    } else {
        EDITED_COUNT
            .replace("{count}", &OPTION_COUNT.to_string())
            .replace("{edited}", &edited.to_string())
    }
}

/// The question that asks before an option goes back from its INI text to its control.
pub fn hand_question(setting: Setting, values: &Values) -> Confirm {
    let kind = setting.kind_word();
    let value = option_texts(values, setting.id()).join(" / ");
    Confirm {
        title: DIALOG_TITLE.replace("{kind}", kind),
        text: DIALOG_COST
            .replace("{value}", &value)
            .replace("{shown}", &setting.shown(values)),
        more: Vec::new(),
        ok: DIALOG_ACTION.replace("{kind}", kind),
        danger: false,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The INI files

/// Where an INI line's value comes from: a hand edit, the Options, or no option at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// The option is under a hand edit: its INI text is the value, and its control is off.
    Hand(&'static str),
    /// The options set the line.
    Option(&'static str),
    /// A line with no option.
    Other,
}

/// One line of a game file as the INI files list it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniLine {
    /// Who controls the line.
    pub owner: Owner,
    /// The line's place among the lines of its option (0 for a line with no option).
    pub index: usize,
    /// The section, without brackets.
    pub section: &'static str,
    /// The key.
    pub key: &'static str,
    /// The value text the line holds.
    pub text: String,
    /// The edit key of the line: `file|section|key`, as `other_id` names it.
    pub id: String,
}

/// The lines of `file`: the option lines and the lines with no option.
pub fn file_lines(values: &Values, file: File) -> Vec<IniLine> {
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

/// The file called `name`, or the first.
pub fn file_named(name: &str) -> File {
    File::ALL
        .into_iter()
        .find(|f| f.name() == name)
        .unwrap_or(File::Fallout)
}

/// The INI files for `values`: the open `file`, the lines the search `q` lets through grouped by their `[Section]`,
/// and the line `hl` the person was sent to.
pub fn ini(values: &Values, file: File, q: &str, hl: Option<&str>) -> IniView {
    let needle = q.trim().to_lowercase();
    let lines: Vec<IniLine> = file_lines(values, file)
        .into_iter()
        .filter(|l| {
            needle.is_empty()
                || format!("{} {} {}", l.section, l.key, l.text)
                    .to_lowercase()
                    .contains(&needle)
        })
        .collect();
    let mut names: Vec<&str> = Vec::new();
    for line in &lines {
        if !names.contains(&line.section) {
            names.push(line.section);
        }
    }
    let sections = names
        .into_iter()
        .map(|name| {
            IniSection::new(
                name,
                lines
                    .iter()
                    .filter(|l| l.section == name)
                    .map(|l| ini_line(l, hl))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    IniView {
        files: File::ALL.map(|f| f.name().to_owned()).to_vec(),
        file: file.name().to_owned(),
        q: q.to_owned(),
        sections,
        empty: if needle.is_empty() {
            super::INI_EMPTY.to_owned()
        } else {
            super::INI_NO_MATCH
                .replace("{file}", file.name())
                .replace("{q}", q.trim())
        },
    }
}

fn ini_line(line: &IniLine, hl: Option<&str>) -> UiLine {
    match line.owner {
        // The Options set the line: its value is read, and a link goes to the option.
        Owner::Option(id) => {
            let card = Setting::of(id).map_or("", |s| s.card().title);
            UiLine::new(line.id.clone(), line.key, line.text.clone())
                .link(id, INI_LINK.replace("{card}", card))
        }
        Owner::Hand(id) => UiLine::new(line.id.clone(), line.key, line.text.clone())
            .edit(true)
            .hl(hl == Some(id))
            .tag(INI_TAG),
        Owner::Other => UiLine::new(line.id.clone(), line.key, line.text.clone()).edit(true),
    }
}

/// The INI text of the lines of option `id`: the hand text when a hand edit holds it, else the page's value.
pub fn option_texts(values: &Values, id: &str) -> Vec<String> {
    values
        .hand
        .get(id)
        .cloned()
        .unwrap_or_else(|| values.texts(id))
}

/// The file an option's first line is in: where "Open in INI" goes.
pub fn option_file(id: &str) -> Option<File> {
    OPTIONS
        .iter()
        .find(|(o, _)| *o == id)
        .and_then(|(_, lines)| lines.first())
        .map(|l| l.file)
}

/// Gives option `id` back to the page (`hand` false) or to a hand edit of its INI text (`hand` true).
pub fn set_hand(values: &mut Values, id: &str, hand: bool) {
    if hand {
        let texts = values.texts(id);
        values.hand.insert(id.to_owned(), texts);
    } else {
        values.hand.remove(id);
    }
}

/// Writes `text` into the line `id` of the set: a hand line of its option (at its index), or a line with no option (by
/// its edit key). A line the Options set is not written here. Whether a line took it.
pub fn set_line(values: &mut Values, file: File, id: &str, text: &str) -> bool {
    let Some(line) = file_lines(values, file).into_iter().find(|l| l.id == id) else {
        return false;
    };
    match line.owner {
        Owner::Hand(option) => {
            if let Some(texts) = values.hand.get_mut(option)
                && let Some(slot) = texts.get_mut(line.index)
            {
                text.clone_into(slot);
                return true;
            }
            false
        }
        Owner::Other => {
            values.other.insert(line.id, text.to_owned());
            true
        }
        Owner::Option(_) => false,
    }
}

/// The snapshot of a frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The page bar.
    pub bar: BarView,
    /// The body.
    pub body: Body,
    /// The open question.
    pub ask: Option<Confirm>,
}

/// The page bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarView {
    /// The state line: how many options, and how many a hand edit holds.
    pub state: String,
    /// The words beside the state line while changes wait or are written; `None` when nothing waits.
    pub unsaved: Option<&'static str>,
    /// Save changes can be pressed.
    pub can_save: bool,
    /// Discard can be pressed.
    pub can_discard: bool,
    /// The INI files show.
    pub advanced: bool,
}

/// A line that says what went wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemView {
    /// What went wrong.
    pub what: String,
    /// The detail and what the command said.
    pub detail: String,
    /// "Try again" reads the settings once more.
    pub retry: bool,
}

/// The body of the page.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// No Instance is chosen.
    NoInstance,
    /// The settings are being read.
    Reading,
    /// The settings.
    Settings(Box<SettingsView>),
}

/// The settings the page shows.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsView {
    /// What went wrong in the read or the save.
    pub problems: Vec<ProblemView>,
    /// The cards.
    pub sections: Vec<SectionView>,
    /// The Advanced section; `None` while the INI files are hidden.
    pub ini: Option<IniView>,
    /// The section the page scrolls to once.
    pub scroll: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cap() -> CapState {
        CapState::default()
    }

    #[test]
    fn the_page_has_the_demos_seventeen_options_in_five_cards() {
        let rows = CARDS.iter().flat_map(|c| c.options).count();
        assert_eq!(rows, OPTION_COUNT);
        assert_eq!(CARDS.len(), 5);
        let ids: Vec<&str> = CARDS
            .iter()
            .flat_map(|c| c.options)
            .map(|s| s.id())
            .collect();
        for id in &ids {
            assert!(OPTIONS.iter().any(|(o, _)| o == id), "{id} is an option");
            assert_eq!(Setting::of(id).map(Setting::id), Some(*id));
        }
        assert_eq!(Setting::of("nope"), None);
    }

    #[test]
    fn the_controls_card_ends_with_the_match_rows_after_a_gap() {
        let all = sections(&Values::default(), &cap(), "Valorant", false, true);
        let controls = all.iter().find(|s| s.id == "controls").expect("controls");
        let n = controls.items.len();
        assert!(matches!(controls.items[n - 2], Item::Gap));
        let Item::Match(m) = &controls.items[n - 1] else {
            panic!("the match rows come last");
        };
        assert_eq!(m.game, "Valorant");
        assert_eq!(m.result, MATCH_NEEDS_MEASURE);
        assert_eq!(matching("nonsense").game, "CS2");
    }

    #[test]
    fn a_switch_row_says_how_it_stands_and_a_slider_row_does_not() {
        let v = Values::default();
        let vsync = row(Setting::Vsync, &v, &cap(), false, true);
        assert_eq!(
            vsync.state,
            Some(if v.vsync {
                super::super::ON
            } else {
                super::super::OFF
            })
        );
        let fov = row(Setting::Fov, &v, &cap(), false, true);
        assert_eq!(fov.state, None);
        assert!(matches!(fov.control, Control::Slider { .. }));
    }

    #[test]
    fn the_display_is_listed_disabled_and_borderless_is_not_offered() {
        let v = Values::default();
        let Control::Choice { dis, opts, .. } =
            row(Setting::Display, &v, &cap(), false, true).control
        else {
            panic!("a list");
        };
        assert!(dis);
        assert_eq!(opts, [model::PRIMARY]);
        let Control::Choice { opts, .. } = row(Setting::Window, &v, &cap(), false, true).control
        else {
            panic!("a list");
        };
        assert_eq!(opts, [WINDOW_FULLSCREEN, WINDOW_WINDOWED]);
        assert!(!apply(
            &mut v.clone(),
            Setting::Window,
            &Choice::Pick(WINDOW_BORDERLESS.to_owned())
        ));
        // A set that is borderless already shows it, and its resolution list is off.
        let borderless = Values {
            window: Window::Borderless,
            ..Values::default()
        };
        let Control::Choice { opts, .. } =
            row(Setting::Window, &borderless, &cap(), false, true).control
        else {
            panic!("a list");
        };
        assert_eq!(opts.len(), 3);
        let Control::Choice { dis, .. } =
            row(Setting::Resolution, &borderless, &cap(), false, true).control
        else {
            panic!("a list");
        };
        assert!(dis);
    }

    #[test]
    fn a_pick_or_a_number_is_written_into_the_set() {
        let mut v = Values::default();
        assert!(apply(
            &mut v,
            Setting::Resolution,
            &Choice::Pick("2560 × 1440".to_owned())
        ));
        assert_eq!((v.width, v.height), (2560, 1440));
        assert!(!apply(
            &mut v,
            Setting::Resolution,
            &Choice::Pick("1 × 1".to_owned())
        ));
        assert!(apply(
            &mut v,
            Setting::Window,
            &Choice::Pick(WINDOW_WINDOWED.to_owned())
        ));
        assert_eq!(v.window, Window::Windowed);
        assert!(apply(
            &mut v,
            Setting::Upscaling,
            &Choice::Pick(ON_OFF_FSR.to_owned())
        ));
        assert!(v.upscaling);
        assert!(apply(
            &mut v,
            Setting::Look,
            &Choice::Pick(LOOK_MODERN.to_owned())
        ));
        assert_eq!(v.look, Look::Modern);
        assert!(apply(
            &mut v,
            Setting::Look,
            &Choice::Pick(LOOK_ORIGINAL.to_owned())
        ));
        assert_eq!(v.look, Look::Original);
        assert!(apply(
            &mut v,
            Setting::Anisotropy,
            &Choice::Pick("16x".to_owned())
        ));
        assert_eq!(v.anisotropy, 16);
        assert!(apply(
            &mut v,
            Setting::Anisotropy,
            &Choice::Pick(CAP_OFF.to_owned())
        ));
        assert_eq!(v.anisotropy, 1);
        assert!(!apply(
            &mut v,
            Setting::Anisotropy,
            &Choice::Pick("3x".to_owned())
        ));
        assert!(apply(&mut v, Setting::Shadow, &Choice::Number(5.0)));
        assert_eq!(v.shadow, 5);
        assert!(apply(&mut v, Setting::Fov, &Choice::Number(90.4)));
        assert_eq!(v.fov, 90);
        assert!(apply(&mut v, Setting::Volume, &Choice::Number(33.0)));
        assert_eq!(v.volume, 33);
        assert!(apply(&mut v, Setting::Sensitivity, &Choice::Number(4.04)));
        assert!((v.sensitivity - 4.0).abs() < f64::EPSILON);
        for (setting, read) in [
            (
                Setting::Vsync,
                (|v: &Values| v.vsync) as fn(&Values) -> bool,
            ),
            (Setting::Subtitles, |v| v.subtitles),
            (Setting::Music, |v| v.music),
            (Setting::Accel, |v| v.accel),
            (Setting::Vertical, |v| v.vertical_match),
            (Setting::Invert, |v| v.invert_y),
        ] {
            assert!(apply(&mut v, setting, &Choice::On(true)));
            assert!(read(&v));
            assert!(apply(&mut v, setting, &Choice::On(false)));
            assert!(!read(&v));
        }
        assert!(!apply(&mut v, Setting::Vsync, &Choice::Number(1.0)));
    }

    #[test]
    fn the_frame_rate_list_offers_off_and_custom_and_a_custom_cap_shows_its_field() {
        assert_eq!(cap_options(), ["60", "90", "120", "144", "Off", "Custom…"]);
        assert_eq!(cap_of("90"), Some(90));
        assert_eq!(cap_of("Off"), Some(0));
        assert_eq!(cap_of("Custom…"), None);
        let v = Values {
            frame_cap: 100,
            ..Values::default()
        };
        let Control::Cap { value, field, .. } =
            row(Setting::FrameCap, &v, &cap(), false, true).control
        else {
            panic!("the cap");
        };
        assert_eq!(value, CAP_CUSTOM);
        assert_eq!(
            field,
            Some(CapField {
                text: "100".to_owned(),
                error: false
            })
        );
        let typed = CapState {
            custom: true,
            text: "12".to_owned(),
            error: true,
        };
        let Control::Cap { field, .. } =
            row(Setting::FrameCap, &Values::default(), &typed, false, true).control
        else {
            panic!("the cap");
        };
        assert_eq!(
            field,
            Some(CapField {
                text: "12".to_owned(),
                error: true
            })
        );
        let Control::Cap { value, field, .. } = row(
            Setting::FrameCap,
            &Values {
                frame_cap: 0,
                ..Values::default()
            },
            &cap(),
            false,
            true,
        )
        .control
        else {
            panic!("the cap");
        };
        assert_eq!((value.as_str(), field), ("Off", None));
    }

    #[test]
    fn a_hand_edit_holds_the_row_and_the_question_names_what_replaces_it() {
        let mut v = Values::default();
        set_hand(&mut v, "shadow", true);
        let held = row(Setting::Shadow, &v, &cap(), false, true);
        assert!(matches!(held.control, Control::Hand { .. }));
        assert!(held.open_ini && !held.hand);
        assert!(!row(Setting::Shadow, &v, &cap(), false, false).open_ini);
        let free = row(Setting::Shadow, &Values::default(), &cap(), false, true);
        assert!(free.hand && !free.open_ini);
        assert!(!row(Setting::Display, &v, &cap(), false, true).hand);
        v.hand.insert("shadow".to_owned(), vec!["4500".to_owned()]);
        let ask = hand_question(Setting::Shadow, &v);
        assert_eq!(ask.title, "Go back to the slider?");
        assert!(ask.text.contains("4500"), "{}", ask.text);
        assert_eq!(ask.ok, "Use slider");
        set_hand(&mut v, "shadow", false);
        assert!(v.hand.is_empty());
        assert_eq!(state_line(&v), "17 options");
        set_hand(&mut v, "fov", true);
        assert_eq!(state_line(&v), "17 options · 1 edited in INI");
    }

    #[test]
    fn the_ini_files_group_the_lines_by_section_and_the_search_narrows_them() {
        let v = Values::default();
        let all = ini(&v, File::Fallout, "", None);
        assert_eq!(
            all.files,
            ["Fallout.ini", "FalloutPrefs.ini", "FalloutCustom.ini"]
        );
        assert!(all.sections.iter().any(|s| s.name == "Display"));
        let shadow = all
            .sections
            .iter()
            .flat_map(|s| &s.lines)
            .find(|l| l.key == "fShadowDistance")
            .expect("the shadow line");
        assert!(!shadow.edit, "an option's line is read only");
        assert_eq!(shadow.link.as_deref(), Some("shadow"));
        assert_eq!(
            shadow.link_title.as_deref(),
            Some("Set in Options → Graphics")
        );
        let grids = all
            .sections
            .iter()
            .flat_map(|s| &s.lines)
            .find(|l| l.key == "uGridsToLoad")
            .expect("a line with no option");
        assert!(grids.edit && grids.link.is_none() && grids.tag.is_none());
        let narrowed = ini(&v, File::Fallout, " grids ", None);
        let keys: Vec<&str> = narrowed
            .sections
            .iter()
            .flat_map(|s| s.lines.iter().map(|l| l.key.as_str()))
            .collect();
        assert_eq!(keys, ["uGridsToLoad"]);
        let none = ini(&v, File::Fallout, "zzz", None);
        assert_eq!(none.sections.len(), 0);
        assert!(none.empty.contains("zzz") && none.empty.contains("Fallout.ini"));
        assert_eq!(all.empty, super::super::INI_EMPTY);
        assert_eq!(file_named("FalloutPrefs.ini"), File::Prefs);
        assert_eq!(file_named("nope"), File::Fallout);
    }

    #[test]
    fn a_hand_line_is_editable_tagged_and_highlighted_where_the_person_was_sent() {
        let mut v = Values::default();
        set_hand(&mut v, "shadow", true);
        let shown = ini(&v, File::Fallout, "", Some("shadow"));
        let line = shown
            .sections
            .iter()
            .flat_map(|s| &s.lines)
            .find(|l| l.key == "fShadowDistance")
            .expect("the hand line");
        assert!(line.edit && line.hl);
        assert_eq!(line.tag.as_deref(), Some(INI_TAG));
        assert!(line.link.is_none());
        let elsewhere = ini(&v, File::Fallout, "", None);
        assert!(
            !elsewhere
                .sections
                .iter()
                .flat_map(|s| &s.lines)
                .any(|l| l.hl)
        );
    }

    #[test]
    fn a_line_takes_text_only_where_a_hand_edit_or_no_option_owns_it() {
        let mut v = Values::default();
        let id = other_id(File::Fallout, "General", "uGridsToLoad");
        assert!(set_line(&mut v, File::Fallout, &id, "7"));
        assert_eq!(v.other.get(&id).map(String::as_str), Some("7"));
        let shadow = other_id(File::Fallout, "Display", "fShadowDistance");
        assert!(
            !set_line(&mut v, File::Fallout, &shadow, "1"),
            "the Options own it"
        );
        set_hand(&mut v, "shadow", true);
        assert!(set_line(&mut v, File::Fallout, &shadow, "9000"));
        assert_eq!(v.hand.get("shadow"), Some(&vec!["9000".to_owned()]));
        assert!(!set_line(&mut v, File::Fallout, "no|such|line", "1"));
        assert_eq!(option_file("shadow"), Some(File::Fallout));
        assert_eq!(option_file("nope"), None);
        assert_eq!(option_texts(&v, "shadow"), ["9000"]);
    }
}
