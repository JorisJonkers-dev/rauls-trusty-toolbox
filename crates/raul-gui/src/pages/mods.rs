// SPDX-License-Identifier: GPL-3.0-only
//! The Mods page (UI-RULES P1, P3, A3, T4, T7): the Profile's Mods in priority order, with a search and a filter,
//! and for the selected Mod: enable or disable, move one place up or down, and remove (asked once, with its cost).
//!
//! A generated LOD Mod gets its own treatment, as the TTW bundle row does (P4): it is tagged Generated, it has
//! Regenerate (on the LOD page) instead of Remove and Update, it is never checked for updates and its file conflicts
//! are expected, and one line says so. Every change is one command; the list is read again after it.

use super::home::{Mark, icon};
use super::mods_install::{self as install_panel, Panel};
use super::mods_test::TestTab;
use super::settings::{Pending, Visits, error_block, failure_of, start, waiting};
use super::{Fixture, Page, PageCx, ShellState, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Tone, segmented, small_button, tag};
use eframe::egui::{self, RichText};
use raul_core::stability::Setup;
use raul_ui_model::dialog::{NAME_MAX, Named};
use raul_ui_model::mod_groups::{
    self as grouping, Filter as GroupFilter, GroupError, Groups, Section, Tri,
};
use raul_ui_model::mods::ModRow;
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::load_order::list_command as plugins_command;
use raul_ui_model::pages::mods::{
    GeneratedList, GeneratedRow, ModEntry, Phase, Problem, StaleRow, Staleness, State,
    addons_command, disable_command, enable_command, generated_command, list_command, move_command,
    parse_addons, parse_generated, parse_list, remove_command, undo_command,
};
use raul_ui_model::pages::mods_install::{self as install_model, Installed, Phase as InstallPhase};
use raul_ui_model::pages::mods_test::Tab;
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
    STATE_EMPTY = "No Mods";
    STATE_CHANGING = "Changing the mod list";
    NO_INSTANCE = "Mods belong to the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    OPEN_SETTINGS = "Settings";
    EMPTY = "Your mod list has no Mods yet.";
    READING = "Reading the mod list";
    SEARCH_HINT = "Search Mods";
    FILTER_ALL = "All";
    FILTER_ENABLED = "On";
    FILTER_DISABLED = "Off";
    FILTER_ATTENTION = "Attention";
    GROUP_NAME_HINT = "Group name";
    GROUP_CANCEL = "Cancel";
    GROUP_MENU = "Group options";
    GROUP_SWITCH = "All Mods in {name}";
    GROUP_DRAG = "Drag to move to another group.";
    SHOWING = "Showing {n} of {m}";
    CLEAR = "Clear";
    NO_MATCH = "No Mod matches the search and the filter.";
    ENABLE_HOVER = "Turns the Mod on or off.";
    TAG_GENERATED = "Generated";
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
    TTW_NOT_ADDED = "Not added";
    TTW_ADD = "Add…";
    TTW_SWITCH_ON = "Tale of Two Wastelands is on. Off: plain New Vegas, and TTW stays installed.";
    TTW_SWITCH_OFF = "Tale of Two Wastelands is off";
    TTW_WHAT = "Fallout 3 and its DLC inside New Vegas";
    TTW_OFF_WORDS = "Plain New Vegas. TTW stays installed.";
    DETAIL_WHAT = "What it does";
    DETAIL_NOTE = "Note";
    DETAIL_PLUGINS = "Plugins";
    DETAIL_PLUGIN_COUNT = "{n} · always load first";
    DETAIL_SIZE = "Size";
    DETAIL_INSTALLED = "Installed";
    DETAIL_OFF = "Off";
    EMPTY_TITLE = "No mods in {profile} yet";
    EMPTY_BODY = "Install one from an archive. The engine already has the script extenders built in.";
    EMPTY_LIBRARY = "Mods an earlier profile installed are not listed here: a profile lists only the mods it was given.";
    UNDO_INSTALLED = "Undo takes back installing {name}.";
    NOT_LAST = "{name} can’t be taken back from here: something changed in the mod list after it. Undo on the Mods page takes back the last change.";
    INSTALLED_TOAST = "Installed {name}";
    INSTALL_UNDONE = "Took back installing {name}.";
    VERSIONS_SECTION = "Versions";
    VERSIONS_COUNTS = "{n} Mods installed, {e} on";
    VERSIONS_NONE = "No Mods are installed yet.";
    VERSIONS_NOTE = "A Mod's own version is not read from its folder, and no earlier versions of the setup are kept yet, so there is nothing to revert to here. Undo takes back the last change to the mod list.";
    WORD_ENABLED = "Enabled";
    WORD_DISABLED = "Disabled";
    PRIORITY = "Priority {n} of {m}";
    ENABLE = "Enable";
    DISABLE = "Disable";
    MOVE_UP = "Move up";
    MOVE_DOWN = "Move down";
    MOVE_HOVER = "A higher place wins file conflicts with the Mods below it.";
    REMOVE = "Remove…";
    REMOVE_TITLE = "Remove this Mod?";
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
    GENERATED_OFF = "It is off. A new run keeps it off.";
    DELETE = "Delete…";
    DELETE_TITLE = "Delete the generated LOD?";
    DELETE_COST = "{name} leaves your mod list: its files move to the Instance's trash. The next LOD run makes it again, on top of the list and on.";
    DELETE_ACTION = "Delete";
    ENABLED_STATUS = "Mod enabled.";
    DISABLED_STATUS = "Mod disabled.";
    MOVED_STATUS = "Mod moved.";
    REMOVED_STATUS = "Mod removed.";
    REMOVED_WITH_LOD_STATUS = "Mod removed. The generated LOD used a Plugin from it and was removed too: generate it again on the LOD page.";
    UNDO_REMOVED_WITH_LOD = "Undo brings {name} back from the trash. The generated LOD stays removed: generate it again on the LOD page.";
    UNDO = "Undo";
    UNDO_HOVER = "Takes back the last change to the mod list.";
    UNDO_ENABLED = "Undo turns {name} off again.";
    UNDO_DISABLED = "Undo turns {name} back on, with its plugins as they were.";
    UNDO_MOVED = "Undo puts {name} back where it was.";
    UNDO_REMOVED = "Undo brings {name} back from the trash.";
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
});

