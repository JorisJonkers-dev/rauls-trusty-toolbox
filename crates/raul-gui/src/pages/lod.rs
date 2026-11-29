// SPDX-License-Identifier: GPL-3.0-only
//! The LOD page (UI-RULES P3, T5, K3, G6): the plan, the blocks with their status and progress, Generate, Stop, and
//! the output folder.
//!
//! The plan comes from `raul lod plan` and says what a run reads and writes; nothing is run for it. Generate starts
//! `raul lod generate`, which runs lodwright and keeps its output as one Mod of the Instance, enabled in the
//! Profile; a new run replaces that Mod. The run keeps going when the page is left, and Stop asks it to end, which
//! leaves the Instance as it was. The output folder is shown read only; its home is Settings.

use super::home::{Mark, icon, mark};
use super::settings::{Pending, Visits, error_block, failure_of, start, waiting};
use super::{Fixture, Page, PageCx, ShellState, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Answer, Dialog};
use crate::icons::Icon;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobId, JobState};
use raul_ui_model::pages::lod::{
    BlockStatus, Estimate, Outcome, Phase, Plan, Problem, Progress, STAGES, State, Written,
    elapsed_words, estimate_command, generate_command, minutes_left_words, parse_estimate,
    parse_plan, plan_command, read_result, stage_of,
};
use raul_ui_model::pages::lod_quality::{
    PRESETS, Preset, custom_texture, preset_commands, preset_of,
};
use raul_ui_model::pages::lod_settings::{Doc, parse as parse_settings, show_command};
use raul_ui_model::pages::mods::{GeneratedRow, generated_command, parse_generated};
use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::{Attention, Flow, PageId, Severity, View};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    OPEN_LOD_SETTINGS = "LOD settings";
    STATE_NO_INSTANCE = "No Instance yet";
    STATE_PLANNING = "Reading the plan";
    STATE_NOT_GENERATED = "{n} of {m} blocks not generated this session";
    STATE_FAILED = "The last run did not finish";
    STATE_CURRENT = "All blocks up to date";
    STATE_MOD_MUST = "The LOD Mod is out of date: generate again";
    STATE_MOD_MAY = "The LOD Mod may be out of date";
    STATE_GENERATING = "Generating · {p}% · you can leave this page";
    STATE_GENERATING_START = "Generating · you can leave this page";
    STATE_GENERATING_STEP = "{what} · {p}% · {elapsed} · you can leave this page";
    STATE_GENERATING_STEP_START = "{what} · {elapsed} · you can leave this page";
    STATE_STOPPING = "Stopping";
    GENERATE = "Generate";
    CONFIRM_TITLE = "Generate LOD?";
    CONFIRM_COST = "Reads {n} active plugins and writes LOD for them. This can take a long time; you can leave the page while it runs. The result replaces the Mod LOD. Stop leaves the Mod LOD as it was and keeps a checkpoint: the next run with the same settings continues from it.";
    CONFIRM_COST_ONE = "Reads 1 active plugin and writes LOD for it. This can take a long time; you can leave the page while it runs. The result replaces the Mod LOD. Stop leaves the Mod LOD as it was and keeps a checkpoint: the next run with the same settings continues from it.";
    STOP = "Stop";
    GENERATE_HOVER = "Generates LOD for the Instance.";
    STOP_HOVER = "Stops the running LOD generation.";
    NO_INSTANCE = "LOD is generated for the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    OPEN_SETTINGS = "Settings";
    SECTION_PLAN = "What a run does";
    SECTION_BLOCKS = "Blocks";
    READS = "Reads";
    READS_VALUE = "{n} active plugins from your mod list";
    READS_ONE = "1 active plugin from your mod list";
    WRITES = "Writes";
    KIND_TERRAIN = "Terrain";
    KIND_OBJECTS = "Objects";
    KIND_TREES = "Trees";
    KIND_NONE = "Nothing: every kind is switched off in the LOD settings";
    KEEPS = "Keeps it as";
    EXISTING = "In your mod list";
    EXISTING_CURRENT = "Generated with LOD generator {v}. Nothing has changed since: it is current.";
    EXISTING_MAY = "Generated with LOD generator {v}. Something changed since that may show in the LOD.";
    EXISTING_MUST = "Generated with LOD generator {v}. Something changed since that shows in the LOD: generate again.";
    EXISTING_UNKNOWN = "Generated with LOD generator {v}. Whether it is still current is not known.";
    EXISTING_BUILT = "Made {when}, {n} files.";
    EXISTING_BUILT_ONE = "Made {when}, 1 file.";
    EXISTING_BUILT_WHEN = "Made {when}.";
    KEEPS_VALUE = "One Mod in your mod list. A new run replaces it and keeps its place and whether it is on.";
    WORK_FOLDER = "Work folder";
    COL_BLOCK = "Block";
    COL_STATUS = "Status";
    COL_PROGRESS = "Progress";
    COL_FILES = "Files";
    EVERY_WORLD = "Every world with terrain";
    STATUS_NOT_GENERATED = "Not set";
    STATUS_BUILDING = "Building";
    STATUS_NEVER = "Not built";
    STATUS_STALE = "Out of date";
    STATUS_UNFINISHED = "Not finished";
    STATUS_STOPPING = "Stopping";
    SUB_NEVER = "Far away looks flat until you build it.";
    SUB_MATCHES = "Matches your {n} active plugins.";
    SUB_MATCHES_ONE = "Matches your 1 active plugin.";
    SUB_STALE_MUST = "Mods changed since the last build.";
    SUB_STALE_MAY = "Something changed since the last build that may show.";
    SUB_STALE_BLOCKS = "Not every block is generated yet: {n} of {m}.";
    SUB_UNFINISHED = "The last run stopped with a problem. The LOD Mod was not touched.";
    TAG_FILES = "{n} files";
    HERO_NEAR = "Near · full detail";
    HERO_FAR = "LOD";
    HERO_FAR_NEVER = "LOD · not built";
    HERO_FAR_BUILDING = "LOD · building";
    HERO_FAR_STALE = "LOD · out of date";
    HERO_FAR_OK = "LOD · matches your mods";
    STATUS_BUILT = "Generated";
    STATUS_CURRENT = "Up to date";
    STATUS_FAILED = "Problem";
    PROGRESS_TEXT = "{p}%";
    PROGRESS_WAITING = "Starting";
    FILES_VALUE = "{n} files";
    DONE_BUILT = "LOD generated: {n} files in the Mod.";
    DONE_CURRENT = "Nothing changed: the LOD output is current.";
    DONE_STATUS = "LOD generated.";
    CURRENT_STATUS = "LOD is up to date.";
    STOPPED_STATUS = "LOD generation stopped. The LOD Mod was not touched; a checkpoint is kept for the next run.";
    OUTPUT_LABEL = "Output";
    STEP_READ_PLUGINS = "Reading the plugins";
    STEP_TERRAIN = "Building distant land";
    STEP_OBJECTS = "Building distant objects";
    STEP_TREES = "Building distant trees";
    STEP_PACK = "Packing the archive";
    STEP_MANIFEST = "Listing the files written";
    STAGE_OF = "step {n} of {m}";
    ESTIMATE = "{words}";
    ESTIMATE_HOVER = "What lodwright's plan expects for the terrain. Objects and trees add to it, and the time depends on your machine.";
    STEP_ADD_MOD = "Adding the LOD Mod";
    STEP_WORKING = "Working";
    UNREADABLE = "The command finished, but what it printed could not be read.";
    BUILD_LOD = "Build LOD";
    REBUILD_LOD = "Rebuild LOD";
    FINE_TUNE = "Fine-tune";
    SECTION_QUALITY = "Quality";
    SECTION_DETAILS = "Details";
    QUALITY_PERFORMANCE = "Smaller textures.";
    QUALITY_BALANCED = "Sharper textures than Performance.";
    QUALITY_HIGH = "The sharpest textures.";
    QUALITY_CUSTOM = "Custom values from Fine-tune.";
    QUALITY_UNKNOWN = "Reading the quality settings.";
    SUB_STALE_QUALITY = "Quality changed since the last build.";
    BUILT_JUST_NOW = "Built just now";
    BUILT_AT = "Built {when}";
    CUSTOM = "Custom";
    PRESET_TITLE = "Replace your fine-tune settings?";
    PRESET_COST = "Your own texture size is replaced by the {name} preset. Fine-tune shows it again; the next build uses it.";
    PRESET_ACTION = "Replace";
    PRESET_SET = "Quality set to {name}. Rebuild LOD to use it.";
});

