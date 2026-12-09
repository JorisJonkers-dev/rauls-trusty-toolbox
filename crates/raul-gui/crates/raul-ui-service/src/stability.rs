// SPDX-License-Identifier: GPL-3.0-only
//! The stability test as a typed job of the window (ADR-0016): `raul stability` over the place lists nv-rs keeps, in
//! this process, with the place it is at as progress, a Cancel that ends the game start, and one result document.
//!
//! The Rapid test is the sweep of ten places most likely to crash (`sweep-rapid`). The Extended test is the Mojave sweep (80
//! places) and, when Tale of Two Wastelands is in, the Capital Wasteland sweep (42). The
//! sweep goes on past a place that stops the game and reports each one; the Capital Wasteland sweep is not started after
//! a Mojave sweep that found a stop, since the setup has failed already. The job prints `raul-events` lines (a progress
//! line when the place moves, then `result` and `finished`) so the job table follows it like the driver commands; the
//! `result` line is a [`StabilityResult`].
//!
//! The sweep is behind [`SweepRunner`], so a test runs the job with a script and no game.

use crate::direct::DirectJob;
use raul_cli::scene::{SweepEnd, SweepList, SweepWhere};
use raul_core::context::Context;
use raul_ui_model::pages::mods_test::Suite;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// What the stability test is asked: which setup, which test, and whether the Capital Wasteland places are in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StabilityRequest {
    /// The Instance; `None`: the one `raul config` names.
    pub instance: Option<PathBuf>,
    /// The Profile; `None`: the Instance's own.
    pub profile: Option<String>,
    /// Tale of Two Wastelands is in: the Capital Wasteland places are swept too (in the Extended test).
    pub ttw: bool,
    /// Which test: Rapid loads the ten places most likely to crash, Extended all of them.
    pub suite: Suite,
}

impl StabilityRequest {
    /// The sweeps the run makes, in order.
    pub fn lists(&self) -> Vec<SweepList> {
        if self.suite == Suite::Rapid {
            return vec![SweepList::Rapid];
        }
        let mut lists = vec![SweepList::Mojave];
        if self.ttw {
            lists.push(SweepList::CapitalWasteland);
        }
        lists
    }

    /// How many places the run loads.
    pub fn places(&self) -> usize {
        self.lists().iter().map(|l| l.places().len()).sum()
    }
}

/// A warning or an error the engine logged during the run, for the log of the Stability tests page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EngineEntry {
    /// When the engine logged it: Unix seconds (UTC), the same clock as every other line of the log; 0 when unknown.
    pub at_secs: u64,
    /// An error; otherwise a warning.
    pub error: bool,
    /// What the engine said.
    pub text: String,
    /// The place the engine was at when it said it; empty when it was at none.
    #[serde(default)]
    pub place: String,
}

/// One place of the run, the line the log keeps for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceEntry {
    /// When the engine went to the place: Unix seconds (UTC); 0 when unknown.
    pub at_secs: u64,
    /// Its name.
    pub name: String,
    /// Milliseconds it took to load; `None` when it never loaded (or the engine does not say).
    pub load_ms: Option<u64>,
    /// Frames that were hitches during the look; `None` when the engine does not count them.
    pub hitches: Option<u32>,
    /// The place loaded, was looked at and the engine went on.
    pub passed: bool,
    /// The last thing the engine did there: loading, looking, turning, walking or done.
    pub last_action: String,
}

/// How the stability test ended: the `result` line of the stream.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StabilityResult {
    /// Which test ran; a result of before there were two is Extended.
    #[serde(default)]
    pub suite: Suite,
    /// Every place loaded and the game left cleanly.
    pub passed: bool,
    /// The places the run loads.
    pub places: u32,
    /// The first place that stopped the game, hung it or was put back; `None` when it passed.
    pub crashed_at: Option<String>,
    /// What went wrong, for the log: why, the engine's log file and its last lines. Empty when it passed.
    pub lines: Vec<String>,
    /// Hitches the game logged.
    pub hitches: u32,
    /// Minutes the run took, rounded.
    pub minutes: u32,
    /// The warnings and errors the engine logged, oldest first.
    #[serde(default)]
    pub engine_log: Vec<EngineEntry>,
    /// A line for each place the engine went to, in order.
    #[serde(default)]
    pub places_log: Vec<PlaceEntry>,
    /// The folder of each sweep of the run, with the engine's logs of every start, for Export log.
    #[serde(default)]
    pub out_dirs: Vec<String>,
}

