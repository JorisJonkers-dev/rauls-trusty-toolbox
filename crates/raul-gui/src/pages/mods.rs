// SPDX-License-Identifier: GPL-3.0-only
//! The Mods page (UI-RULES P1, P3, A3, T4, T7): the Profile's Mods in priority order, with a search and a filter,
//! and for the selected Mod: enable or disable, move one place up or down, and remove (asked once, with its cost).
//!
//! A generated LOD Mod gets its own treatment, as the TTW bundle row does (P4): it is tagged Generated, it has
//! Regenerate (on the LOD page) instead of Remove and Update, it is never checked for updates and its file conflicts
//! are expected, and one line says so. Every change is one command; the list is read again after it.

use super::home::{
    BANNER_HIDDEN_TOAST, BannerAction, revert_to_stable, run_stability_test, untested_banner,
};
use super::mods_install::{self as install_panel, Panel};
use super::settings::{Pending, Visits, error_block, failure_of, start, waiting};
use super::{Fixture, ModRead, Page, PageCx, ShellState, Task, Untested};
use crate::catalogue::{self as msg, ErrorText};
use crate::changes;
use crate::dialog::{Answer, Dialog};
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Tone, segmented, small_button, tag};
use eframe::egui::{self, RichText};
use raul_core::stability::Setup;
use raul_ui_model::dialog::{NAME_MAX, Named};
use raul_ui_model::mod_groups::{
    self as grouping, Filter as GroupFilter, Groups, Landing, NewSpot, Section, Tri,
};
use raul_ui_model::mods::ModRow;
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::load_order::list_command as plugins_command;
use raul_ui_model::pages::mods::{
    Anchor, Generated, GeneratedList, GeneratedRow, ModEntry, Phase, Problem, SeparatorOp,
    StaleRow, Staleness, State, Unlisted, addons_command, adopt_command, disable_command, dry_run,
    enable_command, generated_command, in_profile, list_command, move_command, parse_addons,
    parse_generated, parse_list, parse_report, parse_unlisted, remove_command, reorder_command,
    separator_command, undo_command, unlisted_command,
};
use raul_ui_model::pages::mods_install::{self as install_model, Installed, Phase as InstallPhase};
use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::{Attention, Flow, PageId, Severity, View};
use raul_ui_model::toast::UndoTarget;
use raul_ui_model::wizard::{FomodOption, FomodQuestion, GroupRule, OptionKind};
use raul_ui_service::Output;
use raul_ui_service::conflicts::PluginsReport;
use raul_ui_service::dto::RollbackReport;
use raul_ui_service::mod_facts::{self, Builtin, ModFacts};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::sync::mpsc::{Receiver, channel};

crate::texts!(TEXTS {
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_LOADING = "Reading the mod list";
    STATE_EMPTY = "No mods of your own";
    STATE_CHANGING = "Changing the mod list";
    NO_INSTANCE = "Mods belong to the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    OPEN_SETTINGS = "Settings";
    EMPTY = "Your mod list has no Mods yet.";
    READING = "Reading the mod list";
    SEARCH_HINT = "Search mods";
    FILTER_ALL = "All";
    FILTER_ENABLED = "Enabled";
    FILTER_DISABLED = "Disabled";
    FILTER_ATTENTION = "Attention";
    GROUP_NAME_HINT = "Group name";
    GROUP_CANCEL = "Cancel";
    GROUP_MENU = "Group options";
    GROUP_SWITCH = "All Mods in {name}";
    GROUP_DRAG = "Drag to move to another group.";
    CLEAR = "Clear";
    NO_MATCH = "No Mod matches the search and the filter.";
    ENABLE_HOVER = "Turns the Mod on or off.";
    TAG_GENERATED = "Generated";
    TAG_OFF = "Disabled";
    TAG_LOCKED_TTW = "Always enabled with TTW";
    TAG_ALWAYS = "Always enabled";
    TAG_DLC = "Fallout 3 DLC";
    GENERATED_GROUP = "Generated LOD";
    GENERATED_SWITCH = "Generated LOD enabled or disabled";
    DETAIL_WHAT_IT_IS = "What it is";
    DETAIL_MADE = "Made";
    DETAIL_STATUS = "Status";
    TAG_ADDON = "Made by raul";
    TAG_SEPARATOR = "Separator";
    TAG_MISSING = "Folder missing";
    TAG_GAME = "Managed by the game";
    TAG_FILES_ONLY = "Files only";
    TAG_ENGINE_PLUGIN = "Engine plugin";
    TAG_NEEDS = "Needs {master}";
    NEEDS_HOVER = "{plugin} needs {master}. It won't load until that mod is on.";
    BUILTIN_TITLE = "Built into the engine";
    BUILTIN_INFO = "These ship inside the engine. Nothing to install.";
    BUILT_IN = "Built in";
    IN_PROGRESS = "In progress";
    COMMANDS_DONE = "{m} commands";
    COMMANDS_PART = "{n} of {m} commands";
    TTW_NAME = "Tale of Two Wastelands";
    TTW_SUB = "Fallout 3 inside New Vegas";
    TTW_BUNDLE = "Bundle";
    TTW_NOT_INSTALLED = "Not installed";
    TTW_INSTALL = "Install TTW…";
    TTW_SWITCH_ON = "Tale of Two Wastelands enabled. Disabled: plain New Vegas, TTW stays installed.";
    TTW_SWITCH_OFF = "Tale of Two Wastelands disabled";
    TTW_WHAT = "Fallout 3 and its DLC inside New Vegas";
    TTW_OFF_WORDS = "Plain New Vegas. TTW stays installed.";
    DETAIL_WHAT = "What it does";
    DETAIL_NOTE = "Note";
    DETAIL_PLUGINS = "Plugins";
    DETAIL_PLUGIN_COUNT = "{n} · always load first";
    DETAIL_SIZE = "Size";
    DETAIL_INSTALLED = "Installed";
    DETAIL_OFF = "Disabled";
    EMPTY_TITLE = "No mods in {profile} yet. Install the first one from the top of the page.";
    EMPTY_LIBRARY = "Mods an earlier profile installed are not listed here: a profile lists only the mods it was given.";
    UNDO_INSTALLED = "Undo takes back installing {name}.";
    NOT_LAST = "{name} can’t be taken back from here: something changed in the mod list after it. Undo on the Mods page takes back the last change.";
    INSTALLED_TOAST = "Installed {name}";
    INSTALL_UNDONE = "Took back installing {name}.";
    MOVE_UP = "Up";
    MOVE_DOWN = "Down";
    MOVE_HOVER = "A higher place wins file conflicts with the Mods below it.";
    REMOVE = "Remove…";
    REMOVE_TITLE = "Remove this Mod?";
    REMOVE_PROFILES = "The mod will be removed from the following profiles:";
    REMOVE_COST = "{name} leaves your mod list: its files move to the Instance's trash and its plugins leave the Load order. Getting it back means installing it again.";
    REMOVE_ACTION = "Remove";
    GENERATED_NOTE = "Made by LOD generation. It is not checked for updates, and its file conflicts are expected: it is meant to win them. A new run replaces it and keeps its place and whether it is on.";
    GENERATED_LEGACY = "Made by an earlier LOD run. The next run puts a new LOD Mod in its place.";
    GENERATED_VERSION = "Generator {v}";
    REGENERATE = "Regenerate…";
    REGENERATE_HOVER = "Opens the LOD page, where a new run replaces this Mod.";
    OPEN_LOD = "Open the LOD page";
    STALE_MUST = "LOD out of date";
    STALE_MAY = "LOD may be out of date";
    STALE_ADVICE = "Regenerate it to bring it up to date.";
    GENERATED_OFF = "It is disabled. A new run keeps it disabled.";
    DELETE = "Delete…";
    DELETE_TITLE = "Delete the generated LOD?";
    DELETE_COST = "{name} leaves your mod list: its files move to the Instance's trash. The next LOD run makes it again, on top of the list and on.";
    DELETE_ACTION = "Delete";
    ENABLED_STATUS = "Mod enabled.";
    DISABLED_STATUS = "Mod disabled.";
    MOVED_STATUS = "Mod moved.";
    REMOVED_STATUS = "Mod removed.";
    REMOVED_TOAST = "Removed {name}";
    REMOVED_WITH_LOD_STATUS = "Mod removed. The generated LOD used a Plugin from it and was removed too: generate it again on the LOD page.";
    UNDO_REMOVED_WITH_LOD = "Undo brings {name} back from the trash. The generated LOD stays removed: generate it again on the LOD page.";
    UNDO = "Undo";
    UNDO_HOVER = "Takes back the last change to the mod list.";
    UNDO_ENABLED = "Undo turns {name} off again.";
    UNDO_DISABLED = "Undo turns {name} back on, with its plugins as they were.";
    UNDO_MOVED = "Undo puts {name} back where it was.";
    UNDO_REMOVED = "Undo brings {name} back from the trash.";
    UNDO_GROUP_MOVED = "Undo puts the group {name} back where it was.";
    UNDO_GROUP_ADDED = "Undo takes the group {name} away again.";
    UNDO_GROUP_RENAMED = "Undo gives the group its old name back.";
    UNDO_GROUP_DELETED = "Undo brings the group {name} back.";
    UNDO_ADOPTED = "Undo takes {name} out of the list again.";
    STATUS_GROUP_MOVED = "Group moved.";
    STATUS_GROUP_ADDED = "Group created.";
    STATUS_GROUP_RENAMED = "Group renamed.";
    STATUS_GROUP_DELETED = "Group deleted.";
    STATUS_ADOPTED = "Mod put in this profile.";
    TOAST_GROUP_MOVED = "Moved the group {name}";
    TOAST_GROUP_ADDED = "Created the group {name}";
    TOAST_GROUP_RENAMED = "Renamed the group to {name}";
    TOAST_GROUP_DELETED = "Deleted the group {name}";
    TOAST_ADOPTED = "Put {name} in this profile";
    STALE_LIST = "The mod list changed since it was read, so nothing was moved. It is shown as it is now; try again.";
    BUSY_CHANGE = "A change is still running. Try again when it is done.";
    OTHERS_TITLE = "This also changes other profiles";
    OTHERS_BODY = "The group's folder and name are shared, so these profiles change too: {profiles}.";
    OTHERS_OK = "Change them all";
    UNLISTED_TITLE = "Installed, not in {profile}";
    UNLISTED_INFO = "These Mods are in the Instance and this profile does not list them.";
    UNLISTED_PLUGINS = "Has plugins";
    UNLISTED_PLUGINS_HOVER = "Adding it would not turn its plugins on, so it would not work in the game. nvmod's mods adopt does not do that yet.";
    UNLISTED_ADD = "Put {name} in this profile, on";
    UNLISTED_ELSEWHERE = "In {profiles}";
    UNDONE_STATUS = "Last change undone.";
    UNREADABLE = "The command finished, but what it printed could not be read.";
});

crate::errors!(ERRORS {
    LIST_FAILED = (
        "The mod list could not be read",
        "Nothing changed. The line below says why."
    );
    GENERATED_FAILED = (
        "Generated LOD Mods could not be told apart",
        "Nothing changed. They show as plain Mods until the list is read again. The line below says why."
    );
    CHANGE_FAILED = (
        "The mod list was not changed",
        "Nothing changed. The line below says why."
    );
    UNDO_FAILED = (
        "The last change was not undone",
        "The mod list is as it was. The line below says why."
    );
    UNDO_OTHER = (
        "Undo took back another change",
        "The last change of the Instance was not a mod list change. Run the Doctor and check the mod list."
    );
    REMOVE_FAILED = (
        "The Mod was not removed",
        "Nothing changed. The line below says why."
    );
    GROUP_FAILED = (
        "The mod list was not changed",
        "Nothing was written. The list below is what the Instance has. The line below says why."
    );
    UNLISTED_FAILED = (
        "The installed Mods could not be listed",
        "Nothing changed. The line below says why."
    );
});

const REMOVE_DIALOG: &str = "mods-remove";
/// The start of the change id of the toast that offers to take an install back; the Mod's name follows.
const INSTALL_CHANGE: &str = "mods-install:";
const GROUP_DIALOG: &str = "mods-group-delete";
/// The dialog that shows what a change does in the other profiles, from the dry run.
const OTHERS_DIALOG: &str = "mods-group-others";
/// The start of the change id of the toast that offers to take a change of the list back; the journal id follows.
const CHANGE_TOAST: &str = "mods-change:";

/// The change-id prefix of the toast of a removed Mod.
const REMOVE_TOAST: &str = "mods-remove:";

/// What a refused Remove names as the active plugins that need a plugin of the Mod: the list after the Mod's name, up
/// to the hint, as nvmod words it (need a plugin of `X`: A.esp, B.esp; pass --force to remove it anyway).
fn dependants_of(cause: &str) -> Vec<&str> {
    let Some((_, rest)) = cause.split_once("need a plugin of `") else {
        return Vec::new();
    };
    let Some((_, list)) = rest.split_once("`: ") else {
        return Vec::new();
    };
    let list = list.split_once(';').map_or(list, |(l, _)| l);
    list.split(',')
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .collect()
}

/// Whether the refusal names no plugin but the stub of a packed generated LOD.
fn only_the_packed_stub(cause: &str) -> bool {
    let names = dependants_of(cause);
    !names.is_empty()
        && names
            .iter()
            .all(|n| n.eq_ignore_ascii_case(raul_drivers::lod::PACKED_PLUGIN))
}

/// A refusal as the window shows it: nvmod's hint to pass a flag is a command-line thing, so it is replaced by what a
/// person can do here.
fn plain_refusal(cause: &str) -> String {
    cause.replace(
        "; pass --force to remove it anyway",
        ". Turn those Mods off or remove them first.",
    )
}

/// The Mods page.
#[derive(Debug, Default)]
pub struct Mods {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    /// The Mod the open Remove dialog names.
    asked: Option<String>,
    /// The Mod the running change is for, and the place a move takes it to.
    target: Option<(String, usize)>,
    /// A Remove was refused only because the stub of the packed generated LOD needs a Plugin of the Mod: the Mod
    /// to remove once the generated LOD Mod is gone.
    after_lod: Option<String>,
    /// The Remove that is running took the generated LOD Mod out first.
    with_lod: bool,
    /// Installing a Mod from an archive.
    install: Panel,
    /// What each Mod's folder says (version, plugins, size, install time), read in the background after the list.
    facts: BTreeMap<String, ModFacts>,
    facts_reading: Option<Receiver<BTreeMap<String, ModFacts>>>,
    /// The Mods whose plugins need a master that is not there, with the first such master, as the plugin list says.
    needs: BTreeMap<String, (String, String)>,
    /// The script extenders built into the engine.
    builtin: Vec<Builtin>,
    /// Whether the built-in section shows its rows.
    builtin_open: bool,
    /// The Mod an install of this page made, for the Undo of its toast.
    installed: Option<String>,
    /// The group or Mod whose header takes the keyboard focus in the next frame: a move changes the order the rows are
    /// drawn in, which is what their identity follows, so the focus is put back on the one that moved.
    focus_next: Option<(String, u64)>,
    /// The group being dragged by its header.
    dragging: Option<String>,
    /// The group whose header the pointer button went down on, while it is down.
    pressed_on: Option<String>,
    /// A group dropped on a row, for the card the row is in.
    landed: Option<Drag>,
    /// A Mod to open as soon as the list has it: the palette or Settings asked before the list was read.
    open_after: Option<String>,
    /// Which groups are folded. The groups themselves are the separators of `modlist.txt`; only this is the page's.
    folds: BTreeMap<String, bool>,
    /// The page and profile the folds belong to: they are kept per profile in the window and the state file.
    folds_scope: String,
    /// The change in flight: read again, planned, asked about, or running.
    stage: Stage,
    /// The installed Mods this profile does not list.
    unlisted: Vec<Unlisted>,
    /// The group or Mod that takes the focus once the list after a change has been read.
    focus_after_read: Option<String>,
    /// The profile the commands name: the shell's active one when the Instance has a profile of that name.
    wanted: Option<String>,
    /// Which Mods the page lists.
    filter: GroupFilter,
    /// The inline name field of a new or renamed group (no name dialog is drawn in the app yet).
    edit: Option<NameEdit>,
    /// The name field was confirmed in this frame.
    edit_done: bool,
    /// The group the open Delete dialog names.
    asked_group: Option<String>,
    /// The enable changes a group switch still has to make, one command at a time.
    queue: VecDeque<(String, bool)>,
    /// The Known stable setups of the active profile, as the shell shares them: the chip of the list reads them.
    pub(super) stability: raul_core::stability::Stability,
    /// The change events this list follows (ADR-0032): mods and plugins changed by another page, a job or outside.
    live: crate::live::Live,
    /// How many reads in a row came back empty while the profile's `modlist.txt` has entries (see
    /// [`Mods::empty_but_listed`]).
    empty_reads: u8,
}

/// What the Mods page shows: the Mods, the Plugins their needs come from, and the generated LOD.
const LIVE: &[raul_ui_service::Topic] = &[
    raul_ui_service::Topic::Mods,
    raul_ui_service::Topic::Plugins,
    raul_ui_service::Topic::Lod,
];

/// What a change of the list is doing. One at a time: a second one is refused with a line, not started.
#[derive(Debug, Default)]
enum Stage {
    #[default]
    Idle,
    /// The list is read again; the change goes on only if it is the list the person saw.
    Checking(Planned),
    /// A dry run says what the change does in other profiles.
    Planning(Planned),
    /// The person is asked about the other profiles.
    Confirming(Planned),
    /// The change itself runs.
    Running(Planned),
}

