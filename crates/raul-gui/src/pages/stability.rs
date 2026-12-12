// SPDX-License-Identifier: GPL-3.0-only
//! The Stability tests page of the Play group (demo: "Stability tests", F-TEST-01, F-TEST-03, F-TEST-04, F-TEST-06): the
//! banner for a setup nobody tested, the stability test card with the last result and the setups known stable, and the
//! log of the runs.
//!
//! The test runs: Run starts `raul stability` (the sweep `raul scene sweep` also runs) over the Mojave places (and the Capital Wasteland ones with Tale of Two
//! Wastelands) as a job in this process ([`raul_ui_service::stability`]), the card follows the place it is at, and
//! Cancel ends it. A pass is handed to the shell, which gives it to the page that owns the Known stable record (Home);
//! this page keeps no record of its own, it lists the one it is shown. The log keeps the warnings and errors of the runs,
//! saved with the profile. The page follows its run whichever page is open ([`Page::background`]), so a run that ends
//! elsewhere is recorded then.

use super::home::Mark;
use super::mods_test::{
    BUSY_REASON, CANCELLED, CANNOT_START, COULD_NOT_RUN, CRASHED, Click, FINISHED, FINISHED_PASSED,
    INTERRUPTED, INTERRUPTED_WHY, NO_INSTANCE_HOVER, PASSED, REASON_UNKNOWN, RUN_STABILITY,
    SHOW_IN_LOG, STABILITY_HOVER, STARTED, STOPPED_IN, STOPPING_TEST, TEXTS, count, now_secs,
    refused_reason, running_section,
};
use super::mods_test::{EXPORT_DONE, EXPORT_FAILED, EXPORT_FILE, EXPORT_LOG_TITLE};
use super::{Page, PageCx, StabilityPass, Task};
use crate::icons::Icon;
use crate::local_time::clock;
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_core::stability::{Setup, Stability, signature};
use raul_ui_model::eta::Eta;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mods_test::{Chip, Level, LogLine, RunResult, State, Suite, place_count};
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::stability::{
    PlaceEntry, StabilityRequest, StabilityResult, parse_result, parse_stream,
};
use std::time::{Duration, Instant};

/// The Stability tests page: the run, the known stable setups and the log.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub struct StabilityPage {
    /// Its toolkit-free state: the run that goes on and the log.
    pub state: State,
    /// The Known stable setups of the active profile, as the shell shares them.
    pub stability: Stability,
    /// The job that runs the stability test, while one does.
    job: Option<JobId>,
    /// When the run started.
    started: Option<Instant>,
    /// The time left, estimated from how fast the places load (the estimate every progress bar uses).
    eta: Eta,
    /// The setup the run tests: the one at its start, whatever the lists become while it runs.
    run_setup: Option<Setup>,
    /// The Profile the run tests, as the window showed it at the start; `None`: the Instance's own.
    run_profile: Option<String>,
    /// Cancel was pressed; the job has not ended yet.
    stopping: bool,
    /// The window is quitting: the run's end is logged as interrupted, not as cancelled.
    quitting: bool,
    /// The palette or the Home banner asked for a run: it starts when the page is drawn with an Instance.
    pub autostart: bool,
    /// The lines of the full log that show.
    shown: super::mods_test::log::Shown,
    /// The number of the last line of the engine's live log the page has taken, so each line is taken once.
    streamed: u64,
    /// The run's own estimate of its time, read from the job: the page shows what the service reckoned.
    estimate: Option<raul_ui_service::stability::Estimate>,
    /// Whether the setup the page last drew is known stable (`None`: no mod is on); the header pill follows it.
    shown_stable: Option<bool>,
    /// Why the last start did not run, shown above the card until a run starts or the test ends.
    refused: Option<&'static str>,
}

/// Milliseconds a load cell took in the profile's past runs, for the run's own estimate; 0 when none was measured.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn pace_ms(state: &State) -> u32 {
    if state
        .runs
        .iter()
        .map(|r| &r.meta)
        .chain(state.run.iter())
        .any(|m| {
            m.places > 0
                && m.secs > 0
                && m.result == Some(raul_ui_model::pages::mods_test::RunResult::Passed)
        })
    {
        (state.secs_per_cell() * 1000.0).round() as u32
    } else {
        0
    }
}
/// What the log says of a passed Rapid test.
const RAPID_NOT_TESTED: &str =
    "it looks at ten places only, so the setup still needs an Extended test to count as tested";