/// The result a finished job printed, if it printed one.
pub fn parse_result(stdout: &str) -> Option<StabilityResult> {
    stdout.lines().find_map(|line| {
        let value: serde_json::Value = serde_json::from_str(line).ok()?;
        (value.get("event")?.as_str()? == "result")
            .then(|| serde_json::from_value(value.get("result")?.clone()).ok())?
    })
}

/// What runs one sweep.
pub trait SweepRunner: Send + Sync {
    /// Runs the sweep `list`, calling `on_place` whenever it moves to another place, and ending it early when `stop`
    /// says so (then the end is [`SweepEnd::stopped`]).
    ///
    /// # Errors
    /// Why the sweep could not run at all (no game, no engine, the Instance in use).
    fn sweep(
        &self,
        list: SweepList,
        stop: &(dyn Fn() -> bool + Sync),
        on_place: &mut dyn FnMut(&SweepWhere),
    ) -> Result<SweepEnd, String>;
}

/// The real sweep: the engine's tool, linked into `raul`, over the Profile of the Instance.
#[derive(Debug, Clone)]
pub struct EngineSweep {
    context: Context,
    instance: Option<PathBuf>,
    profile: Option<String>,
}

impl EngineSweep {
    /// The sweep over what `request` names, reading `raul config` from `context`.
    pub fn new(context: Context, request: &StabilityRequest) -> Self {
        Self {
            context,
            instance: request.instance.clone(),
            profile: request.profile.clone(),
        }
    }
}

impl SweepRunner for EngineSweep {
    fn sweep(
        &self,
        list: SweepList,
        stop: &(dyn Fn() -> bool + Sync),
        on_place: &mut dyn FnMut(&SweepWhere),
    ) -> Result<SweepEnd, String> {
        raul_cli::scene::sweep_built_in(
            &self.context,
            self.instance.as_deref(),
            self.profile.as_deref(),
            list,
            stop,
            on_place,
        )
    }
}

/// The job that runs `request` with `runner`.
pub fn job(request: StabilityRequest, runner: Arc<dyn SweepRunner>) -> DirectJob {
    DirectJob::streaming(None, move |sink, cancel| {
        let stop = || cancel.is_cancelled();
        run(&request, runner.as_ref(), &stop, sink)
    })
}

/// The `raul-events` lines of the run, and its exit code and the reason when it did not end well.
fn run(
    request: &StabilityRequest,
    runner: &dyn SweepRunner,
    stop: &(dyn Fn() -> bool + Sync),
    sink: &mut dyn FnMut(&str),
) -> (u8, Option<String>) {
    let started = Instant::now();
    let total = request.places();
    let mut events = Events { seq: 0 };
    let mut done = 0usize;
    let mut failed: Vec<(String, String)> = Vec::new();
    let mut hitches = 0u32;
    let mut engine_log: Vec<EngineEntry> = Vec::new();
    let mut places_log: Vec<PlaceEntry> = Vec::new();
    let mut out_dirs: Vec<String> = Vec::new();
    for list in request.lists() {
        let size = list.places().len();
        let before = done;
        let ended = runner.sweep(list, stop, &mut |at: &SweepWhere| {
            events.say(
                sink,
                &serde_json::json!({
                    "event": "progress", "phase": "places",
                    "done": before + at.place.saturating_sub(1), "of": total, "message": at.name,
                }),
            );
        });
        match ended {
            Err(why) => {
                events.finish(sink, "failed", 4, Some(&why));
                return (4, Some(why));
            }
            Ok(end) if end.stopped => {
                let why = "the stability test was stopped";
                events.finish(sink, "cancelled", 4, Some(why));
                return (4, Some(why.to_owned()));
            }
            Ok(end) => {
                hitches += end.hitches;
                if !end.out.as_os_str().is_empty() {
                    out_dirs.push(end.out.to_string_lossy().into_owned());
                }
                failed.extend(end.failed);
                engine_log.extend(end.engine_log.into_iter().map(|l| EngineEntry {
                    at_secs: l.at_secs,
                    error: l.error,
                    text: l.text,
                    place: l.place,
                }));
                places_log.extend(end.places_log.into_iter().map(|p| PlaceEntry {
                    at_secs: p.at_secs,
                    name: p.name,
                    load_ms: p.load_secs.map(millis),
                    hitches: p.hitches,
                    passed: p.passed,
                    last_action: p.last_action,
                }));
            }
        }
        done += size;
        if !failed.is_empty() {
            break;
        }
    }
    let secs = started.elapsed().as_secs();
    let result = StabilityResult {
        suite: request.suite,
        passed: failed.is_empty(),
        places: u32::try_from(total).unwrap_or(u32::MAX),
        crashed_at: failed.first().map(|(place, _)| place.clone()),
        lines: failed
            .iter()
            .flat_map(|(place, why)| {
                let action = places_log
                    .iter()
                    .rev()
                    .find(|p| &p.name == place)
                    .map(|p| p.last_action.as_str());
                lines_of(place, why, action)
            })
            .collect(),
        hitches,
        minutes: u32::try_from((secs + 30) / 60).unwrap_or(u32::MAX),
        engine_log,
        places_log,
        out_dirs,
    };
    let code = u8::from(!result.passed);
    events.say(
        sink,
        &serde_json::json!({ "event": "result", "result": result }),
    );
    events.finish(sink, "success", code, None);
    (code, None)
}