/// One change of the list, ready to run.
#[derive(Debug, Clone)]
struct Planned {
    command: Command,
    /// The dry run to show what changes elsewhere first, for a rename or a delete.
    dry: Option<Command>,
    status: &'static str,
    undo: String,
    toast: String,
    /// The group or Mod whose header takes the focus once the list is read.
    focus: Option<String>,
    /// The fold the group keeps under its new name.
    renamed: Option<(String, String)>,
    /// What the change does in each other profile, one line with `{profile}` in it, for the question.
    others: String,
}

/// The name field of a group being created (`target` is `None`) or renamed.
#[derive(Debug, Default)]
struct NameEdit {
    target: Option<String>,
    text: String,
    error: Option<&'static str>,
    fresh: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    List,
    Generated,
    Addons,
    Plugins,
    Enable,
    Disable,
    Remove,
    Undo,
    /// The list, read again before a change, to see it is the one the person saw.
    Recheck,
    /// The dry run of a change that reaches other profiles.
    Plan,
    /// The change of a group or of a Mod's place.
    Apply,
    /// The list, read again after a failure, so the page shows what the Instance has.
    Refresh,
    /// The installed Mods this profile does not list.
    Unlisted,
}

impl Mods {
    /// The page in `state`, as a fixture shows it; it reads nothing by itself until its Instance changes.
    pub fn with(state: State) -> Mods {
        Mods {
            state,
            ..Mods::default()
        }
    }

    /// The page with its install dialog looking for archives in `folders` only (the player's Downloads folder and
    /// the Instance's own when not set).
    #[must_use]
    pub fn looking_in(mut self, folders: Vec<std::path::PathBuf>) -> Mods {
        self.install = std::mem::take(&mut self.install).looking_in(folders);
        self
    }

    /// The mod setup the stability test is about: the Mods in order with their switches. The plugin list is read by
    /// the Load order page, so it stays empty here.
    pub(super) fn setup(&self) -> Setup {
        Setup {
            mods: self
                .state
                .mods
                .iter()
                .filter(|m| !m.separator && !m.foreign)
                .map(|m| (m.name.clone(), m.enabled))
                .collect(),
            plugins: Vec::new(),
            ttw: self
                .state
                .mods
                .iter()
                .any(|m| m.name == raul_ui_model::pages::home::TTW_MOD),
        }
    }

    fn command(&self, job: Job) -> Option<Command> {
        let i = self.state.instance.as_deref()?;
        let p = self.wanted.as_deref();
        let (name, _) = match (&self.target, job) {
            (Some((name, to)), Job::Enable | Job::Disable | Job::Remove) => (name.as_str(), *to),
            (None, Job::Enable | Job::Disable | Job::Remove) => return None,
            _ => ("", 0),
        };
        Some(match job {
            Job::List | Job::Recheck | Job::Refresh => in_profile(list_command(i), p),
            Job::Generated => in_profile(generated_command(i), p),
            Job::Addons => in_profile(addons_command(i), p),
            Job::Plugins => in_profile(plugins_command(i), p),
            Job::Unlisted => in_profile(unlisted_command(i), p),
            Job::Enable => in_profile(enable_command(i, name), p),
            Job::Disable => in_profile(disable_command(i, name), p),
            Job::Remove => remove_command(i, name),
            Job::Undo => undo_command(i),
            Job::Plan => match &self.stage {
                Stage::Planning(planned) => planned.dry.clone()?,
                _ => return None,
            },
            Job::Apply => match &self.stage {
                Stage::Running(planned) => planned.command.clone(),
                _ => return None,
            },
        })
    }

    /// Starts `job` for the Mod `name` (and, for a move, the place `to`).
    fn change(&mut self, cx: &mut PageCx<'_>, job: Job, name: String, to: usize) {
        if self.state.busy() {
            return;
        }
        self.target = Some((name, to));
        self.run(cx, job);
    }

    /// Starts the command of `job`, after the state moved to the step it runs.
    fn run(&mut self, cx: &mut PageCx<'_>, job: Job) {
        let Some(command) = self.command(job) else {
            return;
        };
        match job {
            Job::List => self.state.loading(),
            Job::Generated | Job::Addons | Job::Plugins | Job::Refresh | Job::Unlisted => {}
            _ => self.state.changing(),
        }
        match start(cx, &command) {
            Ok(id) => self.pending.add(job, id),
            Err(e) => self.state.failed(Problem {
                id: e.id,
                cause: e.what.to_owned(),
                command: Some(command.shown()),
            }),
        }
    }

    /// Reads the list and which of its Mods are generated LOD.
    fn read(&mut self, cx: &mut PageCx<'_>) {
        self.live.catch_up(cx.jobs.bus());
        self.run(cx, Job::List);
        self.run(cx, Job::Generated);
        self.run(cx, Job::Addons);
        self.run(cx, Job::Plugins);
        self.run(cx, Job::Unlisted);
    }

    /// The profile the commands name: the shell's active profile, when the Instance has a folder for it.
    fn profile_wanted(cx: &PageCx<'_>) -> Option<String> {
        let (instance, name) = (cx.shell.instance.as_deref()?, &cx.shell.active_profile);
        (!name.is_empty()
            && std::path::Path::new(instance)
                .join("profiles")
                .join(name)
                .is_dir())
        .then(|| name.clone())
    }

    /// Starts one change of the list. Only one runs at a time: while one does, this says so and starts nothing. The
    /// list is read again first; the change goes on only when it is still the list the person saw.
    fn begin(&mut self, cx: &mut PageCx<'_>, planned: Planned) {
        if self.state.phase != Phase::Listed || !matches!(self.stage, Stage::Idle) {
            cx.shell.status = Some(BUSY_CHANGE.to_owned());
            return;
        }
        self.stage = Stage::Checking(planned);
        self.run(cx, Job::Recheck);
    }

    /// A change of a group or of a Mod's place, with the lines that say what Undo takes back.
    fn planned(command: Command, status: &'static str, undo: &str, toast: &str) -> Planned {
        Planned {
            command,
            dry: None,
            status,
            undo: undo.to_owned(),
            toast: toast.to_owned(),
            focus: None,
            renamed: None,
            others: String::new(),
        }
    }

    /// Puts the Mod `name` at place `to`, counted from the top of the list as it was read.
    fn place_at(&mut self, cx: &mut PageCx<'_>, name: &str, to: usize) {
        let Some(i) = self.state.instance.clone() else {
            return;
        };
        let command = in_profile(move_command(&i, name, to), self.wanted.as_deref());
        let mut planned = Self::planned(
            command,
            MOVED_STATUS,
            &UNDO_MOVED.replace("{name}", name),
            "",
        );
        planned.focus = Some(name.to_owned());
        self.begin(cx, planned);
    }

    /// Puts the Mod `name` next to an entry, or last.
    fn place_next_to(&mut self, cx: &mut PageCx<'_>, name: &str, to: &Anchor) {
        let Some(i) = self.state.instance.clone() else {
            return;
        };
        let command = in_profile(reorder_command(&i, name, to), self.wanted.as_deref());
        let mut planned = Self::planned(
            command,
            MOVED_STATUS,
            &UNDO_MOVED.replace("{name}", name),
            "",
        );
        planned.focus = Some(name.to_owned());
        self.begin(cx, planned);
    }

    /// One group op: the command, what it says, and for a rename or a delete the dry run that shows other profiles.
    fn group_op(&mut self, cx: &mut PageCx<'_>, op: &SeparatorOp) {
        let Some(i) = self.state.instance.clone() else {
            return;
        };
        let command = in_profile(separator_command(&i, op), self.wanted.as_deref());
        let planned = match op {
            SeparatorOp::Add { label, .. } => {
                let mut p = Self::planned(
                    command,
                    STATUS_GROUP_ADDED,
                    &UNDO_GROUP_ADDED.replace("{name}", label),
                    &TOAST_GROUP_ADDED.replace("{name}", label),
                );
                p.focus = Some(label.clone());
                p
            }
            SeparatorOp::Move { label, .. } => {
                let mut p = Self::planned(
                    command,
                    STATUS_GROUP_MOVED,
                    &UNDO_GROUP_MOVED.replace("{name}", label),
                    &TOAST_GROUP_MOVED.replace("{name}", label),
                );
                p.focus = Some(label.clone());
                p
            }
            SeparatorOp::Rename { from, to } => {
                let mut p = Self::planned(
                    command.clone(),
                    STATUS_GROUP_RENAMED,
                    UNDO_GROUP_RENAMED,
                    &TOAST_GROUP_RENAMED.replace("{name}", to),
                );
                p.dry = Some(dry_run(command));
                p.focus = Some(to.clone());
                p.renamed = Some((from.clone(), to.clone()));
                p.others =
                    format!("{{profile}}: the line {from}_separator becomes {to}_separator.");
                p
            }
            SeparatorOp::Remove { label } => {
                let mut p = Self::planned(
                    command.clone(),
                    STATUS_GROUP_DELETED,
                    &UNDO_GROUP_DELETED.replace("{name}", label),
                    &TOAST_GROUP_DELETED.replace("{name}", label),
                );
                p.dry = Some(dry_run(command));
                p.others = format!(
                    "{{profile}}: the line {label}_separator goes; its Mods stay where they are."
                );
                p
            }
        };
        self.begin(cx, planned);
    }

    /// Lists an installed Mod that this profile lacks, on: the Mod has no plugin, so nothing else has to follow.
    fn adopt(&mut self, cx: &mut PageCx<'_>, name: &str) {
        let Some(i) = self.state.instance.clone() else {
            return;
        };
        let command = in_profile(adopt_command(&i, name), self.wanted.as_deref());
        let planned = Self::planned(
            command,
            STATUS_ADOPTED,
            &UNDO_ADOPTED.replace("{name}", name),
            &TOAST_ADOPTED.replace("{name}", name),
        );
        self.begin(cx, planned);
    }

    /// A change failed: the page says why and reads the Instance again, so it shows what the Instance has.
    fn failed_change(&mut self, cx: &mut PageCx<'_>, cause: &str, command: Option<String>) {
        self.stage = Stage::Idle;
        self.state.failed(Problem {
            id: GROUP_FAILED.id,
            cause: plain_refusal(cause),
            command,
        });
        self.run(cx, Job::Refresh);
    }

    /// Reads the list again in place when another page, a job or a change outside the app changed the Mods or the
    /// Plugins (ADR-0032): the rows stay until the new list is in, and the selection, the folds, the search and the
    /// scroll stay. Only while nothing of the page's own runs: its own changes read the list again themselves.
    fn follow_changes(&mut self, cx: &mut PageCx<'_>) {
        let ready = self.state.phase == Phase::Listed
            && matches!(self.stage, Stage::Idle)
            && self.pending.is_empty()
            && self.queue.is_empty();
        if self.live.poll(cx, LIVE, ready).is_some() {
            for job in [
                Job::Refresh,
                Job::Generated,
                Job::Addons,
                Job::Plugins,
                Job::Unlisted,
            ] {
                self.run(cx, job);
            }
        }
    }

    /// Whether an empty read is to be read again: the profile's `modlist.txt` has entries, so the read most likely
    /// met the file while another program replaced it (nvmod reads a file it cannot open as an empty list). A few
    /// reads in a row at most, so a list that is empty for good still shows as empty.
    fn empty_but_listed(&mut self, profile: &str, mods: &[ModEntry]) -> bool {
        const AT_MOST: u8 = 3;
        if !mods.is_empty() {
            self.empty_reads = 0;
            return false;
        }
        let Some(instance) = self.state.instance.as_deref() else {
            return false;
        };
        let path = std::path::Path::new(instance)
            .join("profiles")
            .join(profile)
            .join("modlist.txt");
        let listed = std::fs::read_to_string(path).is_ok_and(|text| {
            text.lines()
                .any(|l| matches!(l.trim_start().chars().next(), Some('+' | '-' | '*')))
        });
        if listed && self.empty_reads < AT_MOST {
            self.empty_reads += 1;
            true
        } else {
            false
        }
    }

