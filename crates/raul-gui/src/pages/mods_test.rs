// SPDX-License-Identifier: GPL-3.0-only
//! The "Test your setup" tab of the Mods page (F-TEST-01, F-TEST-03, F-TEST-04, F-TEST-06): the stability test
//! card with its states, the benchmark and location pictures cards, and the log.
//!
//! The stability test runs: Run starts `raul scene sweep` over the Mojave places (and the Capital Wasteland ones with
//! Tale of Two Wastelands) as a job in this process ([`raul_ui_service::stability`]), the card follows the place it is
//! at, and Cancel ends it. A pass is handed to the shell, which gives it to the page that owns the Known stable record
//! (Home); this tab keeps no record of its own. The benchmark and the pictures have no job yet, so their buttons are
//! disabled and nothing is faked there. A run that is handed to the state (a fixture) shows as it will.

use super::mods::magnifier;
use super::{PageCx, StabilityPass};
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Row, Tone, section_header, segmented, tag};
use eframe::egui::{self, RichText};
use raul_core::stability::{Setup, Stability, signature};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::{Chip, Level, LogFilter, LogLine, State, Tab, place_count};
use raul_ui_service::stability::{StabilityRequest, StabilityResult, parse_result};
use std::time::{Duration, Instant};

crate::texts!(TEXTS {
    BENCHMARK = "Benchmark";
    RUN_BENCHMARK = "Run benchmark";
    NO_BENCHMARK = "No benchmark yet.";
    BENCHMARK_NOTE = "The benchmark cannot be started from here yet.";
    STABILITY = "Stability test";
    RUN_STABILITY = "Run stability test";
    CANCEL_RUN = "Cancel";
    STABLE_NOW = "This exact mod set and order passed a stability test.";
    NOT_STABLE = "This exact mod set and order has no passed test yet.";
    STABILITY_HOVER = "Switch on at least one mod to test.";
    NO_INSTANCE_HOVER = "There is no Instance to test.";
    STARTED = "Stability test started";
    STOPPING_TEST = "Stopping the test";
    STOPPED_IN = "The game stopped in {place}";
    COULD_NOT_RUN = "The stability test could not run";
    PASSED = "Passed";
    CRASHED = "Crashed";
    SHOW_IN_LOG = "Show in log";
    PICTURES = "Location pictures";
    TAKE_PICTURES = "Take pictures";
    NO_PICTURES = "No pictures yet.";
    PICTURES_NOTE = "Same spot, same time of day, side by side";
    PICTURES_HOVER = "The Toolbox cannot take pictures yet.";
    LOG = "Log";
    LOG_CLEAN = "Clean";
    WARNING = "Warning";
    ERROR = "Error";
    LOG_NONE = "No warnings or errors from the last runs.";
    FULL_LOG = "Full log";
    SEARCH_LOG = "Search the log";
    NOTHING_MATCHES = "Nothing matches.";
    TAB_STRIP = "Mods page tabs";
});

/// The tab's state, and the Known stable record it reads.
#[derive(Debug, Default)]
pub struct TestTab {
    /// Its toolkit-free state.
    pub state: State,
    /// The Known stable setups of the active profile.
    pub stability: Stability,
    /// Whether Tale of Two Wastelands is in, so the run covers the Capital Wasteland places too.
    pub ttw: bool,
    /// The job that runs the stability test, while one does.
    job: Option<JobId>,
    /// When the run started.
    started: Option<Instant>,
    /// The setup the run tests: the one at its start, whatever the lists become while it runs.
    run_setup: Option<Setup>,
    /// Cancel was pressed; the job has not ended yet.
    stopping: bool,
    /// The palette or the Home banner asked for a run: it starts when the tab is drawn with an Instance.
    pub autostart: bool,
}

impl TestTab {
    /// A tab in `state`, as a fixture shows it.
    pub fn with(state: State) -> TestTab {
        TestTab {
            state,
            ..TestTab::default()
        }
    }

    /// Ends the running test as passed: records the pass for `setup` at `now`. Returns whether one was running.
    pub fn record_passed(&mut self, setup: &Setup, now: u64, minutes: u32, hitches: u32) -> bool {
        let Some(label) = self.state.finish_passed(now, minutes, hitches) else {
            return false;
        };
        self.stability.record_pass(signature(setup), label, now);
        true
    }