/// What the dialog of Export log is asked for, to take its answer.
const EXPORT_TAG: &str = "stability.export-log";

/// The line the log keeps for a place: its name, load time, hitches and result, "Freeside · loaded in 2.4 s · 0 hitches · ok".
/// A place with hitches is a warning, one the engine did not get through an error. What the engine does not say is left out.
#[allow(clippy::cast_precision_loss)]
fn place_line(p: &PlaceEntry) -> LogLine {
    let mut parts = vec![p.name.clone()];
    if let Some(ms) = p.load_ms {
        parts.push(format!("loaded in {:.1} s", ms as f64 / 1000.0));
    }
    if let Some(n) = p.hitches {
        parts.push(format!("{n} {}", if n == 1 { "hitch" } else { "hitches" }));
    }
    parts.push(if p.passed { "ok" } else { "failed" }.to_owned());
    let level = if !p.passed {
        Level::Error
    } else if p.hitches.is_some_and(|n| n > 0) {
        Level::Warning
    } else {
        Level::Info
    };
    LogLine::new(level, &clock(p.at_secs), &parts.join(" · "), "")
}

impl StabilityPage {
    /// A page in `state`, as a fixture shows it.
    pub fn with(state: State) -> StabilityPage {
        StabilityPage {
            state,
            ..StabilityPage::default()
        }
    }

    /// Whether a stability test goes on.
    pub fn running(&self) -> bool {
        self.job.is_some()
    }

    /// Ends the running test as passed: records the pass for `setup` at `now`, when the test was an Extended one (a Rapid
    /// pass is shown as its own result and never makes a setup tested). Returns whether one was running.
    pub fn record_passed(&mut self, setup: &Setup, now: u64, minutes: u32, hitches: u32) -> bool {
        let counts = self.state.run_suite().counts_as_tested();
        let Some(label) = self.state.finish_passed(now, minutes, hitches) else {
            return false;
        };
        if counts {
            self.stability.record_pass(signature(setup), label, now);
        }
        true
    }

    /// The chip of the card header for `setup`.
    pub fn chip(&self, setup: &Setup) -> Option<Chip> {
        Chip::of(
            setup.mods.iter().any(|(_, on)| *on),
            self.stability.is_known_stable(&signature(setup)),
        )
    }

    /// Says why a run cannot start, so a start that did nothing is never silent.
    fn refuse(&mut self, ui: &egui::Ui, why: &'static str) {
        self.refused = Some(why);
        ui.ctx().request_repaint();
    }

    /// Why a run that needs the game cannot start: another run of the game is going. Other jobs do not matter.
    fn busy(cx: &PageCx<'_>) -> Option<&'static str> {
        super::mods_test::game_busy(cx.jobs, cx.shell)
    }

    /// Why Run cannot start now, in words; `None` when it can. The card and an autostart both ask this, so a palette
    /// run never starts what the button would not, and an empty setup nobody read is never tested.
    fn cannot_start(
        setup: Option<&Setup>,
        read: super::ModRead,
        has_instance: bool,
        busy: Option<&'static str>,
    ) -> Option<&'static str> {
        if !has_instance {
            Some(NO_INSTANCE_HOVER)
        } else if let Some(why) = super::mods_test::setup_refusal(setup, read) {
            Some(why)
        } else {
            busy
        }
    }