    /// Reads what each Mod's folder says, and the engine's built-in extenders, off the window's thread.
    fn read_facts(&mut self) {
        let (Some(instance), Some(profile)) =
            (self.state.instance.clone(), self.state.profile.clone())
        else {
            // The profile is named by the list, which has not arrived: it is asked again when it does.
            return;
        };
        let names: Vec<String> = self
            .state
            .mods
            .iter()
            .filter(|m| !m.separator && !m.foreign)
            .map(|m| m.name.clone())
            .collect();
        self.builtin = mod_facts::builtin(std::path::Path::new(&instance));
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let _ = send.send(mod_facts::read(
                std::path::Path::new(&instance),
                &profile,
                &names,
            ));
        });
        self.facts_reading = Some(receive);
    }

    /// Takes in the facts the background read finished.
    fn take_facts(&mut self, cx: &PageCx<'_>) {
        let Some(receive) = &self.facts_reading else {
            return;
        };
        match receive.try_recv() {
            Ok(facts) => {
                self.facts = facts;
                self.facts_reading = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                if let Some(ctx) = &cx.repaint {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.facts_reading = None,
        }
    }

    /// The Mods whose plugins need a master that is missing: the Mod, then the plugin and the master it lacks.
    fn read_needs(&mut self, result: &Result<Output, String>) {
        self.needs.clear();
        let Ok(report) = answer(result).and_then(|out| {
            serde_json::from_str::<PluginsReport>(&out.stdout).map_err(|e| e.to_string())
        }) else {
            return;
        };
        for p in &report.plugins {
            if let (Some(owner), Some(master)) = (
                &p.provider,
                p.masters
                    .iter()
                    .find(|m| !m.present)
                    .map(|m| m.name.clone()),
            ) {
                self.needs
                    .entry(owner.clone())
                    .or_insert_with(|| (p.name.clone(), master));
            }
        }
    }

    /// Follows the Instance the shell knows: a new one is read, none clears the page. A command that runs for the
    /// old one ends first.
    fn follow_instance(&mut self, cx: &mut PageCx<'_>) {
        let wanted = Self::profile_wanted(cx);
        if (cx.shell.instance == self.state.instance && wanted == self.wanted)
            || self.state.busy()
            || !matches!(self.stage, Stage::Idle)
        {
            return;
        }
        // Another Instance or another profile: what the page held belongs to the old one.
        self.wanted = wanted;
        self.unlisted.clear();
        self.state = State {
            instance: cx.shell.instance.clone(),
            ..State::default()
        };
        self.read(cx);
    }

    #[allow(clippy::too_many_lines)] // one match over every job of the page
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            let command = self.command(job).map(|c| c.shown());
            let problem = |e: &ErrorText, cause: String| Problem {
                id: e.id,
                cause,
                command: command.clone(),
            };
            match job {
                Job::List => match answer(&result).and_then(|out| parse_list(&out.stdout)) {
                    Ok((profile, mods)) => {
                        let again = self.empty_but_listed(&profile, &mods);
                        self.state.listed(profile, mods);
                        if again {
                            self.run(cx, Job::Refresh);
                        }
                        self.reveal();
                        self.read_facts();
                        if let Some(name) = self.focus_after_read.take() {
                            self.focus_next = Some((name, 0));
                        }
                    }
                    Err(why) => self.state.failed(problem(&LIST_FAILED, why)),
                },
                Job::Addons => self.state.mark_addons(addon_names(&result)),
                Job::Plugins => self.read_needs(&result),
                Job::Generated => {
                    match answer(&result).and_then(|out| parse_generated(&out.stdout)) {
                        Ok(g) => self.state.mark_generated(g),
                        Err(why) => {
                            self.state.mark_generated(GeneratedList::default());
                            self.state.problem = Some(problem(&GENERATED_FAILED, why));
                        }
                    }
                }
                Job::Undo => match answer(&result).and_then(|out| {
                    serde_json::from_str::<RollbackReport>(out.stdout.trim())
                        .map_err(|e| e.to_string())
                }) {
                    Ok(r) => {
                        self.state.undone();
                        self.read(cx);
                        // A Remove is journalled as a lifecycle change, the other changes of this page as mods.
                        if matches!(r.kind.as_str(), "mods" | "lifecycle" | "install") {
                            cx.shell.status = Some(UNDONE_STATUS.to_owned());
                            if let Some(name) = self.installed.take() {
                                cx.shell.toast(INSTALL_UNDONE.replace("{name}", &name));
                            }
                        } else {
                            self.state.problem = Some(problem(&UNDO_OTHER, r.kind));
                        }
                    }
                    Err(why) => self.state.failed(problem(&UNDO_FAILED, why)),
                },
                Job::Unlisted => {
                    match answer(&result).and_then(|out| parse_unlisted(&out.stdout)) {
                        Ok((_, rows)) => self.unlisted = rows,
                        Err(why) => {
                            self.unlisted.clear();
                            if self.state.problem.is_none() {
                                self.state.problem = Some(problem(&UNLISTED_FAILED, why));
                            }
                        }
                    }
                }
                Job::Refresh => {
                    if let Ok((profile, mods)) =
                        answer(&result).and_then(|out| parse_list(&out.stdout))
                        && self.state.phase == Phase::Listed
                    {
                        let names = |m: &[ModEntry]| {
                            m.iter().map(|m| m.name.clone()).collect::<HashSet<_>>()
                        };
                        let new = names(&mods) != names(&self.state.mods);
                        let again = self.empty_but_listed(&profile, &mods);
                        self.state.listed(profile, mods);
                        if again {
                            self.run(cx, Job::Refresh);
                        }
                        if new {
                            self.read_facts();
                        }
                    }
                }
                Job::Recheck => self.rechecked(cx, &result, command.as_deref()),
                Job::Plan => self.planned_answer(cx, &result, command.as_deref()),
                Job::Apply => self.applied(cx, &result, command.clone()),
                Job::Enable | Job::Disable | Job::Remove => {
                    let failed = if job == Job::Remove {
                        &REMOVE_FAILED
                    } else {
                        &CHANGE_FAILED
                    };
                    match answer(&result) {
                        // The generated LOD Mod is gone: now the Mod that its stub needed.
                        Ok(_) if job == Job::Remove && self.after_lod.is_some() => {
                            let name = self.after_lod.take().unwrap_or_default();
                            self.with_lod = true;
                            self.target = Some((name, 0));
                            self.run(cx, Job::Remove);
                        }
                        Ok(_) => {
                            let with_lod = std::mem::take(&mut self.with_lod);
                            cx.shell.status = Some(
                                match job {
                                    Job::Enable => ENABLED_STATUS,
                                    Job::Disable => DISABLED_STATUS,
                                    _ if with_lod => REMOVED_WITH_LOD_STATUS,
                                    _ => REMOVED_STATUS,
                                }
                                .to_owned(),
                            );
                            if let Some((name, _)) = &self.target {
                                let what = match job {
                                    Job::Enable => UNDO_ENABLED,
                                    Job::Disable => UNDO_DISABLED,
                                    _ if with_lod => UNDO_REMOVED_WITH_LOD,
                                    _ => UNDO_REMOVED,
                                }
                                .replace("{name}", name);
                                if matches!(job, Job::Enable | Job::Disable) {
                                    self.state.undoable(what.clone());
                                } else {
                                    self.state.undoable_removal(what.clone(), name);
                                    let removed = name.clone();
                                    Self::toast_removed(cx, &removed, &what);
                                }
                            }
                            self.read(cx);
                        }
                        // Refused only for the stub of the packed generated LOD: that Mod is raul's own and can be made
                        // again, so it goes first, instead of asking for a command-line flag.
                        Err(why)
                            if job == Job::Remove
                                && self.after_lod.is_none()
                                && !self.with_lod
                                && only_the_packed_stub(&why)
                                && let Some(lod) = self.generated_mod()
                                && let Some((name, _)) = self.target.clone() =>
                        {
                            self.after_lod = Some(name);
                            self.target = Some((lod, 0));
                            self.run(cx, Job::Remove);
                        }
                        Err(why) => {
                            self.after_lod = None;
                            self.with_lod = false;
                            self.state.failed(problem(failed, plain_refusal(&why)));
                        }
                    }
                }
            }
        }
    }

    /// The list read before a change: it goes on when it is the list the page shows, and otherwise the page shows the
    /// new list and the change is not made.
    fn rechecked(
        &mut self,
        cx: &mut PageCx<'_>,
        result: &Result<Output, String>,
        command: Option<&str>,
    ) {
        let stage = std::mem::take(&mut self.stage);
        let Stage::Checking(planned) = stage else {
            self.stage = stage;
            return;
        };
        match answer(result).and_then(|out| parse_list(&out.stdout)) {
            Ok((profile, fresh))
                if same_list(&self.state.mods, &fresh)
                    && self.state.profile.as_deref() == Some(profile.as_str()) =>
            {
                if planned.dry.is_some() {
                    self.stage = Stage::Planning(planned);
                    self.run(cx, Job::Plan);
                } else {
                    self.stage = Stage::Running(planned);
                    self.run(cx, Job::Apply);
                }
            }
            Ok((profile, fresh)) => {
                self.state.listed(profile, fresh);
                cx.shell.status = Some(STALE_LIST.to_owned());
                self.read(cx);
            }
            Err(why) => {
                self.state.failed(Problem {
                    id: GROUP_FAILED.id,
                    cause: why,
                    command: command.map(str::to_owned),
                });
            }
        }
    }

    /// The dry run of a rename or a delete: other profiles that change are shown before anything is written.
    fn planned_answer(
        &mut self,
        cx: &mut PageCx<'_>,
        result: &Result<Output, String>,
        command: Option<&str>,
    ) {
        let stage = std::mem::take(&mut self.stage);
        let Stage::Planning(planned) = stage else {
            self.stage = stage;
            return;
        };
        match answer(result).and_then(|out| parse_report(&out.stdout)) {
            Ok(report) if report.other_profiles.is_empty() => {
                self.stage = Stage::Running(planned);
                self.run(cx, Job::Apply);
            }
            Ok(report) => {
                let lines: Vec<String> = report
                    .other_profiles
                    .iter()
                    .map(|p| planned.others.replace("{profile}", p))
                    .collect();
                cx.dialogs.open(Dialog::confirm(
                    OTHERS_DIALOG,
                    OTHERS_TITLE,
                    format!(
                        "{}\n{}",
                        OTHERS_BODY.replace("{profiles}", &report.other_profiles.join(", ")),
                        lines.join("\n")
                    ),
                    OTHERS_OK,
                ));
                self.state.phase = Phase::Listed;
                self.stage = Stage::Confirming(planned);
            }
            Err(why) => {
                self.stage = Stage::Planning(planned);
                self.failed_change(cx, &why, command.map(str::to_owned));
            }
        }
    }

    /// The change ran: what it says and how it is undone, or why it did not happen.
    fn applied(
        &mut self,
        cx: &mut PageCx<'_>,
        result: &Result<Output, String>,
        command: Option<String>,
    ) {
        let stage = std::mem::take(&mut self.stage);
        let Stage::Running(planned) = stage else {
            self.stage = stage;
            return;
        };
        if let Err(why) = answer(result) {
            self.failed_change(cx, &why, command);
            return;
        }
        cx.shell.status = Some(planned.status.to_owned());
        if let Some((from, to)) = &planned.renamed
            && let Some(open) = self.folds.remove(from)
        {
            self.folds.insert(to.clone(), open);
        }
        self.state.undoable(planned.undo.clone());
        if !planned.toast.is_empty()
            && let (Some(instance), Some(profile)) =
                (self.state.instance.clone(), self.state.profile.clone())
            && let Some(id) = mod_facts::last_change_id(std::path::Path::new(&instance), &profile)
        {
            cx.shell.toasts.push(
                planned.toast.clone(),
                Some(UndoTarget {
                    change_id: format!("{CHANGE_TOAST}{id}"),
                    label: planned.undo.clone(),
                }),
                cx.shell.now,
            );
        }
        self.focus_after_read = planned.focus;
        self.read(cx);
    }

    /// The toast of a removed Mod, with Undo: Undo takes the removal back as the bar's Undo does, while it is still the
    /// change Undo would take back.
    fn toast_removed(cx: &mut PageCx<'_>, name: &str, undo: &str) {
        cx.shell.toasts.push(
            REMOVED_TOAST.replace("{name}", name),
            Some(UndoTarget {
                change_id: format!("{REMOVE_TOAST}{name}"),
                label: undo.to_owned(),
            }),
            cx.shell.now,
        );
    }

    /// The name of the generated LOD Mod of the Profile, when the list has one.
    fn generated_mod(&self) -> Option<String> {
        self.state
            .mods
            .iter()
            .find(|m| m.generated.is_some())
            .map(|m| m.name.clone())
    }

    fn ask_remove(&mut self, cx: &mut PageCx<'_>, instance: &str, name: &str, generated: bool) {
        self.asked = Some(name.to_owned());
        let (title, cost, action) = if generated {
            (DELETE_TITLE, DELETE_COST, DELETE_ACTION)
        } else {
            (REMOVE_TITLE, REMOVE_COST, REMOVE_ACTION)
        };
        let mut dialog =
            Dialog::confirm(REMOVE_DIALOG, title, cost.replace("{name}", name), action);
        // A Mod is shared by every profile that lists it: say which ones lose it, and how many of their saved
        // versions hold it (counted from the snapshots).
        if !generated {
            let holders = mod_facts::removal_holders(std::path::Path::new(instance), name);
            if !holders.is_empty() {
                dialog.body.push(REMOVE_PROFILES.to_owned());
                dialog.body.extend(
                    holders
                        .iter()
                        .map(|h| raul_ui_model::pages::mods::removal_line(&h.profile, h.versions)),
                );
            }
        }
        cx.dialogs.open(
            dialog
                .with_command(remove_command(instance, name).shown())
                .danger(),
        );
    }

    /// The Mods as the groups model sees them. `changeable` keeps only the ones a switch can turn on or off; a
    /// search or a filter leaves out separators.
    fn model_rows(&self, changeable: bool) -> Vec<ModRow> {
        self.state
            .mods
            .iter()
            .filter(|m| (!changeable || m.changeable()) && !m.boundary())
            .filter(|m| m.name != TTW_MOD && m.generated.is_none())
            .map(|m| ModRow {
                name: m.name.clone(),
                enabled: m.enabled,
            })
            .collect()
    }

    /// Whether a search or a filter other than All is set.
    fn filtering(&self) -> bool {
        !self.state.query.trim().is_empty() || self.filter != GroupFilter::All
    }

    /// The Mods that need a look: a folder that is missing, or a generated LOD that is out of date.
    fn attention(&self) -> HashSet<String> {
        self.state
            .mods
            .iter()
            .filter(|m| {
                !m.separator
                    && (!m.installed
                        || m.generated.as_ref().is_some_and(|g| g.stale.is_some())
                        || self.needs.contains_key(&m.name))
            })
            .map(|m| m.name.clone())
            .collect()
    }

    /// The sections the page draws for the search and the filter.
    fn sections(&self) -> Vec<Section> {
        let needs = self.attention();
        self.groups().sections(
            &self.model_rows(false),
            self.filter,
            self.state.query.trim(),
            |r| needs.contains(&r.name),
            |name| self.is_open(name),
        )
    }

    /// The groups of the list as the Instance has it: its separators, nothing the page holds.
    fn groups(&self) -> Groups {
        Groups::from_entries(&self.state.mods)
    }

    /// Keeps the folds per profile: a profile that is shown now takes the folds saved for it, and the folds of the
    /// profile that stays are saved.
    fn keep_folds(&mut self, ctx: &egui::Context, profile: &str) {
        let scope = format!("installed\u{1f}{profile}");
        if self.folds_scope == scope {
            for (group, open) in &self.folds {
                if super::settings::group_fold(ctx, &scope, group) != Some(*open) {
                    super::settings::set_group_fold(ctx, &scope, group, *open);
                }
            }
        } else {
            self.folds = super::settings::group_folds(ctx, &scope);
            self.folds_scope = scope;
        }
    }

    /// Whether a group is unfolded: all are until folded.
    fn is_open(&self, name: &str) -> bool {
        self.folds.get(name).copied().unwrap_or(true)
    }

    /// The group switch: every Mod of the group goes on, or all go off when they all were on. The changes run one
    /// after another through the page's own enable and disable commands.
    fn toggle_group(&mut self, group: &str) {
        let rows = self.model_rows(true);
        let changes = self.groups().toggle_group(&rows, group);
        self.queue.extend(changes);
    }

    /// Starts the next change of a group switch, when nothing else runs. A problem drops the rest.
    fn run_queue(&mut self, cx: &mut PageCx<'_>) {
        if self.state.problem.is_some() {
            self.queue.clear();
        }
        if self.state.phase != Phase::Listed {
            return;
        }
        while let Some((name, on)) = self.queue.pop_front() {
            if self
                .state
                .mods
                .iter()
                .any(|m| m.name == name && m.enabled != on)
            {
                self.change(cx, if on { Job::Enable } else { Job::Disable }, name, 0);
                break;
            }
        }
    }

    /// Drops a Mod on a group's card: it goes last in that group, or out of every group for Ungrouped. The place is
    /// next to the group's separator, never a number, so it cannot land in the group beside it.
    fn drop_mod(&mut self, cx: &mut PageCx<'_>, name: &str, group: &str) {
        let to = match self.groups().drop_on(group) {
            Landing::EndOf(label) => {
                let Some(separator) = self
                    .groups()
                    .list()
                    .iter()
                    .find(|g| g.name == label)
                    .map(|g| g.separator.clone())
                else {
                    return;
                };
                Anchor::Before(separator)
            }
            Landing::Bottom => Anchor::Bottom,
        };
        self.place_next_to(cx, name, &to);
    }

    /// Opens the name field for a new group (`None`) or for renaming `target`.
    fn start_edit(&mut self, target: Option<String>) {
        self.edit = Some(NameEdit {
            text: target.clone().unwrap_or_default(),
            target,
            error: None,
            fresh: true,
        });
    }

    /// Applies the name field: the group is created or renamed, or the field says what is wrong.
    fn finish_edit(&mut self, cx: &mut PageCx<'_>) {
        let groups = self.groups();
        let Some(edit) = &mut self.edit else { return };
        match groups.check_label(&edit.text, edit.target.as_deref()) {
            Err(e) => edit.error = e.text(Named::Group),
            Ok(label) => {
                let target = edit.target.clone();
                self.edit = None;
                if target.as_deref() == Some(label.as_str()) {
                    return;
                }
                let op = match target {
                    None => SeparatorOp::Add {
                        label,
                        after: match groups.new_group_spot() {
                            NewSpot::Top => None,
                            NewSpot::After(separator) => Some(separator),
                        },
                    },
                    Some(from) => SeparatorOp::Rename { from, to: label },
                };
                self.group_op(cx, &op);
            }
        }
    }

    /// The search field, the filter with its counts (F-MODS-02), and what they hide (UI-RULES T7).
    /// Whether the exact setup in the list passed a stability test, by the record the shell shares.
    fn known_stable(&self) -> bool {
        self.stability
            .is_known_stable(&raul_core::stability::signature(&self.setup()))
    }

    /// The toolbar row: the search field and the filter (`blocks::search_bar`).
    fn search(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let all = self.state.mod_count();
        let on = self.state.enabled_count();
        let attention = self
            .state
            .mods
            .iter()
            .filter(|m| m.generated.is_none() && self.attention().contains(&m.name))
            .count();
        let filters = [
            (GroupFilter::All, format!("{FILTER_ALL} {all}")),
            (GroupFilter::On, format!("{FILTER_ENABLED} {on}")),
            (GroupFilter::Off, format!("{FILTER_DISABLED} {}", all - on)),
            (
                GroupFilter::Attention,
                format!("{FILTER_ATTENTION} {attention}"),
            ),
        ];
        let labels: Vec<String> = filters.iter().map(|(_, l)| l.clone()).collect();
        let at = filters
            .iter()
            .position(|(f, _)| *f == self.filter)
            .unwrap_or(0);
        let picked = crate::blocks::search_bar(
            ui,
            t,
            &mut self.state.query,
            SEARCH_HINT,
            SEARCH_WIDTH,
            |ui| segmented(ui, &labels, at),
        );
        if let Some(i) = picked {
            self.filter = filters[i].0;
        }
    }

    /// The name field of a new group (above the cards) or of the group being renamed (inside its card).
    fn name_field(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let Some(edit) = &mut self.edit else { return };
        let renaming = edit.target.is_some();
        let (mut confirm, mut cancel) = (false, false);
        ui.horizontal_wrapped(|ui| {
            let field = crate::widgets::TextField::new(&mut edit.text, GROUP_NAME_HINT)
                .char_limit(NAME_MAX)
                .width(220.0)
                .show(ui);
            if edit.fresh {
                field.request_focus();
                edit.fresh = false;
            }
            if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                confirm = true;
            }
            if field.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cancel = true;
            }
            let ok = if renaming {
                grouping::RENAME_OK
            } else {
                grouping::NEW_GROUP_OK
            };
            let can = !edit.text.trim().is_empty();
            ui.add_enabled_ui(can, |ui| {
                confirm |= small_button(ui, ButtonKind::Primary, ok).clicked();
            });
            cancel |= small_button(ui, ButtonKind::Ghost, GROUP_CANCEL).clicked();
        });
        if let Some(error) = edit.error {
            crate::widgets::copyable(ui, RichText::new(error).color(t.err.color()));
        }
        self.edit_done = confirm;
        if cancel {
            self.edit = None;
        }
    }

    /// The list as one card per group (F-MODS-06): a header with the group's name, its count, its switch, its menu
    /// and its chevron, then a row per Mod. A row shows its grip, place, the box that turns the Mod on or off at once
    /// (reversible, so it does not ask), its name and a tag; a click on the row folds its details open below it.
    /// Dragging a row's grip onto another card moves the Mod into that group (F-MODS-09).
    fn list(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, instance: &str) {
        if self.edit.as_ref().is_some_and(|e| e.target.is_none()) {
            stable(ui, "mods-new-group", |ui| {
                widgets::card(ui, |ui| self.name_field(ui, t));
            });
        }
        let sections = self.sections();
        let query = self.state.query.trim().to_lowercase();
        // The engine, the generated LOD and Tale of Two Wastelands look like groups and come first, as in the demo.
        // The engine follows the search only; the generated LOD hides while a search or filter is set; Tale of Two
        // Wastelands stays listed (its rows are not filtered).
        // A block with nothing to show is not given a scope: an empty one still adds the item spacing.
        let builtin_here = self
            .builtin
            .iter()
            .any(|b| query.is_empty() || b.name.to_lowercase().contains(&query));
        let shown_builtin =
            builtin_here && stable(ui, "mods-builtin", |ui| self.builtin_card(ui, t, &query)).inner;
        if query.is_empty()
            && self.filter == GroupFilter::All
            && self.state.mods.iter().any(|m| m.generated.is_some())
        {
            stable(ui, "mods-generated-card", |ui| {
                self.generated_card(ui, cx, t, instance)
            });
        }
        stable(ui, "mods-ttw", |ui| self.ttw_card(ui, cx, t));
        if sections.is_empty() && !shown_builtin {
            widgets::card(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(grouping::no_match_text(self.state.query.trim()))
                            .color(t.muted.color()),
                    );
                    if small_button(ui, ButtonKind::Ghost, grouping::CLEAR_FILTERS).clicked() {
                        self.state.clear_filter();
                        self.filter = GroupFilter::All;
                    }
                });
            });
            return;
        }
        if sections.is_empty() {
            return;
        }
        for s in &sections {
            // The frame is nearly clear: a drop zone with no styling of its own would paint over the card.
            let frame = egui::Frame::new()
                .fill(egui::Color32::from_black_alpha(1))
                .corner_radius(widgets::sizes::CARD_RADIUS);
            // The card keeps its identity by the group, not by its place among the blocks above it.
            let (_, dropped) = stable(ui, ("mods-group", &s.title), |ui| {
                ui.dnd_drop_zone::<Drag, _>(frame, |ui| {
                    widgets::card(ui, |ui| self.group_card(ui, cx, t, instance, s));
                })
            })
            .inner;
            // A drop on a row has been taken by the row; a drop elsewhere on the card is this one's.
            match dropped.map(|d| (*d).clone()).or_else(|| self.landed.take()) {
                // Dropped on the card, not on a row: the Mod goes last in the group.
                Some(Drag::Mod(name)) => self.drop_mod(cx, &name, &s.title),
                Some(Drag::Group(name)) => self.drop_group(cx, &name, &s.title),
                None => {}
            }
        }
        if let Some(Drag::Group(name)) = egui::DragAndDrop::payload::<Drag>(ui.ctx()).as_deref() {
            drag_label(ui, name, t);
        }
    }

    /// Drops the group `name` onto the card of `onto`: it takes that card's place, and the ones between shift. A drop
    /// on itself, or on the bucket of Mods without a group (which is always last), changes nothing there.
    fn drop_group(&mut self, cx: &mut PageCx<'_>, name: &str, onto: &str) {
        if let Some(to) = self.groups().spot_onto(name, onto) {
            self.group_op(
                cx,
                &SeparatorOp::Move {
                    label: name.to_owned(),
                    to,
                },
            );
        }
    }

    /// The header of a group that is not one of the player's (the engine, the generated LOD, Tale of Two Wastelands):
    /// its title and the chevron, with `controls` at the right end left of the chevron, as a group's count and switch
    /// sit. It has no grip and no menu. Returns whether it is open.
    fn system_head(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        title: &str,
        controls: impl FnOnce(&mut egui::Ui),
    ) -> bool {
        let open = self.is_open(key);
        let head = widgets::section_header_open(ui, title, Some(open));
        let rect = head.rect;
        let mut ctl = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 24.0, rect.top()),
                    egui::pos2(rect.right() - 48.0, rect.bottom()),
                ))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        controls(&mut ctl);
        if head.clicked() && !self.filtering() {
            self.folds.insert(key.to_owned(), !open);
        }
        open
    }

    /// The "Built into the engine" group: the script extenders the engine carries, from its own capabilities file,
    /// numbered, with a lock (they cannot be turned off). Returns whether it was drawn: not with no extenders, nor when
    /// the search matches none of them.
    fn builtin_card(&mut self, ui: &mut egui::Ui, t: &Tokens, query: &str) -> bool {
        let rows: Vec<Builtin> = self
            .builtin
            .iter()
            .filter(|b| query.is_empty() || b.name.to_lowercase().contains(query))
            .cloned()
            .collect();
        if rows.is_empty() {
            return false;
        }
        let open = self.builtin_open || !query.is_empty();
        widgets::card(ui, |ui| {
            let head = widgets::section_header_open(ui, BUILTIN_TITLE, Some(open));
            let rect = head.rect;
            let mut ctl = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(egui::Rect::from_min_max(
                        egui::pos2(rect.left() + 24.0, rect.top()),
                        egui::pos2(rect.right() - 48.0, rect.bottom()),
                    ))
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            widgets::tag_icon(&mut ctl, Tone::Ok, Some(Icon::Lock), TAG_ALWAYS)
                .on_hover_text(BUILTIN_INFO);
            let count = rows.len().to_string();
            let font = name_font(&ctl);
            row_text(&mut ctl, &count, t.muted.color(), font);
            if head.clicked() && query.is_empty() {
                self.builtin_open = !self.builtin_open;
            }
            if !open {
                return;
            }
            ui.spacing_mut().item_spacing.y = widgets::sizes::ROWS_GAP;
            for (i, b) in rows.iter().enumerate() {
                let (text, tone) = if b.complete() {
                    (BUILT_IN, Tone::Ok)
                } else {
                    (IN_PROGRESS, Tone::Info)
                };
                let sub = if b.complete() {
                    COMMANDS_DONE.replace("{m}", &b.total.to_string())
                } else {
                    COMMANDS_PART
                        .replace("{n}", &b.implemented.to_string())
                        .replace("{m}", &b.total.to_string())
                };
                widgets::fold_row(
                    ui,
                    &b.name,
                    false,
                    |ui| {
                        system_lead(ui, t, Some(i + 1), Icon::Lock, t.muted.color());
                        row_text(ui, &b.name, t.text.color(), name_font(ui));
                        row_text(
                            ui,
                            &sub,
                            t.muted.color(),
                            egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            tag(ui, tone, text);
                        });
                    },
                    |_| {},
                );
            }
        });
        true
    }

    /// Tale of Two Wastelands as a group, as the demo draws it: its switch and count in the header, its own row (the
    /// box turns the Mod on or off, its details fold below), the five Fallout 3 DLC it lists and the two that are always
    /// enabled with it. Not installed, it is a group of one row with Install TTW… .
    fn ttw_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some(m) = self.state.mods.iter().find(|m| m.name == TTW_MOD).cloned() else {
            self.ttw_missing(ui, cx, t);
            return;
        };
        let busy = self.state.busy();
        let open_row = self.state.selected.as_deref() == Some(TTW_MOD);
        let facts = self.facts.get(TTW_MOD).cloned();
        let count = (1 + TTW_DLC.len() + TTW_LOCKED.len()).to_string();
        let mut toggled = None;
        let mut clicked = false;
        widgets::card(ui, |ui| {
            let (open, head) = self.ttw_head(ui, t, &m, busy, &count);
            toggled = head;
            if !open {
                return;
            }
            let (row_clicked, row) = ttw_row(ui, t, &m, busy, open_row, facts.as_ref());
            clicked = row_clicked;
            toggled = row.or(toggled);
            ttw_dlcs(ui, t, &m);
        });
        if clicked {
            if open_row {
                self.state.selected = None;
            } else {
                self.state.select(TTW_MOD);
            }
        }
        if let Some(on) = toggled {
            let job = if on { Job::Enable } else { Job::Disable };
            self.change(cx, job, TTW_MOD.to_owned(), 0);
        }
    }

    /// The card while TTW is not installed: its one row, and the button that starts the install flow.
    fn ttw_missing(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let mut add = false;
        widgets::card(ui, |ui| {
            let open = self.system_head(ui, TTW_FOLD, TTW_NAME, |ui| {
                row_text(ui, "1", t.muted.color(), name_font(ui));
            });
            if !open {
                return;
            }
            widgets::fold_row(
                ui,
                TTW_NAME,
                false,
                |ui| {
                    system_lead(ui, t, Some(1), Icon::Ttw, t.text.color());
                    ui.vertical(|ui| {
                        row_text(ui, TTW_NAME, t.text.color(), name_font(ui));
                        row_text(
                            ui,
                            TTW_SUB,
                            t.muted.color(),
                            egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        add = widgets::small_button_icon(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Plus),
                            TTW_INSTALL,
                        )
                        .clicked();
                        tag(ui, Tone::Neutral, TTW_NOT_INSTALLED);
                    });
                },
                |_| {},
            );
        });
        if add {
            cx.shell.go_to = Some(View::Flow(Flow::Ttw));
        }
    }

    /// The installed TTW's system head (its fold and switch) and its count. Returns whether the card is open, and
    /// a switch change.
    fn ttw_head(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        m: &ModEntry,
        busy: bool,
        count: &str,
    ) -> (bool, Option<bool>) {
        let mut toggled = None;
        let open = self.system_head(ui, TTW_FOLD, TTW_NAME, |ui| {
            let mut on = m.enabled;
            let label = if m.enabled {
                TTW_SWITCH_ON
            } else {
                TTW_SWITCH_OFF
            };
            let r = ui
                .add_enabled_ui(!busy && m.installed, |ui| {
                    widgets::switch(ui, &mut on, label)
                })
                .inner;
            if r.changed() {
                toggled = Some(on);
            }
            row_text(ui, count, t.muted.color(), name_font(ui));
        });
        (open, toggled)
    }

    /// The right end of a group's header: its count, its switch and its menu.
    fn group_controls(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        s: &Section,
        rect: egui::Rect,
    ) {
        let busy = self.state.busy();
        let mut ctl = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 24.0, rect.top()),
                    egui::pos2(rect.right() - 48.0, rect.bottom()),
                ))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        if !s.ungrouped {
            let menu = widgets::icon_button_drawn(&mut ctl, Icon::More, GROUP_MENU)
                .on_hover_text(GROUP_MENU);
            self.group_menu(cx, &menu, &s.title);
        }
        if let Some(tri) = s.toggle {
            let mut on = tri == Tri::On;
            let label = GROUP_SWITCH.replace("{name}", &s.title);
            let r = ctl
                .add_enabled_ui(!busy, |ui| {
                    widgets::switch_mixed(ui, &mut on, tri == Tri::Mixed, &label)
                })
                .inner;
            if r.changed() {
                self.toggle_group(&s.title);
            }
        }
        ctl.label(RichText::new(&s.count).color(t.muted.color()));
    }

    /// The inside of one group's card.
    #[allow(clippy::too_many_lines)]
    fn group_card(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
        s: &Section,
    ) {
        let busy = self.state.busy();
        let head = widgets::section_header_open(ui, &s.title, Some(s.open));
        let rect = head.rect;
        if !s.ungrouped {
            self.group_head_moves(ui, cx, &head, &s.title);
        }
        if self.focus_due(ui, &s.title) {
            head.request_focus();
        }
        self.group_controls(ui, cx, t, s, rect);
        if head.clicked() && !self.filtering() {
            self.folds.insert(s.title.clone(), !s.open);
        }
        if !s.open {
            return;
        }
        if self
            .edit
            .as_ref()
            .is_some_and(|e| e.target.as_deref() == Some(s.title.as_str()))
        {
            self.name_field(ui, t);
        }
        if let Some(text) = s.empty_text {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(widgets::sizes::ROW_PADDING_X);
                ui.add(egui::Label::new(RichText::new(text).color(t.muted.color())).wrap());
            });
            return;
        }
        ui.spacing_mut().item_spacing.y = widgets::sizes::ROWS_GAP;
        let mut toggled = None;
        let mut clicked = None;
        let mut moved: Option<(String, usize)> = None;
        let selected = self.state.selected.clone();
        let focusing = self.focus_next.as_ref().map(|(n, _)| n.clone());
        let names: Vec<String> = {
            let known: HashSet<&str> = self.state.mods.iter().map(|m| m.name.as_str()).collect();
            s.rows
                .iter()
                .filter(|r| known.contains(r.name.as_str()))
                .map(|r| r.name.clone())
                .collect()
        };
        crate::ui::rows::windowed_with(
            ui,
            ("mods-rows", &s.title),
            &names,
            String::clone,
            |name| {
                selected.as_deref() == Some(name.as_str())
                    || focusing.as_deref() == Some(name.as_str())
            },
            |ui, _, name| {
                let Some(m) = self.state.mods.iter().find(|m| &m.name == name).cloned() else {
                    return;
                };
                let open = self.state.selected.as_deref() == Some(m.name.as_str());
                let facts = self.facts.get(&m.name).cloned();
                let needs = self.needs.get(&m.name).cloned();
                let shown = Shown {
                    facts: facts.as_ref(),
                    needs: needs.as_ref(),
                };
                // The row keeps its identity by the Mod, so a banner or a row that appears above it between a press
                // and a release does not lose the click, the drag or the focus.
                let response = stable(ui, ("mods-row", &m.name), |ui| {
                    widgets::fold_row(
                        ui,
                        &m.name,
                        open,
                        |ui| mod_header(ui, t, &m, &shown, open, busy, &mut toggled),
                        |ui| self.detail(ui, cx, t, instance, &m),
                    )
                })
                .inner;
                if response.clicked() {
                    clicked = Some(m.name.clone());
                }
                if self.focus_due(ui, &m.name) {
                    response.request_focus();
                }
                if let Some(drop) = self.row_drop(&response, &m) {
                    moved = Some(drop);
                }
                if let Some(to) = self.row_key_move(ui, &response, &m) {
                    moved = Some((m.name.clone(), to));
                }
            },
            |_, _, _| {},
        );
        if let Some(name) = clicked {
            if self.state.selected.as_deref() == Some(name.as_str()) {
                self.state.selected = None;
            } else {
                self.state.select(&name);
            }
        }
        if let Some((name, on)) = toggled {
            let job = if on { Job::Enable } else { Job::Disable };
            self.change(cx, job, name, 0);
        }
        if let Some((name, to)) = moved {
            self.place_at(cx, &name, to);
        }
    }

    /// Opens the Mod `open_after` names once the list has it, in an unfolded group.
    fn reveal(&mut self) {
        let Some(name) = self.open_after.clone() else {
            return;
        };
        if !self.state.mods.iter().any(|m| m.name == name) {
            return;
        }
        self.open_after = None;
        if let Some(group) = self.groups().group_of(&name).map(str::to_owned) {
            self.folds.insert(group, true);
        }
        self.state.selected = Some(name);
    }

    /// A Mod was installed: the list is read again, the Mod is opened, the group the person chose takes it, and a
    /// toast says so with Undo.
    fn installed(&mut self, cx: &mut PageCx<'_>, installed: &Installed) {
        let name = installed.name.clone();
        self.state.undoable(UNDO_INSTALLED.replace("{name}", &name));
        self.state.select(&name);
        self.installed = Some(name.clone());
        cx.shell.toasts.push(
            INSTALLED_TOAST.replace("{name}", &name),
            Some(UndoTarget {
                change_id: format!("{INSTALL_CHANGE}{name}"),
                label: UNDO_INSTALLED.replace("{name}", &name),
            }),
            cx.shell.now,
        );
        self.read(cx);
    }

    /// The Undo of an install toast: it takes the install back when that is still the last change of the Instance, and
    /// says so when it is not.
    fn take_toast_undo(&mut self, cx: &mut PageCx<'_>) {
        if self.state.busy() {
            return;
        }
        self.take_change_undo(cx);
        if let Some(at) = cx
            .shell
            .undone
            .iter()
            .position(|u| u.change_id.starts_with(REMOVE_TOAST))
        {
            cx.shell.undone.remove(at);
            if self.state.undo.is_some() {
                self.run(cx, Job::Undo);
            }
        }
        let Some(at) = cx
            .shell
            .undone
            .iter()
            .position(|u| u.change_id.starts_with(INSTALL_CHANGE))
        else {
            return;
        };
        let target = cx.shell.undone.remove(at);
        let name = target.change_id[INSTALL_CHANGE.len()..].to_owned();
        let (Some(instance), Some(profile)) =
            (self.state.instance.clone(), self.state.profile.clone())
        else {
            return;
        };
        if mod_facts::last_change_installed(std::path::Path::new(&instance), &profile, &name) {
            self.installed = Some(name);
            self.run(cx, Job::Undo);
        } else {
            self.state.problem = Some(Problem {
                id: UNDO_OTHER.id,
                cause: NOT_LAST.replace("{name}", &name),
                command: None,
            });
        }
    }

    /// The Undo of the toast of a change of the list: one rollback, and only while that change is still the last one.
    fn take_change_undo(&mut self, cx: &mut PageCx<'_>) {
        let Some(at) = cx
            .shell
            .undone
            .iter()
            .position(|u| u.change_id.starts_with(CHANGE_TOAST))
        else {
            return;
        };
        let target = cx.shell.undone.remove(at);
        let id = &target.change_id[CHANGE_TOAST.len()..];
        let (Some(instance), Some(profile)) =
            (self.state.instance.clone(), self.state.profile.clone())
        else {
            return;
        };
        if mod_facts::last_change_id(std::path::Path::new(&instance), &profile).as_deref()
            == Some(id)
        {
            self.run(cx, Job::Undo);
        } else {
            self.state.problem = Some(Problem {
                id: UNDO_OTHER.id,
                cause: NOT_LAST.replace("{name}", &target.label),
                command: None,
            });
        }
    }

    /// The installed Mods this profile does not list, all off. A Mod without plugins can be added, on, in one change
    /// that Undo takes back. A Mod with plugins cannot: `mods adopt --enabled` turns none of its plugins on, so it
    /// would look on and not work in the game.
    fn unlisted_card(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        if self.unlisted.is_empty() {
            return;
        }
        let profile = self.state.profile.clone().unwrap_or_default();
        let busy = self.state.busy() || !matches!(self.stage, Stage::Idle);
        let mut adopt = None;
        stable(ui, "mods-unlisted", |ui| {
            widgets::card(ui, |ui| {
                ui.label(RichText::new(UNLISTED_TITLE.replace("{profile}", &profile)).strong());
                ui.add(
                    egui::Label::new(RichText::new(UNLISTED_INFO).color(t.muted.color())).wrap(),
                );
                for m in &self.unlisted {
                    stable(ui, ("unlisted", &m.name), |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let mut on = false;
                            let label = UNLISTED_ADD.replace("{name}", &m.name);
                            let r = ui
                                .add_enabled_ui(!busy && m.plugins.is_empty(), |ui| {
                                    widgets::checkbox(ui, &mut on, &label)
                                })
                                .inner;
                            if r.changed() && on {
                                adopt = Some(m.name.clone());
                            }
                            crate::widgets::copyable(
                                ui,
                                RichText::new(&m.name).color(t.muted.color()),
                            );
                            if !m.plugins.is_empty() {
                                tag(ui, Tone::Warn, UNLISTED_PLUGINS)
                                    .on_hover_text(UNLISTED_PLUGINS_HOVER);
                            }
                            if !m.listed_in.is_empty() {
                                ui.label(
                                    RichText::new(
                                        UNLISTED_ELSEWHERE
                                            .replace("{profiles}", &m.listed_in.join(", ")),
                                    )
                                    .color(t.muted.color()),
                                );
                            }
                        });
                    });
                }
            });
        });
        if let Some(name) = adopt {
            self.adopt(cx, &name);
        }
    }

    /// The empty profile: what it has, what the engine carries, and the way to its first Mod.
    fn empty(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, _instance: &str) {
        let profile = self.state.profile.clone().unwrap_or_default();
        // One line of text in a card of its own, above the groups: the page's one Install action is the header's.
        widgets::card(ui, |ui| {
            widgets::card_text(
                ui,
                RichText::new(EMPTY_TITLE.replace("{profile}", &profile)).color(t.muted.color()),
            );
        });
        self.unlisted_card(ui, cx, t);
        self.builtin_card(ui, t, "");
        self.ttw_card(ui, cx, t);
    }

    /// What is dropped on the row of `m` in the group `group`: a Mod takes the row's place in the list and joins the
    /// group (returned as the Mod and its new place); a group is left for the card to take.
    fn row_drop(&mut self, response: &egui::Response, m: &ModEntry) -> Option<(String, usize)> {
        match response.dnd_release_payload::<Drag>().as_deref() {
            Some(Drag::Mod(dragged)) if *dragged != m.name && m.changeable() => {
                Some((dragged.clone(), m.position))
            }
            Some(Drag::Group(dragged)) => {
                self.landed = Some(Drag::Group(dragged.clone()));
                None
            }
            _ => None,
        }
    }

    /// Alt with the up or down arrow on a focused row: the place the Mod moves to, and the focus follows it.
    fn row_key_move(
        &mut self,
        ui: &mut egui::Ui,
        response: &egui::Response,
        m: &ModEntry,
    ) -> Option<usize> {
        if !response.has_focus() || !m.changeable() {
            return None;
        }
        let (up, down) = ui.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown),
            )
        });
        let to = self.state.step(&m.name, up).filter(|_| up || down)?;
        Some(to)
    }

    /// Whether the focus is to go to `name` now: a move asked for it in an earlier pass, the header having moved to
    /// another place since, and this is the one drawn there.
    fn focus_due(&mut self, ui: &egui::Ui, name: &str) -> bool {
        let due = self
            .focus_next
            .as_ref()
            .is_some_and(|(n, pass)| n == name && *pass < ui.ctx().cumulative_pass_nr());
        if due {
            self.focus_next = None;
        }
        due
    }

    /// What the header of a group does besides folding: dragging it starts a move of the group, and Alt with the up or
    /// down arrow moves it one place while it has the focus.
    fn group_head_moves(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        head: &egui::Response,
        name: &str,
    ) {
        let (pressed, down, from, to) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.press_origin(),
                i.pointer.latest_pos(),
            )
        });
        if pressed && head.contains_pointer() {
            self.pressed_on = Some(name.to_owned());
        }
        if !down && self.pressed_on.as_deref() == Some(name) {
            self.pressed_on = None;
            self.dragging = None;
        }
        // Escape in the middle of a drag: egui drops the payload, and the drag does not start again until the
        // button goes down anew.
        if down
            && self.dragging.as_deref() == Some(name)
            && !egui::DragAndDrop::has_any_payload(ui.ctx())
        {
            self.pressed_on = None;
            self.dragging = None;
        }
        if self.pressed_on.as_deref() == Some(name)
            && matches!((from, to), (Some(a), Some(b)) if a.distance(b) > DRAG_START)
            && !egui::DragAndDrop::has_any_payload(ui.ctx())
        {
            self.dragging = Some(name.to_owned());
            egui::DragAndDrop::set_payload(ui.ctx(), Drag::Group(name.to_owned()));
        }
        if head.has_focus() {
            let (up, down) = ui.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp),
                    i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown),
                )
            });
            if (up || down)
                && let Some(to) = self.groups().spot_step(name, if up { -1 } else { 1 })
            {
                self.group_op(
                    cx,
                    &SeparatorOp::Move {
                        label: name.to_owned(),
                        to,
                    },
                );
            }
        }
    }

    /// The group's "⋯" menu: Rename, Move up, Move down and Delete.
    fn group_menu(&mut self, cx: &mut PageCx<'_>, button: &egui::Response, group: &str) {
        let groups = self.groups();
        let at = groups.list().iter().position(|g| g.name == group);
        let last = groups.list().len().saturating_sub(1);
        let busy = self.state.busy() || !matches!(self.stage, Stage::Idle);
        egui::Popup::menu(button).show(|ui| {
            if crate::widgets::button(ui, crate::widgets::ButtonKind::Ghost, grouping::MENU_RENAME)
                .clicked()
            {
                self.start_edit(Some(group.to_owned()));
            }
            if ui
                .add_enabled(
                    !busy && at.is_some_and(|i| i > 0),
                    egui::Button::new(grouping::MENU_MOVE_UP),
                )
                .clicked()
                && let Some(to) = groups.spot_step(group, -1)
            {
                self.group_op(
                    cx,
                    &SeparatorOp::Move {
                        label: group.to_owned(),
                        to,
                    },
                );
            }
            if ui
                .add_enabled(
                    !busy && at.is_some_and(|i| i < last),
                    egui::Button::new(grouping::MENU_MOVE_DOWN),
                )
                .clicked()
                && let Some(to) = groups.spot_step(group, 1)
            {
                self.group_op(
                    cx,
                    &SeparatorOp::Move {
                        label: group.to_owned(),
                        to,
                    },
                );
            }
            let note = groups.delete_note(group).unwrap_or_default();
            if ui
                .add_enabled(!busy, egui::Button::new(grouping::MENU_DELETE))
                .on_hover_text(&note)
                .clicked()
            {
                self.asked_group = Some(group.to_owned());
                cx.dialogs.open(
                    Dialog::confirm(
                        GROUP_DIALOG,
                        grouping::delete_title(group),
                        note,
                        grouping::DELETE_OK,
                    )
                    .danger(),
                );
            }
        });
    }

    /// What the Mod's folder says: its note, its plugins, its size and when it was installed. A fact the Instance does
    /// not hold is not shown.
    fn facts_grid(&self, ui: &mut egui::Ui, t: &Tokens, m: &ModEntry) {
        let Some(f) = self.facts.get(&m.name) else {
            return;
        };
        let rows: Vec<(&str, Vec<String>)> = [
            (DETAIL_NOTE, f.note.iter().cloned().collect::<Vec<String>>()),
            (DETAIL_PLUGINS, f.plugins.clone()),
            (
                DETAIL_SIZE,
                vec![raul_ui_model::pages::mods::size_text(f.size)],
            ),
            (
                DETAIL_INSTALLED,
                f.installed_ms
                    .map(raul_ui_model::pages::mods::date_text)
                    .into_iter()
                    .collect(),
            ),
        ]
        .into_iter()
        .filter(|(_, lines)| !lines.is_empty())
        .collect();
        if rows.is_empty() {
            return;
        }
        egui::Grid::new(("mod-facts", &m.name))
            .num_columns(2)
            .min_col_width(DETAIL_LABEL_WIDTH)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                for (label, lines) in rows {
                    ui.label(RichText::new(label).color(t.muted.color()));
                    ui.vertical(|ui| {
                        for line in lines {
                            if label == DETAIL_PLUGINS {
                                crate::widgets::copyable(ui, RichText::new(line).monospace());
                            } else {
                                ui.add(egui::Label::new(line).wrap().selectable(true));
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        ui.add_space(6.0);
    }

    /// The generated LOD Mods as their own group, as the demo draws it: the group's switch and count in its header,
    /// then a row per generated LOD Mod (the LOD icon where the place is). Not counted among the Mods.
    fn generated_card(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
    ) -> bool {
        let rows: Vec<ModEntry> = self
            .state
            .mods
            .iter()
            .filter(|m| m.generated.is_some())
            .cloned()
            .collect();
        if rows.is_empty() {
            return false;
        }
        let busy = self.state.busy();
        let (mut toggled, mut clicked, mut ask, mut regenerate) = (None, None, None, false);
        let count = rows.len().to_string();
        widgets::card(ui, |ui| {
            let open = self.system_head(ui, GENERATED_FOLD, GENERATED_GROUP, |ui| {
                // One generated LOD Mod per profile (ADR-0021): the switch turns that one on or off.
                let mut on = rows.iter().any(|m| m.enabled);
                let r = ui
                    .add_enabled_ui(!busy, |ui| widgets::switch(ui, &mut on, GENERATED_SWITCH))
                    .inner;
                if r.changed()
                    && let Some(m) = rows.first()
                {
                    toggled = Some((m.name.clone(), on));
                }
                row_text(ui, &count, t.muted.color(), name_font(ui));
            });
            if !open {
                return;
            }
            ui.spacing_mut().item_spacing.y = widgets::sizes::ROWS_GAP;
            for m in &rows {
                let Some(g) = m.generated.clone() else {
                    continue;
                };
                let open = self.state.selected.as_deref() == Some(m.name.as_str());
                let response = stable(ui, ("mods-generated", &m.name), |ui| {
                    widgets::fold_row(
                        ui,
                        &m.name,
                        open,
                        |ui| generated_header(ui, t, m, &g, open, busy, &mut toggled),
                        |ui| {
                            generated_facts(ui, t, m, &g);
                            let width = ui.available_width();
                            ui.allocate_ui_with_layout(
                                egui::vec2(width, widgets::sizes::SMALL_BUTTON_HEIGHT),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let go = widgets::small_button_icon(
                                        ui,
                                        ButtonKind::Ghost,
                                        Some(Icon::Refresh),
                                        REGENERATE,
                                    )
                                    .on_hover_text(REGENERATE_HOVER);
                                    regenerate |= go.clicked();
                                    let del = ui
                                        .add_enabled_ui(!busy, |ui| {
                                            widgets::small_button_icon(
                                                ui,
                                                ButtonKind::Quiet,
                                                Some(Icon::Trash),
                                                DELETE,
                                            )
                                        })
                                        .inner;
                                    if del.clicked() {
                                        ask = Some(m.name.clone());
                                    }
                                },
                            );
                        },
                    )
                })
                .inner;
                if response.clicked() {
                    clicked = Some(m.name.clone());
                }
            }
        });
        if let Some(name) = clicked {
            if self.state.selected.as_deref() == Some(name.as_str()) {
                self.state.selected = None;
            } else {
                self.state.select(&name);
            }
        }
        if let Some((name, on)) = toggled {
            let job = if on { Job::Enable } else { Job::Disable };
            self.change(cx, job, name, 0);
        }
        if let Some(name) = ask {
            self.ask_remove(cx, instance, &name, true);
        }
        if regenerate {
            cx.shell.go_to = Some(View::Page(PageId::Lod));
        }
        true
    }

    /// What can be done with the open Mod: its facts and its changes.
    fn detail(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
        m: &ModEntry,
    ) {
        self.facts_grid(ui, t, m);
        if !m.changeable() {
            return;
        }
        let busy = self.state.busy();
        let mut to_place = None;
        ui.horizontal_wrapped(|ui| {
            for (label, icon, up) in [(MOVE_UP, Icon::Up, true), (MOVE_DOWN, Icon::Down, false)] {
                let to = self.state.step(&m.name, up);
                let r = ui
                    .add_enabled_ui(!busy && to.is_some(), |ui| {
                        widgets::small_button_icon(ui, ButtonKind::Ghost, Some(icon), label)
                    })
                    .inner
                    .on_hover_text(MOVE_HOVER);
                if r.clicked()
                    && let Some(to) = to
                {
                    to_place = Some(to);
                }
            }
            // Remove (and Delete, for the generated LOD) sits with them, as `.btn.danger` does in the demo.
            if m.generated.is_none() {
                let r = ui
                    .add_enabled_ui(!busy, |ui| remove_button(ui, t, REMOVE))
                    .inner;
                if r.clicked() {
                    self.ask_remove(cx, instance, &m.name, false);
                }
            }
        });
        if let Some(to) = to_place {
            self.place_at(cx, &m.name, to);
        }
    }
}

/// The fold keys of the groups that are not the player's: the engine's is [`BUILTIN_TITLE`]'s own flag.
const GENERATED_FOLD: &str = "\u{1}generated";
const TTW_FOLD: &str = "\u{1}ttw";

/// The Fallout 3 DLC Tale of Two Wastelands lists, by name and plugin file.
const TTW_DLC: [(&str, &str); 5] = [
    ("Operation Anchorage", "Anchorage.esm"),
    ("The Pitt", "ThePitt.esm"),
    ("Broken Steel", "BrokenSteel.esm"),
    ("Point Lookout", "PointLookout.esm"),
    ("Mothership Zeta", "Zeta.esm"),
];

/// The two Mods Tale of Two Wastelands always brings with it.
const TTW_LOCKED: [(&str, &str); 2] = [
    ("Fallout 3", "Fallout3.esm"),
    ("TTW core files", "TaleOfTwoWastelands.esm"),
];

/// The width of a row's grip, which a row of a group that cannot be dragged leaves empty.
const GRIP_SPACE: f32 = 22.0;

/// Paints `text` where the row lays it out, with no accessibility node of its own: the row's response carries its
/// name, and a count or a sub line is decoration.
fn row_text(
    ui: &mut egui::Ui,
    text: &str,
    colour: egui::Color32,
    font: egui::FontId,
) -> egui::Rect {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, colour);
    let (rect, _) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
    ui.painter().galley(rect.min, galley, colour);
    rect
}

/// The base-size font of a row's name.
fn name_font(ui: &egui::Ui) -> egui::FontId {
    egui::FontId::proportional(theme::base(ui.ctx()))
}

/// The place of a row among the list, in the number's column.
fn place_label(ui: &mut egui::Ui, t: &Tokens, place: usize) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 20.0), egui::Sense::hover());
    let galley = ui.painter().layout_no_wrap(
        place.to_string(),
        egui::FontId::proportional(theme::base(ui.ctx())),
        t.muted.color(),
    );
    ui.painter().galley(
        egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
        galley,
        t.muted.color(),
    );
}

