// SPDX-License-Identifier: GPL-3.0-only
//! The Load order page (UI-RULES P3, T4, T5, G6): the Profile's plugins, a sort preview with the moves it makes and
//! each plugin's group and messages, Apply, and Undo.
//!
//! Each step runs through the command registry. The preview makes no changes; Apply writes the sorted order; Undo
//! restores the previous one. A sort is reversible, so Apply does not ask; Undo is offered until the page reads
//! another order.

use super::home::{
    BANNER_HIDDEN_TOAST, BannerAction, Mark, icon, revert_to_stable, run_stability_test,
    untested_banner,
};
use super::settings::{Pending, Visits, error_block, failure_of, start, waiting};
use super::{Fixture, Page, PageCx, ShellState, Task, Untested};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Answer, Dialog};
use crate::icons::{self, Icon};
use crate::shell;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone, segmented};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::home::{doctor_command, parse_order_errors};
use raul_ui_model::pages::load_order::{
    Filter, Master, Message, MessageKind, Phase, Place, Plugin, Problem, Section, State,
    apply_command, disable_command, enable_command, list_command, move_command, preview_command,
    section_of, undo_command,
};
use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::{Attention, PageId, Severity, View};
use raul_ui_service::Output;
use raul_ui_service::conflicts::{PluginRow, PluginsReport};
use raul_ui_service::dto::{RollbackReport, SortMessage, SortReport};

