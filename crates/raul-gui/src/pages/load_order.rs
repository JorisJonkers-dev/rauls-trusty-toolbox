// SPDX-License-Identifier: GPL-3.0-only
//! The Load order page (UI-RULES P3, T4, T5, G6): the Profile's plugins, a sort preview with the moves it makes and
//! each plugin's group and messages, Apply, and Undo.
//!
//! Each step runs through the command registry. The preview makes no changes; Apply writes the sorted order; Undo
//! restores the previous one. A sort is reversible, so Apply does not ask; Undo is offered until the page reads
//! another order.

use super::settings::{Pending, Visits, failure_of, start};
use super::{Fixture, Page, PageCx, ShellState, Task, Untested};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::Dialog;
use eframe::egui::{self, RichText};
use raul_ui_model::pages::home::{doctor_command, parse_order_errors};
use raul_ui_model::pages::load_order::{
    Master, Message, MessageKind, Phase, Place, Plugin, Problem, State, apply_command,
    disable_command, enable_command, list_command, move_command, preview_command, undo_command,
};
use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::{Attention, PageId, Severity, View};
use raul_ui_service::Output;
use raul_ui_service::conflicts::{PluginRow, PluginsReport};
use raul_ui_service::dto::{RollbackReport, SortMessage, SortReport};

mod page;
mod ui;
mod view;

crate::texts!(TEXTS {
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_LOADING = "Reading the plugins";
    MASTERS = "Needs {names}";
    STATE_EMPTY = "No plugins";
    STATE_SORTING = "Sorting with the masterlist";
    STATE_SORTED = "Already sorted";
    STATE_IN_ORDER = "sorted";
    STATE_APPLYING = "Applying the sorted order";
    STATE_APPLIED = "Applied · Undo restores the old order";
    STATE_UNDOING = "Restoring the old order";
    STATE_CHANGING = "Changing a plugin";
    STATE_UNTESTED = "untested change";
    COUNTS = "{n} plugins \u{b7} {a} enabled";
    PREVIEW_COUNTS = "{n} plugins \u{b7} preview, {moves}";
    PREVIEW = "{n} moves";
    PREVIEW_ONE = "1 move";
    OUT_OF_ORDER_COUNT = "{n} out of order";
    MISSING_MASTERS = "{n} missing masters";
    MISSING_MASTER_ONE = "1 missing master";
    NOTHING_TO_MOVE = "Nothing to move";
    LOCKED_GROUP = "Always on, and stays where it is";
    SORT = "Sort…";
    APPLY = "Apply {n} moves";
    APPLY_ONE = "Apply 1 move";
    CANCEL = "Cancel";
    UNDO = "Undo";
    SORT_HOVER = "Sorts the plugins with the masterlist. Nothing is written until Apply.";
    APPLY_HOVER = "Writes the sorted order.";
    UNDO_HOVER = "Restores the previous order.";
    NO_INSTANCE = "The Load order belongs to the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    OPEN_SETTINGS = "Settings";
    EMPTY = "Your mod list has no plugins yet.";
    UNSORTED_NOTE = "The list is not in a working order: {n} places load a plugin before one it needs";
    UNSORTED_NOTE_ONE = "The list is not in a working order: 1 place loads a plugin before one it needs";
    UNSORTED_DETAIL = "Sort shows what it would change first. Nothing changes until Apply.";
    APPLIED_NOTE = "The sorted order is written. Undo puts the old one back.";
    CHANGING = "Changing the plugin in your load order";
    ENABLED_STATUS = "{name} is on.";
    DISABLED_STATUS = "{name} is off.";
    MOVED_STATUS = "{name} moved. Undo puts it back.";
    SWITCH_TITLE = "Turn off {name}?";
    SWITCH_COST = "{name} registers the packed LOD archive. With it off the game does not open the archive and uses its own distant land, until you turn it on again or generate the LOD again.";
    SWITCH_ACTION = "Turn off";
    TAG_UP = "Up {n}";
    TAG_DOWN = "Down {n}";
    MOVES_TITLE = "The {n} moves";
    MOVES_TITLE_ONE = "The 1 move";
    ALREADY_SORTED = "Already sorted";
    ALREADY_SORTED_BODY = "Every plugin is where the masterlist wants it.";
    RESTORE_NOTE = "A restore point is made first, and Undo stays after.";
    SECTION_PLUGINS = "Your plugins";
    APPLIED_STATUS = "Load order applied. Undo restores the old one.";
    NOTHING_STATUS = "Nothing to change: the order was already sorted.";
    UNDONE_STATUS = "Previous order restored.";
    READING = "Reading the plugin list";
    UNREADABLE = "The command finished, but what it printed could not be read.";
    SORTING = "Sorting: the pinned masterlist is fetched and checked first";
    TAG_GENERATED = "Generated LOD";
    GENERATED_HOVER = "{name} · generated LOD";
    GENERATED_NOTE = "{name} is written by the LOD generator: it registers the packed LOD archive. Keep it on, or the game does not open the archive and uses its own distant land.";
    TAG_OUT_OF_ORDER = "Out of order";
    NEEDS = "Needs {name}, which is off or missing";
    SEARCH_HINT = "Search plugins";
    FILTER_ALL = "All";
    FILTER_OUT_OF_ORDER = "Out of order";
    FILTER_MOVED = "Moved";
    SECTION_BASE = "Base game";
    SECTION_TTW = "Tale of Two Wastelands";
    ALWAYS_ON = "{n} · always on";
    LOCKED_HOVER = "{name} is always on and stays where it is.";
    NO_MATCH = "No plugins match.";
    GENERATED_OFF = "{name} is off, so the game does not open the packed LOD archive and uses its own distant land. Turn it on here, or generate the LOD again.";
});

crate::errors!(ERRORS {
    LIST_FAILED = (
        "The plugins could not be read",
        "Nothing changed. The line below says why."
    );
    SORT_FAILED = (
        "The sort could not be computed",
        "Nothing changed. The line below says why."
    );
    APPLY_FAILED = (
        "The sorted order was not written",
        "What it changed was rolled back. The line below says why."
    );
    UNDO_FAILED = (
        "The old order could not be restored",
        "The sorted order is still in place. The line below says why."
    );
    MOVE_FAILED = (
        "The plugin could not be moved",
        "Nothing changed. The line below says why."
    );
    CHANGE_FAILED = (
        "The plugin could not be changed",
        "Nothing changed. The line below says why."
    );
    UNDO_OTHER = (
        "Undo took back another change",
        "The last change of the Instance was not this sort. Run the Doctor and check the Load order."
    );
});