/// The lead of a row of a group that is not a box of its own: the grip's space, then the place and the icon in the
/// box's column (`place` given), or the icon alone where the place is (`place` none: a generated LOD row).
fn system_lead(
    ui: &mut egui::Ui,
    t: &Tokens,
    place: Option<usize>,
    icon: Icon,
    colour: egui::Color32,
) {
    ui.add_space(GRIP_SPACE);
    let width = if let Some(n) = place {
        place_label(ui, t, n);
        22.0
    } else {
        28.0
    };
    let (slot, _) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::hover());
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(slot.center(), egui::vec2(16.0, 16.0)),
        icon,
        colour,
    );
}

/// The TTW row under its system head: its place, switch, version and tags. Returns a click on the row and a switch
/// change.
fn ttw_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: &ModEntry,
    busy: bool,
    open_row: bool,
    facts: Option<&ModFacts>,
) -> (bool, Option<bool>) {
    let mut toggled = None;
    let response = widgets::fold_row(
        ui,
        TTW_NAME,
        open_row,
        |ui| {
            ui.add_space(GRIP_SPACE);
            place_label(ui, t, 1);
            let mut on = m.enabled;
            let r = ui
                .add_enabled_ui(!busy && m.installed, |ui| {
                    widgets::checkbox(ui, &mut on, TTW_SWITCH_ON)
                })
                .inner;
            if r.changed() {
                toggled = Some(on);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                chevron(ui, rect.center(), open_row, t);
                if let Some(v) = facts.and_then(|f| f.version.as_deref()) {
                    crate::widgets::copyable(
                        ui,
                        RichText::new(v).monospace().color(t.muted.color()),
                    );
                }
                if !m.installed {
                    tag(ui, Tone::Warn, TAG_MISSING);
                }
                tag(ui, Tone::Neutral, TTW_BUNDLE);
                painted_name(ui, TTW_NAME, if m.enabled { t.text } else { t.muted });
            });
        },
        |ui| ttw_facts(ui, t, facts),
    );
    (response.clicked(), toggled)
}