crate::texts!(TEXTS {
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_LOADING = "Reading the plugins";
    STATE_LISTED = "{n} plugins, {a} active";
    STATE_LISTED_ORDER = "{n} plugins, {a} active, {o} out of order";
    MASTERS = "Needs {names}";
    STATE_EMPTY = "No plugins";
    STATE_SORTING = "Sorting with the masterlist";
    STATE_PREVIEW = "Preview · {n} moves · nothing changes until Apply";
    STATE_PREVIEW_ONE = "Preview · 1 move · nothing changes until Apply";
    STATE_SORTED = "Already sorted";
    STATE_IN_ORDER = "sorted";
    STATE_APPLYING = "Applying the sorted order";
    STATE_APPLIED = "Applied · Undo restores the old order";
    STATE_UNDOING = "Restoring the old order";
    STATE_CHANGING = "Changing a plugin";
    STATE_UNTESTED = "untested change";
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
    PREVIEW_NOTE = "Preview: {n} moves pending";
    PREVIEW_NOTE_ONE = "Preview: 1 move pending";
    PREVIEW_DETAIL = "Nothing changes until Apply. Undo stays available after.";
    UNSORTED_NOTE = "The list is not in a working order: {n} places load a plugin before one it needs";
    UNSORTED_NOTE_ONE = "The list is not in a working order: 1 place loads a plugin before one it needs";
    UNSORTED_DETAIL = "Sort shows what it would change first. Nothing changes until Apply.";
    SORTED_NOTE = "The plugins are already in the masterlist's order.";
    APPLIED_NOTE = "The sorted order is written. Undo puts the old one back.";
    COL_ON = "On";
    SWITCH_HOVER = "Turns {name} on or off in your load order.";
    CHANGING = "Changing the plugin in your load order";
    ENABLED_STATUS = "{name} is on.";
    DISABLED_STATUS = "{name} is off.";
    MOVED_STATUS = "{name} moved. Undo puts it back.";
    GRIP_HOVER = "Drag to move {name}. Keyboard: Alt+Up or Alt+Down.";
    GRIP_LABEL = "Move {name}";
    SWITCH_TITLE = "Turn off {name}?";
    SWITCH_COST = "{name} registers the packed LOD archive. With it off the game does not open the archive and uses its own distant land, until you turn it on again or generate the LOD again.";
    SWITCH_ACTION = "Turn off";
    INACTIVE = "{name} · inactive";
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
    /// The plugin whose grip is being dragged.
    drag: Option<String>,
    /// The plugin whose grip takes the focus back once the list is shown again after its move.
    refocus: Option<String>,
    /// The setup changed since the last stability pass (as the shell last said).
    untested: bool,
    /// The active Profile the page last drew for: another one is read (see [`LoadOrder::follow_instance`]).
    profile: Option<String>,
    /// The header's sub line as parts with their tones, as the page last drew it.
    header_parts: Vec<(String, Option<Tone>)>,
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

    /// The demo's header line as parts: the counts muted, the plugins out of order and "untested change" orange.
    /// Empty (the plain state line) while the page reads or works.
    fn parts(&self) -> Vec<(String, Option<Tone>)> {
        let s = &self.state;
        let mut parts: Vec<(String, Option<Tone>)> = match s.phase {
            Phase::Listed | Phase::Applied if !s.current.is_empty() => {
                let ooo = s.out_of_order().len();
                let mut v = vec![
                    (format!("{} plugins", s.current.len()), None),
                    (format!("{} active", s.active()), None),
                ];
                if ooo > 0 {
                    v.push((format!("{ooo} out of order"), Some(Tone::Warn)));
                } else if s.unsorted().is_none() {
                    // As the demo: a list with nothing out of order says so, so Sort is not taken for a needed step.
                    v.push((STATE_IN_ORDER.to_owned(), Some(Tone::Ok)));
                }
                v
            }
            Phase::Preview => vec![
                (format!("{} plugins", s.proposed.len()), None),
                (
                    match s.moves().len() {
                        0 => STATE_SORTED.to_owned(),
                        1 => "preview, 1 move".to_owned(),
                        n => format!("preview, {n} moves"),
                    },
                    None,
                ),
            ],
            _ => return Vec::new(),
        };
        if self.untested {
            parts.push((STATE_UNTESTED.to_owned(), Some(Tone::Warn)));
        }
        parts
    }

    /// Whether the list has a plugin out of order, or a sort the last read said is required.
    fn sort_is_needed(&self) -> bool {
        !self.state.out_of_order().is_empty() || self.state.unsorted().is_some()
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

    /// The search field and the All / Out of order filter, or All / Moved during a preview: `labels` carry the counts.
    fn search(&mut self, ui: &mut egui::Ui, t: &Tokens, labels: &[String]) {
        let at = usize::from(self.state.filter == Filter::OutOfOrder);
        let width = field_width(ui, labels);
        let chosen =
            crate::blocks::search_bar(ui, t, &mut self.state.query, SEARCH_HINT, width, |ui| {
                segmented(ui, labels, at)
            });
        if let Some(i) = chosen {
            self.state.filter = if i == 0 {
                Filter::All
            } else {
                Filter::OutOfOrder
            };
        }
    }

    /// A locked section of the game's own plugins: its count and "always on", folded by a click on the header.
    fn locked(
        ui: &mut egui::Ui,
        t: &Tokens,
        title: &str,
        rows: &[(usize, &Plugin)],
        open: &mut bool,
    ) {
        if rows.is_empty() {
            return;
        }
        widgets::card(ui, |ui| {
            let head = widgets::section_header_open(ui, title, Some(*open));
            let count = ALWAYS_ON.replace("{n}", &rows.len().to_string());
            let font = egui::FontId::proportional(crate::theme::base(ui.ctx()));
            section_words(ui, head.rect, title, true, &count, font);
            if head.clicked() {
                *open = !*open;
            }
            if !*open {
                return;
            }
            for (i, p) in rows {
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        let number = RichText::new((i + 1).to_string()).color(t.muted.color());
                        ui.add_sized([28.0, 24.0], egui::Label::new(number));
                        ui.add(
                            egui::Label::new(
                                RichText::new(&p.name).monospace().color(t.muted.color()),
                            )
                            .truncate(),
                        )
                        .on_hover_text(LOCKED_HOVER.replace("{name}", &p.name));
                    });
                });
            }
        });
    }

    /// The plugin list as rows in cards: the game's and TTW's plugins in locked sections, the others as rows with
    /// a switch; the answer is the plugin whose switch the person changed, and whether it is now on.
    #[allow(clippy::too_many_lines)]
    fn table(&mut self, ui: &mut egui::Ui, t: &Tokens) -> (Option<(String, bool)>, Option<Wanted>) {
        let mut toggled = None;
        let mut wanted: Option<Wanted> = None;
        let mut rects: Vec<(String, egui::Rect)> = Vec::new();
        let can_switch = matches!(self.state.phase, Phase::Listed | Phase::Applied);
        let preview = matches!(self.state.phase, Phase::Preview | Phase::Applying);
        let out_of_order = self.state.out_of_order();
        // The filter row counts what this card lists: the Profile's own plugins without the game's and TTW's, and
        // during a preview the ones the sort moves, as the demo's "All N" and "Moved N" do.
        let is_a_mod = |name: &str| section_of(name) == Section::Mods;
        let order = if preview {
            &self.state.proposed
        } else {
            &self.state.current
        };
        let total = order.iter().filter(|p| is_a_mod(&p.name)).count();
        let (second, count) = if preview {
            let moves = self.state.moves();
            (
                FILTER_MOVED,
                moves.iter().filter(|m| is_a_mod(&m.name)).count(),
            )
        } else {
            (
                FILTER_OUT_OF_ORDER,
                out_of_order.iter().filter(|n| is_a_mod(n)).count(),
            )
        };
        let labels = vec![format!("{FILTER_ALL} {total}"), format!("{second} {count}")];
        self.search(ui, t, &labels);
        let rows: &[Plugin] = if preview {
            &self.state.proposed
        } else {
            &self.state.current
        };
        let in_section = |s: Section| -> Vec<(usize, &Plugin)> {
            rows.iter()
                .enumerate()
                .filter(|(_, p)| section_of(&p.name) == s)
                .collect()
        };
        Self::locked(
            ui,
            t,
            SECTION_BASE,
            &in_section(Section::Base),
            &mut self.base_open,
        );
        Self::locked(
            ui,
            t,
            SECTION_TTW,
            &in_section(Section::Ttw),
            &mut self.ttw_open,
        );
        let pending = self.state.moves();
        let moved: Vec<&str> = pending.iter().map(|m| m.name.as_str()).collect();
        let shown: Vec<(usize, &Plugin)> = in_section(Section::Mods)
            .into_iter()
            .filter(|(_, p)| {
                // A preview shows the plugins the sort moves; the list shows the ones out of order.
                if preview {
                    found(&self.state, p)
                        && (self.state.filter == Filter::All || moved.contains(&p.name.as_str()))
                } else {
                    self.state.matches(p, &out_of_order)
                }
            })
            .collect();
        widgets::card(ui, |ui| {
            let head = widgets::section_header(ui, SECTION_PLUGINS);
            let font = egui::FontId::proportional(crate::theme::base(ui.ctx()));
            let count = shown.len().to_string();
            section_words(ui, head.rect, SECTION_PLUGINS, false, &count, font);
            if shown.is_empty() {
                ui.label(RichText::new(NO_MATCH).color(t.muted.color()));
            }
            let names: Vec<&str> = shown.iter().map(|(_, p)| p.name.as_str()).collect();
            let drawn = std::cell::RefCell::new(Vec::new());
            let dragged = self.drag.clone();
            let refocus = self.refocus.clone();
            crate::ui::rows::windowed_with(
                ui,
                "plugins",
                &shown,
                |(_, p)| p.name.clone(),
                |(_, p)| {
                    dragged.as_deref() == Some(p.name.as_str())
                        || refocus.as_deref() == Some(p.name.as_str())
                },
                |ui, at, &(i, p)| {
                    let moved = pending.iter().find(|m| m.name == p.name);
                    let lifted = self.drag.as_deref() == Some(p.name.as_str());
                    let misordered = !preview && out_of_order.contains(&p.name);
                    // While the sorted order is being written the rows rest: only a preview marks the moved ones.
                    let marked = (moved.is_some() && self.state.phase == Phase::Preview) || lifted;
                    let row = widgets::row_frame(ui, marked, |ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if let Some(m) = moved {
                                let n = m.from.abs_diff(m.to).to_string();
                                let text = if m.up() { TAG_UP } else { TAG_DOWN };
                                let arrow = if m.up() { Icon::Up } else { Icon::Down };
                                widgets::tag_icon(
                                    ui,
                                    Tone::Accent,
                                    Some(arrow),
                                    &text.replace("{n}", &n),
                                );
                            } else if misordered {
                                widgets::tag(ui, Tone::Warn, TAG_OUT_OF_ORDER);
                            }
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                let grip = grip(ui, t, &p.name, can_switch);
                                if can_switch && self.refocus.as_deref() == Some(p.name.as_str()) {
                                    self.refocus = None;
                                    grip.request_focus();
                                }
                                if grip.drag_started() {
                                    self.drag = Some(p.name.clone());
                                }
                                if grip.has_focus() && can_switch {
                                    let up = ui.input_mut(|i| {
                                        i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp)
                                    });
                                    let down = ui.input_mut(|i| {
                                        i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown)
                                    });
                                    if up && at > 0 {
                                        wanted = Some((
                                            p.name.clone(),
                                            Place::Before(names[at - 1].to_owned()),
                                        ));
                                    } else if down && at + 1 < names.len() {
                                        wanted = Some((
                                            p.name.clone(),
                                            Place::After(names[at + 1].to_owned()),
                                        ));
                                    }
                                }
                                let number =
                                    RichText::new((i + 1).to_string()).color(t.muted.color());
                                ui.add_sized([28.0, 24.0], egui::Label::new(number));
                                let mut on = p.active;
                                let hover = SWITCH_HOVER.replace("{name}", &p.name);
                                let switch = ui
                                    .add_enabled_ui(can_switch, |ui| {
                                        widgets::checkbox(ui, &mut on, &hover)
                                    })
                                    .inner
                                    .on_hover_text(&hover);
                                if switch.changed() {
                                    toggled = Some((p.name.clone(), on));
                                }
                                ui.vertical(|ui| plugin_lines(ui, t, p, moved.is_some()));
                            });
                        });
                    });
                    drawn.borrow_mut().push((p.name.clone(), row.response.rect));
                },
                |_, &(_, p), rect| drawn.borrow_mut().push((p.name.clone(), rect)),
            );
            rects = drawn.into_inner();
        });
        if let Some(to) = self.dragging(ui, t, &rects) {
            wanted = Some(to);
        }
        (toggled, wanted)
    }

    /// While a grip is dragged: the insertion line, and once the pointer is released the move it asks for.
    fn dragging(
        &mut self,
        ui: &egui::Ui,
        t: &Tokens,
        rects: &[(String, egui::Rect)],
    ) -> Option<Wanted> {
        let name = self.drag.clone()?;
        {
            let ctx = ui.ctx().clone();
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            ctx.request_repaint();
            if ctx.input(|i| i.pointer.any_down()) {
                if let Some(pointer) = ctx.pointer_interact_pos() {
                    let others: Vec<&(String, egui::Rect)> =
                        rects.iter().filter(|(n, _)| *n != name).collect();
                    let gap = others
                        .iter()
                        .filter(|(_, r)| r.center().y < pointer.y)
                        .count();
                    if let Some(first) = others.first() {
                        let (x, y) = if gap == 0 {
                            (first.1, first.1.top() - 1.0)
                        } else {
                            (others[gap - 1].1, others[gap - 1].1.bottom() + 1.0)
                        };
                        ui.painter().line_segment(
                            [egui::pos2(x.left(), y), egui::pos2(x.right(), y)],
                            egui::Stroke::new(2.0, t.accent.color()),
                        );
                    }
                }
            } else {
                self.drag = None;
                if let Some(pointer) = ctx.pointer_interact_pos() {
                    return drop_target(rects, &name, pointer.y).map(|to| (name, to));
                }
            }
        }
        None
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

    /// The note under the header for the current step.
    fn step_note(&self, ui: &mut egui::Ui, t: &Tokens, instance: &str) -> bool {
        match self.state.phase {
            Phase::Loading if self.state.current.is_empty() => {
                waiting(ui, t, READING, &list_command(instance));
                return false;
            }
            Phase::Sorting => {
                waiting(ui, t, SORTING, &preview_command(instance));
            }
            Phase::Applying => {
                waiting(ui, t, STATE_APPLYING, &apply_command(instance));
            }
            Phase::Undoing => {
                waiting(ui, t, STATE_UNDOING, &undo_command(instance));
            }
            Phase::Changing => {
                if let Some(name) = &self.target {
                    let on = self
                        .state
                        .current
                        .iter()
                        .any(|p| p.name == *name && p.active);
                    let command = if on {
                        disable_command(instance, name)
                    } else {
                        enable_command(instance, name)
                    };
                    waiting(ui, t, CHANGING, &command);
                }
            }
            Phase::Preview => self.moves_card(ui, t),
            Phase::Applied => {
                widgets::card(ui, |ui| note(ui, t, Mark::Ok, APPLIED_NOTE, None));
            }
            Phase::Listed if self.state.unsorted().is_some() => {
                let head = match self.state.unsorted() {
                    Some(1) => UNSORTED_NOTE_ONE.to_owned(),
                    n => UNSORTED_NOTE.replace("{n}", &n.unwrap_or_default().to_string()),
                };
                widgets::card(ui, |ui| {
                    note(ui, t, Mark::Warning, &head, Some(UNSORTED_DETAIL));
                });
            }
            // A problem already shows its details.
            _ if self.state.problem.is_some() => return true,
            _ => {}
        }
        true
    }

    /// The preview's card (`The N moves`): each moved plugin with its Up or Down tag, or why nothing moves, and the
    /// promise that a restore point comes first.
    fn moves_card(&self, ui: &mut egui::Ui, t: &Tokens) {
        let moves = self.state.moves();
        widgets::card(ui, |ui| {
            let title = match moves.len() {
                0 => ALREADY_SORTED.to_owned(),
                1 => MOVES_TITLE_ONE.to_owned(),
                n => MOVES_TITLE.replace("{n}", &n.to_string()),
            };
            widgets::section_header(ui, &title);
            if moves.is_empty() {
                widgets::Row {
                    title: ALREADY_SORTED_BODY,
                    sub: None,
                    selected: false,
                }
                .show(ui, |_| ());
            }
            for m in moves {
                let n = m.from.abs_diff(m.to).to_string();
                let text = if m.up() { TAG_UP } else { TAG_DOWN };
                widgets::row_frame(ui, false, |ui| {
                    let size = egui::vec2(ui.available_width(), 30.0);
                    ui.allocate_ui_with_layout(
                        size,
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            let arrow = if m.up() { Icon::Up } else { Icon::Down };
                            widgets::tag_icon(
                                ui,
                                Tone::Accent,
                                Some(arrow),
                                &text.replace("{n}", &n),
                            );
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&m.name)
                                                .monospace()
                                                .color(t.text.color()),
                                        )
                                        .truncate(),
                                    );
                                },
                            );
                        },
                    );
                });
            }
            ui.label(RichText::new(RESTORE_NOTE).color(t.muted.color()));
        });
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

    fn state_line(&self) -> String {
        let line = state_text(&self.state);
        if self.untested_shown() {
            format!("{line} · {STATE_UNTESTED}")
        } else {
            line
        }
    }

    fn state_parts(&self) -> Vec<widgets::SubPart<'_>> {
        self.header_parts
            .iter()
            .map(|(text, tone)| widgets::SubPart { text, tone: *tone })
            .collect()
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

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if self.state.instance.is_none() {
            return;
        }
        // The layout runs right to left: the primary button comes first.
        match self.state.phase {
            Phase::Preview => {
                let n = self.state.moves().len();
                if n > 0 {
                    let label = if n == 1 {
                        APPLY_ONE.to_owned()
                    } else {
                        APPLY.replace("{n}", &n.to_string())
                    };
                    if ui
                        .add(shell::primary_button(&t, &label))
                        .on_hover_text(APPLY_HOVER)
                        .clicked()
                    {
                        self.run(cx, Job::Apply);
                    }
                }
                if widgets::bar_button(ui, true, ButtonKind::Ghost, None, CANCEL).clicked() {
                    self.state.cancel_preview();
                }
            }
            Phase::Listed | Phase::Applied => {
                // The primary action only when something is out of order; a list in order keeps Sort as a quiet
                // button, as the demo does.
                let kind = if self.sort_is_needed() {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Ghost
                };
                let sort = widgets::bar_button(
                    ui,
                    !self.state.current.is_empty(),
                    kind,
                    Some(Icon::Load),
                    SORT,
                );
                if sort.on_hover_text(SORT_HOVER).clicked() {
                    self.run(cx, Job::Preview);
                }
                if self.state.journal.is_some()
                    && widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::Undo), UNDO)
                        .on_hover_text(UNDO_HOVER)
                        .clicked()
                {
                    self.run(cx, Job::Undo);
                }
            }
            _ => {}
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        self.keep_folds(ui.ctx(), &cx.shell.active_profile);
        let back = self.visits.returned(ui.ctx());
        self.follow_instance(cx);
        if back && matches!(self.state.phase, Phase::Listed | Phase::Applied) {
            self.run(cx, Job::List);
        }
        self.take_answers(cx);
        let ready =
            matches!(self.state.phase, Phase::Listed | Phase::Applied) && self.pending.is_empty();
        if self.live.poll(cx, LIVE, ready).is_some() {
            self.run(cx, Job::Refresh);
        }
        self.untested = cx.shell.untested == Untested::Shown;
        self.header_parts = self.parts();
        // The answer counts only while the list rests as it was read, and for the plugin the dialog named.
        if let Some(answer) = cx.dialogs.take_answer(SWITCH_DIALOG) {
            if answer == Answer::Confirmed
                && matches!(self.state.phase, Phase::Listed | Phase::Applied)
            {
                self.run(cx, Job::Disable);
            } else {
                self.target = None;
            }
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
        }
        if !self.step_note(ui, &t, &instance) {
            return;
        }
        if cx.shell.untested == Untested::Shown {
            // The banner brings its own gap below it.
            let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
            let answer = untested_banner(
                ui,
                &t,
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
        if self.state.current.is_empty() && self.state.proposed.is_empty() {
            widgets::card(ui, |ui| {
                widgets::section_header(ui, SECTION_PLUGINS);
                ui.label(RichText::new(EMPTY).color(t.muted.color()));
            });
        } else {
            let (toggled, wanted) = self.table(ui, &t);
            if let Some((name, on)) = toggled {
                self.switched(cx, &instance, name, on);
            } else if let Some(m) = wanted {
                self.moving = Some(m);
                self.run(cx, Job::Move);
            }
        }
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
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

/// How wide the search field may be: what the filter `labels` leave of the row, and never less than the demo's
/// minimum, so a narrow window wraps the row instead of squeezing the field to nothing.
fn field_width(ui: &egui::Ui, labels: &[String]) -> f32 {
    let base = crate::theme::base(ui.ctx());
    let font = egui::FontId::new(base, egui::FontFamily::Name(crate::theme::SEMIBOLD.into()));
    let text: f32 = labels
        .iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(label.clone(), font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x
        })
        .sum();
    let cells = f32::from(u16::try_from(labels.len().max(1)).unwrap_or(u16::MAX));
    // The pill's cells with their padding at both sides, its 4 points of inset at each end, and the row's gap.
    let pill = text + 2.0 * 16.0 * cells + 8.0 + crate::layout::BAR_GAP;
    (ui.available_width() - pill).max(crate::layout::SEARCH_MIN_WIDTH)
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

fn mark_of(kind: MessageKind) -> Mark {
    match kind {
        MessageKind::Note => Mark::Info,
        MessageKind::Warning => Mark::Warning,
        MessageKind::Error => Mark::Problem,
    }
}

/// The lines of one plugin's row: its file name in monospace (a plugin of a packed LOD gets its tag), the group
/// as the sub line, and each message worst first, errors in red, every one wrapped in the column.
/// The header line of a listed page: the counts, with the plugins out of order when there are any.
fn listed_line(total: usize, active: usize, out_of_order: usize) -> String {
    let line = if out_of_order == 0 {
        STATE_LISTED
    } else {
        STATE_LISTED_ORDER
    };
    line.replace("{n}", &total.to_string())
        .replace("{a}", &active.to_string())
        .replace("{o}", &out_of_order.to_string())
}

fn state_text(s: &State) -> String {
    match s.phase {
        Phase::NoInstance => STATE_NO_INSTANCE.to_owned(),
        Phase::Loading => STATE_LOADING.to_owned(),
        Phase::Listed if s.current.is_empty() => STATE_EMPTY.to_owned(),
        Phase::Listed => listed_line(s.current.len(), s.active(), s.out_of_order().len()),
        Phase::Sorting => STATE_SORTING.to_owned(),
        Phase::Preview => match s.moves().len() {
            0 => STATE_SORTED.to_owned(),
            1 => STATE_PREVIEW_ONE.to_owned(),
            n => STATE_PREVIEW.replace("{n}", &n.to_string()),
        },
        Phase::Applying => STATE_APPLYING.to_owned(),
        Phase::Applied => STATE_APPLIED.to_owned(),
        Phase::Undoing => STATE_UNDOING.to_owned(),
        Phase::Changing => STATE_CHANGING.to_owned(),
    }
}

/// Where a plugin dropped at height `y` goes: next to the plugin of `rects` (the rows shown, top to bottom) that
/// follows the drop, or after the last one; `None` when that is where it already is.
fn drop_target(rects: &[(String, egui::Rect)], name: &str, y: f32) -> Option<Place> {
    let others: Vec<&(String, egui::Rect)> = rects.iter().filter(|(n, _)| n != name).collect();
    let before = others.iter().filter(|(_, r)| r.center().y < y).count();
    let now = rects.iter().position(|(n, _)| n == name)?;
    if before == now {
        return None;
    }
    match others.get(before) {
        Some((other, _)) => Some(Place::Before(other.clone())),
        None => others.last().map(|(other, _)| Place::After(other.clone())),
    }
}

/// The grip at the left of a row (the demo's `grip` icon at 16, in `ctl`, `text` on hover): drag it, or focus it and press Alt+Up or
/// Alt+Down. It does nothing while `enabled` is false.
fn grip(ui: &mut egui::Ui, t: &Tokens, name: &str, enabled: bool) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 24.0), egui::Sense::hover());
    let id = ui.make_persistent_id(("load-order-grip", name));
    let sense = if enabled {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect.expand2(egui::vec2(4.0, 0.0)), id, sense);
    let label = GRIP_LABEL.replace("{name}", name);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label.clone()));
    if enabled {
        if response.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand2(egui::vec2(3.0, 0.0)),
            3.0,
            egui::Stroke::new(1.5, t.accent.color()),
            egui::StrokeKind::Outside,
        );
    }
    let colour = if response.hovered() && enabled {
        t.text.color()
    } else {
        t.ctl.color()
    };
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        Icon::Grip,
        colour,
    );
    response
}