crate::errors!(ERRORS {
    PRESET_FAILED = (
        "The quality was not changed",
        "Some settings may have changed. The line below says why."
    );
    PLAN_FAILED = (
        "The LOD plan could not be read",
        "Nothing changed. The line below says why."
    );
    GENERATE_FAILED = (
        "LOD was not generated",
        "The Instance is as it was. The line below says why."
    );
    GENERATE_REFUSED = (
        "LOD generation was refused",
        "Nothing changed. The line below says why."
    );
    GENERATE_STOPPED = (
        "LOD generation was stopped",
        "The LOD Mod was not touched. The checkpoint is kept: the next Generate with the same settings continues from it, and changed settings start again."
    );
    STOP_FAILED = (
        "The run could not be stopped",
        "It keeps going. Try again, or wait for it to end."
    );
});

const GENERATE_DIALOG: &str = "lod-generate";
const PRESET_DIALOG: &str = "lod-preset";

/// What the mod list says about the generated LOD Mod: the generator that made it and whether it is current.
fn existing_line(row: &GeneratedRow) -> String {
    let text = match row.stale.as_ref().map(|s| s.state.as_str()) {
        Some("current") => EXISTING_CURRENT,
        Some("may") => EXISTING_MAY,
        Some("must") => EXISTING_MUST,
        _ => EXISTING_UNKNOWN,
    };
    let line = text.replace(
        "{v}",
        row.lodwright_version
            .as_deref()
            .unwrap_or("of an earlier release"),
    );
    let when = row.generated_at.map(raul_drivers::lod::utc_minute);
    let made = match (when, row.files) {
        (Some(when), Some(1)) => Some(EXISTING_BUILT_ONE.replace("{when}", &when)),
        (Some(when), Some(n)) => Some(
            EXISTING_BUILT
                .replace("{when}", &when)
                .replace("{n}", &n.to_string()),
        ),
        (Some(when), None) => Some(EXISTING_BUILT_WHEN.replace("{when}", &when)),
        (None, _) => None,
    };
    match made {
        Some(made) => format!("{made} {line}"),
        None => line,
    }
}

/// The LOD page.
#[derive(Debug, Default)]
pub struct Lod {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Job>,
    visits: Visits,
    generate: Option<JobId>,
    /// The Instance the open Generate dialog names.
    asked: Option<String>,
    /// The Profile's own generated LOD Mod as the mod list has it, read with each plan.
    existing: Option<GeneratedRow>,
    /// When the running Generate started, for the time it has taken.
    started: Option<std::time::Instant>,
    /// The LOD settings of the Profile as last read: what the quality row shows.
    settings: Option<Doc>,
    /// The settings still to write for the preset being applied, in order.
    queue: std::collections::VecDeque<Command>,
    /// The preset being applied.
    applying: Option<Preset>,
    /// The preset the open dialog asks about.
    asked_preset: Option<Preset>,
    /// The preset the settings stood for when the running Generate started, and the one the last run of this
    /// session built with.
    run_preset: Option<Preset>,
    built_preset: Option<Preset>,
    /// The Details section is open.
    details_open: bool,
    /// The size and time lodwright's plan expects, once it has been read; `None` while it is being read or when it
    /// cannot be (terrain switched off, no plan).
    estimate: Option<Estimate>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Plan,
    Generate,
    Existing,
    Settings,
    Apply,
    Estimate,
}

impl Lod {
    /// The page in `state`, as a fixture shows it; it reads nothing by itself until its Instance changes.
    pub fn with(state: State) -> Lod {
        Lod {
            state,
            ..Lod::default()
        }
    }

    fn command(&self, job: Job) -> Option<Command> {
        let i = self.state.instance.as_deref();
        match job {
            Job::Plan => i.map(plan_command),
            Job::Generate => i.map(generate_command),
            Job::Existing => i.map(generated_command),
            Job::Settings => i.map(show_command),
            Job::Estimate => i.map(estimate_command),
            Job::Apply => None,
        }
    }

    fn run(&mut self, cx: &mut PageCx<'_>, job: Job) {
        // One Generate at a time: a second would lose the first one's Stop.
        if job == Job::Generate && self.generate.is_some() {
            return;
        }
        let Some(command) = self.command(job) else {
            return;
        };
        match job {
            Job::Plan => self.state.planning(),
            Job::Generate => {
                self.state.generating();
                self.run_preset = self.settings.as_ref().and_then(preset_of);
                self.started = Some(std::time::Instant::now());
            }
            Job::Existing | Job::Settings | Job::Estimate | Job::Apply => {}
        }
        if matches!(job, Job::Existing | Job::Settings | Job::Estimate) {
            // A read for the page's note: when it cannot be made the note is simply not shown.
            if let Ok(id) = start(cx, &command) {
                self.pending.add(job, id);
            }
            return;
        }
        match start(cx, &command) {
            Ok(id) => {
                self.pending.add(job, id);
                if job == Job::Generate {
                    self.generate = Some(id);
                    cx.shell.lod_job = Some(id);
                }
            }
            Err(e) => self.state.failed(Problem {
                id: e.id,
                cause: e.what.to_owned(),
                command: Some(command.shown()),
            }),
        }
    }

    /// Generate is long and replaces the Mod, so it asks once and states the cost (UI-RULES T4).
    fn ask_generate(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        self.asked = Some(instance.to_owned());
        let plugins = self.state.plan.as_ref().map_or(0, |p| p.plugins);
        let cost = if plugins == 1 {
            CONFIRM_COST_ONE.to_owned()
        } else {
            CONFIRM_COST.replace("{n}", &plugins.to_string())
        };
        cx.dialogs.open(
            Dialog::confirm(GENERATE_DIALOG, CONFIRM_TITLE, cost, GENERATE)
                .with_command(generate_command(instance).shown()),
        );
    }

    fn stop(&mut self, cx: &mut PageCx<'_>) {
        let Some(id) = self.generate else {
            return;
        };
        match cx.jobs.cancel(id) {
            Ok(()) => self.state.stopping(),
            Err(_) => {
                self.state.problem = Some(Problem {
                    id: STOP_FAILED.id,
                    cause: String::new(),
                    command: None,
                });
            }
        }
    }

    /// Follows the Instance the shell knows: a new one is planned, none clears the page. A running command ends
    /// first.
    fn follow_instance(&mut self, cx: &mut PageCx<'_>) {
        if cx.shell.instance == self.state.instance || self.state.busy() {
            return;
        }
        self.state = State {
            instance: cx.shell.instance.clone(),
            ..State::default()
        };
        self.settings = None;
        self.estimate = None;
        self.built_preset = None;
        self.run(cx, Job::Plan);
        self.run(cx, Job::Existing);
        self.run(cx, Job::Settings);
        self.run(cx, Job::Estimate);
    }

    /// Whether the quality settings are being written.
    fn applying_now(&self) -> bool {
        self.applying.is_some()
    }