/// The Fallout 3 DLC are listed with the Mod: they go on and off with it, dimmed while it is off.
fn ttw_dlcs(ui: &mut egui::Ui, t: &Tokens, m: &ModEntry) {
    for (i, (name, file)) in TTW_DLC.iter().enumerate() {
        dlc_row(ui, t, i + 2, name, file, m.enabled, TAG_DLC, false);
    }
    for (i, (name, file)) in TTW_LOCKED.iter().enumerate() {
        let place = i + 2 + TTW_DLC.len();
        dlc_row(ui, t, place, name, file, m.enabled, TAG_LOCKED_TTW, true);
    }
}

/// A row of Tale of Two Wastelands that is not its own Mod: a Fallout 3 DLC (its box shows the Mod's state and cannot
/// be turned) or a Mod that is always on with it (a lock). Its plugin file is set at the right end, the tag before it.
#[allow(clippy::too_many_arguments)] // one row of the group: its place, names, state and kind
fn dlc_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    place: usize,
    name: &str,
    file: &str,
    on: bool,
    tag_text: &str,
    locked: bool,
) {
    let colour = if on { t.text } else { t.muted };
    widgets::fold_row(
        ui,
        name,
        false,
        |ui| {
            ui.add_space(GRIP_SPACE);
            place_label(ui, t, place);
            if locked {
                let (slot, _) =
                    ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::hover());
                icons::paint(
                    ui.painter(),
                    egui::Rect::from_center_size(slot.center(), egui::vec2(16.0, 16.0)),
                    Icon::Lock,
                    t.muted.color(),
                );
            } else {
                let mut shown = on;
                let state = if on { "enabled" } else { "disabled" };
                let label = format!("{name} {state}");
                ui.add_enabled_ui(false, |ui| widgets::checkbox(ui, &mut shown, &label));
            }
            row_text(ui, name, colour.color(), name_font(ui));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                crate::widgets::copyable(
                    ui,
                    RichText::new(file).monospace().color(t.muted.color()),
                );
                if locked {
                    widgets::tag_icon(ui, Tone::Neutral, Some(Icon::Lock), tag_text);
                } else {
                    tag(ui, Tone::Neutral, tag_text);
                }
            });
        },
        |_| {},
    );
}