const REMOVE_DIALOG: &str = "mods-remove";
/// The start of the change id of the toast that offers to take an install back; the Mod's name follows.
const INSTALL_CHANGE: &str = "mods-install:";
const GROUP_DIALOG: &str = "mods-group-delete";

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
    /// The groups of the list. They live in memory only: nothing stores them between runs yet (F-PROF-04).
    groups: Groups,
    /// Which Mods the page lists.
    filter: GroupFilter,
    /// The inline name field of a new or renamed group (no name dialog is drawn in the app yet).
    edit: Option<NameEdit>,
    /// The group the open Delete dialog names.
    asked_group: Option<String>,
    /// The enable changes a group switch still has to make, one command at a time.
    queue: VecDeque<(String, bool)>,
    /// The Test your setup tab and the tab strip's choice.
    pub(super) test: TestTab,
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
    Move,
    Remove,
    Undo,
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
            ttw: self.test.ttw
                || self
                    .state
                    .mods
                    .iter()
                    .any(|m| m.name == raul_ui_model::pages::home::TTW_MOD),
        }
    }

    fn command(&self, job: Job) -> Option<Command> {
        let i = self.state.instance.as_deref()?;
        let (name, to) = match (&self.target, job) {
            (_, Job::List | Job::Generated | Job::Addons | Job::Plugins | Job::Undo) => ("", 0),
            (Some((name, to)), _) => (name.as_str(), *to),
            (None, _) => return None,
        };
        Some(match job {
            Job::List => list_command(i),
            Job::Generated => generated_command(i),
            Job::Addons => addons_command(i),
            Job::Plugins => plugins_command(i),
            Job::Enable => enable_command(i, name),
            Job::Disable => disable_command(i, name),
            Job::Move => move_command(i, name, to),
            Job::Remove => remove_command(i, name),
            Job::Undo => undo_command(i),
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
            Job::Generated | Job::Addons | Job::Plugins => {}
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
        self.run(cx, Job::List);
        self.run(cx, Job::Generated);
        self.run(cx, Job::Addons);
        self.run(cx, Job::Plugins);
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
        if cx.shell.instance == self.state.instance || self.state.busy() {
            return;
        }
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
                        self.state.listed(profile, mods);
                        self.reveal();
                        self.read_facts();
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
                Job::Enable | Job::Disable | Job::Move | Job::Remove => {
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
                                    Job::Move => MOVED_STATUS,
                                    _ if with_lod => REMOVED_WITH_LOD_STATUS,
                                    _ => REMOVED_STATUS,
                                }
                                .to_owned(),
                            );
                            if let Some((name, _)) = &self.target {
                                let what = match job {
                                    Job::Enable => UNDO_ENABLED,
                                    Job::Disable => UNDO_DISABLED,
                                    Job::Move => UNDO_MOVED,
                                    _ if with_lod => UNDO_REMOVED_WITH_LOD,
                                    _ => UNDO_REMOVED,
                                }
                                .replace("{name}", name);
                                if matches!(job, Job::Enable | Job::Disable | Job::Move) {
                                    self.state.undoable(what);
                                } else {
                                    self.state.undoable_removal(what, name);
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
        cx.dialogs.open(
            Dialog::confirm(REMOVE_DIALOG, title, cost.replace("{name}", name), action)
                .with_command(remove_command(instance, name).shown())
                .danger(),
        );
    }

    /// Undo for the last change of the list, with what it would take back; not shown when there is nothing to undo.
    fn undo_row(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, instance: &str) {
        let Some(line) = self.state.undo.clone() else {
            return;
        };
        let can = !self.state.busy();
        let mut clicked = false;
        ui.horizontal_wrapped(|ui| {
            clicked = ui
                .add_enabled_ui(can, |ui| {
                    widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Undo), UNDO)
                })
                .inner
                .on_hover_text(UNDO_HOVER)
                .on_hover_text(undo_command(instance).shown())
                .clicked();
            ui.add(egui::Label::new(RichText::new(&line).color(t.muted.color())).wrap());
        });
        ui.add_space(8.0);
        if clicked {
            self.run(cx, Job::Undo);
        }
    }

    /// The Mods as the groups model sees them. `changeable` keeps only the ones a switch can turn on or off; a
    /// search or a filter leaves out separators.
    fn model_rows(&self, changeable: bool) -> Vec<ModRow> {
        let hide_separators = self.filtering();
        self.state
            .mods
            .iter()
            .filter(|m| (!changeable || m.changeable()) && !(hide_separators && m.separator))
            .filter(|m| m.name != TTW_MOD)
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
        self.groups.sections(
            &self.model_rows(false),
            self.filter,
            self.state.query.trim(),
            |r| needs.contains(&r.name),
        )
    }

    /// The group switch: every Mod of the group goes on, or all go off when they all were on. The changes run one
    /// after another through the page's own enable and disable commands.
    fn toggle_group(&mut self, group: &str) {
        let rows = self.model_rows(true);
        let changes = self.groups.toggle_group(&rows, group);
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

    /// Drops a Mod into a group: it goes last among the group's members.
    fn drop_mod(&mut self, name: &str, group: &str) {
        // The group is one of the sections just drawn, so it exists.
        let _ = self.groups.move_member(name, group, usize::MAX);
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
    fn finish_edit(&mut self) {
        let Some(edit) = &mut self.edit else { return };
        let done = match &edit.target {
            None => self.groups.create(&edit.text),
            Some(from) => self.groups.rename(from, &edit.text),
        };
        match done {
            Err(GroupError::Name(e)) => edit.error = e.text(Named::Group),
            Ok(_) | Err(_) => self.edit = None,
        }
    }

    /// The search field, the filter with its counts (F-MODS-02), and what they hide (UI-RULES T7).
    /// Whether the exact setup in the list passed a stability test, by the record the shell shares.
    fn known_stable(&self) -> bool {
        self.test
            .stability
            .is_known_stable(&raul_core::stability::signature(&self.setup()))
    }

    /// The Versions tab: what is real. The installed Mods and their count, and Undo; the Profile's earlier versions and
    /// a Mod's own version are not recorded anywhere yet, and nothing is invented for them.
    fn versions_tab(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some(instance) = self.state.instance.clone() else {
            ui.label(NO_INSTANCE);
            return;
        };
        widgets::section_header(ui, VERSIONS_SECTION);
        let line = if self.state.mods.is_empty() {
            VERSIONS_NONE.to_owned()
        } else {
            VERSIONS_COUNTS
                .replace("{n}", &self.state.mod_count().to_string())
                .replace("{e}", &self.state.enabled_count().to_string())
        };
        widgets::card(ui, |ui| {
            ui.label(line);
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(VERSIONS_NOTE).color(t.muted.color())).wrap());
        });
        ui.add_space(12.0);
        self.undo_row(ui, cx, t, &instance);
    }

    fn search(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        ui.horizontal_wrapped(|ui| {
            egui::Frame::new()
                .fill(t.raise2.color())
                .corner_radius(widgets::sizes::BUTTON_HEIGHT / 2.0)
                .inner_margin(egui::Margin::symmetric(16, 0))
                .show(ui, |ui| {
                    ui.set_height(widgets::sizes::BUTTON_HEIGHT);
                    ui.set_width(240.0);
                    ui.horizontal_centered(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        magnifier(ui, rect.center(), t);
                        let width = ui.available_width();
                        ui.add_sized(
                            [width, 24.0],
                            egui::TextEdit::singleline(&mut self.state.query)
                                .hint_text(SEARCH_HINT)
                                .frame(egui::Frame::NONE)
                                .align(egui::Align2::LEFT_CENTER),
                        );
                    });
                });
            let all = self.state.mod_count();
            let on = self.state.enabled_count();
            let attention = self
                .state
                .mods
                .iter()
                .filter(|m| self.attention().contains(&m.name))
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
            if let Some(i) = segmented(ui, &labels, at) {
                self.filter = filters[i].0;
            }
        });
    }

    /// The name field of a new group (above the cards) or of the group being renamed (inside its card).
    fn name_field(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let Some(edit) = &mut self.edit else { return };
        let renaming = edit.target.is_some();
        let (mut confirm, mut cancel) = (false, false);
        ui.horizontal_wrapped(|ui| {
            let field = ui.add(
                egui::TextEdit::singleline(&mut edit.text)
                    .hint_text(GROUP_NAME_HINT)
                    .char_limit(NAME_MAX)
                    .desired_width(220.0),
            );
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
            ui.label(RichText::new(error).color(t.err.color()));
        }
        if confirm {
            self.finish_edit();
        } else if cancel {
            self.edit = None;
        }
    }

    /// The list as one card per group (F-MODS-06): a header with the group's name, its count, its switch, its menu
    /// and its chevron, then a row per Mod. A row shows its grip, place, the box that turns the Mod on or off at once
    /// (reversible, so it does not ask), its name and a tag; a click on the row folds its details open below it.
    /// Dragging a row's grip onto another card moves the Mod into that group (F-MODS-09).
    fn list(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, instance: &str) {
        if self.edit.as_ref().is_some_and(|e| e.target.is_none()) {
            widgets::card(ui, |ui| self.name_field(ui, t));
        }
        let sections = self.sections();
        let query = self.state.query.trim().to_lowercase();
        let extras = self.filter == GroupFilter::All;
        let shown_builtin = extras && self.builtin_card(ui, t, &query);
        let shown_ttw = extras && self.ttw_card(ui, cx, t, instance, &query);
        if sections.is_empty() && !shown_builtin && !shown_ttw {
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
            return;
        }
        if sections.is_empty() {
            return;
        }
        if self.filtering() {
            let shown: usize = sections.iter().map(|s| s.rows.len()).sum();
            let line = SHOWING
                .replace("{n}", &shown.to_string())
                .replace("{m}", &self.state.mods.len().to_string());
            ui.label(RichText::new(line).color(t.muted.color()));
            ui.add_space(4.0);
        }
        for s in &sections {
            // The frame is nearly clear: a drop zone with no styling of its own would paint over the card.
            let frame = egui::Frame::new()
                .fill(egui::Color32::from_black_alpha(1))
                .corner_radius(widgets::sizes::CARD_RADIUS);
            let (_, dropped) = ui.dnd_drop_zone::<Drag, _>(frame, |ui| {
                widgets::card(ui, |ui| self.group_card(ui, cx, t, instance, s));
            });
            // A drop on a row has been taken by the row; a drop elsewhere on the card is this one's.
            match dropped.map(|d| (*d).clone()).or_else(|| self.landed.take()) {
                // Dropped on the card, not on a row: the Mod goes last in the group.
                Some(Drag::Mod(name)) => self.drop_mod(&name, &s.title),
                Some(Drag::Group(name)) => self.drop_group(&name, &s.title),
                None => {}
            }
        }
        if let Some(Drag::Group(name)) = egui::DragAndDrop::payload::<Drag>(ui.ctx()).as_deref() {
            drag_label(ui, name, t);
        }
    }

    /// Drops the group `name` onto the card of `onto`: it takes that card's place, and the ones between shift. A drop
    /// on itself, or on the bucket of Mods without a group (which is always last), changes nothing there.
    fn drop_group(&mut self, name: &str, onto: &str) {
        if name == onto {
            return;
        }
        let to = self
            .groups
            .list()
            .iter()
            .position(|g| g.name == onto)
            .unwrap_or(usize::MAX);
        let _ = self.groups.move_group_to(name, to);
    }

    /// The "Built into the engine" card: the script extenders the engine carries, from its own capabilities file.
    /// Returns whether it was drawn: not with no extenders, nor when the search matches none of them.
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
            widgets::header_count(ui, &head.rect, rows.len(), t);
            widgets::header_hint(ui, &head.rect, BUILTIN_INFO);
            if head.clicked() && query.is_empty() {
                self.builtin_open = !self.builtin_open;
            }
            if !open {
                return;
            }
            ui.spacing_mut().item_spacing.y = widgets::sizes::ROWS_GAP;
            for b in &rows {
                let sub = if b.complete() {
                    COMMANDS_DONE.replace("{m}", &b.total.to_string())
                } else {
                    COMMANDS_PART
                        .replace("{n}", &b.implemented.to_string())
                        .replace("{m}", &b.total.to_string())
                };
                widgets::Row {
                    title: &b.name,
                    sub: Some(&sub),
                    selected: false,
                }
                .show(ui, |ui| {
                    if b.complete() {
                        tag(ui, Tone::Ok, BUILT_IN);
                    } else {
                        tag(ui, Tone::Info, IN_PROGRESS);
                    }
                });
            }
        });
        true
    }

    /// The pinned Tale of Two Wastelands row: on or off with the switch, Bundle, its version, and what the Instance
    /// says about it; "Not added" with Add… while the Mod is not in the list. Returns whether it was drawn.
    fn ttw_card(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
        query: &str,
    ) -> bool {
        let _ = instance;
        if !query.is_empty() && !TTW_NAME.to_lowercase().contains(query) {
            return false;
        }
        let Some(m) = self.state.mods.iter().find(|m| m.name == TTW_MOD).cloned() else {
            let mut add = false;
            widgets::card(ui, |ui| {
                widgets::Row {
                    title: TTW_NAME,
                    sub: Some(TTW_SUB),
                    selected: false,
                }
                .show(ui, |ui| {
                    add = widgets::small_button_icon(
                        ui,
                        ButtonKind::Primary,
                        Some(Icon::Plus),
                        TTW_ADD,
                    )
                    .clicked();
                    tag(ui, Tone::Neutral, TTW_NOT_ADDED);
                });
            });
            if add {
                cx.shell.go_to = Some(View::Flow(Flow::Ttw));
            }
            return true;
        };
        let busy = self.state.busy();
        let open = self.state.selected.as_deref() == Some(TTW_MOD);
        let facts = self.facts.get(TTW_MOD).cloned();
        let mut toggled = None;
        let mut clicked = false;
        widgets::card(ui, |ui| {
            let response = widgets::fold_row(
                ui,
                TTW_NAME,
                open,
                |ui| {
                    crate::icons::show(ui, Icon::Pin, 16.0, t.muted.color());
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
                    crate::icons::show(ui, Icon::Ttw, 20.0, t.text.color());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        chevron(ui, rect.center(), open, t);
                        if let Some(v) = facts.as_ref().and_then(|f| f.version.as_deref()) {
                            ui.label(RichText::new(v).monospace().color(t.muted.color()));
                        }
                        if !m.installed {
                            tag(ui, Tone::Warn, TAG_MISSING);
                        }
                        tag(ui, Tone::Neutral, TTW_BUNDLE);
                        painted_name(ui, TTW_NAME, if m.enabled { t.text } else { t.muted });
                    });
                },
                |ui| ttw_facts(ui, t, facts.as_ref()),
            );
            clicked = response.clicked();
        });
        if clicked {
            if open {
                self.state.selected = None;
            } else {
                self.state.select(TTW_MOD);
            }
        }
        if let Some(on) = toggled {
            let job = if on { Job::Enable } else { Job::Disable };
            self.change(cx, job, TTW_MOD.to_owned(), 0);
        }
        true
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
            self.group_head_moves(ui, &head, &s.title);
        }
        if self.focus_due(ui, &s.title) {
            head.request_focus();
        }
        self.group_controls(ui, cx, t, s, rect);
        if head.clicked() && !self.filtering() {
            let _ = self.groups.set_open(&s.title, !s.open);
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
        for row in &s.rows {
            let Some(m) = self.state.mods.iter().find(|m| m.name == row.name).cloned() else {
                continue;
            };
            let open = self.state.selected.as_deref() == Some(m.name.as_str());
            let facts = self.facts.get(&m.name).cloned();
            let needs = self.needs.get(&m.name).cloned();
            let shown = Shown {
                facts: facts.as_ref(),
                needs: needs.as_ref(),
            };
            let response = widgets::fold_row(
                ui,
                &m.name,
                open,
                |ui| mod_header(ui, t, &m, &shown, open, busy, &mut toggled),
                |ui| self.detail(ui, cx, t, instance, &m),
            );
            if response.clicked() {
                clicked = Some(m.name.clone());
            }
            if self.focus_due(ui, &m.name) {
                response.request_focus();
            }
            if let Some(drop) = self.row_drop(&response, &m, &s.title) {
                moved = Some(drop);
            }
            if let Some(to) = self.row_key_move(ui, &response, &m) {
                moved = Some((m.name.clone(), to));
            }
        }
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
            self.change(cx, Job::Move, name, to);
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
        if let Some(group) = self
            .groups
            .list()
            .iter()
            .find(|g| g.members.contains(&name))
            .map(|g| g.name.clone())
        {
            let _ = self.groups.set_open(&group, true);
        }
        self.state.selected = Some(name);
    }

    /// A Mod was installed: the list is read again, the Mod is opened, the group the person chose takes it, and a
    /// toast says so with Undo.
    fn installed(&mut self, cx: &mut PageCx<'_>, installed: &Installed, group: Option<String>) {
        let name = installed.name.clone();
        if let Some(group) = group {
            let _ = self.groups.move_member(&name, &group, usize::MAX);
        }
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

    /// The empty profile: what it has, what the engine carries, and the way to its first Mod.
    fn empty(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, instance: &str) {
        let profile = self.state.profile.clone().unwrap_or_default();
        widgets::card(ui, |ui| {
            ui.label(RichText::new(EMPTY_TITLE.replace("{profile}", &profile)).strong());
            ui.add(egui::Label::new(RichText::new(EMPTY_BODY).color(t.muted.color())).wrap());
            if self.install.can_open()
                && widgets::button_icon(
                    ui,
                    ButtonKind::Primary,
                    Some(Icon::Plus),
                    install_panel::INSTALL,
                )
                .clicked()
            {
                self.install.open(instance);
            }
        });
        ui.add_space(8.0);
        self.builtin_card(ui, t, "");
        self.ttw_card(ui, cx, t, instance, "");
    }

    /// What is dropped on the row of `m` in the group `group`: a Mod takes the row's place in the list and joins the
    /// group (returned as the Mod and its new place); a group is left for the card to take.
    fn row_drop(
        &mut self,
        response: &egui::Response,
        m: &ModEntry,
        group: &str,
    ) -> Option<(String, usize)> {
        match response.dnd_release_payload::<Drag>().as_deref() {
            Some(Drag::Mod(dragged)) if *dragged != m.name && m.changeable() => {
                let _ = self.groups.move_member(dragged, group, usize::MAX);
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
        self.focus_next = Some((m.name.clone(), ui.ctx().cumulative_pass_nr()));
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
    fn group_head_moves(&mut self, ui: &mut egui::Ui, head: &egui::Response, name: &str) {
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
                && self
                    .groups
                    .move_group(name, if up { -1 } else { 1 })
                    .unwrap_or(false)
            {
                self.focus_next = Some((name.to_owned(), ui.ctx().cumulative_pass_nr()));
            }
        }
    }

    /// The group's "⋯" menu: Rename, Move up, Move down and Delete.
    fn group_menu(&mut self, cx: &mut PageCx<'_>, button: &egui::Response, group: &str) {
        let at = self.groups.list().iter().position(|g| g.name == group);
        let last = self.groups.list().len().saturating_sub(1);
        egui::Popup::menu(button).show(|ui| {
            if crate::widgets::button(ui, crate::widgets::ButtonKind::Ghost, grouping::MENU_RENAME)
                .clicked()
            {
                self.start_edit(Some(group.to_owned()));
            }
            if ui
                .add_enabled(
                    at.is_some_and(|i| i > 0),
                    egui::Button::new(grouping::MENU_MOVE_UP),
                )
                .clicked()
            {
                let _ = self.groups.move_group(group, -1);
            }
            if ui
                .add_enabled(
                    at.is_some_and(|i| i < last),
                    egui::Button::new(grouping::MENU_MOVE_DOWN),
                )
                .clicked()
            {
                let _ = self.groups.move_group(group, 1);
            }
            if ui
                .button(grouping::MENU_DELETE)
                .on_hover_text(grouping::MENU_DELETE_HINT)
                .clicked()
            {
                self.asked_group = Some(group.to_owned());
                cx.dialogs.open(
                    Dialog::confirm(
                        GROUP_DIALOG,
                        grouping::delete_title(group),
                        grouping::DELETE_BODY,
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
            .spacing([24.0, 6.0])
            .show(ui, |ui| {
                for (label, lines) in rows {
                    ui.label(RichText::new(label).color(t.muted.color()));
                    ui.vertical(|ui| {
                        for line in lines {
                            if label == DETAIL_PLUGINS {
                                ui.label(RichText::new(line).monospace());
                            } else {
                                ui.add(egui::Label::new(line).wrap());
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        ui.add_space(6.0);
    }

    /// What can be done with the open Mod: its facts, its changes, and the generated treatment.
    #[allow(clippy::too_many_lines)] // one panel: the Mod's facts, its changes, and the generated treatment
    fn detail(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        instance: &str,
        m: &ModEntry,
    ) {
        self.facts_grid(ui, t, m);
        ui.horizontal_wrapped(|ui| {
            if m.enabled {
                super::home::mark(ui, t, Mark::Ok, WORD_ENABLED);
            } else {
                super::home::mark(ui, t, Mark::Unset, WORD_DISABLED);
            }
            let priority = PRIORITY
                .replace("{n}", &m.position.to_string())
                .replace("{m}", &self.state.mods.len().to_string());
            ui.label(RichText::new(priority).color(t.muted.color()));
        });
        ui.add_space(4.0);
        if !m.changeable() {
            return;
        }
        let busy = self.state.busy();
        let mut next = None;
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!busy, |ui| {
                let toggle = if m.enabled { DISABLE } else { ENABLE };
                if small_button(ui, ButtonKind::Ghost, toggle).clicked() {
                    next = Some((if m.enabled { Job::Disable } else { Job::Enable }, 0));
                }
            });
            for (label, up) in [(MOVE_UP, true), (MOVE_DOWN, false)] {
                let to = self.state.step(&m.name, up);
                let r = ui
                    .add_enabled_ui(!busy && to.is_some(), |ui| {
                        small_button(ui, ButtonKind::Ghost, label)
                    })
                    .inner
                    .on_hover_text(MOVE_HOVER);
                if r.clicked()
                    && let Some(to) = to
                {
                    next = Some((Job::Move, to));
                }
            }
        });
        if let Some((job, to)) = next {
            self.change(cx, job, m.name.clone(), to);
        }
        ui.add_space(8.0);
        match &m.generated {
            Some(g) => {
                if let Some(stale) = g.stale {
                    ui.horizontal_wrapped(|ui| {
                        let (tone, word) = match stale {
                            Staleness::Must => (Tone::Err, STALE_MUST),
                            Staleness::May => (Tone::Warn, STALE_MAY),
                        };
                        tag(ui, tone, word);
                        if let Some(why) = &g.stale_reason {
                            ui.label(RichText::new(why).color(t.muted.color()));
                        }
                    });
                    ui.label(RichText::new(STALE_ADVICE).color(t.muted.color()));
                    ui.add_space(4.0);
                }
                ui.horizontal_wrapped(|ui| {
                    icon(ui, t, Mark::Info);
                    ui.add(
                        egui::Label::new(
                            RichText::new(if g.legacy {
                                GENERATED_LEGACY
                            } else {
                                GENERATED_NOTE
                            })
                            .color(t.muted.color()),
                        )
                        .wrap(),
                    );
                });
                if !m.enabled {
                    ui.label(RichText::new(GENERATED_OFF).color(t.muted.color()));
                }
                if let Some(v) = &g.version {
                    ui.label(
                        RichText::new(GENERATED_VERSION.replace("{v}", v)).color(t.muted.color()),
                    );
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let regenerate = small_button(ui, ButtonKind::Ghost, REGENERATE)
                        .on_hover_text(REGENERATE_HOVER)
                        .clicked();
                    let link = ui.link(OPEN_LOD).clicked();
                    if regenerate || link {
                        cx.shell.go_to = Some(View::Page(PageId::Lod));
                    }
                });
                // On its own line: a disabled button is a scope of its own, which does not wrap with the others.
                if ui
                    .add_enabled_ui(!busy, |ui| small_button(ui, ButtonKind::Danger, DELETE))
                    .inner
                    .clicked()
                {
                    self.ask_remove(cx, instance, &m.name, true);
                }
            }
            None => {
                if ui
                    .add_enabled_ui(!busy, |ui| small_button(ui, ButtonKind::Danger, REMOVE))
                    .inner
                    .clicked()
                {
                    self.ask_remove(cx, instance, &m.name, false);
                }
            }
        }
    }
}

/// What the open Tale of Two Wastelands row says: what it is, its plugins, size and install day from the Instance, and
/// what turning it off does.
fn ttw_facts(ui: &mut egui::Ui, t: &Tokens, facts: Option<&ModFacts>) {
    let label = |ui: &mut egui::Ui, text: &str| {
        ui.label(RichText::new(text).color(t.muted.color()));
    };
    egui::Grid::new("ttw-facts")
        .num_columns(2)
        .spacing([24.0, 6.0])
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
                ui.label(raul_ui_model::pages::mods::size_text(f.size));
                ui.end_row();
                if let Some(ms) = f.installed_ms {
                    label(ui, DETAIL_INSTALLED);
                    ui.label(raul_ui_model::pages::mods::date_text(ms));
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
            ui.label(RichText::new(v).monospace().color(t.muted.color()));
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
                    ui.label(RichText::new(name).color(t.text.color()));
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

/// The grip a row is dragged by: six dots; while dragged, the Mod's name goes with the pointer.
fn grip(ui: &mut egui::Ui, t: &Tokens, name: &str) {
    if ui.ctx().is_being_dragged(drag_id(name)) {
        ui.label(RichText::new(name).color(t.text.color()));
        return;
    }
    let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), egui::Sense::hover());
    for col in [-3.0, 3.0] {
        for row in [-5.0, 0.0, 5.0] {
            ui.painter()
                .circle_filled(rect.center() + egui::vec2(col, row), 1.2, t.muted.color());
        }
    }
}

/// A magnifying glass at `centre`.
pub(crate) fn magnifier(ui: &egui::Ui, centre: egui::Pos2, t: &Tokens) {
    let stroke = egui::Stroke::new(1.6, t.muted.color());
    let lens = centre + egui::vec2(-1.5, -1.5);
    ui.painter().circle_stroke(lens, 4.5, stroke);
    ui.painter().line_segment(
        [lens + egui::vec2(3.2, 3.2), centre + egui::vec2(6.0, 6.0)],
        stroke,
    );
}

/// A chevron at `centre`: pointing right when folded, down when open.
pub(super) fn chevron(ui: &egui::Ui, centre: egui::Pos2, open: bool, t: &Tokens) {
    let d = 4.0;
    let points = if open {
        [
            centre + egui::vec2(-d, -d / 2.0),
            centre + egui::vec2(0.0, d / 2.0),
            centre + egui::vec2(d, -d / 2.0),
        ]
    } else {
        [
            centre + egui::vec2(-d / 2.0, -d),
            centre + egui::vec2(d / 2.0, 0.0),
            centre + egui::vec2(-d / 2.0, d),
        ]
    };
    ui.painter().add(egui::Shape::line(
        points.to_vec(),
        egui::Stroke::new(1.8, t.muted.color()),
    ));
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

    fn palette_task(&mut self, task: &Task, _cx: &mut PageCx<'_>) -> bool {
        match task {
            Task::InstallMod => {
                self.test.state.tab = Tab::ModList;
                if self.install.state.phase == InstallPhase::Closed
                    && let Some(instance) = self.state.instance.clone()
                {
                    self.install.open(&instance);
                }
                true
            }
            Task::RunStabilityTest => {
                self.test.state.tab = Tab::TestSetup;
                self.test.autostart = true;
                true
            }
            Task::RunBenchmark => {
                self.test.state.tab = Tab::TestSetup;
                self.test.autostart_bench = true;
                true
            }
            Task::OpenMod(name) => {
                self.test.state.tab = Tab::ModList;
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
        self.test.stability = state.stability();
        self.test.bench = state.benchmark();
    }

    fn capture(&self, state: &mut crate::store::AppState) {
        state.set_benchmark(self.test.bench.clone());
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
    fn tools(&mut self, ui: &mut egui::Ui, _cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        if self.test.state.tab != Tab::ModList {
            return;
        }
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
            self.install.open(&instance);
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
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let back = self.visits.returned(ui.ctx());
        self.follow_instance(cx);
        if back && self.state.phase == Phase::Listed {
            self.read(cx);
        }
        self.take_answers(cx);
        if let Some(known) = &cx.shell.stability {
            self.test.stability.clone_from(known);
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
            && let (Answer::Confirmed, Some(name)) = (answer, self.asked_group.take())
        {
            let _ = self.groups.delete(&name);
        }
        self.run_queue(cx);
        if !self.queue.is_empty() {
            ui.ctx().request_repaint();
        }
        if let Some(tab) = self.test.strip(ui) {
            self.test.state.tab = tab;
        }
        ui.add_space(12.0);
        if self.test.state.tab == Tab::TestSetup {
            let setup = self.setup();
            let profile = self.state.profile.clone();
            self.test.ui(
                ui,
                cx,
                &setup,
                self.state.instance.clone().as_deref(),
                profile.as_deref(),
            );
            return;
        }
        if self.test.state.tab == Tab::Versions {
            self.versions_tab(ui, cx, &t);
            return;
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
            error_block(ui, &t, &e, Some(&p.cause));
            ui.add_space(12.0);
        }
        let groups: Vec<String> = self.groups.list().iter().map(|g| g.name.clone()).collect();
        self.install.ui(ui.ctx(), cx, &t, &instance, &groups);
        ui.add_space(12.0);
        self.undo_row(ui, cx, &t, &instance);
        if self.state.phase == Phase::Loading && self.state.mods.is_empty() {
            waiting(ui, &t, READING, &list_command(&instance));
            return;
        }
        if self.state.mods.is_empty() {
            self.empty(ui, cx, &t, &instance);
            return;
        }
        self.search(ui, &t);
        ui.add_space(12.0);
        self.list(ui, cx, &t, &instance);
    }

    /// Work the page does whichever page is open: taking the answers of its jobs and of the install, so an install
    /// that ends while another page shows is not lost, and the Undo of its toast.
    fn background(&mut self, cx: &mut PageCx<'_>) {
        self.take_answers(cx);
        self.take_facts(cx);
        let done = self.install.background(cx);
        if let Some((installed, group)) = done.installed {
            self.installed(cx, &installed, group);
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
    let names = [
        "Sample Bug Fixes",
        "Sample Stutter Fix",
        "Sample Crash Patch",
        "Sample Texture Pack",
        "Sample Weather",
        "Sample Interface",
        "Sample Weapons",
        "Sample Armour",
        "Sample Radio",
        "Sample Lighting",
        "Sample Quest Pack",
        "Sample Companions",
    ];
    let mut mods = entries(&names);
    for i in [5, 9, 11] {
        mods[i].enabled = false;
    }
    let mut state = State::default();
    state.listed("Beautiful".to_owned(), mods);
    state.instance = Some(INSTANCE.to_owned());
    let group = |name: &str, members: &[&str], open: bool| grouping::Group {
        name: name.to_owned(),
        members: members.iter().map(|m| (*m).to_owned()).collect(),
        open,
    };
    Mods {
        groups: Groups::new(vec![
            group(
                "Fixes",
                &[
                    "Sample Bug Fixes",
                    "Sample Stutter Fix",
                    "Sample Crash Patch",
                ],
                false,
            ),
            group(
                "Textures",
                &["Sample Texture Pack", "Sample Weather", "Sample Interface"],
                true,
            ),
            group(
                "Gameplay",
                &["Sample Weapons", "Sample Armour", "Sample Radio"],
                false,
            ),
        ]),
        ..Mods::with(state)
    }
}

/// [`demo_list`] with a recorded passing stability test for exactly this setup.
fn demo_list_tested() -> Mods {
    let mut page = demo_list();
    let sig = raul_core::stability::signature(&page.setup());
    page.test.stability.record_pass(
        sig,
        "80 places, 40 min, 0 hitches".to_owned(),
        1_700_000_000,
    );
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

/// [`listed`] with its Mods in groups: one unfolded, one folded, one empty, and one Mod left over.
fn grouped_fixture(name: &'static str, state: State) -> Fixture {
    let group = |name: &str, members: &[&str], open: bool| grouping::Group {
        name: name.to_owned(),
        members: members.iter().map(|m| (*m).to_owned()).collect(),
        open,
    };
    let mut f = fixture(name, state);
    f.page = Box::new(Mods {
        groups: Groups::new(vec![
            group(
                "Textures",
                &["Sample Texture Pack", "Sample Interface"],
                true,
            ),
            group("Gameplay", &["Sample Weapons", "Sample Radio"], false),
            group("Fixes", &[], true),
        ]),
        ..Mods::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..listed()
        })
    });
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

/// The states the snapshot tests render (UI-RULES S1).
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
    let mut changing = selected.clone();
    changing.changing();
    let mut undoable = selected.clone();
    undoable.undoable(UNDO_DISABLED.replace("{name}", "Sample Weapons"));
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
    asking.asking(vec![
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
    ]);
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
        install_fixture("install-choosing", listed(), choosing),
        install_fixture("install-installing", listed(), installing),
        install_fixture("install-questions", listed(), asking),
        install_fixture("install-review", listed(), review),
        install_fixture("install-failed", listed(), install_failed),
        install_fixture("install-damaged", listed(), damaged),
        install_fixture("install-stopped", listed(), stopped),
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
        fixture("undo-available", undoable),
        fixture("error", failed),
        fixture("long-text", long_text),
        fixture("large-list", large_list),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_pill_fact_follows_the_stability_record_of_this_exact_setup() {
        let mut page = grouped();
        assert_eq!(page.nav_facts().known_stable, Some(false));
        let sig = raul_core::stability::signature(&page.setup());
        page.test.stability.record_pass(sig, "ok".into(), 1);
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
        page.install.open(INSTANCE);
        assert!(!page.install.can_open());
    }

    #[test]
    fn the_header_counts_the_mods_and_the_enabled_ones() {
        let page = Mods::with(listed());
        assert_eq!(page.state_line(), "5 of 6 on");
        let mut one = State::default();
        one.listed("Default".into(), entries(&["Only"]));
        assert_eq!(Mods::with(one).state_line(), "1 of 1 on");
        assert_eq!(Mods::default().state_line(), STATE_NO_INSTANCE);
    }

    fn grouped() -> Mods {
        let mut page = Mods::with(listed());
        page.groups = Groups::new(vec![grouping::Group {
            name: "Textures".to_owned(),
            members: vec![
                "Sample Texture Pack".to_owned(),
                "Sample Weapons".to_owned(),
            ],
            open: true,
        }]);
        page
    }

    #[test]
    fn the_group_switch_queues_the_changes_the_model_names() {
        let mut page = grouped();
        page.state.mods[1].enabled = false;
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
    fn a_dropped_row_moves_into_the_group_and_out_of_the_other() {
        let mut page = grouped();
        page.groups
            .create("Gameplay")
            .expect("a new group name is accepted");
        page.drop_mod("Sample Weapons", "Gameplay");
        assert_eq!(page.groups.group_of("Sample Weapons"), Some("Gameplay"));
        assert_eq!(
            page.groups.group_of("Sample Texture Pack"),
            Some("Textures")
        );
        page.drop_mod("Sample Weapons", grouping::UNGROUPED);
        assert_eq!(page.groups.group_of("Sample Weapons"), None);
    }

    #[test]
    fn the_name_field_creates_and_renames_and_names_a_taken_name() {
        let mut page = grouped();
        page.start_edit(None);
        "gameplay".clone_into(&mut page.edit.as_mut().unwrap().text);
        page.finish_edit();
        assert!(page.edit.is_none());
        page.start_edit(Some("gameplay".to_owned()));
        "Textures".clone_into(&mut page.edit.as_mut().unwrap().text);
        page.finish_edit();
        assert_eq!(
            page.edit.as_ref().unwrap().error,
            Some("A group with that name exists.")
        );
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