/// A move asked for: the plugin and where it goes.
type Wanted = (String, Place);

/// The Load order page.
#[derive(Debug, Default)]
pub struct LoadOrder {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    /// The plugin a switch or the open question is about.
    target: Option<String>,
    /// The Base game section is unfolded.
    base_open: bool,
    /// The Tale of Two Wastelands section is unfolded.
    ttw_open: bool,
    /// The profile the two folds belong to: they are kept per profile in the window and the state file.
    folds_scope: String,
    /// The plugin and the place a move is about, while its command runs.
    moving: Option<Wanted>,
    /// What a drag of a handle keeps between frames.
    scratch: ui::Scratch,
    /// The plugin whose grip takes the focus back once the list is shown again after its move.
    refocus: Option<String>,
    /// The setup changed since the last stability pass (as the shell last said).
    untested: bool,
    /// The active Profile the page last drew for: another one is read (see [`LoadOrder::follow_instance`]).
    profile: Option<String>,
    /// The view of this frame: built once, then drawn by the bar, the body and what floats over them.
    frame: Option<view::View>,
    /// The change events the list follows (ADR-0032): plugins and mods changed by another page, a job or outside.
    live: crate::live::Live,
}

/// What the Load order page shows: the plugins, which the Mods that carry them decide.
const LIVE: &[raul_ui_service::Topic] = &[
    raul_ui_service::Topic::Plugins,
    raul_ui_service::Topic::Mods,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    List,
    /// The list read again in place after a change made elsewhere (ADR-0032).
    Refresh,
    Preview,
    Apply,
    Undo,
    Doctor,
    Enable,
    Disable,
    Move,
}

/// The id of the dialog that asks before the stub of a packed LOD is turned off.
const SWITCH_DIALOG: &str = "load-order-generated-off";

impl LoadOrder {
    /// Whether the setup counts as untested here: the untested banner shows over a listed, applied or previewed
    /// order, and the header and the sidebar say so.
    fn untested_shown(&self) -> bool {
        self.untested
            && matches!(
                self.state.phase,
                Phase::Listed | Phase::Applied | Phase::Preview
            )
    }

    /// The page in `state`, as a fixture shows it; it reads nothing by itself until its Instance changes.
    pub fn with(state: State) -> LoadOrder {
        LoadOrder {
            state,
            ..LoadOrder::default()
        }
    }

    fn command(&self, job: Job) -> Option<Command> {
        let i = self.state.instance.as_deref()?;
        Some(match job {
            Job::List | Job::Refresh => list_command(i),
            Job::Preview => preview_command(i),
            Job::Apply => apply_command(i),
            Job::Undo => undo_command(i),
            Job::Doctor => doctor_command(i),
            Job::Enable => enable_command(i, self.target.as_deref()?),
            Job::Disable => disable_command(i, self.target.as_deref()?),
            Job::Move => {
                let (name, to) = self.moving.as_ref()?;
                move_command(i, name, to)
            }
        })
    }

    /// Starts the command of `job`, after the state moved to the step it runs.
    fn run(&mut self, cx: &mut PageCx<'_>, job: Job) {
        let Some(command) = self.command(job) else {
            return;
        };
        match job {
            Job::List => {
                self.live.catch_up(cx.jobs.bus());
                self.state.loading();
            }
            Job::Preview => self.state.sorting(),
            Job::Apply => self.state.applying(),
            Job::Undo => self.state.undoing(),
            Job::Enable | Job::Disable | Job::Move => self.state.changing(),
            // Read in the background: it changes nothing the person sees until it answers.
            Job::Doctor | Job::Refresh => {}
        }
        match start(cx, &command) {
            Ok(id) => self.pending.add(job, id),
            Err(_) if matches!(job, Job::Doctor | Job::Refresh) => {}
            Err(e) => self.state.failed(Problem {
                id: e.id,
                cause: e.what.to_owned(),
                command: Some(command.shown()),
            }),
        }
    }

    /// Keeps the two sections' folds per profile: a profile that is shown now takes the folds saved for it, and the
    /// folds of the profile that stays are saved.
    fn keep_folds(&mut self, ctx: &egui::Context, profile: &str) {
        let scope = format!("load-order\u{1f}{profile}");
        let mine = [("base", &mut self.base_open), ("ttw", &mut self.ttw_open)];
        let same = self.folds_scope == scope;
        for (name, open) in mine {
            let saved = super::settings::group_fold(ctx, &scope, name);
            if same {
                if saved != Some(*open) {
                    super::settings::set_group_fold(ctx, &scope, name, *open);
                }
            } else if let Some(saved) = saved {
                *open = saved;
            }
        }
        self.folds_scope = scope;
    }

    /// Follows the Instance and the active Profile the shell knows: a new one is read, none clears the page, and a
    /// Profile that became active is read too, so the rows and Sort never describe the Profile before it. A command
    /// that runs for the old one ends first.
    fn follow_instance(&mut self, cx: &mut PageCx<'_>) {
        let switched = self
            .profile
            .as_ref()
            .is_some_and(|profile| *profile != cx.shell.active_profile);
        if self.state.busy() {
            return;
        }
        if cx.shell.instance == self.state.instance && !switched {
            self.profile = Some(cx.shell.active_profile.clone());
            return;
        }
        self.state = State {
            instance: cx.shell.instance.clone(),
            ..State::default()
        };
        self.profile = Some(cx.shell.active_profile.clone());
        self.run(cx, Job::List);
    }