/// Seconds as whole milliseconds (a load time is never negative).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn millis(secs: f64) -> u64 {
    (secs.max(0.0) * 1000.0).round() as u64
}

/// The numbered lines of the stream.
struct Events {
    seq: u64,
}

impl Events {
    /// Prints `event` as the next line of the stream.
    fn say(&mut self, sink: &mut dyn FnMut(&str), event: &serde_json::Value) {
        self.seq += 1;
        let mut line = serde_json::json!({
            "schema_version": 1,
            "contract": "raul-events",
            "seq": self.seq,
            "command": "scene",
        });
        if let (Some(line), Some(event)) = (line.as_object_mut(), event.as_object()) {
            line.extend(event.clone());
        }
        sink(&line.to_string());
    }

    /// Prints the last line: how the run ended.
    fn finish(
        &mut self,
        sink: &mut dyn FnMut(&str),
        status: &str,
        exit: u8,
        message: Option<&str>,
    ) {
        self.say(
            sink,
            &serde_json::json!({
                "event": "finished", "status": status, "exit_code": exit, "code": null,
                "message": message, "resumable": false, "changed": false,
            }),
        );
    }
}

/// The place the engine's sweep names when every place loaded, but the engine logged an error or did not leave cleanly.
const AFTER_THE_LAST_PLACE: &str = "(after the last place)";

/// The log lines of one failed place: where, what the engine was doing there, why, the crash log and what it said last.
fn lines_of(place: &str, why: &str, action: Option<&str>) -> Vec<String> {
    let (head, tail) = why.split_once("; last lines: ").unwrap_or((why, ""));
    let mut lines = vec![if place == AFTER_THE_LAST_PLACE {
        "Every place loaded, but the engine reported errors or did not exit cleanly".to_owned()
    } else {
        format!("Stopped in {place}")
    }];
    if place != AFTER_THE_LAST_PLACE {
        lines.push(format!("Last place: {place}"));
        if let Some(action) = action {
            lines.push(format!("Last action: {}", action_word(action)));
        }
    }
    lines.extend(head.split("; ").map(|part| {
        part.strip_prefix("log ")
            .map_or_else(|| part.to_owned(), |path| format!("Crash log: {path}"))
    }));
    lines.extend(tail.split(" | ").map(str::to_owned));
    lines.retain(|l| !l.trim().is_empty());
    lines
}