    /// Writes `preset`: the settings of its row, one command after the other.
    fn apply_preset(&mut self, cx: &mut PageCx<'_>, preset: Preset) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        if self.state.busy() || self.applying_now() {
            return;
        }
        self.queue = preset_commands(&instance, preset).into();
        self.applying = Some(preset);
        self.next_apply(cx);
    }

    fn next_apply(&mut self, cx: &mut PageCx<'_>) {
        let Some(command) = self.queue.pop_front() else {
            return;
        };
        match start(cx, &command) {
            Ok(id) => self.pending.add(Job::Apply, id),
            Err(e) => {
                self.queue.clear();
                self.applying = None;
                self.state.problem = Some(Problem {
                    id: PRESET_FAILED.id,
                    cause: e.what.to_owned(),
                    command: Some(command.shown()),
                });
            }
        }
    }

    /// A preset was chosen: written at once, or after a question when it would replace a custom texture size.
    fn choose_preset(&mut self, cx: &mut PageCx<'_>, preset: Preset) {
        if self.settings.as_ref().is_some_and(custom_texture) {
            self.asked_preset = Some(preset);
            cx.dialogs.open(Dialog::confirm(
                PRESET_DIALOG,
                PRESET_TITLE,
                PRESET_COST.replace("{name}", preset.name()),
                PRESET_ACTION,
            ));
        } else {
            self.apply_preset(cx, preset);
        }
    }

    fn track_progress(&mut self, cx: &PageCx<'_>) {
        let Some(job) = self.generate.and_then(|id| cx.jobs.table().get(id)) else {
            return;
        };
        if job.state == JobState::Running || job.state == JobState::Cancelling {
            self.state.progress = Progress {
                phase: job.phase.clone(),
                done: job.done,
                total: job.total,
                minutes_left: job.minutes_left,
            };
        }
    }

    /// What the mod list says about the generated LOD Mod: the Mod itself, or that it is gone.
    fn read_existing(&mut self, result: &Result<Output, String>) {
        if let Ok(out) = result
            && let Ok(list) = parse_generated(&out.stdout)
        {
            self.existing = list
                .mods
                .iter()
                .find(|m| m.own)
                .or_else(|| list.mods.first())
                .cloned();
            // A Mod deleted on the Mods page takes the result of this session's run with it.
            if self.existing.is_none() {
                self.state.mod_gone();
            }
        }
    }

    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        for (job, result) in self.pending.finished(cx.jobs) {
            let command = self.command(job).map(|c| c.shown());
            match job {
                Job::Existing => self.read_existing(&result),
                Job::Settings => {
                    if let Ok(out) = &result
                        && let Ok(doc) = parse_settings(&out.stdout)
                        && doc.error.is_none()
                    {
                        self.settings = Some(doc);
                    }
                }
                Job::Estimate => {
                    self.estimate = match &result {
                        Ok(out) if out.code == Some(0) => parse_estimate(&out.stdout).ok(),
                        _ => None,
                    };
                }
                Job::Apply => match &result {
                    Ok(out) if out.code == Some(0) => {
                        if self.queue.is_empty() {
                            if let Some(p) = self.applying.take() {
                                cx.shell.status = Some(PRESET_SET.replace("{name}", p.name()));
                            }
                            self.run(cx, Job::Settings);
                            self.run(cx, Job::Existing);
                            self.run(cx, Job::Estimate);
                        } else {
                            self.next_apply(cx);
                        }
                    }
                    other => {
                        self.queue.clear();
                        self.applying = None;
                        let cause = match other {
                            Ok(out) => failure_of(out),
                            Err(why) => why.clone(),
                        };
                        self.state.problem = Some(Problem {
                            id: PRESET_FAILED.id,
                            cause,
                            command: None,
                        });
                        self.run(cx, Job::Settings);
                    }
                },
                Job::Plan => match plan_answer(&result) {
                    Ok(plan) => self.state.planned(plan),
                    Err(cause) => self.state.failed(Problem {
                        id: PLAN_FAILED.id,
                        cause,
                        command,
                    }),
                },
                Job::Generate => {
                    self.generate = None;
                    let stopped = self.state.phase == Phase::Stopping;
                    let outcome = match &result {
                        Ok(out) => read_result(&out.stdout).map_err(|why| {
                            if out.code == Some(0) {
                                why
                            } else {
                                failure_of(out)
                            }
                        }),
                        Err(why) => Err(why.clone()),
                    };
                    self.run(cx, Job::Existing);
                    match outcome {
                        Ok(o) => self.finished(cx, o, command),
                        Err(cause) => {
                            if stopped {
                                cx.shell.status = Some(STOPPED_STATUS.to_owned());
                            }
                            self.state.failed(Problem {
                                id: if stopped {
                                    GENERATE_STOPPED.id
                                } else {
                                    GENERATE_FAILED.id
                                },
                                cause,
                                command,
                            });
                        }
                    }
                }
            }
        }
    }

    fn finished(&mut self, cx: &mut PageCx<'_>, o: Outcome, command: Option<String>) {
        let problem = match o.status {
            Status::Success => {
                cx.shell.status = Some(
                    if o.up_to_date {
                        CURRENT_STATUS
                    } else {
                        DONE_STATUS
                    }
                    .to_owned(),
                );
                None
            }
            Status::Cancelled => {
                cx.shell.status = Some(STOPPED_STATUS.to_owned());
                Some(GENERATE_STOPPED)
            }
            Status::Refused | Status::Unsupported | Status::Unverifiable => Some(GENERATE_REFUSED),
            Status::Failed => Some(GENERATE_FAILED),
        };
        let cause = o
            .error
            .as_ref()
            .map_or_else(String::new, |(_, message)| message.clone());
        if o.status == Status::Success && !o.dry_run && !o.up_to_date {
            self.built_preset = self.run_preset;
        }
        self.state.generated(o);
        if let Some(e) = problem {
            self.state.problem = Some(Problem {
                id: e.id,
                cause,
                command,
            });
        }
    }

    fn plan_section(
        ui: &mut egui::Ui,
        t: &Tokens,
        plan: &Plan,
        mod_name: Option<&str>,
        existing: Option<&GeneratedRow>,
    ) {
        let kinds: Vec<&str> = [
            (plan.terrain, KIND_TERRAIN),
            (plan.objects, KIND_OBJECTS),
            (plan.trees, KIND_TREES),
        ]
        .into_iter()
        .filter_map(|(on, k)| on.then_some(k))
        .collect();
        let writes = if kinds.is_empty() {
            KIND_NONE.to_owned()
        } else {
            kinds.join(", ")
        };
        let reads = if plan.plugins == 1 {
            READS_ONE.to_owned()
        } else {
            READS_VALUE.replace("{n}", &plan.plugins.to_string())
        };
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_PLAN);
            ui.add_space(6.0);
            egui::Grid::new("lod-plan")
                .num_columns(2)
                .spacing([18.0, 8.0])
                .show(ui, |ui| {
                    let label = |ui: &mut egui::Ui, text: &str| {
                        ui.label(RichText::new(text).color(t.muted.color()));
                    };
                    label(ui, READS);
                    ui.vertical(|ui| {
                        ui.label(reads);
                        path(ui, t, &plan.data_folder);
                    });
                    ui.end_row();
                    label(ui, WRITES);
                    ui.label(writes);
                    ui.end_row();
                    label(ui, KEEPS);
                    ui.vertical(|ui| {
                        if let Some(name) = mod_name {
                            ui.label(RichText::new(name).strong());
                        }
                        ui.label(RichText::new(KEEPS_VALUE).color(t.muted.color()));
                    });
                    ui.end_row();
                    if let Some(e) = existing {
                        label(ui, EXISTING);
                        ui.add(egui::Label::new(existing_line(e)).wrap());
                        ui.end_row();
                    }
                    label(ui, WORK_FOLDER);
                    path(ui, t, &plan.output_dir);
                    ui.end_row();
                });
        });
    }

    /// The Quality card: the presets as one segmented control with what the chosen one means. Settings that stand
    /// for no preset show as Custom, with none selected.
    fn quality(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let chosen = self.settings.as_ref().map(preset_of);
        let mut clicked = None;
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_QUALITY);
            ui.add_space(6.0);
            let labels: Vec<String> = PRESETS.iter().map(|r| r.name.to_owned()).collect();
            let at = chosen
                .flatten()
                .and_then(|p| PRESETS.iter().position(|r| r.preset == p))
                .unwrap_or(usize::MAX);
            let enabled = chosen.is_some() && !self.state.busy() && !self.applying_now();
            // The demo's one line: the choice, what the chosen quality costs, and Fine-tune at the right. A narrow
            // window stacks them.
            let estimate = self
                .estimate
                .as_ref()
                .map(|e| ESTIMATE.replace("{words}", &e.words()));
            let choose = |ui: &mut egui::Ui| {
                ui.add_enabled_ui(enabled, |ui| widgets::segmented(ui, &labels, at))
                    .inner
            };
            let tune = |ui: &mut egui::Ui, cx: &mut PageCx<'_>| {
                if widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Sliders), FINE_TUNE)
                    .clicked()
                {
                    cx.shell.go_to = Some(View::Flow(Flow::LodSettings));
                }
            };
            let cost = |ui: &mut egui::Ui| {
                if let Some(text) = &estimate {
                    ui.label(RichText::new(text).color(t.muted.color()))
                        .on_hover_text(ESTIMATE_HOVER);
                }
            };
            if ui.available_width() >= 640.0 {
                ui.horizontal(|ui| {
                    clicked = choose(ui);
                    cost(ui);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        tune(ui, cx);
                    });
                });
            } else {
                clicked = choose(ui);
                ui.horizontal_wrapped(|ui| {
                    cost(ui);
                    tune(ui, cx);
                });
            }
            let blurb = match chosen {
                None => QUALITY_UNKNOWN,
                Some(None) => QUALITY_CUSTOM,
                Some(Some(Preset::Performance)) => QUALITY_PERFORMANCE,
                Some(Some(Preset::Balanced)) => QUALITY_BALANCED,
                Some(Some(Preset::High)) => QUALITY_HIGH,
            };
            ui.add_space(6.0);
            ui.label(RichText::new(blurb).color(t.muted.color()));
        });
        if let Some(i) = clicked
            && let Some(row) = PRESETS.get(i)
            && chosen != Some(Some(row.preset))
        {
            self.choose_preset(cx, row.preset);
        }
    }

    /// The Details section: what a run does and its blocks, folded until opened.
    fn details(&mut self, ui: &mut egui::Ui, t: &Tokens, plan: &Plan, mod_name: Option<&str>) {
        let open = self.details_open;
        let head = widgets::card(ui, |ui| {
            widgets::section_header_open(ui, SECTION_DETAILS, Some(open))
        })
        .inner;
        if head.clicked() {
            self.details_open = !self.details_open;
        }
        if self.details_open {
            Self::plan_section(ui, t, plan, mod_name, self.existing.as_ref());
            self.blocks(ui, t);
        }
    }

    fn blocks(&self, ui: &mut egui::Ui, t: &Tokens) {
        widgets::card(ui, |ui| {
            widgets::section_header(ui, SECTION_BLOCKS);
            ui.add_space(6.0);
            self.block_rows(ui, t);
        });
    }

    fn block_rows(&self, ui: &mut egui::Ui, t: &Tokens) {
        let progress = self.state.progress.percent();
        let width = ui.available_width();
        let narrow = width < 480.0;
        let name_width = (width * 0.28).clamp(if narrow { 56.0 } else { 120.0 }, 320.0);
        egui::Grid::new("lod-blocks")
            .num_columns(4)
            .spacing([if narrow { 8.0 } else { 18.0 }, 10.0])
            .min_row_height(28.0)
            .show(ui, |ui| {
                for h in [COL_BLOCK, COL_STATUS, COL_PROGRESS, COL_FILES] {
                    ui.label(RichText::new(h).color(t.muted.color()).small());
                }
                ui.end_row();
                for b in self.state.blocks() {
                    let name = b.world.as_deref().unwrap_or(EVERY_WORLD);
                    // A truncating label in a grid takes no width of its own: give the column its share.
                    ui.allocate_ui(egui::vec2(name_width, 28.0), |ui| {
                        ui.set_min_width(name_width);
                        ui.add(egui::Label::new(name).truncate())
                            .on_hover_text(name);
                    });
                    let (m, word) = match b.status {
                        BlockStatus::NotGenerated => (Mark::Unset, STATUS_NOT_GENERATED),
                        BlockStatus::Building => (Mark::Working, STATUS_BUILDING),
                        BlockStatus::Built => (Mark::Ok, STATUS_BUILT),
                        BlockStatus::UpToDate => (Mark::Ok, STATUS_CURRENT),
                        BlockStatus::Failed => (Mark::Problem, STATUS_FAILED),
                    };
                    mark(ui, t, m, word);
                    let (share, text) = match b.status {
                        BlockStatus::Building => match progress {
                            Some(p) => (
                                f32::from(p) / 100.0,
                                PROGRESS_TEXT.replace("{p}", &p.to_string()),
                            ),
                            None => (0.0, PROGRESS_WAITING.to_owned()),
                        },
                        BlockStatus::Built | BlockStatus::UpToDate => {
                            (1.0, PROGRESS_TEXT.replace("{p}", "100"))
                        }
                        BlockStatus::NotGenerated | BlockStatus::Failed => {
                            (0.0, PROGRESS_TEXT.replace("{p}", "0"))
                        }
                    };
                    ui.horizontal(|ui| {
                        widgets::progress_sized(
                            ui,
                            (width * 0.3).clamp(if narrow { 64.0 } else { 120.0 }, 360.0),
                            Some(share),
                            widgets::Tone::Accent,
                        );
                        ui.label(RichText::new(text).color(t.muted.color()));
                    });
                    let files = if b.files > 0 {
                        FILES_VALUE.replace("{n}", &b.files.to_string())
                    } else {
                        "—".to_owned()
                    };
                    ui.label(RichText::new(files).color(t.muted.color()));
                    ui.end_row();
                }
            });
    }
}