    /// The list read again after a change made elsewhere: only a list at rest takes the new rows, so a preview or a
    /// change on its way keeps what it shows. A read that failed changes nothing.
    fn refreshed(&mut self, result: &Result<Output, String>) {
        if let Ok(r) = parse(result, serde_json::from_value::<PluginsReport>)
            && matches!(self.state.phase, Phase::Listed | Phase::Applied)
        {
            self.state
                .listed(r.profile, r.plugins.iter().map(plugin).collect());
        }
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
                Job::List => match parse(&result, serde_json::from_value::<PluginsReport>) {
                    Ok(r) => {
                        self.state
                            .listed(r.profile, r.plugins.iter().map(plugin).collect());
                        self.state.order_errors = None;
                        self.run(cx, Job::Doctor);
                    }
                    Err(why) => self.state.failed(problem(&LIST_FAILED, why)),
                },
                Job::Refresh => self.refreshed(&result),
                // A Doctor that cannot be read leaves the list without a warning: the sort still tells the truth.
                Job::Doctor => {
                    self.state.order_errors = result
                        .as_ref()
                        .ok()
                        .and_then(|out| parse_order_errors(&out.stdout).ok());
                }
                Job::Enable | Job::Disable => {
                    match parse(&result, serde_json::from_value::<serde_json::Value>) {
                        Ok(_) => {
                            let name = self.target.take().unwrap_or_default();
                            let status = if job == Job::Enable {
                                ENABLED_STATUS
                            } else {
                                DISABLED_STATUS
                            };
                            cx.shell.status = Some(status.replace("{name}", &name));
                            self.state.changed();
                            self.run(cx, Job::List);
                        }
                        Err(why) => {
                            self.target = None;
                            self.state.failed(problem(&CHANGE_FAILED, why));
                        }
                    }
                }
                Job::Move => {
                    let moved = self.moving.take();
                    match parse(&result, serde_json::from_value::<serde_json::Value>) {
                        Ok(report) => {
                            let journal = report
                                .get("journal")
                                .and_then(serde_json::Value::as_str)
                                .map(str::to_owned);
                            let name = moved.map_or_else(String::new, |(n, _)| n);
                            self.refocus = Some(name.clone());
                            cx.shell.status = Some(MOVED_STATUS.replace("{name}", &name));
                            self.state.moved(journal);
                            self.run(cx, Job::List);
                        }
                        Err(why) => self.state.failed(problem(&MOVE_FAILED, why)),
                    }
                }
                Job::Preview => match parse(&result, serde_json::from_value::<SortReport>) {
                    Ok(r) => {
                        let (proposed, notes) = preview_of(&r);
                        self.state.previewed(proposed, notes);
                    }
                    Err(why) => self.state.failed(problem(&SORT_FAILED, why)),
                },
                Job::Apply => match parse(&result, serde_json::from_value::<SortReport>) {
                    Ok(r) => {
                        let journal = r.applied.and_then(|a| a.journal);
                        cx.shell.status = Some(
                            if journal.is_some() {
                                APPLIED_STATUS
                            } else {
                                NOTHING_STATUS
                            }
                            .to_owned(),
                        );
                        self.state.applied(journal);
                        // Read back what was written.
                        self.run(cx, Job::List);
                    }
                    Err(why) => self.state.failed(problem(&APPLY_FAILED, why)),
                },
                Job::Undo => match parse(&result, serde_json::from_value::<RollbackReport>) {
                    Ok(r) => {
                        let ours = r.kind == "sort" || r.kind == "plugins";
                        self.state.undone();
                        self.run(cx, Job::List);
                        if ours {
                            cx.shell.status = Some(UNDONE_STATUS.to_owned());
                        } else {
                            self.state.problem = Some(problem(&UNDO_OTHER, r.kind));
                        }
                    }
                    Err(why) => self.state.failed(problem(&UNDO_FAILED, why)),
                },
            }
        }
    }

    /// A switch was changed: turning the stub of a packed LOD off asks first; anything else is done at once.
    fn switched(&mut self, cx: &mut PageCx<'_>, instance: &str, name: String, on: bool) {
        if !on && is_generated_lod(&name) {
            let cost = SWITCH_COST.replace("{name}", &name);
            let title = SWITCH_TITLE.replace("{name}", &name);
            let command = disable_command(instance, &name).shown();
            cx.dialogs.open(
                Dialog::confirm(SWITCH_DIALOG, title, cost, SWITCH_ACTION)
                    .with_command(command)
                    .danger(),
            );
            self.target = Some(name);
            return;
        }
        self.target = Some(name);
        self.run(cx, if on { Job::Enable } else { Job::Disable });
    }
}

impl Page for LoadOrder {
    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        let sortable = matches!(self.state.phase, Phase::Listed | Phase::Applied)
            && !self.state.current.is_empty();
        if *task == Task::SortLoadOrder && sortable {
            self.run(cx, Job::Preview);
            return true;
        }
        false
    }

    fn view(&self) -> View {
        View::Page(PageId::LoadOrder)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_LOAD_ORDER
    }

    /// The demo's Load order badge: the masters that active plugins need and are missing or off, the plugins out of
    /// order and one for an untested change. Red while a master is missing, orange otherwise.
    fn attention(&self) -> Option<Attention> {
        let s = &self.state;
        let missing: usize = s.current.iter().map(|p| p.needs().len()).sum();
        let untested = usize::from(self.untested_shown());
        let count = missing + s.out_of_order().len() + untested;
        (count > 0).then(|| Attention {
            severity: if missing > 0 {
                Severity::Problem
            } else {
                Severity::Warning
            },
            count: u32::try_from(count).unwrap_or(u32::MAX),
        })
    }

    /// While the banner shows, the setup is untested: the header says so. Otherwise the Mods page knows.
    fn nav_facts(&self) -> super::NavFacts {
        let shown = self.untested_shown();
        super::NavFacts {
            enabled_mods: shown.then_some(1),
            known_stable: shown.then_some(false),
            ..super::NavFacts::default()
        }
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
        static ALL: std::sync::OnceLock<Vec<(&'static str, &'static str)>> =
            std::sync::OnceLock::new();
        ALL.get_or_init(|| {
            TEXTS
                .iter()
                .chain(ui::TEXTS)
                .chain(super::parts::page_acts::TEXTS)
                .chain(super::parts::rec_snack::TEXTS)
                .copied()
                .collect()
        })
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// Muted words at the right end of the section header `header` titled `title`, before its fold button when it has
/// one (`fold`). They are laid out in the room the title and the button leave, and cut short in it rather than drawn
/// over either. A label, not paint, so they are read out like any other words.
pub(super) fn section_words(
    ui: &mut egui::Ui,
    header: egui::Rect,
    title: &str,
    fold: bool,
    words: &str,
    font: egui::FontId,
) {
    use crate::widgets::sizes;
    let title_font = egui::FontId::new(
        sizes::SECTION_TITLE_SIZE,
        egui::FontFamily::Name(crate::theme::SEMIBOLD.into()),
    );
    let title_width = ui
        .painter()
        .layout_no_wrap(title.to_uppercase(), title_font, egui::Color32::PLACEHOLDER)
        .size()
        .x;
    let left = header.left()
        + sizes::SECTION_PADDING_LEFT
        + sizes::SECTION_BAR_WIDTH
        + sizes::SECTION_BAR_GAP
        + title_width
        + sizes::SECTION_BAR_GAP;
    let end = if fold {
        sizes::SECTION_PADDING + sizes::FOLD_SIZE + 12.0
    } else {
        2.0 * sizes::SECTION_PADDING
    };
    let room = egui::Rect::from_min_max(
        egui::pos2(left, header.top()),
        egui::pos2((header.right() - end).max(left), header.bottom()),
    );
    let color = crate::theme::display(ui.ctx()).tokens().muted.color();
    // A child that takes no room of its own: the header has allocated it already.
    ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    )
    .add(
        egui::Label::new(RichText::new(words).font(font).color(color))
            .truncate()
            .selectable(false),
    );
}