    /// The chip of the card header for `setup`.
    pub fn chip(&self, setup: &Setup) -> Option<Chip> {
        Chip::of(
            setup.mods.iter().any(|(_, on)| *on),
            self.stability.is_known_stable(&signature(setup)),
        )
    }

    /// Draws the tab strip; returns the tab clicked.
    pub fn strip(&self, ui: &mut egui::Ui) -> Option<Tab> {
        let labels: Vec<String> = Tab::ALL.iter().map(|t| t.label().to_owned()).collect();
        let at = Tab::ALL
            .iter()
            .position(|t| *t == self.state.tab)
            .unwrap_or(0);
        segmented(ui, &labels, at).map(|i| Tab::ALL[i])
    }

    /// Draws the tab's content for `setup`, which is the setup of the Instance `instance` and its Profile `profile`.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        instance: Option<&str>,
        profile: Option<&str>,
    ) {
        let t = *cx.tokens;
        // The record has one owner; this is its latest state, for the chip.
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        self.follow_run(ui, cx);
        Self::benchmark(ui, &t);
        let request = instance.map(|i| StabilityRequest {
            instance: Some(i.into()),
            profile: profile.map(str::to_owned),
            ttw: setup.ttw,
        });
        let mut run = self.stability_card(ui, &t, setup, request.is_some());
        if std::mem::take(&mut self.autostart) && request.is_some() {
            run = Click::Run;
        }
        match run {
            Click::Run => {
                if let Some(request) = request {
                    self.start_run(ui, cx, setup, request);
                }
            }
            Click::Cancel => self.stop_run(cx),
            Click::None => {}
        }
        Self::pictures(ui, &t);
        self.log(ui, &t);
    }

    /// Starts the stability test of `setup` as a job.
    fn start_run(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        request: StabilityRequest,
    ) {
        if self.job.is_some() || !self.state.start(place_count(request.ttw)) {
            return;
        }
        match cx.jobs.start_stability(request) {
            Ok(id) => {
                self.job = Some(id);
                self.started = Some(Instant::now());
                self.run_setup = Some(setup.clone());
                self.stopping = false;
                self.state.log.push(LogLine::new(
                    Level::Info,
                    "00:00",
                    STARTED,
                    &format!("{} mods", setup.mods.iter().filter(|(_, on)| *on).count()),
                ));
                ui.ctx().request_repaint();
            }
            Err(e) => {
                self.state.cancel();
                self.state.log.push(LogLine::new(
                    Level::Error,
                    "00:00",
                    COULD_NOT_RUN,
                    &format!("{e:?}"),
                ));
            }
        }
    }

    /// Cancel: the card goes back to its last result at once; the job ends at its next safe point.
    fn stop_run(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.job {
            let _ = cx.jobs.cancel(id);
            self.stopping = true;
            self.state.cancel();
            cx.shell.status = Some(STOPPING_TEST.to_owned());
        }
    }

    /// Follows the job: the place it is at while it runs, its end when it has one.
    fn follow_run(&mut self, ui: &egui::Ui, cx: &mut PageCx<'_>) {
        let Some(id) = self.job else {
            return;
        };
        let elapsed = self.started.map_or(0, |at| at.elapsed().as_secs());
        let minutes = u32::try_from(elapsed / 60).unwrap_or(u32::MAX);
        if let Some(job) = cx.jobs.table().get(id) {
            let place = u32::try_from(job.done)
                .unwrap_or(u32::MAX)
                .saturating_add(1);
            self.state.advance(place, minutes, 0);
        }
        if !cx.jobs.is_over(id) {
            ui.ctx().request_repaint_after(Duration::from_millis(500));
            return;
        }
        self.job = None;
        self.started = None;
        let setup = self.run_setup.take();
        if std::mem::take(&mut self.stopping) {
            return;
        }
        let at = now_secs();
        let clock = format!("{:02}:{:02}", elapsed / 60, elapsed % 60);
        let result = cx
            .jobs
            .output(id)
            .filter(|o| o.code.is_some_and(|c| c <= 1))
            .and_then(|o| parse_result(&o.stdout));
        match (result, setup) {
            (Some(r), Some(setup)) if r.passed => {
                self.passed(cx, &setup, &r, at);
            }
            (Some(r), _) => self.crashed(&r, at, &clock),
            (None, _) => {
                let why = cx.jobs.output(id).map_or_else(
                    || {
                        cx.jobs
                            .failure(id)
                            .map_or_else(String::new, |f| f.what.clone())
                    },
                    super::settings::failure_of,
                );
                self.state.cancel();
                self.state
                    .log
                    .push(LogLine::new(Level::Error, &clock, COULD_NOT_RUN, &why));
            }
        }
    }

    /// The run passed: the card says so and the pass goes to the owner of the Known stable record.
    fn passed(&mut self, cx: &mut PageCx<'_>, setup: &Setup, r: &StabilityResult, at: u64) {
        let Some(label) = self.state.finish_passed(at, r.minutes, r.hitches) else {
            return;
        };
        cx.shell.stability_passes.push(StabilityPass {
            signature: signature(setup),
            label,
            at_secs: at,
        });
    }

    /// The game stopped in a place: the card says where, the log has what the engine said.
    fn crashed(&mut self, r: &StabilityResult, at: u64, clock: &str) {
        let place = r.crashed_at.clone().unwrap_or_default();
        self.state.finish_crashed(at, &place, r.minutes);
        let detail = r.lines.join("\n");
        self.state.log.push(LogLine::new(
            Level::Error,
            clock,
            &STOPPED_IN.replace("{place}", &place),
            &detail,
        ));
    }

    fn benchmark(ui: &mut egui::Ui, t: &Tokens) {
        widgets::card(ui, |ui| {
            card_header(ui, BENCHMARK, |ui| {
                disabled_small(ui, RUN_BENCHMARK, BENCHMARK_NOTE);
            });
            ui.add_space(8.0);
            ui.label(RichText::new(NO_BENCHMARK).color(t.muted.color()));
        });
    }

    fn stability_card(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        setup: &Setup,
        has_instance: bool,
    ) -> Click {
        let chip = self.chip(setup);
        let mut show_in_log = false;
        let mut click = Click::None;
        let any_on = setup.mods.iter().any(|(_, on)| *on);
        let idle = self.job.is_none();
        let ttw = self.ttw || setup.ttw;
        widgets::card(ui, |ui| {
            card_header(ui, STABILITY, |ui| {
                match chip {
                    Some(Chip::TestedStable) => tag(ui, Tone::Ok, Chip::TestedStable.label()),
                    Some(Chip::NotTested) => tag(ui, Tone::Warn, Chip::NotTested.label()),
                    None => return,
                };
            });
            ui.add_space(8.0);
            if let Some(p) = self.state.running {
                run_panel(ui, t, &p.stage_line(), &p.facts_line(), p.fraction());
            } else {
                let line = if chip == Some(Chip::TestedStable) {
                    STABLE_NOW
                } else {
                    NOT_STABLE
                };
                Row {
                    title: line,
                    sub: None,
                    selected: false,
                }
                .show(ui, |_| {});
                ui.add_space(widgets::sizes::ROWS_GAP);
                if let Some(last) = &self.state.last {
                    let (title, line) = (if last.passed() { PASSED } else { CRASHED }, last.line());
                    let response = Row {
                        title,
                        sub: Some(&line),
                        selected: false,
                    }
                    .show(ui, |ui| {
                        if !last.passed()
                            && widgets::small_button(ui, ButtonKind::Ghost, SHOW_IN_LOG).clicked()
                        {
                            show_in_log = true;
                        }
                    });
                    let _ = response;
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.state.note(ttw)).color(t.muted.color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.state.running.is_some() {
                        if widgets::button(ui, ButtonKind::Ghost, CANCEL_RUN).clicked() {
                            click = Click::Cancel;
                        }
                    } else {
                        let kind = if chip == Some(Chip::TestedStable) {
                            ButtonKind::Ghost
                        } else {
                            ButtonKind::Primary
                        };
                        let can = idle && any_on && has_instance;
                        let hover = if has_instance {
                            STABILITY_HOVER
                        } else {
                            NO_INSTANCE_HOVER
                        };
                        let button =
                            ui.add_enabled_ui(can, |ui| widgets::button(ui, kind, RUN_STABILITY));
                        let clicked = button.inner.clicked();
                        button.response.on_disabled_hover_text(hover);
                        if can && clicked {
                            click = Click::Run;
                        }
                    }
                });
            });
        });
        if show_in_log {
            self.state.show_crash_in_log();
        }
        click
    }

    fn pictures(ui: &mut egui::Ui, t: &Tokens) {
        widgets::card(ui, |ui| {
            card_header(ui, PICTURES, |_| {});
            ui.add_space(8.0);
            ui.label(RichText::new(NO_PICTURES).color(t.muted.color()));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(PICTURES_NOTE).color(t.muted.color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_enabled_ui(false, |ui| {
                        widgets::button(ui, ButtonKind::Primary, TAKE_PICTURES)
                    })
                    .response
                    .on_disabled_hover_text(PICTURES_HOVER);
                });
            });
        });
    }

    fn log(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let (warnings, errors) = (self.state.warnings(), self.state.errors());
        widgets::card(ui, |ui| {
            card_header(ui, LOG, |ui| {
                if errors > 0 {
                    tag(ui, Tone::Err, &count(errors, "error"));
                }
                if warnings > 0 {
                    tag(ui, Tone::Warn, &count(warnings, "warning"));
                }
                if warnings + errors == 0 {
                    tag(ui, Tone::Ok, LOG_CLEAN);
                }
            });
            ui.add_space(8.0);
            let preview = self.state.preview();
            if preview.is_empty() {
                ui.label(RichText::new(LOG_NONE).color(t.muted.color()));
            }
            for line in preview {
                log_line(ui, line, false);
            }
            let title = format!("{FULL_LOG} · {} lines", self.state.log.len());
            let open = self.state.full_log_open;
            let response = widgets::fold_row(
                ui,
                &title,
                open,
                |ui| {
                    ui.label(RichText::new(&title).color(t.muted.color()));
                },
                |ui| self.full_log(ui, t),
            );
            if response.clicked() {
                self.state.full_log_open = !open;
            }
        });
    }

    fn full_log(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        {
            let labels: Vec<String> = LogFilter::ALL
                .iter()
                .map(|f| f.label().to_owned())
                .collect();
            let at = LogFilter::ALL
                .iter()
                .position(|f| *f == self.state.filter)
                .unwrap_or(0);
            if let Some(i) = segmented(ui, &labels, at) {
                self.state.filter = LogFilter::ALL[i];
            }
            ui.add_space(8.0);
            egui::Frame::new()
                .fill(t.raise2.color())
                .corner_radius(widgets::sizes::BUTTON_HEIGHT / 2.0)
                .inner_margin(egui::Margin::symmetric(16, 0))
                .show(ui, |ui| {
                    ui.set_height(widgets::sizes::BUTTON_HEIGHT);
                    ui.set_width(ui.available_width().min(260.0));
                    ui.horizontal_centered(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        magnifier(ui, rect.center(), t);
                        let width = ui.available_width();
                        ui.add_sized(
                            [width, 24.0],
                            egui::TextEdit::singleline(&mut self.state.query)
                                .hint_text(SEARCH_LOG)
                                .frame(egui::Frame::NONE)
                                .align(egui::Align2::LEFT_CENTER),
                        );
                    });
                });
        }
        ui.add_space(8.0);
        let shown = self.state.shown();
        if shown.is_empty() {
            ui.label(RichText::new(NOTHING_MATCHES).color(t.muted.color()));
        }
        for i in shown {
            let line = self.state.log[i].clone();
            if log_line(ui, &line, self.state.opened == Some(i)).clicked() {
                self.state.toggle_line(i);
            }
        }
    }
}