    /// Starts the stability test of `setup` as a job.
    fn start_run(
        &mut self,
        ui: &egui::Ui,
        cx: &mut PageCx<'_>,
        setup: &Setup,
        request: StabilityRequest,
    ) {
        if let Some(why) = Self::busy(cx) {
            self.refuse(ui, why);
            return;
        }
        self.state.suite = request.suite;
        if !self.state.start(request.suite.places(request.ttw)) {
            self.refuse(ui, BUSY_REASON);
            return;
        }
        self.state.begin_run(now_secs());
        self.state.set_run_places(place_count(request.ttw));
        let profile = request.profile.clone();
        let (suite, places) = (request.suite, request.suite.places(request.ttw));
        match cx.jobs.start_stability(request) {
            Ok(id) => {
                self.job = Some(id);
                self.refused = None;
                self.started = Some(Instant::now());
                self.eta = Eta::new();
                self.run_setup = Some(setup.clone());
                self.run_profile = profile;
                self.stopping = false;
                self.streamed = 0;
                self.estimate = None;
                // The start says which test it is, so the log of every run shows the suite it used.
                self.state.push_log(LogLine::new(
                    Level::Info,
                    &clock(now_secs()),
                    STARTED,
                    &format!("{} test, {places} places", suite.label()),
                ));
                ui.ctx().request_repaint();
            }
            Err(e) => {
                self.refuse(ui, COULD_NOT_RUN);
                self.state.cancel();
                self.state.end_run(now_secs(), RunResult::CouldNotRun);
                self.state.push_log(LogLine::new(
                    Level::Error,
                    &clock(now_secs()),
                    COULD_NOT_RUN,
                    refused_reason(&e),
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
    fn follow_run(&mut self, ctx: Option<&egui::Context>, cx: &mut PageCx<'_>) {
        let Some(id) = self.job else {
            return;
        };
        let elapsed_f = self.started.map_or(0.0, |at| at.elapsed().as_secs_f64());
        let elapsed = self.started.map_or(0, |at| at.elapsed().as_secs());
        let minutes = u32::try_from(elapsed / 60).unwrap_or(u32::MAX);
        if let Some(job) = cx.jobs.table().get(id) {
            let place = u32::try_from(job.done)
                .unwrap_or(u32::MAX)
                .saturating_add(1);
            // The job reports the place and the time, never the hitches: what the run counted stays, and a run that
            // counted none does not have "hitches 0" put in its mouth.
            self.state.advance_place(place, minutes);
            self.estimate = raul_ui_service::stability::parse_estimate(&job.log_tail);
            // The engine's log as it is written: the curated lines the job carries, each taken once.
            for message in &job.log_tail {
                if let Some((n, at, level, text)) = parse_stream(message)
                    && n > self.streamed
                {
                    self.streamed = n;
                    let level = match level {
                        raul_cli::scene::StreamLevel::Info => Level::Info,
                        raul_cli::scene::StreamLevel::Warn => Level::Warning,
                        raul_cli::scene::StreamLevel::Error => Level::Error,
                    };
                    self.state
                        .push_log(LogLine::new(level, &clock(at), &text, ""));
                }
            }
            if let Some(p) = self.state.running {
                self.eta.sample(elapsed_f, p.fraction());
            }
        }
        if !cx.jobs.is_over(id) {
            if let Some(ctx) = ctx {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            return;
        }
        self.job = None;
        self.started = None;
        self.refused = None;
        let setup = self.run_setup.take();
        if std::mem::take(&mut self.stopping) {
            // The run was cancelled: the log says it ended, so no start stands without an end. A quit says it was
            // interrupted, so the next start does not read it as a crash or a pass (#943, #989).
            if self.quitting {
                self.state.push_log(LogLine::new(
                    Level::Info,
                    &clock(now_secs()),
                    INTERRUPTED,
                    INTERRUPTED_WHY,
                ));
                self.state.end_run(now_secs(), RunResult::Interrupted);
            } else {
                self.state
                    .push_log(LogLine::new(Level::Info, &clock(now_secs()), CANCELLED, ""));
                self.state.end_run(now_secs(), RunResult::Cancelled);
            }
            return;
        }
        let at = now_secs();
        let result = cx
            .jobs
            .output(id)
            .filter(|o| o.code.is_some_and(|c| c <= 1))
            .and_then(|o| parse_result(&o.stdout));
        match (result, setup) {
            (Some(r), Some(setup)) if r.passed => {
                self.log_engine(&r);
                self.passed(cx, &setup, &r, at);
                self.state.end_run(at, RunResult::Passed);
            }
            (Some(r), _) => {
                self.log_engine(&r);
                self.crashed(&r, at, &clock(at));
                self.state.end_run(at, RunResult::Crashed);
            }
            (None, _) => {
                let why = cx.jobs.output(id).map_or_else(
                    || {
                        cx.jobs
                            .failure(id)
                            .map_or_else(|| REASON_UNKNOWN.to_owned(), |f| f.what.clone())
                    },
                    super::settings::failure_of,
                );
                self.state.cancel();
                self.state
                    .push_log(LogLine::new(Level::Error, &clock(at), COULD_NOT_RUN, &why));
                self.state.end_run(at, RunResult::CouldNotRun);
            }
        }
    }

    /// The log of the run: a line for each place (its name, load time, hitches and result) and the warnings and errors the
    /// engine logged, each with the place it came at, all in the order they happened.
    fn log_engine(&mut self, r: &StabilityResult) {
        if let Some(run) = &mut self.state.run {
            run.out_dirs.clone_from(&r.out_dirs);
        }
        // A run whose log was streamed has these lines already; the result only has them for a run that was not.
        if self.streamed > 0 {
            return;
        }
        let mut lines: Vec<(u64, LogLine)> = Vec::new();
        for place in r.places_log.iter().filter(|p| p.at_secs > 0) {
            // A place the engine never reached has no time, and no line: its failure is told with the others'.
            lines.push((place.at_secs, place_line(place)));
        }
        for entry in &r.engine_log {
            let text = if entry.place.is_empty() {
                entry.text.clone()
            } else {
                format!("{}: {}", entry.place, entry.text)
            };
            lines.push((
                entry.at_secs,
                LogLine::new(
                    if entry.error {
                        Level::Error
                    } else {
                        Level::Warning
                    },
                    &clock(entry.at_secs),
                    &text,
                    "",
                ),
            ));
        }
        // Stable: a place's line stays before what the engine said in it, which was logged after the player was sent.
        lines.sort_by_key(|l| l.0);
        for (_, line) in lines {
            self.state.push_log(line);
        }
    }

    /// The run passed: the card says so and the pass goes to the owner of the Known stable record.
    fn passed(&mut self, cx: &mut PageCx<'_>, setup: &Setup, r: &StabilityResult, at: u64) {
        let suite = self.state.run_suite();
        let Some(label) = self.state.finish_passed(at, r.minutes, r.hitches) else {
            return;
        };
        self.state.push_log(LogLine::new(
            Level::Info,
            &clock(at),
            FINISHED,
            &if suite.counts_as_tested() {
                FINISHED_PASSED.to_owned()
            } else {
                format!(
                    "{FINISHED_PASSED} ({} test): {RAPID_NOT_TESTED}",
                    suite.label()
                )
            },
        ));
        if !suite.counts_as_tested() {
            // A Rapid pass is its own result: the setup stays "Not tested yet" until an Extended test passes, so nothing
            // goes to the Known stable record or to the point "Revert to last stable" goes back to.
            return;
        }
        cx.shell.stability_passes.push(StabilityPass {
            signature: signature(setup),
            label,
            at_secs: at,
        });
        // The journal position of this setup is what "Revert to last stable" goes back to. Home, which owns whether
        // that is on offer, looks again when it takes the pass; a point that could not be saved is then not offered.
        if let Some(instance) = &cx.shell.instance {
            let root = std::path::Path::new(instance);
            let tested = self.run_profile.as_deref();
            if let Ok(profile) = raul_core::stable_point::resolve_profile(root, tested) {
                let _ = raul_core::stable_point::record(root, &profile, at);
            }
        }
    }

    /// Writes the log where the dialog of Export log said (where a dialog cannot open: the Downloads folder) and says so.
    fn take_export(&mut self, cx: &mut PageCx<'_>) {
        let path = match cx.shell.picker.take(EXPORT_TAG) {
            Some(crate::picker::Reply::Chosen(path)) => path,
            Some(crate::picker::Reply::Unavailable) => {
                raul_ui_model::pages::ttw::default_downloads(cx.shell.home.as_deref())
                    .join(EXPORT_FILE)
            }
            Some(crate::picker::Reply::Cancelled) | None => return,
        };
        let dirs: Vec<std::path::PathBuf> = self.state.shown_run().map_or_else(Vec::new, |r| {
            r.out_dirs.iter().map(std::path::PathBuf::from).collect()
        });
        let text = raul_ui_service::log_export::export_text(self.state.lines(), &dirs);
        let said = match std::fs::write(&path, text) {
            Ok(()) => format!("{EXPORT_DONE}: {}", path.display()),
            Err(e) => format!("{EXPORT_FAILED}: {e}"),
        };
        cx.shell.toast(said);
    }

    /// The game stopped in a place: the card says where, the log has what the engine said.
    fn crashed(&mut self, r: &StabilityResult, at: u64, clock: &str) {
        let place = r.crashed_at.clone().unwrap_or_default();
        self.state.finish_crashed(at, &place, r.minutes);
        let detail = r.lines.join("\n");
        self.state.push_log(LogLine::new(
            Level::Error,
            clock,
            &STOPPED_IN.replace("{place}", &place),
            &detail,
        ));
    }

    /// The stability test card: Run (or Cancel), the progress while it runs, the last result, the known stable setups.
    fn stability_card(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        setup: &Setup,
        refuse: Option<&'static str>,
    ) -> Click {
        let chip = self.chip(setup);
        let mut show_in_log = false;
        let mut click = Click::None;
        widgets::card(ui, |ui| {
            // The page header above carries the title and the "Not tested yet" chip: the card repeats neither.
            if let Some(p) = self.state.running {
                // The run is one progress section with Cancel at the bar; the plan note and Run come back with the result.
                if running_section(ui, &p.step_line(), p.fraction(), self.estimate) {
                    click = Click::Cancel;
                }
                return;
            }
            let labels: Vec<String> = Suite::ALL
                .iter()
                .map(|s| s.choice_label(setup.ttw))
                .collect();
            let picked = Suite::ALL.iter().position(|s| *s == self.state.suite);
            ui.vertical_centered(|ui| {
                if let Some(i) = widgets::segmented(ui, &labels, picked.unwrap_or(0)) {
                    self.state.suite = Suite::ALL[i];
                }
            });
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
            ui.horizontal(|ui| {
                ui.label(RichText::new(self.state.note(setup.ttw)).color(t.muted.color()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let kind = if chip == Some(Chip::TestedStable) {
                        ButtonKind::Ghost
                    } else {
                        ButtonKind::Primary
                    };
                    let hover = match refuse {
                        Some(why) => why,
                        None => STABILITY_HOVER,
                    };
                    let button = ui.add_enabled_ui(refuse.is_none(), |ui| {
                        widgets::button_icon(ui, kind, Some(Icon::Play), RUN_STABILITY)
                    });
                    let clicked = button.inner.clicked();
                    button.response.on_disabled_hover_text(hover);
                    if refuse.is_none() && clicked {
                        click = Click::Run;
                    }
                });
            });
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
            if let Some(last) = &self.state.last {
                let passed = last.passed();
                let line = last.line();
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        let (tone, word) = if passed {
                            (Tone::Ok, PASSED)
                        } else {
                            (Tone::Err, CRASHED)
                        };
                        widgets::status_text(ui, tone, word);
                        // The button takes its place at the end first; the line has the room between the two and
                        // wraps in it, so a narrow window widens neither the row nor the page.
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if !passed
                                && widgets::small_button(ui, ButtonKind::Ghost, SHOW_IN_LOG)
                                    .clicked()
                            {
                                show_in_log = true;
                            }
                            ui.with_layout(
                                egui::Layout::left_to_right(egui::Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&line).color(t.muted.color()),
                                        )
                                        .wrap(),
                                    );
                                },
                            );
                        });
                    });
                });
            }
        });
        if show_in_log {
            self.state.show_crash_in_log();
        }
        click
    }
}