/// The report a finished command printed, read by `read`, or why there is none: a command that could not start,
/// that did not exit 0, or whose output does not read.
fn parse<T, E>(
    result: &Result<Output, String>,
    read: impl Fn(serde_json::Value) -> Result<T, E>,
) -> Result<T, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    serde_json::from_str(out.stdout.trim())
        .ok()
        .and_then(|v| read(v).ok())
        .ok_or_else(|| UNREADABLE.to_owned())
}

/// Whether `name` is the stub Plugin of a packed LOD Mod (the generator's fixed name).
fn is_generated_lod(name: &str) -> bool {
    name.eq_ignore_ascii_case(raul_drivers::lod::PACKED_PLUGIN)
}

/// Whether `p` passes the search text alone. A preview narrows its rows by "Moved", so the filter of the list below
/// is not applied there.
fn found(s: &State, p: &Plugin) -> bool {
    let q = s.query.trim().to_lowercase();
    q.is_empty()
        || p.name.to_lowercase().contains(&q)
        || p.group
            .as_ref()
            .is_some_and(|g| g.to_lowercase().contains(&q))
}

fn plugin(row: &PluginRow) -> Plugin {
    Plugin {
        name: row.name.clone(),
        active: row.active,
        masters: row
            .masters
            .iter()
            .map(|m| Master {
                name: m.name.clone(),
                present: m.present,
                active: m.active,
            })
            .collect(),
        ..Plugin::default()
    }
}

fn message(m: &SortMessage) -> Message {
    Message {
        kind: MessageKind::parse(&m.kind),
        text: without_links(&m.text),
    }
}

/// `text` with each Markdown link, `[words](address)`, written as its words: the masterlist's messages are
/// Markdown, and the window shows plain text.
fn without_links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let link = rest[open + 1..]
            .split_once("](")
            .and_then(|(words, after)| {
                let (_, tail) = after.split_once(')')?;
                (!words.contains(['[', ']'])).then_some((words, tail))
            });
        if let Some((words, tail)) = link {
            out.push_str(&rest[..open]);
            out.push_str(words);
            rest = tail;
        } else {
            out.push_str(&rest[..=open]);
            rest = &rest[open + 1..];
        }
    }
    out.push_str(rest);
    out
}

/// The proposed order of a sort, with each plugin's group, messages and findings, and the notes about the whole
/// list: its general messages, the sorter's warnings and the plugins the Profile names that are not installed.
fn preview_of(r: &SortReport) -> (Vec<Plugin>, Vec<Message>) {
    let proposed = r
        .order
        .iter()
        .map(|row| {
            let mut messages: Vec<Message> = row
                .messages
                .iter()
                .chain(&row.generated_messages)
                .map(message)
                .collect();
            messages.extend(row.findings.iter().map(|f| Message {
                kind: if f.hard {
                    MessageKind::Error
                } else {
                    MessageKind::Warning
                },
                text: f.text.clone(),
            }));
            Plugin {
                name: row.name.clone(),
                active: row.active,
                group: row.group.clone(),
                messages,
                masters: Vec::new(),
            }
        })
        .collect();
    let mut notes: Vec<Message> = r.general_messages.iter().map(message).collect();
    let warn = |text: &String| Message {
        kind: MessageKind::Warning,
        text: text.clone(),
    };
    notes.extend(r.warnings.iter().map(warn));
    notes.extend(r.not_installed.iter().map(warn));
    (proposed, notes)
}

/// The bar's line while there are no counts to give: the page reads, works or has nothing to list.
fn state_text(s: &State) -> String {
    match s.phase {
        Phase::NoInstance => STATE_NO_INSTANCE,
        Phase::Loading => STATE_LOADING,
        Phase::Listed => STATE_EMPTY,
        Phase::Sorting => STATE_SORTING,
        Phase::Preview => STATE_SORTED,
        Phase::Applying => STATE_APPLYING,
        Phase::Applied => STATE_APPLIED,
        Phase::Undoing => STATE_UNDOING,
        Phase::Changing => STATE_CHANGING,
    }
    .to_owned()
}

const INSTANCE: &str = "/users/player/raul-storage/instance";

const CURRENT: &[&str] = &[
    "BaseGame.esm",
    "BaseDLC_A.esm",
    "SampleQuestPack.esp",
    "SampleLighting.esp",
    "SampleInterior.esp",
    "SampleWeaponsA.esp",
    "SampleRadio.esp",
];

const SORTED: &[&str] = &[
    "BaseGame.esm",
    "BaseDLC_A.esm",
    "SampleWeaponsA.esp",
    "SampleQuestPack.esp",
    "SampleInterior.esp",
    "SampleLighting.esp",
    "SampleRadio.esp",
];

fn sample(names: &[&str]) -> Vec<Plugin> {
    names.iter().map(|n| Plugin::named(*n)).collect()
}

fn fixture(name: &'static str, state: State) -> Fixture {
    Fixture {
        name,
        page: Box::new(LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })),
        shell: ShellState {
            instance: Some(INSTANCE.to_owned()),
            new_vegas: Some("/games/steamapps/common/Fallout New Vegas".to_owned()),
            ..ShellState::default()
        },
    }
}

fn listed(names: &[&str]) -> State {
    let mut s = State::default();
    s.listed("Default".to_owned(), sample(names));
    if let Some(last) = s.current.last_mut() {
        last.active = false;
    }
    s
}

