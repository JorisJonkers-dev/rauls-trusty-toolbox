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
use raul_ui_model::pages::mods::{
    GeneratedList, GeneratedRow, ModEntry, Phase, Problem, StaleRow, Staleness, State,
    addons_command, disable_command, enable_command, generated_command, list_command, move_command,
    parse_addons, parse_generated, parse_list, remove_command, undo_command,
};
use raul_ui_model::pages::mods_install::{self as install_model, Installed, Phase as InstallPhase};
use raul_ui_model::pages::mods_test::Tab;
use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::{Attention, PageId, Severity, View};
use raul_ui_model::wizard::{FomodOption, FomodQuestion, FomodWizard, GroupRule, OptionKind};
use raul_ui_service::Output;
use raul_ui_service::dto::RollbackReport;
use std::collections::{HashSet, VecDeque};

crate::texts!(TEXTS {
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_LOADING = "Reading the mod list";
    STATE_EMPTY = "No Mods";
    STATE_LISTED = "{n} Mods, {e} enabled";
    STATE_LISTED_ONE = "1 Mod, {e} enabled";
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
            (_, Job::List | Job::Generated | Job::Addons | Job::Undo) => ("", 0),
            (Some((name, to)), _) => (name.as_str(), *to),
            (None, _) => return None,
        };
        Some(match job {
            Job::List => list_command(i),
            Job::Generated => generated_command(i),
            Job::Addons => addons_command(i),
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
            Job::Generated | Job::Addons => {}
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
                    Ok((profile, mods)) => self.state.listed(profile, mods),
                    Err(why) => self.state.failed(problem(&LIST_FAILED, why)),
                },
                Job::Addons => self.state.mark_addons(addon_names(&result)),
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
                        if matches!(r.kind.as_str(), "mods" | "lifecycle") {
                            cx.shell.status = Some(UNDONE_STATUS.to_owned());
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
                    && (!m.installed || m.generated.as_ref().is_some_and(|g| g.stale.is_some()))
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
        if sections.is_empty() {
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
            let (_, dropped) = ui.dnd_drop_zone::<String, _>(frame, |ui| {
                widgets::card(ui, |ui| self.group_card(ui, cx, t, instance, s));
            });
            if let Some(name) = dropped {
                self.drop_mod(&name, &s.title);
            }
        }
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
        for row in &s.rows {
            let Some(m) = self.state.mods.iter().find(|m| m.name == row.name).cloned() else {
                continue;
            };
            let open = self.state.selected.as_deref() == Some(m.name.as_str());
            let response = widgets::fold_row(
                ui,
                &m.name,
                open,
                |ui| mod_header(ui, t, &m, open, busy, &mut toggled),
                |ui| self.detail(ui, cx, t, instance, &m),
            );
            if response.clicked() {
                clicked = Some(m.name.clone());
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

/// The header of a Mod's row: its place, the box, the name, the tag, and the chevron. `toggled` takes the box's
/// change.
fn mod_header(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: &ModEntry,
    open: bool,
    busy: bool,
    toggled: &mut Option<(String, bool)>,
) {
    ui.dnd_drag_source(drag_id(&m.name), m.name.clone(), |ui| {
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
        mod_tag(ui, m);
        let text = if m.separator || !m.enabled {
            t.muted
        } else {
            t.text
        };
        let mut job = egui::text::LayoutJob::simple_singleline(
            m.name.clone(),
            egui::FontId::proportional(theme::base(ui.ctx())),
            text.color(),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(ui.available_width().max(1.0));
        let galley = ui.painter().layout_job(job);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().max(1.0), galley.size().y),
            egui::Sense::hover(),
        );
        ui.painter()
            .galley(egui::pos2(rect.left(), rect.top()), galley, text.color());
        response.on_hover_text(&m.name);
    });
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

/// The tag after a name: Generated, Made by raul, Separator, Folder missing, or Managed by the game.
fn mod_tag(ui: &mut egui::Ui, m: &ModEntry) {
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
            severity: Severity::Warning,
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
                self.test.state.tab = Tab::ModList;
                if self.install.state.phase == InstallPhase::Closed {
                    self.install
                        .state
                        .open(install_panel::downloads(cx.shell.home.as_deref(), 8));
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
                if self.state.mods.iter().any(|m| &m.name == name) {
                    self.state.selected = Some(name.clone());
                }
                true
            }
            _ => false,
        }
    }

    // The known stable setups are read here for the tab's chip, and not handed back: Home owns the record, a pass goes
    // to it through the shell, and a second copy written at the end of each frame would undo its changes.
    fn restore(&mut self, state: &crate::store::AppState) {
        self.test.restore(state);
    }

    fn capture(&self, state: &mut crate::store::AppState) {
        self.test.capture(state);
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        self.test.background(cx);
    }

    fn holds_profile(&self) -> bool {
        self.test.running()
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
                1 => STATE_LISTED_ONE.replace("{e}", &s.enabled_count().to_string()),
                n => STATE_LISTED
                    .replace("{n}", &n.to_string())
                    .replace("{e}", &s.enabled_count().to_string()),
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
        if self.test.state.tab != Tab::ModList || self.state.instance.is_none() {
            return;
        }
        // The layout runs right to left: the primary pill comes first.
        if widgets::bar_button(
            ui,
            self.install.can_open(),
            ButtonKind::Primary,
            Some(Icon::Plus),
            install_panel::INSTALL,
        )
        .clicked()
        {
            self.install.open(cx.shell.home.as_deref());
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
        if self.install.ui(ui, cx, &t, &instance).installed {
            self.read(cx);
        }
        ui.add_space(12.0);
        self.undo_row(ui, cx, &t, &instance);
        if self.state.phase == Phase::Loading && self.state.mods.is_empty() {
            waiting(ui, &t, READING, &list_command(&instance));
            return;
        }
        if self.state.mods.is_empty() {
            ui.label(RichText::new(EMPTY).color(t.muted.color()));
            return;
        }
        self.search(ui, &t);
        ui.add_space(12.0);
        self.list(ui, cx, &t, &instance);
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
    let choosing = install_model::State {
        phase: InstallPhase::Choosing,
        archive: "/users/player/Downloads/Sample Armour-1234.zip".to_owned(),
        found: vec![
            "/users/player/Downloads/Sample Armour-1234.zip".to_owned(),
            "/users/player/Downloads/Sample Retexture-77.7z".to_owned(),
        ],
        ..install_model::State::default()
    };
    let installing = install_model::State {
        phase: InstallPhase::Installing,
        ..choosing.clone()
    };
    let asking = install_model::State {
        phase: InstallPhase::Asking,
        questions: Some(FomodWizard::new(vec![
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
        ])),
        ..choosing.clone()
    };
    let done = install_model::State {
        phase: InstallPhase::Done,
        installed: Some(Installed {
            name: "Sample Armour".to_owned(),
            files: 14,
            plugins: vec!["Sample Armour.esp".to_owned()],
        }),
        ..choosing.clone()
    };
    let install_failed = install_model::State {
        phase: InstallPhase::Failed,
        problem: Some("install: refused: the archive has no files".to_owned()),
        ..choosing.clone()
    };
    vec![
        install_fixture("install-choosing", listed(), choosing),
        install_fixture("install-installing", listed(), installing),
        install_fixture("install-questions", listed(), asking),
        install_fixture("install-done", listed(), done),
        install_fixture("install-failed", listed(), install_failed),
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
        page.install.open(None);
        assert!(!page.install.can_open());
    }

    #[test]
    fn the_archives_offered_are_those_of_the_home_folder_given_and_none_without_one() {
        let home = nvmod_testkit::TempDir::new("install-home");
        let downloads = home.path().join("Downloads");
        std::fs::create_dir_all(&downloads).unwrap();
        std::fs::write(downloads.join("Example.zip"), b"x").unwrap();
        std::fs::write(downloads.join("notes.txt"), b"x").unwrap();
        assert_eq!(
            install_panel::downloads(Some(home.path()), 8),
            [downloads.join("Example.zip").to_string_lossy()]
        );
        assert_eq!(install_panel::downloads(None, 8), Vec::<String>::new());
    }

    #[test]
    fn the_header_counts_the_mods_and_the_enabled_ones() {
        let page = Mods::with(listed());
        assert_eq!(page.state_line(), "6 Mods, 5 enabled");
        let mut one = State::default();
        one.listed("Default".into(), entries(&["Only"]));
        assert_eq!(Mods::with(one).state_line(), "1 Mod, 1 enabled");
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