/// The header of a generated LOD row: the LOD icon, the box, the name, its tags, the day it was made and the chevron.
fn generated_header(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: &ModEntry,
    g: &Generated,
    open: bool,
    busy: bool,
    toggled: &mut Option<(String, bool)>,
) {
    system_lead(ui, t, None, Icon::Lod, t.muted.color());
    let mut on = m.enabled;
    let r = ui
        .add_enabled_ui(!busy, |ui| {
            widgets::checkbox(ui, &mut on, &format!("{ENABLE_HOVER} {}", m.name))
        })
        .inner
        .on_hover_text(ENABLE_HOVER);
    if r.changed() {
        *toggled = Some((m.name.clone(), on));
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        chevron(ui, rect.center(), open, t);
        if let Some(at) = g.generated_at {
            ui.label(
                RichText::new(raul_ui_model::pages::mods::time_text(
                    at.saturating_mul(1000),
                ))
                .monospace()
                .color(t.muted.color()),
            );
        }
        if !m.enabled {
            tag(ui, Tone::Neutral, TAG_OFF);
        }
        match g.stale {
            Some(Staleness::Must) => {
                tag(ui, Tone::Warn, STALE_MUST);
            }
            Some(Staleness::May) => {
                tag(ui, Tone::Warn, STALE_MAY);
            }
            None => {}
        }
        tag(ui, Tone::Accent, TAG_GENERATED);
        painted_name(ui, &m.name, if m.enabled { t.text } else { t.muted });
    });
}

/// The facts of an open generated LOD row (`dl.kv`): what it is, when it was made, its status and whether it is off.
fn generated_facts(ui: &mut egui::Ui, t: &Tokens, m: &ModEntry, g: &Generated) {
    let mut rows: Vec<(&str, String)> = vec![(
        DETAIL_WHAT_IT_IS,
        (if g.legacy {
            GENERATED_LEGACY
        } else {
            GENERATED_NOTE
        })
        .to_owned(),
    )];
    if let Some(at) = g.generated_at {
        rows.push((
            DETAIL_MADE,
            raul_ui_model::pages::mods::date_text(at.saturating_mul(1000)),
        ));
    }
    if let Some(stale) = g.stale {
        let word = match stale {
            Staleness::Must => STALE_MUST,
            Staleness::May => STALE_MAY,
        };
        rows.push((DETAIL_STATUS, format!("{word}. {STALE_ADVICE}")));
    }
    if !m.enabled {
        rows.push((DETAIL_OFF, GENERATED_OFF.to_owned()));
    }
    egui::Grid::new(("generated-facts", &m.name))
        .num_columns(2)
        .min_col_width(DETAIL_LABEL_WIDTH)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            for (label, text) in rows {
                ui.label(RichText::new(label).color(t.muted.color()));
                ui.add(egui::Label::new(text).wrap().selectable(true));
                ui.end_row();
            }
        });
    ui.add_space(6.0);
}

/// A small button with the error colour on its label and the trash icon (`.btn.sm.danger`): a destructive choice
/// that is not the page's primary action.
fn remove_button(ui: &mut egui::Ui, t: &Tokens, label: &str) -> egui::Response {
    let font = egui::FontId::new(
        widgets::sizes::SMALL_BUTTON_TEXT,
        egui::FontFamily::Proportional,
    );
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, t.err.color());
    let icon = widgets::sizes::SMALL_BUTTON_ICON;
    let lead = icon + widgets::sizes::BUTTON_ICON_GAP;
    let size = egui::vec2(
        lead + galley.size().x + 2.0 * widgets::sizes::SMALL_BUTTON_PADDING_X,
        widgets::sizes::SMALL_BUTTON_HEIGHT,
    );
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let response = widgets::hand(response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), false, label)
    });
    let fill = if response.hovered() {
        t.hover.color()
    } else {
        t.raise2.color()
    };
    let p = ui.painter();
    p.rect_filled(rect, rect.height() / 2.0, fill);
    let left = rect.center().x - f32::midpoint(lead, galley.size().x);
    icons::paint(
        p,
        egui::Rect::from_center_size(
            egui::pos2(left + icon / 2.0, rect.center().y),
            egui::vec2(icon, icon),
        ),
        Icon::Trash,
        t.err.color(),
    );
    p.galley(
        egui::pos2(left + lead, rect.center().y - galley.size().y / 2.0),
        galley,
        t.err.color(),
    );
    response
}

/// What the open Tale of Two Wastelands row says: what it is, its plugins, size and install day from the Instance, and
/// what turning it off does.
fn ttw_facts(ui: &mut egui::Ui, t: &Tokens, facts: Option<&ModFacts>) {
    let label = |ui: &mut egui::Ui, text: &str| {
        ui.label(RichText::new(text).color(t.muted.color()));
    };
    egui::Grid::new("ttw-facts")
        .num_columns(2)
        .min_col_width(DETAIL_LABEL_WIDTH)
        .spacing([12.0, 6.0])
        .show(ui, |ui| {
            label(ui, DETAIL_WHAT);
            ui.label(TTW_WHAT);
            ui.end_row();
            if let Some(f) = facts {
                if !f.plugins.is_empty() {
                    label(ui, DETAIL_PLUGINS);
                    ui.label(DETAIL_PLUGIN_COUNT.replace("{n}", &f.plugins.len().to_string()));
                    ui.end_row();
                }
                label(ui, DETAIL_SIZE);
                crate::widgets::copyable(ui, raul_ui_model::pages::mods::size_text(f.size));
                ui.end_row();
                if let Some(ms) = f.installed_ms {
                    label(ui, DETAIL_INSTALLED);
                    crate::widgets::copyable(ui, raul_ui_model::pages::mods::date_text(ms));
                    ui.end_row();
                }
            }
            label(ui, DETAIL_OFF);
            ui.label(TTW_OFF_WORDS);
            ui.end_row();
        });
}

/// The header of a Mod's row: its place, the box, the name, the tag, and the chevron. `toggled` takes the box's
/// change.
fn mod_header(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: &ModEntry,
    shown: &Shown<'_>,
    open: bool,
    busy: bool,
    toggled: &mut Option<(String, bool)>,
) {
    ui.dnd_drag_source(drag_id(&m.name), Drag::Mod(m.name.clone()), |ui| {
        grip(ui, t, &m.name);
    })
    .response
    .on_hover_text(GROUP_DRAG);
    ui.add_sized(
        [28.0, 20.0],
        egui::Label::new(RichText::new(m.position.to_string()).color(t.muted.color()))
            .selectable(false),
    );
    if m.changeable() {
        let mut on = m.enabled;
        let r = ui
            .add_enabled_ui(!busy, |ui| {
                widgets::checkbox(ui, &mut on, &format!("{ENABLE_HOVER} {}", m.name))
            })
            .inner
            .on_hover_text(ENABLE_HOVER);
        if r.changed() {
            *toggled = Some((m.name.clone(), on));
        }
    } else {
        ui.add_space(widgets::sizes::CHECKBOX);
    }
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
        chevron(ui, rect.center(), open, t);
        if let Some(v) = shown.facts.and_then(|f| f.version.as_deref()) {
            crate::widgets::copyable(ui, RichText::new(v).monospace().color(t.muted.color()));
        }
        mod_tag(ui, m, shown);
        painted_name(
            ui,
            &m.name,
            if m.separator || !m.enabled {
                t.muted
            } else {
                t.text
            },
        );
    });
}

/// The search field's width (`.srch` in the Mods toolbar).
const SEARCH_WIDTH: f32 = 272.0;

/// `.mdet .kv` first column: the label column of an open row's facts.
const DETAIL_LABEL_WIDTH: f32 = 110.0;

/// How far, in points, the pointer moves with the button down on a group header before the group is being dragged.
const DRAG_START: f32 = 6.0;

/// What is dragged: a Mod by its grip, or a group by its header; the name of it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Drag {
    Mod(String),
    Group(String),
}

/// The name of what is dragged, following the pointer.
fn drag_label(ui: &egui::Ui, name: &str, t: &Tokens) {
    let Some(at) = ui.ctx().pointer_latest_pos() else {
        return;
    };
    egui::Area::new(egui::Id::unique("group-drag-label"))
        .order(egui::Order::Tooltip)
        .fixed_pos(at + egui::vec2(14.0, 10.0))
        .interactable(false)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(t.raise2.color())
                .corner_radius(widgets::sizes::ROW_RADIUS)
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    crate::widgets::copyable(ui, RichText::new(name).color(t.text.color()));
                });
        });
}

/// A row's name, painted in `colour` and cut at the width left, so the row's own node is the only one that names it.
fn painted_name(ui: &mut egui::Ui, name: &str, colour: theme::Rgb) {
    let mut job = egui::text::LayoutJob::simple_singleline(
        name.to_owned(),
        egui::FontId::proportional(theme::base(ui.ctx())),
        colour.color(),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(ui.available_width().max(1.0));
    let galley = ui.painter().layout_job(job);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().max(1.0), galley.size().y),
        egui::Sense::hover(),
    );
    ui.painter()
        .galley(egui::pos2(rect.left(), rect.top()), galley, colour.color());
    response.on_hover_text(name);
}

/// The id of the drag of the row of the Mod `name`.
fn drag_id(name: &str) -> egui::Id {
    egui::Id::unique(("mod-drag", name))
}

/// The grip a row is dragged by: the demo's `grip` icon at 16, in `ctl`; while dragged, the Mod's name goes with
/// the pointer.
fn grip(ui: &mut egui::Ui, t: &Tokens, name: &str) {
    if ui.ctx().is_being_dragged(drag_id(name)) {
        crate::widgets::copyable(ui, RichText::new(name).color(t.text.color()));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::hover());
    icons::paint(ui.painter(), rect, Icon::Grip, t.ctl.color());
}

/// The demo's `search` icon at 16, in `muted`, centred at `centre`.
pub(crate) fn magnifier(ui: &egui::Ui, centre: egui::Pos2, t: &Tokens) {
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(centre, egui::vec2(16.0, 16.0)),
        Icon::Search,
        t.muted.color(),
    );
}

/// A chevron at `centre`: the demo's `chev` at 16, pointing right when folded and turned a quarter (down) when
/// open, as the demo's `.fold.on` turns it.
pub(super) fn chevron(ui: &egui::Ui, centre: egui::Pos2, open: bool, t: &Tokens) {
    icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(centre, egui::vec2(16.0, 16.0)),
        Icon::Chev,
        t.muted.color(),
        if open {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        },
    );
}

/// What the page knows about a row beyond the list: its folder's facts and the master it lacks.
struct Shown<'a> {
    facts: Option<&'a ModFacts>,
    /// The plugin that lacks a master, and the master.
    needs: Option<&'a (String, String)>,
}

/// The tag after a name: Generated, Made by raul, Separator, Folder missing, Managed by the game, Needs a master,
/// Engine plugin or Files only.
fn mod_tag(ui: &mut egui::Ui, m: &ModEntry, shown: &Shown<'_>) {
    let (tone, text) = if m.generated.is_some() {
        (Tone::Info, TAG_GENERATED)
    } else if m.addon {
        (Tone::Info, TAG_ADDON)
    } else if m.separator {
        (Tone::Neutral, TAG_SEPARATOR)
    } else if !m.installed {
        (Tone::Warn, TAG_MISSING)
    } else if m.foreign {
        (Tone::Neutral, TAG_GAME)
    } else if let Some((plugin, master)) = shown.needs {
        let hover = NEEDS_HOVER
            .replace("{plugin}", plugin)
            .replace("{master}", master);
        tag(ui, Tone::Err, &TAG_NEEDS.replace("{master}", master)).on_hover_text(hover);
        return;
    } else if let Some(f) = shown.facts {
        if f.engine_plugin && f.plugins.is_empty() {
            (Tone::Neutral, TAG_ENGINE_PLUGIN)
        } else if f.plugins.is_empty() {
            (Tone::Neutral, TAG_FILES_ONLY)
        } else {
            return;
        }
    } else {
        return;
    };
    tag(ui, tone, text);
}

/// The add-on Mods `raul addons list` named. An older raul without add-ons, or an answer that cannot be read, names
/// none: the entries are then plain Mods, and no problem is shown.
fn addon_names(result: &Result<Output, String>) -> Vec<String> {
    answer(result)
        .and_then(|out| parse_addons(&out.stdout))
        .unwrap_or_default()
}

/// Whether two reads of the list are the same list: the same entries in the same order, in the same groups and
/// with the same switches. What the page marks on them (generated, add-on) is not part of the file.
fn same_list(a: &[ModEntry], b: &[ModEntry]) -> bool {
    let key = |m: &ModEntry| {
        (
            m.name.clone(),
            m.enabled,
            m.separator,
            m.foreign,
            m.installed,
            m.group.clone(),
        )
    };
    a.len() == b.len() && a.iter().map(key).eq(b.iter().map(key))
}

/// Runs `add` in a part of the window whose widgets are known by `key` (the Mod, the group, the block) and not by
/// their place among what is drawn above them. egui numbers a widget by how many came before it, so a banner or a
/// row that appears above would give every control below it another id between a press and its release, and the
/// click, the drag and the keyboard focus would be lost.
pub(super) fn stable<R>(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    ui.scope_builder(egui::UiBuilder::new().scope_id(egui::Id::unique(key)), add)
}

/// The output of a command that ran and exited 0, or why there is none.
fn answer(result: &Result<Output, String>) -> Result<&Output, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    if out.code == Some(0) {
        Ok(out)
    } else {
        Err(failure_of(out))
    }
}

impl Page for Mods {
    fn attention(&self) -> Option<Attention> {
        // The demo's Mods badge: how many Mods need attention (not installed, or a generated Mod out of date).
        let n = Mods::attention(self).len();
        (n > 0).then(|| Attention {
            severity: if self.needs.is_empty() {
                Severity::Warning
            } else {
                Severity::Problem
            },
            count: u32::try_from(n).unwrap_or(u32::MAX),
        })
    }