/// A list that holds the stub of a packed LOD Mod, on or off.
fn with_stub(active: bool) -> State {
    let mut names = SORTED.to_vec();
    names.push(raul_drivers::lod::PACKED_PLUGIN);
    let mut s = State::default();
    s.listed("Default".to_owned(), sample(&names));
    if let Some(stub) = s.current.last_mut() {
        stub.active = active;
    }
    s
}

/// The game's own plugins, TTW's, and two plugins that load before a master they need.
fn with_sections() -> State {
    let mut names: Vec<&str> = BASE_GAME_SAMPLE.to_vec();
    names.extend(["Fallout3.esm", "TaleOfTwoWastelands.esm"]);
    names.extend([
        "SampleQuestPack.esp",
        "SampleLighting.esp",
        "SampleRadio.esp",
    ]);
    let mut plugins = sample(&names);
    let master = |name: &str, present, active| Master {
        name: name.to_owned(),
        present,
        active,
    };
    let at = plugins.len();
    plugins[at - 3].masters = vec![master("SampleLighting.esp", true, true)];
    plugins[at - 1].masters = vec![master("SampleLibrary.esm", false, false)];
    let mut s = State::default();
    s.listed("Default".to_owned(), plugins);
    s
}

const BASE_GAME_SAMPLE: &[&str] = &["FalloutNV.esm", "DeadMoney.esm", "HonestHearts.esm"];

/// A full list as the demo shows it: the game's plugins, TTW's, and ten of the person's with groups and masters,
/// two of them ahead of a master and one off.
fn with_full_list() -> State {
    let mut plugins = sample(raul_ui_model::pages::load_order::BASE_GAME);
    plugins.extend(sample(&[
        "Fallout3.esm",
        "Anchorage.esm",
        "ThePitt.esm",
        "BrokenSteel.esm",
        "PointLookout.esm",
        "Zeta.esm",
        "TaleOfTwoWastelands.esm",
    ]));
    let mods: [(&str, &str, &[&str]); 10] = [
        ("SampleLibrary.esm", "Default", &[]),
        ("SampleTtwPatch.esm", "Fixes", &["TaleOfTwoWastelands.esm"]),
        ("SampleQuestPack.esp", "Quests", &["SampleLibrary.esm"]),
        ("SampleInterior.esp", "Locations", &["FalloutNV.esm"]),
        ("SampleLighting.esp", "Visuals", &["SampleInterior.esp"]),
        ("SampleWeaponsA.esp", "Weapons", &["GunRunnersArsenal.esm"]),
        ("SampleWeaponsB.esp", "Weapons", &["SampleWeaponsA.esp"]),
        ("SampleRadio.esp", "Audio", &["SampleLibrary.esm"]),
        ("SamplePatch.esp", "Patches", &["SampleLighting.esp"]),
        ("SampleTweaks.esp", "Default", &[]),
    ];
    for (name, group, masters) in mods {
        let mut p = Plugin::named(name);
        p.group = Some(group.to_owned());
        p.masters = masters
            .iter()
            .map(|m| Master {
                name: (*m).to_owned(),
                present: true,
                active: true,
            })
            .collect();
        plugins.push(p);
    }
    // Two plugins load before a master they need.
    let at = |plugins: &[Plugin], name: &str| plugins.iter().position(|p| p.name == name);
    if let (Some(a), Some(b)) = (
        at(&plugins, "SampleLighting.esp"),
        at(&plugins, "SampleInterior.esp"),
    ) {
        plugins.swap(a, b);
    }
    if let (Some(a), Some(b)) = (
        at(&plugins, "SampleQuestPack.esp"),
        at(&plugins, "SampleLibrary.esm"),
    ) {
        plugins.swap(a, b);
    }
    if let Some(last) = plugins.last_mut() {
        last.active = false;
    }
    let mut s = State::default();
    s.listed("Hardcore".to_owned(), plugins);
    s
}

fn preview() -> State {
    let mut proposed = sample(SORTED);
    for p in &mut proposed {
        let group = if p.name.starts_with("Base") {
            "Base"
        } else {
            "Default"
        };
        p.group = Some(group.to_owned());
    }
    proposed[2].messages.push(Message {
        kind: MessageKind::Note,
        text: "Loads after the quest pack's master records.".to_owned(),
    });
    proposed[5].messages.push(Message {
        kind: MessageKind::Warning,
        text: "Needs a patch to work with the interior pack.".to_owned(),
    });
    let mut s = listed(CURRENT);
    s.sorting();
    s.previewed(
        proposed,
        vec![Message {
            kind: MessageKind::Note,
            text: "Masterlist for this synthetic list.".to_owned(),
        }],
    );
    s
}