/// What the stability card was asked.
enum Click {
    None,
    Run,
    Cancel,
}

/// Seconds since the Unix epoch.
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// "3 warnings", "1 error".
fn count(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// A card's header: the section bar with its title, and `trailing` at its right end.
fn card_header(ui: &mut egui::Ui, title: &str, trailing: impl FnOnce(&mut egui::Ui)) {
    let response = section_header(ui, title);
    let inner = response.rect.shrink2(egui::vec2(12.0, 0.0));
    let mut right = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    trailing(&mut right);
}

/// A small primary button that cannot be pressed, saying why on hover.
fn disabled_small(ui: &mut egui::Ui, label: &str, why: &str) {
    ui.add_enabled_ui(false, |ui| {
        widgets::small_button(ui, ButtonKind::Primary, label)
    })
    .response
    .on_disabled_hover_text(why);
}

/// The running panel: the stage, the facts and the progress bar.
fn run_panel(ui: &mut egui::Ui, t: &Tokens, stage: &str, facts: &str, fraction: f32) {
    egui::Frame::new()
        .fill(t.sunk.color())
        .corner_radius(widgets::sizes::ROW_RADIUS)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(stage).family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
            );
            ui.label(RichText::new(facts).color(t.muted.color()));
            ui.add_space(6.0);
            widgets::progress(ui, Some(fraction));
        });
}