    fn palette_mods(&self) -> Vec<raul_ui_model::palette::ModRef> {
        self.state
            .mods
            .iter()
            .filter(|m| !m.separator)
            .map(|m| raul_ui_model::palette::ModRef {
                name: m.name.clone(),
                short_id: String::new(),
                plugins: Vec::new(),
            })
            .collect()
    }

    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        match task {
            Task::InstallMod => {
                if self.install.state.phase == InstallPhase::Closed
                    && let Some(instance) = self.state.instance.clone()
                {
                    self.install.open(&instance, cx.shell.home.as_deref());
                }
                true
            }
            Task::OpenMod(name) => {
                self.state.query.clear();
                self.state.filter = raul_ui_model::pages::mods::Filter::All;
                self.filter = GroupFilter::All;
                self.open_after = Some(name.clone());
                self.reveal();
                true
            }
            _ => false,
        }
    }

    // The known stable setups are read here for the tab's chip, and not handed back: Home owns the record, a pass goes
    // to it through the shell, and a second copy written at the end of each frame would undo its changes.
    fn restore(&mut self, state: &crate::store::AppState) {
        self.stability = state.stability();
    }

    fn holds_profile(&self) -> bool {
        // A run of the Test tab, or an install, belongs to the profile it started in until it ends.
        self.install.state.busy()
    }

    fn view(&self) -> View {
        View::Page(PageId::Mods)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_MODS
    }

    fn state_line(&self) -> String {
        let s = &self.state;
        match s.phase {
            Phase::NoInstance => STATE_NO_INSTANCE.to_owned(),
            Phase::Loading => STATE_LOADING.to_owned(),
            Phase::Changing => STATE_CHANGING.to_owned(),
            Phase::Listed => match s.mod_count() {
                0 => STATE_EMPTY.to_owned(),
                n => raul_ui_model::pages::mods::on_of_text(s.enabled_count(), n),
            },
        }
    }

    fn nav_facts(&self) -> super::NavFacts {
        let listed = self.state.phase == Phase::Listed;
        super::NavFacts {
            enabled_mods: listed.then(|| self.state.enabled_count()),
            known_stable: listed.then(|| self.known_stable()),
            ..super::NavFacts::default()
        }
    }

    /// The floating bar (A1, A3): "Install a Mod…" is the primary pill, "New group" sits beside it. Only the Mod list
    /// tab has them, and only once the Instance is known.
    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        // The layout runs right to left: the primary pill comes first.
        let install = widgets::bar_button(
            ui,
            self.install.can_open(),
            ButtonKind::Primary,
            Some(Icon::Plus),
            install_panel::INSTALL,
        );
        self.install.opened_by(install.id);
        if self.install.take_refocus() {
            install.request_focus();
        }
        if install.clicked() {
            self.install.open(&instance, cx.shell.home.as_deref());
        }
        if !self.state.mods.is_empty()
            && widgets::bar_button(
                ui,
                self.edit.is_none(),
                ButtonKind::Ghost,
                Some(Icon::Plus),
                grouping::NEW_GROUP_BUTTON,
            )
            .clicked()
        {
            self.start_edit(None);
        }
        // Undo is the leftmost button of the bar (`.abar`), while there is a change to take back.
        if self.state.undo.is_some()
            && widgets::bar_button(
                ui,
                !self.state.busy(),
                ButtonKind::Ghost,
                Some(Icon::Undo),
                UNDO,
            )
            .on_hover_text(UNDO_HOVER)
            .on_hover_text(undo_command(&instance).shown())
            .clicked()
        {
            self.run(cx, Job::Undo);
        }
    }

    #[allow(clippy::too_many_lines)] // one page: the tabs, the dialogs' answers and the list
    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        self.keep_folds(ui.ctx(), &cx.shell.active_profile);
        let back = self.visits.returned(ui.ctx());
        self.follow_instance(cx);
        if back && self.state.phase == Phase::Listed {
            self.read(cx);
        }
        self.take_answers(cx);
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        // The answer counts only for the Mod the dialog named (the generated LOD Mod too: its Delete asks here), and only
        // while nothing runs.
        if let Some(answer) = cx.dialogs.take_answer(REMOVE_DIALOG) {
            let asked = self.asked.take();
            if answer == Answer::Confirmed
                && self.state.phase == Phase::Listed
                && let Some(name) = asked
                && self.state.mods.iter().any(|m| m.name == name)
            {
                self.change(cx, Job::Remove, name, 0);
            }
        }
        if let Some(answer) = cx.dialogs.take_answer(GROUP_DIALOG)
            && let (Answer::Confirmed, Some(label)) = (answer, self.asked_group.take())
        {
            self.group_op(cx, &SeparatorOp::Remove { label });
        }
        if let Some(answer) = cx.dialogs.take_answer(OTHERS_DIALOG) {
            match (answer, std::mem::take(&mut self.stage)) {
                (Answer::Confirmed, Stage::Confirming(planned)) => {
                    self.stage = Stage::Running(planned);
                    self.run(cx, Job::Apply);
                }
                (_, Stage::Confirming(_)) => {}
                (_, other) => self.stage = other,
            }
        }
        if std::mem::take(&mut self.edit_done) {
            self.finish_edit(cx);
        }
        self.run_queue(cx);
        if !self.queue.is_empty() {
            ui.ctx().request_repaint();
        }
        let Some(instance) = self.state.instance.clone() else {
            ui.label(NO_INSTANCE);
            ui.add_space(8.0);
            if crate::widgets::button(ui, crate::widgets::ButtonKind::Ghost, OPEN_SETTINGS)
                .clicked()
            {
                cx.shell.go_to = Some(View::Page(PageId::Settings));
            }
            return;
        };
        if let Some(p) = &self.state.problem {
            let e = ERRORS
                .iter()
                .chain(msg::SHELL_ERRORS)
                .chain(super::settings::ERRORS)
                .find(|e| e.id == p.id)
                .copied()
                .unwrap_or(LIST_FAILED);
            stable(ui, "mods-problem", |ui| {
                error_block(ui, &t, &e, Some(&p.cause));
            });
        }
        let groups = self.groups();
        self.install.follow_profile(self.wanted.clone());
        self.install.ui(ui.ctx(), cx, &t, &instance, &groups);
        if self.state.phase == Phase::Loading && self.state.mods.is_empty() {
            waiting(ui, &t, READING, &list_command(&instance));
            return;
        }
        if self.state.mods.is_empty() {
            self.empty(ui, cx, &t, &instance);
            return;
        }
        stability_banner(ui, cx, &t);
        // Not in a scope of its own: a scope adds the item spacing under the bar, over the gap the bar leaves.
        self.search(ui, &t);
        self.list(ui, cx, &t, &instance);
        ui.add_space(8.0);
        self.unlisted_card(ui, cx, &t);
    }

    /// Work the page does whichever page is open: taking the answers of its jobs and of the install, so an install
    /// that ends while another page shows is not lost, and the Undo of its toast.
    fn background(&mut self, cx: &mut PageCx<'_>) {
        // The Stability tests page tests the setup this list holds, so the list is read whichever page is open and the
        // setup is handed over every frame.
        self.follow_instance(cx);
        // Only a list that was read is a setup: before the first read lands there is none, so the test pages say the
        // list is still being read rather than "no mod is on" (A59).
        (cx.shell.mod_setup, cx.shell.mod_read) = if self.state.profile.is_some() {
            (Some(self.setup()), ModRead::Read)
        } else if self.state.problem.is_some() && self.state.phase == Phase::Listed {
            (None, ModRead::Failed)
        } else {
            (None, ModRead::Unread)
        };
        self.take_answers(cx);
        self.follow_changes(cx);
        self.take_facts(cx);
        self.install.follow_profile(self.wanted.clone());
        let done = self.install.background(cx);
        if let Some(installed) = done.installed {
            self.installed(cx, &installed);
        }
        self.take_toast_undo(cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        static ALL: std::sync::OnceLock<Vec<(&'static str, &'static str)>> =
            std::sync::OnceLock::new();
        ALL.get_or_init(|| {
            TEXTS
                .iter()
                .chain(install_panel::PANEL_TEXTS)
                .chain(super::mods_test::TEXTS)
                .copied()
                .collect()
        })
    }

    fn errors(&self) -> &'static [ErrorText] {
        static ALL: std::sync::OnceLock<Vec<ErrorText>> = std::sync::OnceLock::new();
        ALL.get_or_init(|| {
            ERRORS
                .iter()
                .chain(install_panel::PANEL_ERRORS)
                .copied()
                .collect()
        })
    }
}

const INSTANCE: &str = "/users/player/raul-storage/instance";

const NAMES: &[&str] = &[
    "Sample Texture Pack",
    "Sample Weapons",
    "Sample Interface",
    "Sample Lighting",
    "Sample Radio",
];

fn fixture(name: &'static str, state: State) -> Fixture {
    install_fixture(name, state, install_model::State::default())
}

/// A fixture whose install panel is in `install`.
fn install_fixture(name: &'static str, state: State, install: install_model::State) -> Fixture {
    Fixture {
        name,
        page: Box::new(Mods {
            install: Panel::with(install),
            ..Mods::with(State {
                instance: Some(INSTANCE.to_owned()),
                ..state
            })
        }),
        shell: ShellState {
            instance: Some(INSTANCE.to_owned()),
            new_vegas: Some("/games/steamapps/common/Fallout New Vegas".to_owned()),
            ..ShellState::default()
        },
    }
}

/// The Mods of the design demo's list: twelve in three groups, a few switched off, none missing, none open.
fn demo_list() -> Mods {
    let mut page = Mods::with(State {
        instance: Some(INSTANCE.to_owned()),
        ..State::default()
    });
    let mods = grouped_entries(
        &[
            (
                "Fixes",
                &[
                    "Sample Bug Fixes",
                    "Sample Stutter Fix",
                    "Sample Crash Patch",
                ],
            ),
            (
                "Textures",
                &["Sample Texture Pack", "Sample Weather", "Sample Interface"],
            ),
            (
                "Gameplay",
                &["Sample Weapons", "Sample Armour", "Sample Radio"],
            ),
        ],
        &["Sample Lighting", "Sample Quest Pack", "Sample Companions"],
    );
    page.state.listed("Beautiful".to_owned(), mods);
    for name in ["Sample Interface", "Sample Lighting", "Sample Companions"] {
        if let Some(m) = page.state.mods.iter_mut().find(|m| m.name == name) {
            m.enabled = false;
        }
    }
    page.folds.insert("Fixes".to_owned(), false);
    page.folds.insert("Gameplay".to_owned(), false);
    page
}

/// Entries in file order as nvmod lists them: each group's members, then its separator, then the entries that belong
/// to no group.
fn grouped_entries(groups: &[(&str, &[&str])], loose: &[&str]) -> Vec<ModEntry> {
    let mut out = Vec::new();
    for (label, members) in groups {
        for name in *members {
            out.push(ModEntry {
                group: Some((*label).to_owned()),
                ..ModEntry::named(*name, 0)
            });
        }
        out.push(ModEntry {
            separator: true,
            group: Some((*label).to_owned()),
            ..ModEntry::named(format!("{label}_separator"), 0)
        });
    }
    for name in loose {
        out.push(ModEntry::named(*name, 0));
    }
    for (i, m) in out.iter_mut().enumerate() {
        m.position = i + 1;
    }
    out
}

/// The Installed page of the demo's Hardcore profile (`docs/design/screenshots/32`): Tale of Two Wastelands added and
/// on, the generated LOD out of date, two groups of Mods (one on, and two loose and off), and the engine's Mods. The
/// names are synthetic; the shape is the demo's.
fn hardcore() -> Mods {
    let mut ttw = ModEntry::named(TTW_MOD, 1);
    ttw.enabled = true;
    let mut lod = ModEntry::named("Generated LOD (Hardcore)", 9);
    lod.enabled = true;
    let groups = grouped_entries(
        &[(
            "Gameplay",
            &[
                "Sample Weapons",
                "Sample Armour",
                "Sample Radio",
                "Sample Companions",
            ],
        )],
        &["Sample Interface", "Sample Lighting"],
    );
    let mut mods = vec![ttw, lod];
    mods.extend(groups);
    for (i, m) in mods.iter_mut().enumerate() {
        m.position = i + 1;
    }
    for name in ["Sample Interface", "Sample Lighting"] {
        if let Some(m) = mods.iter_mut().find(|m| m.name == name) {
            m.enabled = false;
        }
    }
    let mut page = Mods::with(State {
        instance: Some(INSTANCE.to_owned()),
        ..State::default()
    });
    page.state.listed("Hardcore".to_owned(), mods);
    let lod = GeneratedList {
        own_name: "Generated LOD (Hardcore)".to_owned(),
        mods: vec![GeneratedRow {
            name: "Generated LOD (Hardcore)".to_owned(),
            own: true,
            legacy: false,
            lodwright_version: Some("0.3.0".to_owned()),
            stale: Some(StaleRow {
                state: "must".to_owned(),
                reason: "The LOD settings changed since the last run.".to_owned(),
            }),
            generated_at: Some(1_700_000_000),
            files: None,
        }],
    };
    page.state.mark_generated(lod);
    page.builtin = [
        ("Sample Script Extender", 60, 60),
        ("Sample Script Functions", 40, 40),
        ("Sample Script Helpers", 12, 30),
    ]
    .into_iter()
    .map(|(name, implemented, total)| Builtin {
        name: name.to_owned(),
        implemented,
        total,
    })
    .collect();
    for (name, version) in [
        (TTW_MOD, "3.4"),
        ("Sample Weapons", "2.1"),
        ("Sample Armour", "1.8"),
        ("Sample Radio", "1.3"),
        ("Sample Companions", "1.3"),
    ] {
        page.facts.insert(
            name.to_owned(),
            ModFacts {
                version: Some(version.to_owned()),
                ..ModFacts::default()
            },
        );
    }
    page.folds.insert("Gameplay".to_owned(), true);
    page
}

/// [`demo_list`] with a recorded passing stability test for exactly this setup.
fn demo_list_tested() -> Mods {
    let mut page = demo_list();
    let sig = raul_core::stability::signature(&page.setup());
    page.stability
        .record_pass(sig, "80 cells, 40 min, 0 hitches".to_owned(), 1_700_000_000);
    page
}

fn demo_fixture(name: &'static str, page: Mods) -> Fixture {
    Fixture {
        name,
        page: Box::new(page),
        shell: ShellState {
            instance: Some(INSTANCE.to_owned()),
            new_vegas: Some("/games/steamapps/common/Fallout New Vegas".to_owned()),
            ..ShellState::default()
        },
    }
}

/// [`fixture`] with the changes bar of [`changes::sample`] on it, and its dialog as `open` leaves it.
fn changes_fixture(
    name: &'static str,
    state: State,
    open: impl FnOnce(&mut changes::Unsaved),
) -> Fixture {
    let mut f = fixture(name, state);
    let mut unsaved = changes::sample();
    open(&mut unsaved);
    f.shell.unsaved = Some(unsaved);
    f
}

/// [`listed`] with its Mods in groups: one unfolded, one folded, one empty, and one Mod left over.
fn grouped_fixture(name: &'static str, state: State) -> Fixture {
    let mut f = fixture(name, state);
    let mut page = Mods::with(State {
        instance: Some(INSTANCE.to_owned()),
        ..State::default()
    });
    let mods = grouped_entries(
        &[
            ("Textures", &["Sample Texture Pack", "Sample Interface"]),
            ("Gameplay", &["Sample Weapons", "Sample Radio"]),
            ("Fixes", &[]),
        ],
        &["Sample Lighting"],
    );
    page.state.listed("Default".to_owned(), mods);
    page.folds.insert("Gameplay".to_owned(), false);
    f.page = Box::new(page);
    f
}

fn entries(names: &[&str]) -> Vec<ModEntry> {
    names
        .iter()
        .enumerate()
        .map(|(i, n)| ModEntry::named(*n, i + 1))
        .collect()
}

/// A Profile with a generated LOD Mod at place 2, one disabled Mod and one whose folder is missing.
fn listed() -> State {
    let mut mods = entries(NAMES);
    mods.insert(1, ModEntry::named("Generated LOD (Default)", 2));
    for (i, m) in mods.iter_mut().enumerate() {
        m.position = i + 1;
    }
    mods[3].enabled = false;
    mods[5].installed = false;
    let mut s = State::default();
    s.listed("Default".to_owned(), mods);
    s.mark_generated(GeneratedList {
        own_name: "Generated LOD (Default)".to_owned(),
        mods: vec![GeneratedRow {
            name: "Generated LOD (Default)".to_owned(),
            own: true,
            legacy: false,
            lodwright_version: Some("0.3.0".to_owned()),
            stale: None,
            generated_at: None,
            files: None,
        }],
    });
    s
}

/// A Profile of two Mods, short enough that the page behind a dialog ends above the action bar: the dialog holds the
/// wheel, so what is behind it cannot be scrolled.
fn few() -> State {
    let mut s = State::default();
    s.listed("Default".to_owned(), entries(&NAMES[..2]));
    s
}

/// [`listed`] with the generated Mod marked out of date for `state` (`may` or `must`) because of `reason`.
fn out_of_date(state: &str, reason: &str) -> State {
    let mut s = listed();
    let mut g = s.lod.clone();
    g.mods[0].stale = Some(StaleRow {
        state: state.to_owned(),
        reason: reason.to_owned(),
    });
    s.mark_generated(g);
    s
}

/// The states the tests run (UI-RULES S1).
#[allow(clippy::too_many_lines)] // one list of named states
/// The changes dialog and its name step open over the Installed page. They are kept apart from [`fixtures`]: an open
/// dialog is not page content, so the layout check of the page's end does not read them.
pub fn dialog_fixtures() -> Vec<Fixture> {
    vec![
        changes_fixture(
            "changes-dialog",
            selected_state(),
            changes::Unsaved::open_list,
        ),
        changes_fixture("changes-create", selected_state(), |u| {
            u.open_name("Without flora");
        }),
    ]
}

/// The state the changes fixtures show: the sample Installed page.
fn selected_state() -> State {
    let mut selected = listed();
    selected.select("Sample Weapons");
    selected
}