/// The states the tests run.
pub fn fixtures() -> Vec<Fixture> {
    let large: Vec<String> = (1..=60)
        .map(|i| format!("SamplePlugin{i:02}.esp"))
        .collect();
    let large: Vec<&str> = large.iter().map(String::as_str).collect();
    let long: Vec<String> = CURRENT
        .iter()
        .map(|n| format!("A Very Long Synthetic Plugin Name That Keeps Going On - {n}"))
        .collect();
    let long: Vec<&str> = long.iter().map(String::as_str).collect();
    let mut applying = preview();
    applying.applying();
    let mut applied = preview();
    applied.applying();
    applied.applied(Some("journal-1".to_owned()));
    let mut sorted = listed(CURRENT);
    sorted.sorting();
    sorted.previewed(sample(CURRENT), Vec::new());
    let mut failed = listed(CURRENT);
    failed.sorting();
    failed.failed(Problem {
        id: SORT_FAILED.id,
        cause: "the masterlist could not be fetched: the network is not reachable".to_owned(),
        command: Some(preview_command(INSTANCE).shown()),
    });
    let mut sorting = listed(CURRENT);
    sorting.sorting();
    let mut empty = State::default();
    empty.listed("Default".to_owned(), Vec::new());
    vec![
        Fixture {
            name: "no-instance",
            page: Box::new(LoadOrder::with(State::default())),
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
        Fixture {
            shell: ShellState {
                untested: Untested::Shown,
                active_profile: "Hardcore".to_owned(),
                ..fixture("listed", State::default()).shell
            },
            ..fixture("listed", with_full_list())
        },
        fixture("listed-unsorted", {
            let mut s = listed(CURRENT);
            s.order_errors = Some(21);
            s
        }),
        fixture("sections", with_sections()),
        fixture("sorting", sorting),
        Fixture {
            shell: ShellState {
                untested: Untested::Shown,
                active_profile: "Hardcore".to_owned(),
                ..fixture("preview", State::default()).shell
            },
            ..fixture("preview", preview())
        },
        fixture("sorted", sorted),
        fixture("applying", applying),
        fixture("applied", applied),
        fixture("error", failed),
        fixture("long-text", listed(&long)),
        fixture("generated-lod", with_stub(true)),
        fixture("generated-lod-off", with_stub(false)),
        fixture("large-list", listed(&large)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use crate::ui::status::Kind as StatusKind;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_ui_service::dto::{SortApplied, SortFinding, SortRow};
    use std::sync::Arc;
    use view::Do;

    struct Silent;

    impl raul_ui_service::Exec for Silent {
        fn run(&self, _args: &[String]) -> Result<Output, String> {
            Err("not asked".to_owned())
        }
    }

    /// The page named `name`, drawn once, and the number of labels with `text`.
    fn labels_of(name: &str, text: &str) -> usize {
        let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
        let app = App::fixture(fixture, Jobs::new(Arc::new(Silent)).scripted(&[]));
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.query_all_by_label(text).count()
    }

    #[test]
    fn the_stub_of_a_packed_lod_is_marked_generated_with_one_line_that_says_what_off_does() {
        let on = GENERATED_NOTE.replace("{name}", raul_drivers::lod::PACKED_PLUGIN);
        let off = GENERATED_OFF.replace("{name}", raul_drivers::lod::PACKED_PLUGIN);
        assert_eq!(labels_of("generated-lod", TAG_GENERATED), 1);
        assert_eq!(labels_of("generated-lod", &on), 1);
        assert_eq!(labels_of("generated-lod", &off), 0);
        assert_eq!(labels_of("generated-lod-off", TAG_GENERATED), 1);
        assert_eq!(labels_of("generated-lod-off", &off), 1);
        assert_eq!(labels_of("generated-lod-off", &on), 0);
        assert_eq!(labels_of("listed", TAG_GENERATED), 0, "no stub, no mark");
    }

    #[test]
    fn the_stub_is_found_by_its_fixed_name_in_any_case() {
        assert!(is_generated_lod("Lodwright LOD.esp"));
        assert!(is_generated_lod("lodwright lod.ESP"));
        assert!(!is_generated_lod("Lodwright LOD.esm"));
        assert!(!is_generated_lod("SampleRadio.esp"));
    }

    #[test]
    fn a_sort_report_becomes_the_preview_with_its_messages_and_notes() {
        let row = |name: &str, hard: Option<bool>| SortRow {
            position: 1,
            name: name.to_owned(),
            active: true,
            installed: true,
            group: Some("default".to_owned()),
            messages: vec![SortMessage {
                kind: "say".into(),
                text: "hello".into(),
            }],
            generated_messages: Vec::new(),
            findings: hard
                .map(|hard| SortFinding {
                    kind: "missing_master".into(),
                    text: "needs a master".into(),
                    hard,
                })
                .into_iter()
                .collect(),
        };
        let report = SortReport {
            profile: "Default".into(),
            reordered: true,
            order: vec![row("A.esm", None), row("B.esp", Some(true))],
            general_messages: Vec::new(),
            not_installed: vec!["Gone.esp".into()],
            warnings: Vec::new(),
            applied: Some(SortApplied {
                lists_written: true,
                stamped: 0,
                detached: 0,
                journal: None,
            }),
        };
        let (proposed, notes) = preview_of(&report);
        assert_eq!(proposed[1].worst(), Some(MessageKind::Error));
        assert_eq!(proposed[0].worst(), Some(MessageKind::Note));
        assert_eq!(proposed[0].group.as_deref(), Some("default"));
        assert_eq!(notes[0].text, "Gone.esp");
    }

    #[test]
    fn only_a_successful_command_is_a_report() {
        let read = serde_json::from_value::<RollbackReport>;
        let ok = Ok(Output {
            code: Some(0),
            stdout: r#"{"journal":"j","kind":"sort","mod":"","profile":"Default"}"#.into(),
            stderr: String::new(),
        });
        assert_eq!(parse(&ok, read).unwrap().kind, "sort");
        let refused = Ok(Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul rollback: refused: nothing to undo\n".into(),
        });
        assert!(
            parse(&refused, read)
                .unwrap_err()
                .contains("nothing to undo")
        );
        assert_eq!(parse(&Err("no raul".into()), read).unwrap_err(), "no raul");
    }

    #[test]
    fn markdown_links_are_shown_as_their_words() {
        assert_eq!(
            without_links("See [Latest LOOT thread](https://loot.github.io/latest-thread/)."),
            "See Latest LOOT thread."
        );
        assert_eq!(without_links("[a](x) and [b](y)!"), "a and b!");
        assert_eq!(without_links("no link [here"), "no link [here");
        assert_eq!(without_links("[open](no close"), "[open](no close");
        assert_eq!(without_links("[[a]](x) [b](y)"), "[[a]](x) b");
        assert_eq!(without_links("plain"), "plain");
        let m = message(&SortMessage {
            kind: "say".into(),
            text: "[x](y)".into(),
        });
        assert_eq!(m.text, "x");
    }

    #[test]
    fn the_preview_shows_the_untested_banner_after_the_moves_and_no_masterlist_card() {
        use egui_kittest::kittest::Queryable;
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "preview")
            .unwrap();
        let app = App::fixture(fixture, Jobs::new(Arc::new(Silent)).scripted(&[]));
        let mut h = Harness::builder()
            .with_size([1280.0, 900.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.get_by_label("Not now");
        assert!(h.query_by_label("About the list").is_none());
        let moves = h.get_by_label_contains("The 3 moves").rect().top();
        let banner = h.get_by_label("Not now").rect().top();
        assert!(moves < banner, "the banner follows the moves");
        assert_eq!(SORT, "Sort…");
    }

    /// The page in `state`, with the Instance a page that acts has.
    fn with_instance(state: State) -> LoadOrder {
        LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })
    }

    /// A listed page whose first plugin loads before a master the list also holds.
    fn out_of_order_list() -> State {
        let mut s = listed(CURRENT);
        s.current[0].masters = vec![Master {
            name: CURRENT[1].to_owned(),
            present: true,
            active: true,
        }];
        s
    }

    #[test]
    fn the_bar_counts_the_plugins_and_colours_what_is_out_of_order_and_untested() {
        let mut page = LoadOrder::with(listed(CURRENT));
        page.untested = true;
        let (counts, statuses) = page.counts();
        assert_eq!(counts, "7 plugins \u{b7} 6 enabled");
        assert_eq!(
            statuses,
            [
                (StatusKind::Ok, STATE_IN_ORDER.to_owned()),
                (StatusKind::Warn, STATE_UNTESTED.to_owned())
            ]
        );
        let (_, statuses) = LoadOrder::with(out_of_order_list()).counts();
        assert_eq!(statuses, [(StatusKind::Warn, "1 out of order".to_owned())]);
        assert_eq!(
            LoadOrder::with(State::default()).counts(),
            (STATE_NO_INSTANCE.to_owned(), Vec::new())
        );
    }

    #[test]
    fn a_missing_master_is_counted_before_the_plugins_out_of_order() {
        let mut s = out_of_order_list();
        let gone = |name: &str| Master {
            name: name.into(),
            present: false,
            active: false,
        };
        s.current[2].masters = vec![gone("Gone.esm"), gone("Gone2.esm")];
        let (_, statuses) = LoadOrder::with(s.clone()).counts();
        assert_eq!(
            statuses,
            [(StatusKind::Err, "2 missing masters".to_owned())]
        );
        s.current[2].masters.pop();
        let (_, statuses) = LoadOrder::with(s).counts();
        assert_eq!(statuses, [(StatusKind::Err, "1 missing master".to_owned())]);
    }

    #[test]
    fn a_list_that_is_not_known_to_be_in_order_does_not_say_sorted() {
        let mut s = listed(CURRENT);
        s.order_errors = Some(2);
        let (_, statuses) = LoadOrder::with(s).counts();
        assert!(statuses.is_empty(), "{statuses:?}");
    }

    #[test]
    fn the_bar_in_a_preview_counts_the_moves_and_offers_apply_with_cancel_in_the_menu() {
        let page = with_instance(preview());
        assert_eq!(page.counts().0, "7 plugins \u{b7} preview, 3 moves");
        let (main, rest) = page.actions();
        let (act, main) = main.expect("Apply is the main action");
        assert_eq!((act, main.label.as_str()), (Do::Apply, "Apply 3 moves"));
        assert!(!main.dis);
        assert_eq!(
            rest.iter().map(|(d, _)| *d).collect::<Vec<_>>(),
            [Do::Cancel]
        );
        // Nothing to move: the button says so and cannot be pressed.
        let mut s = listed(CURRENT);
        s.sorting();
        s.previewed(sample(CURRENT), Vec::new());
        let page = with_instance(s);
        assert_eq!(page.counts().0, "7 plugins \u{b7} preview, Already sorted");
        let (act, main) = page.actions().0.unwrap();
        assert_eq!(
            (act, main.label.as_str(), main.dis),
            (Do::Apply, NOTHING_TO_MOVE, true)
        );
        // One move.
        let mut s = listed(&["A.esp", "B.esp"]);
        s.sorting();
        s.previewed(sample(&["B.esp"]), Vec::new());
        let page = with_instance(s);
        assert_eq!(page.actions().0.unwrap().1.label, APPLY_ONE);
        assert!(page.counts().0.ends_with("preview, 1 move"));
    }

    #[test]
    fn sort_is_the_main_action_of_a_list_and_undo_is_in_the_menu_once_there_is_something_to_undo() {
        let mut page = LoadOrder::with(listed(CURRENT));
        page.state.instance = Some(INSTANCE.to_owned());
        let (main, rest) = page.actions();
        let (act, sort) = main.unwrap();
        assert_eq!(
            (act, sort.label.as_str(), sort.dis),
            (Do::Sort, SORT, false)
        );
        assert_eq!(rest.len(), 0);
        page.state.journal = Some("j".into());
        let (_, rest) = page.actions();
        assert_eq!(rest.len(), 1);
        assert_eq!((rest[0].0, rest[0].1.label.as_str()), (Do::Undo, UNDO));
        // No Sort without plugins, and no actions while the page works or has no Instance.
        let mut empty = State::default();
        empty.listed("Default".to_owned(), Vec::new());
        let page = LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..empty
        });
        assert!(page.actions().0.unwrap().1.dis);
        assert!(LoadOrder::with(State::default()).actions().0.is_none());
        let mut s = listed(CURRENT);
        s.instance = Some(INSTANCE.to_owned());
        s.sorting();
        assert!(LoadOrder::with(s).actions().0.is_none());
    }

    #[test]
    fn the_badge_follows_the_state() {
        let page = LoadOrder::with(listed(CURRENT));
        assert!(page.attention().is_none());
        // The badge counts the missing masters of active plugins (red), the plugins out of order and an untested change.
        let mut s = listed(CURRENT);
        s.current[0].active = true;
        s.current[0].masters.push(Master {
            name: "Gone.esm".into(),
            present: false,
            active: false,
        });
        let missing = LoadOrder::with(s.clone())
            .attention()
            .expect("a master is missing");
        assert_eq!(missing.count, 1);
        assert_eq!(missing.severity, Severity::Problem);
        let mut page = LoadOrder::with(s);
        page.untested = true;
        assert_eq!(page.attention().map(|a| a.count), Some(2));
    }

    #[test]
    fn the_line_before_the_counts_says_what_the_page_does() {
        let line = |phase| {
            state_text(&State {
                phase,
                ..State::default()
            })
        };
        assert_eq!(line(Phase::NoInstance), STATE_NO_INSTANCE);
        assert_eq!(line(Phase::Loading), STATE_LOADING);
        assert_eq!(line(Phase::Listed), STATE_EMPTY);
        assert_eq!(line(Phase::Sorting), STATE_SORTING);
        assert_eq!(line(Phase::Preview), STATE_SORTED);
        assert_eq!(line(Phase::Applying), STATE_APPLYING);
        assert_eq!(line(Phase::Applied), STATE_APPLIED);
        assert_eq!(line(Phase::Undoing), STATE_UNDOING);
        assert_eq!(line(Phase::Changing), STATE_CHANGING);
    }

    #[test]
    fn a_plugin_line_names_its_group_and_its_masters() {
        let mut p = sample(&["A.esp"]).remove(0);
        p.masters = vec![Master {
            name: "B.esm".into(),
            present: true,
            active: true,
        }];
        let page = LoadOrder::with(listed(&["A.esp"]));
        let row = page.row_view(0, 1, &p, &["A.esp"]);
        assert_eq!(row.sub.as_deref(), Some("Needs B.esm"));
        p.group = Some("Fixes".into());
        let row = page.row_view(0, 1, &p, &["A.esp"]);
        assert_eq!(row.sub.as_deref(), Some("Fixes \u{b7} Needs B.esm"));
        p.masters.clear();
        let row = page.row_view(0, 1, &p, &["A.esp"]);
        assert_eq!(row.sub.as_deref(), Some("Fixes"));
    }

    #[test]
    fn the_filter_row_counts_the_plugins_the_card_lists() {
        // The "sections" list holds the game's plugins, TTW's and three of the person's: the card lists three of
        // them, so its "All" count is 3 and never the six rows of the whole page.
        assert_eq!(labels_of("sections", &format!("{FILTER_ALL} 3")), 1);
        assert_eq!(labels_of("sections", &format!("{FILTER_ALL} 6")), 0);
    }

    #[test]
    fn a_preview_offers_the_moves_it_makes_instead_of_the_plugins_out_of_order() {
        assert_eq!(labels_of("preview", &format!("{FILTER_MOVED} 3")), 1);
        assert_eq!(labels_of("preview", &format!("{FILTER_ALL} 7")), 1);
        assert_eq!(labels_of("preview", &format!("{FILTER_OUT_OF_ORDER} 0")), 0);
    }

    /// The page in `state`, drawn in a window `width` wide with `display`.
    fn page(state: State, width: f32, display: crate::theme::Display) -> Harness<'static, App> {
        let app = App::fixture(
            fixture("counts", state),
            Jobs::new(Arc::new(Silent)).scripted(&[]),
        );
        let mut h = Harness::builder()
            .with_size([width, 900.0])
            .build_eframe(|cc| {
                crate::set_up_with(&cc.egui_ctx, display);
                app
            });
        h.run_steps(4);
        h
    }

    #[test]
    fn a_locked_plugin_is_in_none_of_the_filter_counts() {
        // Two of the game's own plugins in the wrong order, ahead of one of the person's.
        let mut plugins = sample(&["FalloutNV.esm", "DeadMoney.esm", "SampleRadio.esp"]);
        plugins[0].masters = vec![Master {
            name: "DeadMoney.esm".into(),
            present: true,
            active: true,
        }];
        let mut s = State::default();
        s.listed("Default".to_owned(), plugins);
        let h = page(s.clone(), 1280.0, crate::theme::Display::default());
        h.get_by_label(&format!("{FILTER_ALL} 1"));
        h.get_by_label(&format!("{FILTER_OUT_OF_ORDER} 0"));
        s.sorting();
        s.previewed(
            sample(&["DeadMoney.esm", "FalloutNV.esm", "SampleRadio.esp"]),
            Vec::new(),
        );
        let h = page(s, 1280.0, crate::theme::Display::default());
        h.get_by_label(&format!("{FILTER_ALL} 1"));
        h.get_by_label(&format!("{FILTER_MOVED} 0"));
    }

    #[test]
    fn a_section_count_stays_clear_of_its_title_and_the_fold_button_at_large_text() {
        let large = crate::theme::Display {
            larger_text: true,
            ..crate::theme::Display::default()
        };
        let h = page(with_sections(), 900.0, large);
        for (title, count, fold) in [
            (SECTION_BASE, ALWAYS_ON.replace("{n}", "3"), true),
            (SECTION_TTW, ALWAYS_ON.replace("{n}", "2"), true),
            (SECTION_PLUGINS, "3".to_owned(), false),
        ] {
            let words = h
                .query_all_by_role_and_label(egui::accesskit::Role::Label, &count)
                .map(|n| n.rect())
                .next()
                .unwrap_or_else(|| panic!("`{title}` has no count `{count}` in its header"));
            assert!(
                words.right() <= 900.0,
                "{title}: the count {words:?} leaves the window"
            );
            if fold {
                let button = h
                    .get_by_role_and_label(
                        egui::accesskit::Role::Button,
                        &format!("Unfold {title}"),
                    )
                    .rect();
                assert!(
                    !button.intersects(words),
                    "{title}: the count {words:?} runs into the fold button {button:?}"
                );
            }
        }
    }

    #[test]
    fn the_search_field_keeps_the_width_of_the_component() {
        let field = |size: f32| -> f32 {
            let fixture = fixtures().into_iter().find(|f| f.name == "listed").unwrap();
            let mut h = Harness::builder()
                .with_size([size, 900.0])
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    App::fixture(fixture, Jobs::new(Arc::new(Silent)).scripted(&[]))
                });
            h.run_steps(4);
            h.get_by_role(egui::accesskit::Role::SearchInput)
                .rect()
                .width()
        };
        let narrow = field(900.0);
        let wide = field(1280.0);
        // The demo's search of a page bar keeps the width of the component in any window.
        assert!(
            narrow >= crate::ui::search::MIN_WIDTH - 60.0,
            "a narrow window keeps the field's width: {narrow}"
        );
        assert!(
            (wide - narrow).abs() < 1.0,
            "the field is the same in a wide window: {narrow} then {wide}"
        );
    }

    #[test]
    fn a_profile_that_becomes_active_is_read_again() {
        let t = crate::theme::DARK;
        let mut shell = ShellState {
            instance: Some(INSTANCE.to_owned()),
            active_profile: "Default".to_owned(),
            ..ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let mut jobs = Jobs::new(Arc::new(Silent)).scripted(&[]);
        let mut state = listed(CURRENT);
        state.instance = Some(INSTANCE.to_owned());
        let mut page = LoadOrder::with(state);
        let mut cx = PageCx {
            tokens: &t,
            shell: &mut shell,
            dialogs: &mut dialogs,
            jobs: &mut jobs,
            repaint: None,
        };
        page.follow_instance(&mut cx);
        assert!(
            matches!(page.state.phase, Phase::Listed),
            "the Profile the page was given is left as it is: {:?}",
            page.state.phase
        );
        // The person switches profile: the rows must not keep describing the one before it.
        cx.shell.active_profile = "Hardcore".to_owned();
        page.follow_instance(&mut cx);
        assert!(
            matches!(page.state.phase, Phase::Loading),
            "the list of the new Profile is read: {:?}",
            page.state.phase
        );
    }
}