impl Page for Lod {
    fn palette_task(&mut self, task: &Task, cx: &mut PageCx<'_>) -> bool {
        if *task == Task::BuildLod
            && self.state.phase == Phase::Planned
            && self.state.plan.is_some()
            && !self.applying_now()
            && let Some(instance) = self.state.instance.clone()
        {
            self.ask_generate(cx, &instance);
            return true;
        }
        false
    }

    fn view(&self) -> View {
        View::Page(PageId::Lod)
    }

    fn title(&self) -> &'static str {
        msg::PAGE_LOD
    }

    fn state_line(&self) -> String {
        let s = &self.state;
        match s.phase {
            Phase::NoInstance => STATE_NO_INSTANCE.to_owned(),
            Phase::Planning => STATE_PLANNING.to_owned(),
            Phase::Generating => {
                generating_line(&s.progress, self.started.map(|at| at.elapsed().as_secs()))
            }
            Phase::Stopping => STATE_STOPPING.to_owned(),
            Phase::Planned => {
                let blocks = s.blocks();
                if blocks.iter().any(|b| b.status == BlockStatus::Failed) {
                    STATE_FAILED.to_owned()
                } else if s.not_current() == 0 {
                    // The Mod can be out of date although every block is current (a setting that rebuilds none,
                    // such as packing): the header must not say it is all fine then.
                    match self
                        .existing
                        .as_ref()
                        .and_then(|e| e.stale.as_ref())
                        .map(|st| st.state.as_str())
                    {
                        Some("must") => STATE_MOD_MUST.to_owned(),
                        Some("may") => STATE_MOD_MAY.to_owned(),
                        _ => STATE_CURRENT.to_owned(),
                    }
                } else {
                    STATE_NOT_GENERATED
                        .replace("{n}", &s.not_current().to_string())
                        .replace("{m}", &blocks.len().to_string())
                }
            }
        }
    }

    fn attention(&self) -> Option<Attention> {
        if matches!(self.state.phase, Phase::Generating | Phase::Stopping) {
            return Some(Attention {
                severity: Severity::Info,
                count: 1,
            });
        }
        // The demo's LOD badge: one, in orange, while the LOD was never built or is out of date.
        (self
            .state
            .blocks()
            .iter()
            .any(|b| b.status == BlockStatus::Failed)
            || matches!(self.far_state(), FarState::Never | FarState::Stale))
        .then_some(Attention {
            severity: Severity::Warning,
            count: 1,
        })
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance.clone() else {
            return;
        };
        // The layout runs right to left: the primary button comes first, Fine-tune beside it.
        match self.state.phase {
            Phase::Generating => {
                if widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::Stop), STOP)
                    .on_hover_text(STOP_HOVER)
                    .clicked()
                {
                    self.stop(cx);
                }
            }
            Phase::Planned if self.state.plan.is_some() => {
                let label = if self.far_state() == FarState::Never {
                    BUILD_LOD
                } else {
                    REBUILD_LOD
                };
                if widgets::bar_button(
                    ui,
                    !self.applying_now(),
                    ButtonKind::Primary,
                    Some(Icon::Play),
                    label,
                )
                .on_hover_text(GENERATE_HOVER)
                .clicked()
                {
                    self.ask_generate(cx, &instance);
                }
            }
            _ => {}
        }
        if self.state.phase != Phase::Generating
            && widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::Sliders), FINE_TUNE)
                .clicked()
        {
            cx.shell.go_to = Some(View::Flow(Flow::LodSettings));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let back = self.visits.returned(ui.ctx());
        self.follow_instance(cx);
        if back && self.state.phase == Phase::Planned {
            self.run(cx, Job::Plan);
            self.run(cx, Job::Existing);
            self.run(cx, Job::Settings);
        }
        self.take_answers(cx);
        // The answer counts only for the Instance the dialog named, and only while nothing runs.
        if let Some(answer) = cx.dialogs.take_answer(GENERATE_DIALOG) {
            let asked = self.asked.take();
            if answer == Answer::Confirmed
                && self.state.phase == Phase::Planned
                && asked.is_some()
                && asked == self.state.instance
            {
                self.run(cx, Job::Generate);
            }
        }
        if cx.dialogs.take_answer(PRESET_DIALOG) == Some(Answer::Confirmed)
            && let Some(preset) = self.asked_preset.take()
        {
            self.apply_preset(cx, preset);
        }
        self.track_progress(cx);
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
                .unwrap_or(GENERATE_FAILED);
            error_block(
                ui,
                &t,
                &e,
                (!p.cause.is_empty()).then_some(p.cause.as_str()),
            );
            ui.add_space(12.0);
        }
        if self.state.phase == Phase::Planning && self.state.plan.is_none() {
            waiting(ui, &t, STATE_PLANNING, &plan_command(&instance));
            return;
        }
        let running = matches!(self.state.phase, Phase::Generating | Phase::Stopping);
        if running || self.state.problem.is_none() {
            self.status_card(ui, &t);
        }
        if running {
            // The time on screen moves once a second.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));
        }
        if let Some(plan) = self.state.plan.clone() {
            let mod_name = self
                .state
                .outcome
                .as_ref()
                .and_then(|o| o.mod_name.clone())
                .or_else(|| self.existing.as_ref().map(|e| e.name.clone()));
            self.quality(ui, cx, &t);
            self.details(ui, &t, &plan, mod_name.as_deref());
        }
        self.footer(ui, cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Lod {
    /// The output folder, read only, with the way to its home page.
    fn footer(&self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        ui.horizontal_wrapped(|ui| {
            if let Some(plan) = &self.state.plan {
                ui.label(RichText::new(OUTPUT_LABEL).color(t.muted.color()));
                path(ui, &t, &plan.output_dir);
            }
            if widgets::small_button(ui, ButtonKind::Ghost, OPEN_SETTINGS).clicked() {
                cx.shell.go_to = Some(View::Page(PageId::Settings));
            }
        });
    }

    /// Which of the demo's four states the LOD is in: never built, building, up to date, or out of date (and the
    /// last run that did not finish).
    fn far_state(&self) -> FarState {
        let s = &self.state;
        if matches!(s.phase, Phase::Generating | Phase::Stopping) {
            return FarState::Building;
        }
        if s.blocks().iter().any(|b| b.status == BlockStatus::Failed) {
            return FarState::Unfinished;
        }
        if s.not_current() == 0 {
            return match self
                .existing
                .as_ref()
                .and_then(|e| e.stale.as_ref())
                .map(|st| st.state.as_str())
            {
                Some("must") => FarState::Stale,
                Some("may") => FarState::MayBeStale,
                _ => FarState::Done,
            };
        }
        if self.existing.is_none() && s.outcome.is_none() {
            FarState::Never
        } else {
            FarState::Stale
        }
    }

    /// The status card (`.card.farhero`): the picture of near detail and the LOD on the left, the state, why, and
    /// the build or its progress on the right.
    fn status_card(&self, ui: &mut egui::Ui, t: &Tokens) {
        let state = self.far_state();
        widgets::card(ui, |ui| {
            let wide = ui.available_width() >= 560.0;
            if wide {
                ui.columns(2, |cols| {
                    hero(&mut cols[0], t, state);
                    self.status_text(&mut cols[1], t, state);
                });
            } else {
                hero(ui, t, state);
                ui.add_space(8.0);
                self.status_text(ui, t, state);
            }
        });
    }

    fn status_text(&self, ui: &mut egui::Ui, t: &Tokens, state: FarState) {
        let s = &self.state;
        let stopping = s.phase == Phase::Stopping;
        let (mark, title) = match state {
            FarState::Never => (Mark::Warning, STATUS_NEVER),
            FarState::Building if stopping => (Mark::Working, STATUS_STOPPING),
            FarState::Building => (Mark::Working, STATUS_BUILDING),
            FarState::Done => (Mark::Ok, STATUS_CURRENT),
            FarState::Stale | FarState::MayBeStale => (Mark::Warning, STATUS_STALE),
            FarState::Unfinished => (Mark::Problem, STATUS_UNFINISHED),
        };
        ui.horizontal(|ui| {
            icon(ui, t, mark);
            let mut text = title.to_owned();
            if state == FarState::Building
                && let Some(p) = s.progress.percent()
            {
                text = format!("{text} · {p} %");
            }
            ui.label(RichText::new(text).size(theme_base(ui) * 1.4).strong());
        });
        if state == FarState::Building {
            let what = if s.progress.phase.is_empty() {
                PROGRESS_WAITING.to_owned()
            } else {
                let elapsed = self.started.map(|at| elapsed_words(at.elapsed().as_secs()));
                running_words(&s.progress, elapsed)
            };
            ui.label(RichText::new(what).color(t.muted.color()));
            ui.add_space(8.0);
            widgets::progress(ui, s.progress.percent().map(|p| f32::from(p) / 100.0));
            return;
        }
        let plugins = s.plan.as_ref().map(|p| p.plugins);
        let sub = match state {
            FarState::Never => SUB_NEVER.to_owned(),
            FarState::Done => match (
                s.outcome.as_ref().filter(|o| o.status == Status::Success),
                plugins,
            ) {
                (Some(o), _) if o.up_to_date => DONE_CURRENT.to_owned(),
                (Some(o), _) => DONE_BUILT.replace("{n}", &o.files.unwrap_or_default().to_string()),
                (None, Some(1)) => SUB_MATCHES_ONE.to_owned(),
                (None, Some(n)) => SUB_MATCHES.replace("{n}", &n.to_string()),
                (None, None) => CURRENT_STATUS.to_owned(),
            },
            FarState::Stale
                if self
                    .existing
                    .as_ref()
                    .and_then(|e| e.stale.as_ref())
                    .is_some_and(|st| st.state == "must" && st.reason.contains("settings")) =>
            {
                SUB_STALE_QUALITY.to_owned()
            }
            FarState::Stale => SUB_STALE_MUST.to_owned(),
            FarState::MayBeStale => SUB_STALE_MAY.to_owned(),
            FarState::Unfinished => SUB_UNFINISHED.to_owned(),
            FarState::Building => String::new(),
        };
        let sub = if state == FarState::Stale
            && s.not_current() > 0
            && self.existing.as_ref().is_none_or(|e| e.stale.is_none())
        {
            SUB_STALE_BLOCKS
                .replace("{n}", &s.not_current().to_string())
                .replace("{m}", &s.blocks().len().to_string())
        } else {
            sub
        };
        ui.add(egui::Label::new(RichText::new(sub).color(t.muted.color())).wrap());
        self.chips(ui, state);
    }

    /// The chips under the status: when it was built, how big it is, and the quality it was built with. What is not
    /// known is left out: lodwright gives no estimate and the mod list no size.
    fn chips(&self, ui: &mut egui::Ui, state: FarState) {
        let s = &self.state;
        let run = s
            .outcome
            .as_ref()
            .filter(|o| o.status == Status::Success && !o.dry_run);
        let built = match (run.filter(|o| !o.up_to_date), self.existing.as_ref()) {
            (Some(_), _) => Some(BUILT_JUST_NOW.to_owned()),
            (None, Some(e)) => e
                .generated_at
                .map(|at| BUILT_AT.replace("{when}", &raul_drivers::lod::utc_minute(at))),
            (None, None) => None,
        };
        let bytes: u64 = run.map_or(0, |o| o.written.iter().map(|w| w.bytes).sum());
        let size = if bytes > 0 {
            Some(size_words(bytes))
        } else {
            run.and_then(|o| o.files)
                .or_else(|| self.existing.as_ref().and_then(|e| e.files))
                .map(|n| TAG_FILES.replace("{n}", &n.to_string()))
        };
        // The quality the LOD was built with: this session's run, else what the settings stand for while the LOD
        // is current; once they changed the built one is not known.
        let quality = self.built_preset.or_else(|| {
            (state == FarState::Done)
                .then(|| self.settings.as_ref().and_then(preset_of))
                .flatten()
        });
        // The demo's chips: a clock before when it was built and a box before its size.
        let chips: Vec<(Option<Icon>, String)> = built
            .into_iter()
            .map(|b| (Some(Icon::Clock), b))
            .chain(size.map(|s| (Some(Icon::Box), s)))
            .chain(quality.map(|p| (None, p.name().to_owned())))
            .collect();
        if !chips.is_empty() {
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                for (icon, c) in &chips {
                    widgets::tag_icon(ui, Tone::Neutral, *icon, c);
                }
            });
        }
    }
}