/// The states the tests run (UI-RULES S1).
#[allow(clippy::too_many_lines)] // one list of named states
pub fn fixtures() -> Vec<Fixture> {
    let mut empty = State::default();
    empty.listed("Default".to_owned(), Vec::new());
    let mut selected = listed();
    selected.select("Sample Weapons");
    let mut generated = listed();
    generated.select("Generated LOD (Default)");
    let mut stale = out_of_date("must", "The LOD settings changed since the last run.");
    stale.select("Generated LOD (Default)");
    let mut maybe = out_of_date("may", "The Load order changed since the last run.");
    maybe.select("Generated LOD (Default)");
    let mut off = listed();
    off.mods[1].enabled = false;
    off.select("Generated LOD (Default)");
    let mut filtered = listed();
    "sample".clone_into(&mut filtered.query);
    // The changes bar as the demo shows it: unsaved changes, and the last change can be taken back.
    let mut changed = selected.clone();
    changed.undoable(UNDO_DISABLED.replace("{name}", "Sample Weapons"));
    let mut changing = selected.clone();
    changing.changing();
    let mut undoable = selected.clone();
    undoable.undoable(UNDO_DISABLED.replace("{name}", "Sample Weapons"));
    let undo_changed = undoable.clone();
    let mut failed = selected.clone();
    failed.failed(Problem {
        id: REMOVE_FAILED.id,
        cause: "active plugins of other Mods need its plugins".to_owned(),
        command: Some(remove_command(INSTANCE, "Sample Weapons").shown()),
    });
    let long: Vec<String> = NAMES
        .iter()
        .map(|n| format!("A Very Long Synthetic Mod Name That Keeps Going On - {n}"))
        .collect();
    let long: Vec<&str> = long.iter().map(String::as_str).collect();
    let mut long_text = State::default();
    long_text.listed("Default".to_owned(), entries(&long));
    long_text.select(long[0]);
    let large: Vec<String> = (1..=60).map(|i| format!("Sample Mod {i:02}")).collect();
    let large: Vec<&str> = large.iter().map(String::as_str).collect();
    let mut large_list = State::default();
    large_list.listed("Default".to_owned(), entries(&large));
    let archive =
        |name: &str, size: u64, options: Option<bool>, installed: bool| install_model::Archive {
            path: format!("/users/player/Downloads/{name}"),
            name: name.to_owned(),
            size,
            options,
            installed,
        };
    let choosing = install_model::State {
        phase: InstallPhase::Choosing,
        archive: "/users/player/Downloads/Sample Armour-1234.zip".to_owned(),
        found: vec![
            archive("Sample Armour-1234.zip", 15_000_000, Some(true), false),
            archive("Sample Retexture-77.7z", 120_000_000, Some(false), false),
            archive("Sample Radio-5.zip", 54_000_000, Some(true), true),
            archive("Sample Odd-9.rar", 2_000_000, None, false),
        ],
        ..install_model::State::default()
    };
    let installing = install_model::State {
        phase: InstallPhase::Installing,
        ..choosing.clone()
    };
    let mut asking = choosing.clone();
    asking.asking(
        install_model::PageInfo {
            step: "Main".to_owned(),
            locked: Vec::new(),
        },
        vec![
            FomodQuestion {
                id: "Main/Look".to_owned(),
                step: "Main".to_owned(),
                group: "Look".to_owned(),
                rule: GroupRule::SelectExactlyOne,
                min: 1,
                max: 1,
                options: vec![
                    FomodOption {
                        name: "Worn".to_owned(),
                        description: "Scratched and dusty.".to_owned(),
                        kind: Some(OptionKind::Recommended),
                    },
                    FomodOption {
                        name: "Clean".to_owned(),
                        description: String::new(),
                        kind: None,
                    },
                ],
            },
            FomodQuestion {
                id: "Main/Extras".to_owned(),
                step: "Main".to_owned(),
                group: "Extras".to_owned(),
                rule: GroupRule::SelectAny,
                min: 0,
                max: 2,
                options: vec![FomodOption {
                    name: "Patch".to_owned(),
                    description: "Fixes a clipping gap.".to_owned(),
                    kind: None,
                }],
            },
        ],
        &std::collections::BTreeMap::new(),
    );
    asking.choose("Main/Look", "Worn", true);
    let mut review = choosing.clone();
    review.reviewing(install_model::Plan {
        name: "Sample Armour-1234".to_owned(),
        version: Some("1.2".to_owned()),
        plugins: vec!["Sample Armour.esp".to_owned()],
        files: 14,
    });
    let mut install_failed = choosing.clone();
    install_failed.failed(
        "install: refused: the archive has no files".to_owned(),
        install_model::Failure::Other,
    );
    let mut damaged = choosing.clone();
    damaged.failed(
        "not a readable zip".to_owned(),
        install_model::Failure::Damaged,
    );
    let mut stopped = choosing.clone();
    stopped.failed(
        "The mod list is as it was.".to_owned(),
        install_model::Failure::Stopped,
    );
    vec![
        install_fixture("install-choosing", few(), choosing),
        install_fixture("install-installing", few(), installing),
        install_fixture("install-questions", few(), asking),
        install_fixture("install-review", few(), review),
        install_fixture("install-failed", few(), install_failed),
        install_fixture("install-damaged", few(), damaged),
        install_fixture("install-stopped", few(), stopped),
        Fixture {
            name: "no-instance",
            page: Box::new(Mods::with(State::default())),
            shell: ShellState::default(),
        },
        fixture(
            "loading",
            State {
                phase: Phase::Loading,
                ..State::default()
            },
        ),
        fixture("empty", empty),
        demo_fixture("listed", demo_list()),
        demo_fixture("hardcore", hardcore()),
        demo_fixture("tested", demo_list_tested()),
        fixture("selected", selected),
        fixture("generated", generated),
        fixture("generated-stale", stale),
        fixture("generated-maybe-stale", maybe),
        fixture("generated-off", off),
        Fixture {
            page: Box::new(Mods {
                filter: GroupFilter::On,
                ..Mods::with(State {
                    instance: Some(INSTANCE.to_owned()),
                    ..filtered
                })
            }),
            ..fixture("filtered", State::default())
        },
        grouped_fixture("groups", listed()),
        fixture("changing", changing),
        changes_fixture("changes-bar", changed.clone(), |_| {}),
        changes_fixture("changes-undo", undo_changed, |_| {}),
        fixture("undo-available", undoable),
        fixture("error", failed),
        fixture("long-text", long_text),
        fixture("large-list", large_list),
    ]
}

/// The untested-setup banner under the header (the demo's `recCard` on Installed), as on Home and Load order: shown
/// while the shell says the setup is untested and nobody has said "Not now".
fn stability_banner(ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
    if cx.shell.untested != Untested::Shown {
        return;
    }
    let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
    let answer = untested_banner(
        ui,
        t,
        cx.shell.can_revert_stable,
        cx.shell.stability_running,
    );
    ui.spacing_mut().item_spacing.y = gap;
    match answer {
        Some(BannerAction::Run) => run_stability_test(cx),
        Some(BannerAction::Revert) => revert_to_stable(cx),
        Some(BannerAction::NotNow) => {
            cx.shell.untested = Untested::Dismissed;
            cx.shell.toast(BANNER_HIDDEN_TOAST);
        }
        Some(BannerAction::Show) | None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_read_of_a_listed_profile_is_read_again_a_few_times_only() {
        let dir = std::env::temp_dir().join(format!("raul-empty-read-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("profiles/Default")).unwrap();
        std::fs::write(
            dir.join("profiles/Default/modlist.txt"),
            "# header\r\n+Alpha\r\n",
        )
        .unwrap();
        let mut page = Mods::default();
        page.state.instance = Some(dir.to_string_lossy().into_owned());
        let alpha = ModEntry {
            name: "Alpha".to_owned(),
            enabled: true,
            foreign: false,
            separator: false,
            installed: true,
            position: 1,
            generated: None,
            addon: false,
            group: None,
        };
        assert!(!page.empty_but_listed("Default", std::slice::from_ref(&alpha)));
        for _ in 0..3 {
            assert!(
                page.empty_but_listed("Default", &[]),
                "the file has an entry"
            );
        }
        assert!(
            !page.empty_but_listed("Default", &[]),
            "at most three in a row"
        );
        assert!(!page.empty_but_listed("Default", std::slice::from_ref(&alpha)));
        assert!(
            page.empty_but_listed("Default", &[]),
            "a full read starts the count again"
        );
        std::fs::write(dir.join("profiles/Default/modlist.txt"), "# header\r\n").unwrap();
        let mut fresh = Mods::default();
        fresh.state.instance = page.state.instance.clone();
        assert!(
            !fresh.empty_but_listed("Default", &[]),
            "an empty file is an empty list"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    struct Silent;

    impl raul_ui_service::Exec for Silent {
        fn run(&self, _args: &[String]) -> Result<raul_ui_service::Output, String> {
            Err("not asked".to_owned())
        }
    }

    /// What `background` hands the test pages for `page`, in a window whose shell is on `instance`.
    fn shared(
        page: &mut Mods,
        instance: Option<&str>,
    ) -> (Option<raul_core::stability::Setup>, ModRead) {
        let tokens = crate::theme::DARK;
        let mut shell = ShellState {
            instance: instance.map(str::to_owned),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = crate::jobs::Jobs::new(std::sync::Arc::new(Silent)).scripted(&[]);
        let mut cx = PageCx {
            tokens: &tokens,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.background(&mut cx);
        (shell.mod_setup, shell.mod_read)
    }

    /// Until the list is read there is no setup: the test pages must not take an empty one for "no mod is on" (A59).
    #[test]
    fn the_setup_is_shared_only_once_the_list_was_read() {
        let mut page = Mods::default();
        assert_eq!(
            shared(&mut page, None),
            (None, ModRead::Unread),
            "nothing read yet"
        );

        let mut read = grouped();
        let instance = read.state.instance.clone();
        let (setup, how) = shared(&mut read, instance.as_deref());
        assert_eq!(how, ModRead::Read);
        assert_eq!(
            setup,
            Some(read.setup()),
            "the list that was read is the setup"
        );

        let mut failed = Mods::default();
        failed.state.instance = Some("/an/instance".to_owned());
        failed.state.failed(Problem {
            id: LIST_FAILED.id,
            cause: "the list could not be read".to_owned(),
            command: None,
        });
        assert_eq!(
            shared(&mut failed, Some("/an/instance")),
            (None, ModRead::Failed),
            "a read that failed is not an empty list"
        );
    }

    #[test]
    fn the_rows_of_an_installed_group_share_the_header_insets_and_have_a_gap_between_them() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let fixture = fixtures().into_iter().find(|f| f.name == "listed").unwrap();
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)).scripted(&[]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 1200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        let gap = crate::layout::ROWS_GAP;
        let header = h.get_by_label("Fixes").rect();
        let rows: Vec<_> = [
            "Sample Bug Fixes",
            "Sample Stutter Fix",
            "Sample Crash Patch",
        ]
        .iter()
        .map(|name| h.get_by_label(name).rect())
        .collect();
        for row in &rows {
            assert!(
                (row.left() - header.left()).abs() < 0.5,
                "{row:?} {header:?}"
            );
            assert!(
                (row.right() - header.right()).abs() < 0.5,
                "{row:?} {header:?}"
            );
        }
        assert!(
            rows[0].top() - header.bottom() >= gap - 0.5,
            "{header:?} {:?}",
            rows[0]
        );
        for pair in rows.windows(2) {
            assert!(
                pair[1].top() - pair[0].bottom() >= gap - 0.5,
                "rows touch: {pair:?}"
            );
        }
    }

    #[test]
    fn a_group_of_the_installed_page_folds_on_a_click_and_stays_folded_through_change_events() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        use raul_ui_service::bus::{Change, Topic};
        let fixture = fixtures().into_iter().find(|f| f.name == "listed").unwrap();
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)).scripted(&[]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 1200.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(h.query_by_label("Sample Bug Fixes").is_some());
        h.get_by_label("Fixes").click();
        h.run_steps(3);
        assert!(
            h.query_by_label("Sample Bug Fixes").is_none(),
            "the click did not fold"
        );
        for _ in 0..3 {
            h.state_mut()
                .jobs_mut()
                .bus()
                .publish(Change::new(Topic::Mods, None));
            h.run_steps(4);
            assert!(
                h.query_by_label("Sample Bug Fixes").is_none(),
                "a change event unfolded the group"
            );
        }
        h.get_by_label("Fixes").click();
        h.run_steps(3);
        assert!(
            h.query_by_label("Sample Bug Fixes").is_some(),
            "the click did not unfold"
        );
    }

    #[test]
    fn the_installed_page_shows_the_untested_banner_until_not_now_hides_it() {
        use egui_kittest::Harness;
        use egui_kittest::kittest::Queryable;
        let mut fixture = fixtures().into_iter().find(|f| f.name == "listed").unwrap();
        fixture.shell.untested = Untested::Shown;
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)).scripted(&[]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.get_by_label("Not now");
        h.get_by_label("Not now").click();
        h.run_steps(4);
        assert!(h.query_by_label("Not now").is_none());
    }

    #[test]
    fn the_header_pill_fact_follows_the_stability_record_of_this_exact_setup() {
        let mut page = grouped();
        assert_eq!(page.nav_facts().known_stable, Some(false));
        let sig = raul_core::stability::signature(&page.setup());
        page.stability.record_pass(sig, "ok".into(), 1);
        assert_eq!(page.nav_facts().known_stable, Some(true));
        // Another switch makes it another setup: it is untested again.
        let name = page.state.mods[0].name.clone();
        page.state.mods[0].enabled = !page.state.mods[0].enabled;
        assert_eq!(page.nav_facts().known_stable, Some(false), "{name}");
    }

    #[test]
    fn the_install_pill_opens_the_panel_once() {
        let mut page = grouped();
        assert!(page.install.can_open());
        page.install.open(INSTANCE, None);
        assert!(!page.install.can_open());
    }

    #[test]
    fn the_archives_are_looked_for_in_the_home_folder_given_and_in_none_without_one() {
        let home = nvmod_testkit::TempDir::new("install-home");
        let instance = std::path::Path::new("/i");
        assert_eq!(
            raul_ui_service::archives::folders(instance, Some(home.path())),
            [home.path().join("Downloads"), instance.join("downloads")]
        );
        assert_eq!(
            raul_ui_service::archives::folders(instance, None),
            [instance.join("downloads")],
            "a window with no home folder searches no one's files"
        );
    }

    #[test]
    fn the_header_counts_the_mods_and_the_enabled_ones() {
        let page = Mods::with(listed());
        assert_eq!(
            page.state_line(),
            "4 of 5 enabled",
            "the generated LOD card is not a mod of the list"
        );
        let mut one = State::default();
        one.listed("Default".into(), entries(&["Only"]));
        assert_eq!(Mods::with(one).state_line(), "1 of 1 enabled");
        assert_eq!(Mods::default().state_line(), STATE_NO_INSTANCE);
    }

    fn grouped() -> Mods {
        let mut page = Mods::with(State::default());
        page.state.listed(
            "Default".to_owned(),
            grouped_entries(
                &[("Textures", &["Sample Texture Pack", "Sample Weapons"][..])],
                &["Sample Radio", "Sample Lighting"],
            ),
        );
        page
    }

    #[test]
    fn the_group_switch_queues_the_changes_the_model_names() {
        let mut page = grouped();
        // Sample Weapons is on, Sample Texture Pack is on: all on, so all go off.
        page.toggle_group("Textures");
        assert_eq!(
            page.queue,
            [
                ("Sample Texture Pack".to_owned(), false),
                ("Sample Weapons".to_owned(), false)
            ]
        );
        page.queue.clear();
        // One off: every Mod of the group goes on, and only the one that is off changes.
        page.state.mods[0].enabled = false;
        page.toggle_group("Textures");
        assert_eq!(page.queue, [("Sample Texture Pack".to_owned(), true)]);
    }

    #[test]
    fn the_groups_are_read_off_the_list_and_a_separator_is_no_row() {
        let page = grouped();
        let groups = page.groups();
        assert_eq!(groups.group_of("Sample Weapons"), Some("Textures"));
        assert_eq!(groups.group_of("Sample Radio"), None);
        let rows: Vec<String> = page.model_rows(false).into_iter().map(|r| r.name).collect();
        assert!(!rows.iter().any(|n| n.ends_with("_separator")), "{rows:?}");
        assert!(page.is_open("Textures"), "a group is unfolded until folded");
    }

    #[test]
    fn a_group_that_moves_makes_the_setup_untested_and_moving_it_back_makes_it_tested_again() {
        let mut page = grouped();
        let sig = raul_core::stability::signature(&page.setup());
        page.stability.record_pass(sig, "ok".into(), 1);
        assert_eq!(page.nav_facts().known_stable, Some(true));
        // The group Textures and its Mods go below the Mods that belong to none: the order of the Mods changes.
        let before = page.state.mods.clone();
        page.state.mods.rotate_left(3);
        assert_eq!(page.nav_facts().known_stable, Some(false));
        page.state.mods = before;
        assert_eq!(
            page.nav_facts().known_stable,
            Some(true),
            "undone: the tested setup again"
        );
    }

    #[test]
    fn two_reads_are_the_same_list_only_with_the_same_order_groups_and_switches() {
        let page = grouped();
        let mut other = page.state.mods.clone();
        assert!(same_list(&page.state.mods, &other));
        other.swap(0, 1);
        assert!(!same_list(&page.state.mods, &other), "another order");
        let mut other = page.state.mods.clone();
        other[0].enabled = false;
        assert!(!same_list(&page.state.mods, &other), "another switch");
        let mut other = page.state.mods.clone();
        other[0].group = None;
        assert!(!same_list(&page.state.mods, &other), "another group");
        assert!(!same_list(&page.state.mods, &[]));
    }

    #[test]
    fn only_a_command_that_exited_0_is_an_answer() {
        let ok: Result<Output, String> = Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        });
        assert!(answer(&ok).is_ok());
        let refused: Result<Output, String> = Ok(Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul mods remove: refused: needed by others\n".into(),
        });
        assert!(answer(&refused).unwrap_err().contains("needed by others"));
        assert_eq!(answer(&Err("no raul".into())).unwrap_err(), "no raul");
    }

    const REFUSAL: &str = "refused: active plugin(s) of other Mods need a plugin of `Tale of Two Wastelands`: Lodwright LOD.esp; pass --force to remove it anyway";

    #[test]
    fn a_refusal_that_names_only_the_stub_of_the_packed_lod_is_told_apart() {
        assert_eq!(dependants_of(REFUSAL), ["Lodwright LOD.esp"]);
        assert!(only_the_packed_stub(REFUSAL));
        assert!(only_the_packed_stub(
            &REFUSAL.replace("Lodwright LOD.esp", "lodwright lod.ESP")
        ));
        let other = REFUSAL.replace("Lodwright LOD.esp", "Lodwright LOD.esp, Patch.esp");
        assert_eq!(dependants_of(&other), ["Lodwright LOD.esp", "Patch.esp"]);
        assert!(
            !only_the_packed_stub(&other),
            "another Mod's plugin needs it too"
        );
        assert!(!only_the_packed_stub("refused: not in the list"));
        assert_eq!(dependants_of("need a plugin of `X` no list").len(), 0);
    }

    #[test]
    fn a_refusal_shown_in_the_window_has_no_command_line_flag() {
        let shown = plain_refusal(REFUSAL);
        assert!(!shown.contains("--"), "{shown}");
        assert!(
            shown.ends_with("Turn those Mods off or remove them first."),
            "{shown}"
        );
        assert_eq!(plain_refusal("another text"), "another text");
    }
}