/// One line of the log: its time and its text, a tag for a warning or an error; opened, its detail under it.
fn log_line(ui: &mut egui::Ui, line: &LogLine, open: bool) -> egui::Response {
    let sub = open
        .then_some(line.detail.as_str())
        .filter(|d| !d.is_empty());
    let title = format!("{}  {}", line.time, line.text);
    Row {
        title: &title,
        sub,
        selected: open,
    }
    .show(ui, |ui| match line.level {
        Level::Info => {}
        Level::Warning => {
            tag(ui, Tone::Warn, WARNING);
        }
        Level::Error => {
            tag(ui, Tone::Err, ERROR);
        }
    })
}

/// The Instance the fixtures test.
const FIXTURE_INSTANCE: &str = "/users/player/raul-storage/instance";

/// The states the snapshot tests render (UI-RULES S1).
pub fn fixtures() -> Vec<super::Fixture> {
    use raul_ui_model::pages::mods::{ModEntry, State as ModsState};
    let mut mods = ModsState {
        instance: Some(FIXTURE_INSTANCE.to_owned()),
        ..ModsState::default()
    };
    let names = ["Sample Texture Pack", "Sample Weapons", "Sample Quest"];
    mods.listed(
        "Default".to_owned(),
        names
            .iter()
            .enumerate()
            .map(|(i, n)| ModEntry::named(*n, i + 1))
            .collect(),
    );
    let page = |tab: TestTab| {
        let mut p = super::mods::Mods::with(mods.clone());
        p.test = tab;
        p
    };
    let open = || State {
        tab: Tab::TestSetup,
        ..State::default()
    };
    let setup = page(TestTab::default()).setup();
    let log = vec![
        LogLine::new(
            Level::Info,
            "00:00",
            "Stability test started",
            "3 mods, 4 plugins",
        ),
        LogLine::new(
            Level::Warning,
            "03:12",
            "Missing texture in Sample Texture Pack",
            "A shrub near Primm uses a texture the mod does not ship. It draws grey; nothing breaks.",
        ),
        LogLine::new(
            Level::Warning,
            "06:40",
            "Slow place load: Freeside (2.1 s)",
            "",
        ),
        LogLine::new(
            Level::Warning,
            "09:05",
            "Face tint mismatch for two characters",
            "",
        ),
        LogLine::new(
            Level::Error,
            "11:02",
            "The game stopped in Freeside",
            "Access violation.",
        ),
    ];

    let never = TestTab::with(open());

    let mut running = TestTab::with(open());
    running.state.start(place_count(false));
    running.state.advance(23, 12, 1);

    let mut passed = TestTab::with(open());
    passed.state.start(place_count(false));
    passed.state.advance(80, 40, 1);
    passed.record_passed(&setup, 1_732_752_000, 40, 1);

    let mut crashed = TestTab::with(State {
        log: log.clone(),
        ..open()
    });
    crashed.state.start(place_count(false));
    crashed.state.finish_crashed(1_732_752_000, "Freeside", 11);
    crashed.state.show_crash_in_log();

    let mut full_log = TestTab::with(State {
        log,
        full_log_open: true,
        opened: Some(1),
        filter: LogFilter::Warnings,
        ..open()
    });
    full_log.ttw = true;

    // The Instance is the shell's too, so the page keeps it and the Run button is available, as it is for a person.
    let with_instance = |name, page| {
        let mut f = super::Fixture::new(name, page);
        f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
        f
    };
    vec![
        with_instance("test-never-run", page(never)),
        with_instance("test-running", page(running)),
        with_instance("test-passed", page(passed)),
        with_instance("test-crashed", page(crashed)),
        with_instance("test-log", page(full_log)),
    ]
}