impl Page for StabilityPage {
    fn view(&self) -> View {
        View::Page(PageId::Stability)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_STABILITY
    }

    fn nav_facts(&self) -> super::NavFacts {
        super::NavFacts {
            known_stable: self.shown_stable,
            ..super::NavFacts::default()
        }
    }

    fn state_line(&self) -> String {
        // Every way a run ends counts, so a crash or a start that was refused is not "0 runs" beside its own log line.
        let stopped = STOPPED_IN.strip_suffix("{place}").unwrap_or(STOPPED_IN);
        let runs = self
            .state
            .log
            .iter()
            .filter(|l| {
                l.text == FINISHED || l.text == COULD_NOT_RUN || l.text.starts_with(stopped)
            })
            .count();
        count(runs, "run")
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if let Some(known) = &cx.shell.stability {
            self.stability.clone_from(known);
        }
        if let Some(why) = self.refused {
            crate::blocks::notice_card(ui, &t, Mark::Warning, CANNOT_START, why, |_| {});
            ui.add_space(crate::layout::SECTION_HEADER_GAP);
        }
        // Until the Mods page has read its list there is no setup to test, and the refusal says which (A59).
        let setup = cx.shell.mod_setup.clone();
        let shown = setup.clone().unwrap_or(Setup {
            mods: Vec::new(),
            plugins: Vec::new(),
            ttw: false,
        });
        if self.autostart {
            // The Home banner and the palette ask for the test that counts.
            self.state.suite = Suite::Extended;
        }
        let suite = self.state.suite;
        let request = cx.shell.instance.as_deref().map(|i| StabilityRequest {
            instance: Some(i.into()),
            profile: Some(cx.shell.active_profile.clone()).filter(|p| !p.is_empty()),
            ttw: shown.ttw,
            ms_per_cell: pace_ms(&self.state),
            suite,
        });
        self.shown_stable = match self.chip(&shown) {
            Some(Chip::TestedStable) => Some(true),
            Some(Chip::NotTested) => Some(false),
            None => None,
        };
        let busy = Self::busy(cx);
        let refuse = Self::cannot_start(setup.as_ref(), cx.shell.mod_read, request.is_some(), busy);
        let mut run = self.stability_card(ui, &t, &shown, refuse);
        if std::mem::take(&mut self.autostart) {
            run = Click::Run;
        }
        match run {
            Click::Run => match refuse {
                Some(why) => self.refuse(ui, why),
                None => {
                    if let (Some(request), Some(setup)) = (request, setup) {
                        self.start_run(ui, cx, &setup, request);
                    }
                }
            },
            Click::Cancel => self.stop_run(cx),
            Click::None => {}
        }
        let asked = super::mods_test::log::card(ui, &t, &mut self.state, &mut self.shown);
        if asked.export {
            let start = Some(raul_ui_model::pages::ttw::default_downloads(
                cx.shell.home.as_deref(),
            ));
            let ask = crate::picker::Ask::save(EXPORT_LOG_TITLE, EXPORT_FILE, &["txt"], start);
            cx.shell.picker.ask(EXPORT_TAG, ask, Some(ui.ctx().clone()));
        }
        self.take_export(cx);
    }