fn plugin_lines(ui: &mut egui::Ui, t: &Tokens, p: &Plugin, moved: bool) {
    let name = RichText::new(&p.name).monospace();
    let name = if moved {
        name.strong().color(t.text.color())
    } else if p.active {
        name.color(t.text.color())
    } else {
        name.color(t.muted.color())
    };
    let generated = is_generated_lod(&p.name);
    let hover = if generated {
        GENERATED_HOVER.replace("{name}", &p.name)
    } else if p.active {
        p.name.clone()
    } else {
        INACTIVE.replace("{name}", &p.name)
    };
    ui.horizontal(|ui| {
        if generated {
            widgets::tag(ui, Tone::Info, TAG_GENERATED);
        }
        ui.add(egui::Label::new(name).truncate())
            .on_hover_text(hover);
    });
    let masters: Vec<&str> = p.masters.iter().map(|m| m.name.as_str()).collect();
    let line = match (&p.group, masters.is_empty()) {
        (Some(g), true) => Some(g.clone()),
        (None, false) => Some(MASTERS.replace("{names}", &masters.join(", "))),
        (Some(g), false) => Some(format!(
            "{g} · {}",
            MASTERS.replace("{names}", &masters.join(", "))
        )),
        (None, true) => None,
    };
    if let Some(group) = &line {
        ui.add(
            egui::Label::new(
                RichText::new(group)
                    .size(widgets::sizes::ROW_SUB_SIZE)
                    .color(t.muted.color()),
            )
            .truncate(),
        );
    }
    if generated {
        let (mark, text, colour) = if p.active {
            (Mark::Info, GENERATED_NOTE, t.muted)
        } else {
            (Mark::Warning, GENERATED_OFF, t.warn)
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            icon(ui, t, mark);
            ui.add(
                egui::Label::new(
                    RichText::new(text.replace("{name}", &p.name))
                        .size(widgets::sizes::ROW_SUB_SIZE)
                        .color(colour.color()),
                )
                .wrap(),
            );
        });
    }
    for need in p.needs() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            icon(ui, t, Mark::Problem);
            ui.add(
                egui::Label::new(
                    RichText::new(NEEDS.replace("{name}", need))
                        .size(widgets::sizes::ROW_SUB_SIZE)
                        .color(t.err.color()),
                )
                .wrap(),
            );
        });
    }
    let mut ordered: Vec<&Message> = p.messages.iter().collect();
    ordered.sort_by_key(|m| std::cmp::Reverse(m.kind));
    for m in ordered {
        let colour = match m.kind {
            MessageKind::Error => t.err,
            MessageKind::Warning => t.warn,
            MessageKind::Note => t.muted,
        };
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            icon(ui, t, mark_of(m.kind));
            ui.add(
                egui::Label::new(
                    RichText::new(&m.text)
                        .size(widgets::sizes::ROW_SUB_SIZE)
                        .color(colour.color()),
                )
                .wrap(),
            );
        });
    }
}