/// The engine's word for what it was doing, as the log says it.
fn action_word(action: &str) -> &str {
    match action {
        "loading" => "loading the place",
        "looking" => "starting to look around",
        "turning" => "turning the camera",
        "walking" => "walking",
        "done" => "finished the place",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::CancelHandle;
    use crate::jobs::JobSpec;
    use crate::registry::Action;
    use raul_ui_model::job::{JobId, JobState, JobTable, Outcome};
    use std::sync::Mutex;

    /// What a scripted sweep of one list does.
    #[derive(Clone)]
    enum Script {
        /// Every place loads.
        Pass,
        /// The game stops in the place at this index; the rest load.
        Stop { at: usize, why: String },
        /// The sweep cannot start.
        Refuse(String),
        /// The sweep waits for the stop request in the place at this index.
        WaitForStop { at: usize },
        /// Every place loads, and the sweep fails for this reason.
        Errors { why: String },
    }

    struct Fake {
        script: Script,
        asked: Mutex<Vec<SweepList>>,
    }

    impl Fake {
        fn new(script: Script) -> Arc<Fake> {
            Arc::new(Fake {
                script,
                asked: Mutex::new(Vec::new()),
            })
        }
    }

    impl SweepRunner for Fake {
        fn sweep(
            &self,
            list: SweepList,
            stop: &(dyn Fn() -> bool + Sync),
            on_place: &mut dyn FnMut(&SweepWhere),
        ) -> Result<SweepEnd, String> {
            self.asked.lock().unwrap().push(list);
            let names = list.places();
            let mut end = SweepEnd {
                places: names.len(),
                ..SweepEnd::default()
            };
            for (i, name) in names.iter().enumerate() {
                on_place(&SweepWhere {
                    place: i + 1,
                    of: names.len(),
                    name: name.clone(),
                });
                match &self.script {
                    Script::Refuse(why) => return Err(why.clone()),
                    Script::WaitForStop { at } if i == *at => {
                        while !stop() {
                            std::thread::sleep(std::time::Duration::from_millis(5));
                        }
                        end.stopped = true;
                        return Ok(end);
                    }
                    Script::Stop { at, why } if i == *at => {
                        end.failed.push((name.clone(), why.clone()));
                        end.places_log.push(raul_cli::scene::PlaceLine {
                            name: name.clone(),
                            at_secs: i as u64,
                            load_secs: Some(1.5),
                            last_action: "turning".to_owned(),
                            ..raul_cli::scene::PlaceLine::default()
                        });
                        continue;
                    }
                    _ => {}
                }
                end.passed += 1;
                end.places_log.push(raul_cli::scene::PlaceLine {
                    name: name.clone(),
                    at_secs: i as u64,
                    load_secs: Some(2.0),
                    hitches: Some(1),
                    passed: true,
                    last_action: "done".to_owned(),
                });
            }
            end.engine_log = vec![raul_cli::scene::EngineLine {
                at_secs: 5,
                error: false,
                text: format!("slow load in {list:?}"),
                place: "Goodsprings".to_owned(),
            }];
            if let Script::Errors { why } = &self.script {
                end.failed
                    .push((AFTER_THE_LAST_PLACE.to_owned(), why.clone()));
            }
            Ok(end)
        }
    }

    fn run_job(
        request: StabilityRequest,
        fake: &Arc<Fake>,
        cancel: &CancelHandle,
    ) -> (JobTable, crate::exec::Output) {
        let mut table = JobTable::default();
        let spec = JobSpec::new(JobId(1), Action::Stability, Vec::new());
        let runner: Arc<dyn SweepRunner> = fake.clone();
        let out = crate::direct::run_direct(
            &spec,
            job(request, runner),
            &mut |e| {
                table.apply(e);
            },
            cancel,
        );
        (table, out)
    }

    fn request(ttw: bool) -> StabilityRequest {
        StabilityRequest {
            ttw,
            ..StabilityRequest::default()
        }
    }

    #[test]
    fn the_lists_are_eighty_mojave_places_and_forty_two_capital_ones_with_ttw() {
        assert_eq!(request(false).places(), 80);
        assert_eq!(request(true).places(), 122);
        assert_eq!(
            request(true).lists(),
            [SweepList::Mojave, SweepList::CapitalWasteland]
        );
    }

    #[test]
    fn the_rapid_test_is_the_ten_places_of_its_own_list_even_with_ttw() {
        for ttw in [false, true] {
            let rapid = StabilityRequest {
                suite: Suite::Rapid,
                ..request(ttw)
            };
            assert_eq!(rapid.lists(), [SweepList::Rapid]);
            assert_eq!(rapid.places(), 10);
        }
        assert_eq!(SweepList::Rapid.places_name(), "sweep-rapid");
        let names = SweepList::Rapid.places();
        assert_eq!(names.len(), 10);
        let mojave = SweepList::Mojave.places();
        assert!(names.iter().all(|n| mojave.contains(n)), "{names:?}");
    }

    #[test]
    fn a_rapid_run_asks_the_runner_for_the_rapid_list_only_and_says_so_in_its_result() {
        let fake = Fake::new(Script::Pass);
        let rapid = StabilityRequest {
            suite: Suite::Rapid,
            ttw: true,
            ..StabilityRequest::default()
        };
        let (table, out) = run_job(rapid, &fake, &CancelHandle::new());
        let job = table.get(JobId(1)).unwrap();
        assert_eq!((job.done, job.total), (9, Some(10)));
        let result = parse_result(&out.stdout).unwrap();
        assert!(result.passed);
        assert_eq!((result.suite, result.places), (Suite::Rapid, 10));
        assert_eq!(*fake.asked.lock().unwrap(), [SweepList::Rapid]);
        let (_, out) = run_job(
            request(false),
            &Fake::new(Script::Pass),
            &CancelHandle::new(),
        );
        assert_eq!(parse_result(&out.stdout).unwrap().suite, Suite::Extended);
    }

    #[test]
    fn a_passing_run_reports_each_place_and_ends_as_passed() {
        let fake = Fake::new(Script::Pass);
        let (table, out) = run_job(request(false), &fake, &CancelHandle::new());
        let job = table.get(JobId(1)).unwrap();
        assert_eq!(job.state, JobState::Finished(Outcome::Completed));
        assert_eq!(
            (job.done, job.total),
            (79, Some(80)),
            "the last place of 80"
        );
        let first = SweepList::Mojave.places();
        assert_eq!(job.log_tail.last(), first.last());
        let result = parse_result(&out.stdout).unwrap();
        assert!(result.passed);
        assert_eq!(
            (result.places, result.crashed_at, result.lines.len()),
            (80, None, 0)
        );
        assert_eq!(out.code, Some(0));
        assert_eq!(*fake.asked.lock().unwrap(), [SweepList::Mojave]);
    }

    #[test]
    fn the_warnings_of_the_engine_come_with_the_result_in_the_order_of_the_lists() {
        let fake = Fake::new(Script::Pass);
        let (_, out) = run_job(request(true), &fake, &CancelHandle::new());
        let log = parse_result(&out.stdout).unwrap().engine_log;
        let texts: Vec<_> = log.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(
            texts,
            ["slow load in Mojave", "slow load in CapitalWasteland"]
        );
        assert!(log.iter().all(|l| !l.error && l.at_secs >= 5));
        let old =
            r#"{"passed":true,"places":80,"crashed_at":null,"lines":[],"hitches":0,"minutes":1}"#;
        let old: StabilityResult = serde_json::from_str(old).unwrap();
        assert_eq!(
            old.engine_log.len(),
            0,
            "a result without the log still reads"
        );
    }

    #[test]
    fn every_place_has_a_line_and_the_engine_lines_name_their_place() {
        let fake = Fake::new(Script::Pass);
        let (_, out) = run_job(request(false), &fake, &CancelHandle::new());
        let result = parse_result(&out.stdout).unwrap();
        assert_eq!(result.places_log.len(), 80);
        let first = &result.places_log[0];
        assert_eq!(first.name, SweepList::Mojave.places()[0]);
        assert_eq!(
            (first.load_ms, first.hitches, first.passed),
            (Some(2000), Some(1), true)
        );
        assert_eq!(result.engine_log[0].place, "Goodsprings");
        let old = r#"{"passed":true,"places":80,"crashed_at":null,"lines":[],"hitches":0,"minutes":1,"engine_log":[{"at_secs":1,"error":false,"text":"x"}]}"#;
        let old: StabilityResult = serde_json::from_str(old).unwrap();
        assert_eq!(
            (old.places_log.len(), old.engine_log[0].place.as_str()),
            (0, "")
        );
    }

    #[test]
    fn a_crash_names_the_last_place_the_last_action_and_the_crash_log() {
        let why = "exit status 1, 1 stops, 2 error lines; log /out/run1/soak/run.log; last lines: access violation";
        let fake = Fake::new(Script::Stop {
            at: 3,
            why: why.to_owned(),
        });
        let (_, out) = run_job(request(false), &fake, &CancelHandle::new());
        let result = parse_result(&out.stdout).unwrap();
        let place = SweepList::Mojave.places()[3].clone();
        assert_eq!(result.lines[0], format!("Stopped in {place}"));
        assert_eq!(result.lines[1], format!("Last place: {place}"));
        assert_eq!(result.lines[2], "Last action: turning the camera");
        assert!(
            result
                .lines
                .contains(&"Crash log: /out/run1/soak/run.log".to_owned())
        );
        let line = result.places_log.iter().find(|p| p.name == place).unwrap();
        assert!(!line.passed);
    }

    #[test]
    fn the_words_for_what_the_engine_was_doing_are_plain() {
        for (said, plain) in [
            ("loading", "loading the place"),
            ("looking", "starting to look around"),
            ("turning", "turning the camera"),
            ("walking", "walking"),
            ("done", "finished the place"),
            ("other", "other"),
        ] {
            assert_eq!(action_word(said), plain);
        }
        let after = lines_of(AFTER_THE_LAST_PLACE, "exit status 0", Some("done"));
        assert!(!after.iter().any(|l| l.starts_with("Last place")));
    }

    #[test]
    fn ttw_adds_the_capital_wasteland_places_after_the_mojave_ones() {
        let fake = Fake::new(Script::Pass);
        let (table, out) = run_job(request(true), &fake, &CancelHandle::new());
        assert_eq!(
            *fake.asked.lock().unwrap(),
            [SweepList::Mojave, SweepList::CapitalWasteland]
        );
        let job = table.get(JobId(1)).unwrap();
        assert_eq!((job.done, job.total), (121, Some(122)));
        assert_eq!(parse_result(&out.stdout).unwrap().places, 122);
    }

    #[test]
    fn a_place_that_stops_the_game_is_the_result_with_the_log_lines_and_ends_the_run() {
        let why = "exit status 1, 1 stops, 2 error lines; log /out/run.log; last lines: access violation | main stopped";
        let fake = Fake::new(Script::Stop {
            at: 12,
            why: why.to_owned(),
        });
        let (table, out) = run_job(request(true), &fake, &CancelHandle::new());
        let result = parse_result(&out.stdout).unwrap();
        let place = SweepList::Mojave.places()[12].clone();
        assert!(!result.passed);
        assert_eq!(result.crashed_at.as_deref(), Some(place.as_str()));
        assert_eq!(result.lines[0], format!("Stopped in {place}"));
        assert!(result.lines.contains(&"access violation".to_owned()));
        assert!(result.lines.contains(&"Crash log: /out/run.log".to_owned()));
        assert!(result.lines.contains(&format!("Last place: {place}")));
        assert_eq!(out.code, Some(1));
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Completed)
        );
        assert_eq!(
            *fake.asked.lock().unwrap(),
            [SweepList::Mojave],
            "the Capital Wasteland sweep is not started after a stop"
        );
    }

    /// A drawing fault stops nothing: every place loads and the engine's log has the error.
    #[test]
    fn an_engine_error_fails_a_run_in_which_every_place_loaded_and_is_shown() {
        let error =
            "memo check: the world-view product gave an old answer for mesh part \"Lamp:0\"";
        let fake = Fake::new(Script::Errors {
            why: format!(
                "exit status 0, 0 stops, 1 error lines; log /out/run.log; last lines: {error}"
            ),
        });
        let (_, out) = run_job(request(false), &fake, &CancelHandle::new());
        let result = parse_result(&out.stdout).unwrap();
        assert!(!result.passed);
        assert_eq!(out.code, Some(1));
        assert_eq!(
            result.lines[0],
            "Every place loaded, but the engine reported errors or did not exit cleanly"
        );
        assert!(
            result.lines.contains(&error.to_owned()),
            "{:?}",
            result.lines
        );
    }

    #[test]
    fn a_stop_ends_the_run_cancelled_with_no_result() {
        let fake = Fake::new(Script::WaitForStop { at: 5 });
        let cancel = CancelHandle::new();
        let asker = cancel.clone();
        let stopper = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            asker.request();
        });
        let (table, out) = run_job(request(false), &fake, &cancel);
        stopper.join().unwrap();
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Cancelled)
        );
        assert_eq!(parse_result(&out.stdout), None);
        assert_eq!(table.get(JobId(1)).unwrap().done, 5);
    }

    #[test]
    fn a_sweep_that_cannot_start_fails_the_job_with_the_reason() {
        let fake = Fake::new(Script::Refuse("no game folder".to_owned()));
        let (table, out) = run_job(request(false), &fake, &CancelHandle::new());
        assert_eq!(parse_result(&out.stdout), None);
        assert!(out.stderr.contains("no game folder"), "{}", out.stderr);
        assert!(matches!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(o) if o != Outcome::Completed
        ));
    }
}