    fn restore(&mut self, saved: &crate::store::AppState) {
        self.stability = saved.stability();
        self.state.log = saved.test_log();
        close_open_runs(&mut self.state.log);
        (self.state.runs, self.state.run) = saved.test_runs();
        self.state.viewing = None;
        self.state.close_unfinished_run();
        self.shown.height = saved.shared.stability_log_height;
        self.state.revision += 1;
        self.state.opened = None;
    }

    fn capture(&self, saved: &mut crate::store::AppState) {
        saved.set_test_log(self.state.log.clone());
        saved.set_test_runs(self.state.runs.clone(), self.state.run.clone());
        saved.shared.stability_log_height = self.shown.height;
    }

    fn holds_profile(&self) -> bool {
        self.running()
    }

    fn running_jobs(&self) -> Vec<super::RunningJob> {
        self.job
            .filter(|_| !self.stopping)
            .map(|id| super::RunningJob {
                id,
                label: super::mods_test::STABILITY,
            })
            .into_iter()
            .collect()
    }

    fn cancel_running(&mut self, id: raul_ui_model::job::JobId, cx: &mut PageCx<'_>) {
        if self.job == Some(id) {
            self.stop_run(cx);
        }
    }

    fn quitting(&mut self) {
        self.quitting = true;
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        let ctx = cx.repaint.clone();
        self.follow_run(ctx.as_ref(), cx);
        cx.shell.stability_running = self.state.running.map(|p| p.fraction());
    }