/// A size in plain words: `2.2 GB`, `640 MB`.
#[allow(clippy::cast_precision_loss)] // a figure for people, rounded to a tenth
fn size_words(bytes: u64) -> String {
    let mb = bytes as f64 / 1_000_000.0;
    if mb >= 1000.0 {
        format!("{:.1} GB", mb / 1000.0)
    } else {
        format!("{:.0} MB", mb.max(1.0))
    }
}

/// The states of the status card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FarState {
    Never,
    Building,
    Done,
    Stale,
    MayBeStale,
    Unfinished,
}

fn theme_base(ui: &egui::Ui) -> f32 {
    crate::theme::base(ui.ctx())
}

/// The picture of the status card (`farHero`): near objects at full detail on the left, the LOD on the right,
/// drawn in the colour of the state (dashed and bare when nothing is built).
#[allow(clippy::many_single_char_names, clippy::too_many_lines)] // one drawing in the demo's own coordinates
pub(crate) fn hero(ui: &mut egui::Ui, t: &Tokens, state: FarState) {
    const W: f32 = 560.0;
    const H: f32 = 140.0;
    let width = ui.available_width().min(W);
    let k = width / W;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, H * k), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let at = |x: f32, y: f32| rect.min + egui::vec2(x * k, y * k);
    let line = |pts: &[(f32, f32)], stroke: egui::Stroke| {
        let pts: Vec<egui::Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        p.add(egui::Shape::line(pts, stroke));
    };
    let near = egui::Stroke::new(2.0, t.text.color());
    let far_colour = match state {
        FarState::Done => t.accent,
        FarState::Never => t.ctl,
        FarState::Building => t.info,
        _ => t.warn,
    }
    .color();
    let far = egui::Stroke::new(2.0, far_colour);
    let small = egui::FontId::proportional(12.0 * k.max(0.8));
    p.text(
        at(22.0, 22.0),
        egui::Align2::LEFT_CENTER,
        HERO_NEAR,
        small.clone(),
        t.muted.color(),
    );
    let label = match state {
        FarState::Done => HERO_FAR_OK,
        FarState::Never => HERO_FAR_NEVER,
        FarState::Building => HERO_FAR_BUILDING,
        _ => HERO_FAR_STALE,
    };
    p.text(
        at(300.0, 22.0),
        egui::Align2::LEFT_CENTER,
        label,
        small.clone(),
        t.text.color(),
    );
    // Near: a person, a pole and a house.
    p.circle_stroke(at(40.0, 80.0), 6.0 * k, near);
    line(&[(40.0, 86.0), (40.0, 104.0)], near);
    line(&[(33.0, 118.0), (40.0, 104.0), (47.0, 118.0)], near);
    line(&[(31.0, 98.0), (40.0, 92.0), (52.0, 88.0)], near);
    line(&[(86.0, 118.0), (86.0, 80.0)], near);
    line(
        &[(78.0, 84.0), (78.0, 92.0), (94.0, 92.0), (94.0, 84.0)],
        near,
    );
    line(
        &[
            (124.0, 118.0),
            (124.0, 90.0),
            (156.0, 66.0),
            (188.0, 90.0),
            (188.0, 118.0),
        ],
        near,
    );
    line(
        &[
            (142.0, 118.0),
            (142.0, 100.0),
            (156.0, 100.0),
            (156.0, 118.0),
        ],
        near,
    );
    line(
        &[
            (166.0, 92.0),
            (178.0, 92.0),
            (178.0, 102.0),
            (166.0, 102.0),
            (166.0, 92.0),
        ],
        near,
    );
    // The divide.
    let mut y = 32.0;
    while y < 128.0 {
        line(
            &[(276.0, y), (276.0, (y + 4.0).min(128.0))],
            egui::Stroke::new(1.0, t.muted.color()),
        );
        y += 9.0;
    }
    // The LOD.
    if state == FarState::Never {
        let mut x = 300.0;
        while x < 540.0 {
            line(&[(x, 118.0), ((x + 4.0).min(540.0), 118.0)], far);
            x += 9.0;
        }
    } else {
        line(
            &[(300.0, 118.0), (330.0, 84.0), (372.0, 84.0), (396.0, 118.0)],
            far,
        );
        line(
            &[
                (412.0, 118.0),
                (412.0, 92.0),
                (424.0, 92.0),
                (424.0, 82.0),
                (434.0, 82.0),
                (434.0, 118.0),
            ],
            far,
        );
        line(
            &[(440.0, 118.0), (440.0, 96.0), (452.0, 96.0), (452.0, 118.0)],
            far,
        );
        line(
            &[
                (462.0, 118.0),
                (480.0, 104.0),
                (498.0, 118.0),
                (514.0, 106.0),
                (528.0, 118.0),
            ],
            far,
        );
    }
    line(
        &[(14.0, 120.0), (546.0, 120.0)],
        egui::Stroke::new(2.0, t.line.color()),
    );
}