/// A note under the header: a mark, a line and an optional plain detail.
fn note(ui: &mut egui::Ui, t: &Tokens, m: Mark, line: &str, detail: Option<&str>) {
    ui.horizontal_top(|ui| {
        ui.add_space(widgets::sizes::ROW_PADDING_X);
        icon(ui, t, m);
        ui.vertical(|ui| {
            ui.label(RichText::new(line).color(t.text.color()));
            if let Some(d) = detail {
                ui.label(RichText::new(d).color(t.muted.color()));
            }
        });
    });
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
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;
    use raul_ui_service::dto::{SortApplied, SortFinding, SortRow};
    use std::sync::Arc;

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

    #[test]
    fn the_header_line_colours_what_is_out_of_order_and_untested() {
        let mut page = LoadOrder::with(listed(CURRENT));
        page.untested = true;
        let parts = page.parts();
        assert_eq!(parts[0], ("7 plugins".to_owned(), None));
        assert_eq!(
            parts.last().unwrap(),
            &("untested change".to_owned(), Some(Tone::Warn))
        );
        let mut s = listed(CURRENT);
        s.current[0].masters = vec![Master {
            name: CURRENT[1].to_owned(),
            present: true,
            active: true,
        }];
        let page = LoadOrder::with(s);
        assert!(
            page.parts()
                .iter()
                .any(|(t, tone)| t.ends_with("out of order") && *tone == Some(Tone::Warn))
        );
        assert_eq!(LoadOrder::with(State::default()).parts().len(), 0);
    }

    #[test]
    fn a_list_in_order_says_sorted_and_keeps_sort_quiet() {
        let page = LoadOrder::with(listed(CURRENT));
        assert!(
            page.parts()
                .contains(&(STATE_IN_ORDER.to_owned(), Some(Tone::Ok))),
            "{:?}",
            page.parts()
        );
        assert!(!page.sort_is_needed());
        let mut s = listed(CURRENT);
        s.current[0].masters = vec![Master {
            name: CURRENT[1].to_owned(),
            present: true,
            active: true,
        }];
        let page = LoadOrder::with(s);
        assert!(page.sort_is_needed());
        assert!(!page.parts().iter().any(|(t, _)| t == STATE_IN_ORDER));
        let mut s = listed(CURRENT);
        s.order_errors = Some(2);
        let page = LoadOrder::with(s);
        assert!(page.sort_is_needed());
        assert!(!page.parts().iter().any(|(t, _)| t == STATE_IN_ORDER));
    }

    #[test]
    fn the_header_and_the_chip_follow_the_state() {
        let page = LoadOrder::with(preview());
        assert_eq!(
            page.state_line(),
            "Preview · 3 moves · nothing changes until Apply"
        );
        let page = LoadOrder::with(listed(CURRENT));
        assert_eq!(page.state_line(), "7 plugins, 6 active");
        assert_eq!(listed_line(7, 6, 4), "7 plugins, 6 active, 4 out of order");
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
    fn a_plugin_line_names_its_masters_with_its_group() {
        let mut p = sample(&["A.esp"]).remove(0);
        p.masters = vec![Master {
            name: "B.esm".into(),
            present: true,
            active: true,
        }];
        assert_eq!(
            MASTERS.replace("{names}", &p.masters[0].name),
            "Needs B.esm"
        );
        assert_eq!(listed_line(3, 3, 0), "3 plugins, 3 active");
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
    fn a_section_count_stays_between_its_title_and_the_fold_button_at_large_text() {
        use crate::widgets::sizes;
        let large = crate::theme::Display {
            larger_text: true,
            ..crate::theme::Display::default()
        };
        let h = page(with_sections(), 900.0, large);
        let title_end = |header: egui::Rect, title: &str| {
            let font = egui::FontId::new(
                sizes::SECTION_TITLE_SIZE,
                egui::FontFamily::Name(crate::theme::SEMIBOLD.into()),
            );
            let width = h.ctx.fonts_mut(|f| {
                f.layout_no_wrap(title.to_uppercase(), font, egui::Color32::WHITE)
                    .size()
                    .x
            });
            header.left()
                + sizes::SECTION_PADDING_LEFT
                + sizes::SECTION_BAR_WIDTH
                + sizes::SECTION_BAR_GAP
                + width
        };
        for (title, count, fold) in [
            (SECTION_BASE, ALWAYS_ON.replace("{n}", "3"), true),
            (SECTION_TTW, ALWAYS_ON.replace("{n}", "2"), true),
            (SECTION_PLUGINS, "3".to_owned(), false),
        ] {
            let role = if fold {
                egui::accesskit::Role::Button
            } else {
                egui::accesskit::Role::Heading
            };
            let header = h.get_by_role_and_label(role, title).rect();
            let words = h
                .query_all_by_label(&count)
                .map(|n| n.rect())
                .find(|r| header.contains(r.center()))
                .unwrap_or_else(|| panic!("`{title}` has no count `{count}` in its header"));
            assert!(
                header.expand(0.5).contains_rect(words),
                "{title}: {words:?}"
            );
            assert!(
                words.left() >= title_end(header, title),
                "{title}: the count {words:?} runs into the title"
            );
            let button = if fold { sizes::FOLD_SIZE } else { 0.0 };
            assert!(
                words.right() <= header.right() - sizes::SECTION_PADDING - button,
                "{title}: the count {words:?} runs into the end of {header:?}"
            );
        }
    }

    #[test]
    fn the_search_field_takes_the_room_the_filters_leave() {
        let field = |size: f32| -> f32 {
            let fixture = fixtures().into_iter().find(|f| f.name == "listed").unwrap();
            let mut h = Harness::builder()
                .with_size([size, 900.0])
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    App::fixture(fixture, Jobs::new(Arc::new(Silent)).scripted(&[]))
                });
            h.run_steps(4);
            h.get_by_role(egui::accesskit::Role::TextInput)
                .rect()
                .width()
        };
        let narrow = field(900.0);
        let wide = field(1280.0);
        assert!(
            narrow >= crate::layout::SEARCH_MIN_WIDTH - 1.0,
            "a narrow window keeps the field's minimum: {narrow}"
        );
        assert!(
            wide > narrow + 100.0,
            "the field grows with the window instead of staying at 240: {narrow} then {wide}"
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