    fn palette_task(&mut self, task: &Task, _cx: &mut PageCx<'_>) -> bool {
        if *task == Task::RunStabilityTest {
            self.autostart = true;
            return true;
        }
        false
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }
}

/// Whether `line` ends a run: the log keeps no start without an end.
fn ends_a_run(line: &LogLine) -> bool {
    let stopped = STOPPED_IN.strip_suffix("{place}").unwrap_or(STOPPED_IN);
    line.text == FINISHED
        || line.text == COULD_NOT_RUN
        || line.text == CANCELLED
        || line.text == INTERRUPTED
        || line.text.starts_with(stopped)
}

/// Gives every run of the saved `log` that has a start and no end an end: a run that was cut off by closing the Toolbox
/// leaves its start behind, and the next runs would then stack "Stability test started" lines with nothing between them.
fn close_open_runs(log: &mut Vec<LogLine>) {
    let mut at = 0;
    while at < log.len() {
        if log[at].text != STARTED {
            at += 1;
            continue;
        }
        let next = log[at + 1..]
            .iter()
            .position(|l| l.text == STARTED)
            .map_or(log.len(), |p| at + 1 + p);
        if log[at + 1..next].iter().any(ends_a_run) {
            at = next;
        } else {
            let time = log[next - 1].time.clone();
            log.insert(
                next,
                LogLine::new(Level::Info, &time, INTERRUPTED, INTERRUPTED_WHY),
            );
            at = next + 1;
        }
    }
}