/// The plan a finished `raul lod plan` printed, or why there is none: the command failed, or its answer is not a
/// plan.
fn plan_answer(result: &Result<Output, String>) -> Result<Plan, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse_plan(&out.stdout).map_err(|_| UNREADABLE.to_owned())
}

/// A path in monospace that truncates, in full in its tooltip (UI-RULES A5).
fn path(ui: &mut egui::Ui, t: &Tokens, p: &str) {
    ui.add(egui::Label::new(RichText::new(p).monospace().color(t.text.color())).truncate())
        .on_hover_text(p);
}

const INSTANCE: &str = "/users/player/raul-storage/instance";

fn plan(worlds: &[&str]) -> Plan {
    Plan {
        plugins: 14,
        worlds: worlds.iter().map(|w| (*w).to_owned()).collect(),
        data_folder: format!("{INSTANCE}/.raul/staging/Default/Data"),
        output_dir: format!("{INSTANCE}/.raul/lod/out"),
        terrain: true,
        objects: true,
        trees: true,
    }
}

fn fixture(name: &'static str, state: State) -> Fixture {
    Fixture {
        name,
        page: Box::new(Lod::with(State {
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

fn planned(worlds: &[&str]) -> State {
    let mut s = State::default();
    s.planned(plan(worlds));
    s
}

/// The LOD Mod of the fixture Profile, as `raul lod generate` names it.
const FIXTURE_MOD: &str = "Generated LOD (Default)";

fn outcome(status: Status, up_to_date: bool, worlds: &[&str]) -> Outcome {
    Outcome {
        status,
        up_to_date,
        dry_run: false,
        mod_name: (status == Status::Success).then(|| FIXTURE_MOD.to_owned()),
        files: (status == Status::Success).then_some(26),
        worlds: worlds.iter().map(|w| (*w).to_owned()).collect(),
        written: if up_to_date || status != Status::Success {
            Vec::new()
        } else {
            worlds
                .iter()
                .map(|w| Written {
                    world: (*w).to_owned(),
                    kind: "terrain_mesh".to_owned(),
                    files: 13,
                    bytes: 1_100_000_000,
                })
                .collect()
        },
        error: (status != Status::Success).then(|| {
            (
                "lodwright_failed".to_owned(),
                "Could not read a terrain record of a synthetic plugin".to_owned(),
            )
        }),
    }
}

/// The words for a phase of a LOD run; a phase this build does not know is a step starting, never an error.
/// The line that says how a running Generate stands: the share of the whole run (lodwright 0.14.0 reports it and it never
/// goes back), the step the run is in and the time the run has taken. A library that reports only each step's own share
/// makes the number fall back when a step starts; the step's name then explains the drop.
fn generating_line(progress: &Progress, elapsed: Option<u64>) -> String {
    let elapsed = elapsed.map(elapsed_words);
    if progress.phase.is_empty() {
        return progress.percent().map_or_else(
            || STATE_GENERATING_START.to_owned(),
            |p| STATE_GENERATING.replace("{p}", &p.to_string()),
        );
    }
    let what = step_text(&progress.phase);
    match (progress.percent(), elapsed) {
        (Some(p), Some(e)) => STATE_GENERATING_STEP
            .replace("{what}", what)
            .replace("{p}", &p.to_string())
            .replace("{elapsed}", &e),
        (Some(p), None) => STATE_GENERATING.replace("{p}", &p.to_string()),
        (None, Some(e)) => STATE_GENERATING_STEP_START
            .replace("{what}", what)
            .replace("{elapsed}", &e),
        (None, None) => STATE_GENERATING_START.to_owned(),
    }
}

/// The sub line of a running build, as the demo words it: the step, which one of five it is, the time left lodwright
/// estimates (once it does), and the time the run has taken.
fn running_words(progress: &Progress, elapsed: Option<String>) -> String {
    let mut parts = vec![step_text(&progress.phase).to_owned()];
    if let Some(stage) = stage_of(&progress.phase) {
        parts.push(
            STAGE_OF
                .replace("{n}", &(stage + 1).to_string())
                .replace("{m}", &STAGES.to_string()),
        );
    }
    parts.extend(progress.minutes_left.map(minutes_left_words));
    parts.extend(elapsed);
    parts.join(" · ")
}

pub(crate) fn step_text(phase: &str) -> &'static str {
    match phase {
        "read_plugins" => STEP_READ_PLUGINS,
        "terrain" => STEP_TERRAIN,
        "objects" => STEP_OBJECTS,
        "trees" => STEP_TREES,
        "pack" => STEP_PACK,
        "manifest" => STEP_MANIFEST,
        "add_mod" => STEP_ADD_MOD,
        _ => STEP_WORKING,
    }
}

/// The LOD settings of a fixture Profile: every terrain level at `texture` pixels (set when it is not 256).
fn quality_doc(texture: u32) -> Doc {
    use raul_ui_model::pages::lod_quality::texture_keys;
    use raul_ui_model::pages::lod_settings::{Kind, OptionRow};
    Doc {
        options: texture_keys()
            .into_iter()
            .map(|key| OptionRow {
                key,
                tier: 2,
                kind: Kind::TextureSize,
                value: texture.into(),
                default: 256.into(),
                overridden: texture != 256,
                restores: true,
            })
            .collect(),
        restore_point: None,
        warnings: Vec::new(),
        run_in_progress: false,
        change: None,
        error: None,
    }
}

/// What `raul lod estimate` prints for the fixture Instance: 2.2 GB and about 15 minutes.
fn fixture_estimate() -> Estimate {
    parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#)
        .expect("a synthetic estimate")
}

/// A fixture page whose Profile has LOD settings and a generated LOD Mod in the state `stale`.
fn with_mod(state: State, texture: u32, freshness: Option<(&str, &str)>) -> Lod {
    Lod {
        settings: Some(quality_doc(texture)),
        estimate: Some(fixture_estimate()),
        existing: Some(GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: Some("0.21.0".to_owned()),
            stale: freshness.map(|(word, reason)| raul_ui_model::pages::mods::StaleRow {
                state: word.to_owned(),
                reason: reason.to_owned(),
            }),
            generated_at: Some(1_795_221_599),
            files: Some(26_921),
        }),
        ..Lod::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })
    }
}

/// The states the snapshot tests render.
#[allow(clippy::too_many_lines)] // one list of states
pub fn fixtures() -> Vec<Fixture> {
    const WORLDS: &[&str] = &["NorthRidge", "OldHighway"];
    let mut generating = planned(WORLDS);
    generating.generating();
    generating.progress = Progress {
        phase: "terrain".to_owned(),
        done: 3,
        total: Some(8),
        minutes_left: Some(12),
    };
    let mut objects = planned(WORLDS);
    objects.generating();
    objects.progress = Progress {
        phase: "objects".to_owned(),
        done: 5,
        total: Some(12),
        minutes_left: None,
    };
    let mut built = planned(WORLDS);
    built.generated(outcome(Status::Success, false, WORLDS));
    let mut current = planned(WORLDS);
    current.generated(outcome(Status::Success, true, WORLDS));
    let mut failed = planned(WORLDS);
    let o = outcome(Status::Failed, false, WORLDS);
    let command = Some(generate_command(INSTANCE).shown());
    failed.generated(o.clone());
    failed.problem = Some(Problem {
        id: GENERATE_FAILED.id,
        cause: o.error.map_or_else(String::new, |(_, m)| m),
        command,
    });
    let long: Vec<String> = (1..=3)
        .map(|i| format!("ASyntheticWorldWithAVeryLongEditorIdThatKeepsGoing{i:02}"))
        .collect();
    let long: Vec<&str> = long.iter().map(String::as_str).collect();
    let mut long_state = planned(&long);
    if let Some(p) = &mut long_state.plan {
        p.output_dir = format!(
            "{INSTANCE}/a/very/long/folder/name/that/keeps/going/and/going/until/it/cannot/fit/.raul/lod/out"
        );
    }
    let many: Vec<String> = (1..=24).map(|i| format!("SyntheticWorld{i:02}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let mut plan_failed = State::default();
    plan_failed.planning();
    plan_failed.failed(Problem {
        id: PLAN_FAILED.id,
        cause: "There is no staging tree yet.".to_owned(),
        command: Some(plan_command(INSTANCE).shown()),
    });
    vec![
        Fixture {
            name: "no-instance",
            page: Box::new(Lod::with(State::default())),
            shell: ShellState::default(),
        },
        fixture(
            "loading",
            State {
                phase: Phase::Planning,
                ..State::default()
            },
        ),
        fixture("planned", planned(&[])),
        {
            let mut f = fixture("never-built", planned(&["NorthRidge"]));
            f.page = Box::new(Lod {
                settings: Some(quality_doc(1024)),
                estimate: Some(fixture_estimate()),
                ..Lod::with(State {
                    instance: Some(INSTANCE.to_owned()),
                    ..planned(&["NorthRidge"])
                })
            });
            f
        },
        {
            let mut f = fixture("far-current", planned(&["NorthRidge"]));
            let mut s = planned(&["NorthRidge"]);
            s.generated(outcome(Status::Success, false, &["NorthRidge"]));
            f.page = Box::new(with_mod(s, 512, Some(("current", "nothing changed"))));
            f
        },
        {
            let mut f = fixture("far-stale-quality", planned(&["NorthRidge"]));
            f.page = Box::new(with_mod(
                planned(&["NorthRidge"]),
                1024,
                Some(("must", "The LOD settings changed since the last run.")),
            ));
            f
        },
        {
            let mut f = fixture("existing-mod", planned(&["NorthRidge"]));
            f.page = Box::new(Lod {
                existing: Some(GeneratedRow {
                    name: FIXTURE_MOD.to_owned(),
                    own: true,
                    legacy: false,
                    lodwright_version: Some("0.8.0".to_owned()),
                    stale: Some(raul_ui_model::pages::mods::StaleRow {
                        state: "may".to_owned(),
                        reason: "the load order changed".to_owned(),
                    }),
                    generated_at: Some(1_795_221_599),
                    files: Some(26_921),
                }),
                ..Lod::with(State {
                    instance: Some(INSTANCE.to_owned()),
                    ..planned(&["NorthRidge"])
                })
            });
            f
        },
        fixture("generating", generating),
        fixture("generating-objects", objects),
        // A settled page: the settings are read, the estimate is known and the Mod is in the mod list.
        {
            let mut f = fixture("generated", planned(&["NorthRidge"]));
            f.page = Box::new(with_mod(built, 512, Some(("current", "nothing changed"))));
            f
        },
        {
            let mut f = fixture("up-to-date", planned(&["NorthRidge"]));
            f.page = Box::new(with_mod(current, 512, Some(("current", "nothing changed"))));
            f
        },
        fixture("error", failed),
        fixture("plan-error", plan_failed),
        fixture("long-text", long_state),
        fixture("large-list", planned(&many)),
    ]
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;

    /// A runner that answers nothing: the page shows what it was given.
    struct Silent;

    impl raul_ui_service::Exec for Silent {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            Err("no answer".to_owned())
        }
    }

    #[test]
    fn a_run_whose_steps_start_over_at_zero_names_each_step_and_shows_the_time() {
        // A recorded run: the terrain reached 87 percent, the objects then count from 0 (30 percent a while later), and
        // the trees count from 0 again. The number alone goes 87, 30, 4; with the step named it reads as the next step.
        let events = [
            ("terrain", 87, 100, 200),
            ("objects", 30, 100, 260),
            ("trees", 4, 100, 330),
        ];
        let lines: Vec<String> = events
            .iter()
            .map(|(phase, done, total, secs)| {
                generating_line(
                    &Progress {
                        phase: (*phase).to_owned(),
                        done: *done,
                        total: Some(*total),
                        minutes_left: None,
                    },
                    Some(*secs),
                )
            })
            .collect();
        assert!(lines[0].contains(STEP_TERRAIN) && lines[0].contains("87%"));
        assert!(lines[1].contains(STEP_OBJECTS) && lines[1].contains("30%"));
        assert!(lines[2].contains(STEP_TREES) && lines[2].contains("4%"));
        assert!(lines[0].contains("3 min 20 s") && lines[2].contains("5 min 30 s"));
        // The time keeps rising over the whole run, which the share does not.
        assert_ne!(lines[0], lines[1]);
        // Before the first event, and with no share yet.
        assert_eq!(
            generating_line(&Progress::default(), Some(3)),
            STATE_GENERATING_START
        );
        let start = Progress {
            phase: "read_plugins".to_owned(),
            ..Progress::default()
        };
        assert!(generating_line(&start, Some(3)).contains(STEP_READ_PLUGINS));
        assert!(generating_line(&start, Some(3)).contains("3 s"));
    }

    use super::*;

    #[test]
    fn a_mod_list_without_the_generated_mod_clears_the_result_of_the_run() {
        let list = |mods: &str| {
            Ok(Output {
                code: Some(0),
                stdout: format!(
                    r#"{{"contract":"raul-lod-mods","schema_version":1,"own_name":"Generated LOD (Default)","mods":[{mods}]}}"#
                ),
                stderr: String::new(),
            })
        };
        let mut s = planned(&["A"]);
        s.generated(outcome(Status::Success, false, &["A"]));
        let mut page = Lod::with(s);
        let mod_row = r#"{"name":"Generated LOD (Default)","own":true,"legacy":false,"lodwright_version":"0.8.0"}"#;
        page.read_existing(&list(mod_row));
        assert!(page.existing.is_some() && page.state.outcome.is_some());
        page.read_existing(&Err("no answer".to_owned()));
        assert!(
            page.state.outcome.is_some(),
            "an unreadable answer changes nothing"
        );
        page.read_existing(&list(""));
        assert!(page.existing.is_none() && page.state.outcome.is_none());
        assert_eq!(
            page.state_line(),
            "1 of 1 blocks not generated this session"
        );
    }

    #[test]
    fn a_running_build_names_its_step_of_five_the_minutes_left_and_the_time_taken() {
        let at = |phase: &str, minutes_left| Progress {
            phase: phase.to_owned(),
            done: 1,
            total: Some(4),
            minutes_left,
        };
        assert_eq!(
            running_words(&at("terrain", Some(12)), Some("2 min 5 s".to_owned())),
            "Building distant land · step 2 of 5 · about 12 min left · 2 min 5 s"
        );
        assert_eq!(
            running_words(&at("read_plugins", None), None),
            "Reading the plugins · step 1 of 5"
        );
        assert_eq!(
            running_words(&at("pack", Some(0)), None),
            "Packing the archive · step 5 of 5 · less than a minute left"
        );
        assert_eq!(
            running_words(&at("manifest", None), None),
            "Listing the files written · step 5 of 5"
        );
        assert_eq!(
            running_words(&at("water_outline", Some(3)), None),
            "Working · about 3 min left",
            "a phase this build does not know is named no step"
        );
    }

    #[test]
    fn the_quality_card_shows_the_estimate_of_the_plan_once_it_has_one() {
        let mut page = with_mod(
            State {
                instance: Some(INSTANCE.to_owned()),
                ..planned(&["SyntheticWorld"])
            },
            512,
            None,
        );
        page.estimate = Some(
            parse_estimate(
                r#"{"output_bytes":1900000000,"expected_seconds":900,"threads":8,"worlds":["A"],"covers":["terrain"]}"#,
            )
            .unwrap(),
        );
        let mut fixture = Fixture::new("lod-estimate", page);
        fixture.shell.instance = Some(INSTANCE.to_owned());
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(std::sync::Arc::new(Silent)),
        );
        let mut h = egui_kittest::Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(3);
        assert!(h.query_by_label("about 1.9 GB · about 15 min").is_some());
    }

    #[test]
    fn each_phase_of_a_run_has_its_words_and_an_unknown_one_is_a_step_not_an_error() {
        assert_eq!(step_text("terrain"), STEP_TERRAIN);
        assert_eq!(step_text("objects"), STEP_OBJECTS);
        assert_eq!(step_text("trees"), STEP_TREES);
        assert_eq!(step_text("add_mod"), STEP_ADD_MOD);
        assert_eq!(step_text("pack"), STEP_PACK);
        assert_eq!(step_text("water_outline"), STEP_WORKING);
    }

    #[test]
    fn the_header_follows_the_blocks_and_the_run() {
        let mut s = planned(&["A", "B"]);
        assert_eq!(
            Lod::with(s.clone()).state_line(),
            "2 of 2 blocks not generated this session"
        );
        s.generating();
        assert_eq!(
            Lod::with(s.clone()).state_line(),
            "Generating · you can leave this page"
        );
        s.progress.total = Some(4);
        s.progress.done = 2;
        assert_eq!(
            Lod::with(s.clone()).state_line(),
            "Generating · 50% · you can leave this page"
        );
        assert_eq!(
            Lod::with(s.clone()).attention().map(|a| a.severity),
            Some(Severity::Info)
        );
        s.generated(outcome(Status::Success, false, &["A", "B"]));
        assert_eq!(Lod::with(s.clone()).state_line(), "All blocks up to date");
        assert!(Lod::with(s.clone()).attention().is_none());
        s.generated(outcome(Status::Failed, false, &["A", "B"]));
        assert_eq!(Lod::with(s).state_line(), "The last run did not finish");
    }

    #[test]
    fn a_plan_counts_only_when_it_exits_0_and_reads() {
        let p = plan(&["A"]);
        let document = serde_json::json!({
            "contract": "lodwright-request",
            "schema_version": 1,
            "data_folder": p.data_folder,
            "plugins": ["A.esp"],
            "worlds": p.worlds,
            "output_dir": p.output_dir,
            "terrain": { "enabled": true },
            "objects": { "enabled": true },
            "trees": { "enabled": true },
        });
        let ok = Ok(Output {
            code: Some(0),
            stdout: document.to_string(),
            stderr: String::new(),
        });
        assert_eq!(plan_answer(&ok).unwrap().plugins, 1);
        let unreadable = Ok(Output {
            code: Some(0),
            stdout: "not a plan".into(),
            stderr: String::new(),
        });
        assert_eq!(plan_answer(&unreadable).unwrap_err(), UNREADABLE);
        let refused = Ok(Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul lod plan: refused: no Instance\n".into(),
        });
        assert!(plan_answer(&refused).unwrap_err().contains("no Instance"));
    }

    #[test]
    fn the_note_about_the_existing_mod_says_how_current_it_is() {
        let row = |state: Option<&str>, version: Option<&str>| GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: version.map(str::to_owned),
            stale: state.map(|s| raul_ui_model::pages::mods::StaleRow {
                state: s.to_owned(),
                reason: String::new(),
            }),
            generated_at: None,
            files: None,
        };
        assert!(existing_line(&row(Some("current"), Some("0.8.0"))).contains("it is current"));
        assert!(existing_line(&row(Some("may"), Some("0.8.0"))).contains("may show"));
        assert!(existing_line(&row(Some("must"), Some("0.8.0"))).contains("generate again"));
        let unknown = existing_line(&row(None, None));
        assert!(unknown.contains("not known") && unknown.contains("an earlier release"));
        assert!(!unknown.contains("Made"), "no date without a marker time");
    }

    #[test]
    fn the_note_about_the_existing_mod_gives_its_date_and_file_count() {
        let mut row = GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: Some("0.8.0".to_owned()),
            stale: None,
            generated_at: Some(1_795_221_599),
            files: Some(26_921),
        };
        assert!(
            existing_line(&row)
                .starts_with("Made 2026-11-21 00:39 UTC, 26921 files. Generated with")
        );
        row.files = Some(1);
        assert!(existing_line(&row).starts_with("Made 2026-11-21 00:39 UTC, 1 file. "));
        row.files = None;
        assert!(existing_line(&row).starts_with("Made 2026-11-21 00:39 UTC. "));
    }

    #[test]
    fn the_header_does_not_say_all_is_current_when_the_mod_is_out_of_date() {
        let row = |state: Option<&str>| GeneratedRow {
            name: FIXTURE_MOD.to_owned(),
            own: true,
            legacy: false,
            lodwright_version: None,
            stale: state.map(|s| raul_ui_model::pages::mods::StaleRow {
                state: s.to_owned(),
                reason: String::new(),
            }),
            generated_at: None,
            files: None,
        };
        let mut s = planned(&["A", "B"]);
        s.generated(outcome(Status::Success, false, &["A", "B"]));
        let mut page = Lod::with(s);
        assert_eq!(page.state_line(), STATE_CURRENT, "no existing Mod read yet");
        for (state, line) in [
            (Some("current"), STATE_CURRENT),
            (None, STATE_CURRENT),
            (Some("may"), STATE_MOD_MAY),
            (Some("must"), STATE_MOD_MUST),
        ] {
            page.existing = Some(row(state));
            assert_eq!(page.state_line(), line, "{state:?}");
        }
    }
}