/// The Instance the fixtures test.
const FIXTURE_INSTANCE: &str = "/users/player/raul-storage/instance";

/// The states the page's tests run (UI-RULES S1).
pub fn fixtures() -> Vec<super::Fixture> {
    let names = ["Sample Texture Pack", "Sample Weapons", "Sample Quest"];
    let setup = Setup {
        mods: names.iter().map(|n| ((*n).to_owned(), true)).collect(),
        plugins: Vec::new(),
        ttw: false,
    };
    let open = || State::default();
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

    let never = StabilityPage::with(open());

    let mut running = StabilityPage::with(open());
    running.state.start(place_count(false));
    running.state.advance(23, 12, 1);
    // Two samples a minute apart give the estimate the card shows.
    running.eta.sample(0.0, 0.0);
    running
        .eta
        .sample(60.0, running.state.running.map_or(0.0, |p| p.fraction()));

    let mut passed = StabilityPage::with(open());
    passed.state.start(place_count(false));
    passed.state.advance(80, 40, 1);
    passed.record_passed(&setup, 1_732_752_000, 40, 1);

    let mut crashed = StabilityPage::with(State {
        log: log.clone(),
        ..open()
    });
    crashed.state.start(place_count(false));
    crashed.state.finish_crashed(1_732_752_000, "Freeside", 11);
    crashed.state.show_crash_in_log();

    let full_log = StabilityPage::with(State {
        log,
        full_log_open: true,
        opened: Some(1),
        filter: raul_ui_model::pages::mods_test::LogFilter::Warnings,
        ..open()
    });

    // The Instance and the mod setup are the shell's, so the page keeps the Run button available, as it is for a person.
    let with_setup = |name, page| {
        let mut f = super::Fixture::new(name, page);
        f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
        f.shell.mod_setup = Some(setup.clone());
        f
    };
    vec![
        with_setup("never-run", never),
        with_setup("running", running),
        with_setup("passed", passed),
        with_setup("crashed", crashed),
        with_setup("log", full_log),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The height the log box was dragged to is kept with the other saved state, and the next page takes it.
    #[test]
    fn the_dragged_log_height_survives_closing_and_reopening() {
        let mut page = StabilityPage::default();
        page.shown.height = Some(412.0);
        let mut saved = crate::store::AppState::default();
        page.capture(&mut saved);
        let json = serde_json::to_string(&saved).unwrap();
        let back: crate::store::AppState = serde_json::from_str(&json).unwrap();
        let mut reopened = StabilityPage::default();
        assert_eq!(
            reopened.shown.height, None,
            "the default until a height is saved"
        );
        reopened.restore(&back);
        assert_eq!(reopened.shown.height, Some(412.0));
    }

    fn line(text: &str) -> LogLine {
        LogLine::new(Level::Info, "00:00", text, "")
    }

    fn texts(log: &[LogLine]) -> Vec<&str> {
        log.iter().map(|l| l.text.as_str()).collect()
    }

    /// Runs cut off by closing the Toolbox leave their start; the log ends each of them, so no start stands alone.
    #[test]
    fn a_saved_start_without_an_end_gets_one() {
        let mut log = vec![
            line(STARTED),
            line(STARTED),
            line(STARTED),
            line(CANCELLED),
            line(STARTED),
        ];
        close_open_runs(&mut log);
        assert_eq!(
            texts(&log),
            [
                STARTED,
                INTERRUPTED,
                STARTED,
                INTERRUPTED,
                STARTED,
                CANCELLED,
                STARTED,
                INTERRUPTED
            ]
        );
        let before = log.clone();
        close_open_runs(&mut log);
        assert_eq!(log, before, "a log that is closed stays as it is");
    }

    #[test]
    fn every_way_a_run_ends_closes_it() {
        let stopped = STOPPED_IN.replace("{place}", "Freeside");
        let mut log = vec![
            line(STARTED),
            line(FINISHED),
            line(STARTED),
            line(COULD_NOT_RUN),
            line(STARTED),
            line(&stopped),
        ];
        let before = log.clone();
        close_open_runs(&mut log);
        assert_eq!(log, before);
        let mut empty = Vec::new();
        close_open_runs(&mut empty);
        assert_eq!(empty, Vec::<LogLine>::new());
    }
}
