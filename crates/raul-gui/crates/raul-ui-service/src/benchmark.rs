// SPDX-License-Identifier: GPL-3.0-only
//! The in-engine benchmark as a typed job of the window (ADR-0016): `raul bench game` over the built-in `quick` suite, in
//! this process, with a Cancel that ends the game start and one result document.
//!
//! The job prints `raul-events` lines (a progress line, then `result` and `finished`) so the job table follows it like
//! the stability test; the `result` line is a [`BenchmarkResult`]. The Benchmarks page keeps the last result and the one before
//! it per profile ([`BenchmarkRecord`]), which is what "Against 23 Nov" compares.
//!
//! The run is behind [`BenchRunner`], so a test runs the job with a script and no game.

use crate::direct::DirectJob;
use raul_cli::scene::{BenchEnd, BenchSummary};
use raul_core::context::Context;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

/// The suite the benchmark runs: a short walk over a few places.
pub const SUITE: &str = "quick";

/// What the benchmark is asked: which setup.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BenchmarkRequest {
    /// The Instance; `None`: the one `raul config` names.
    pub instance: Option<PathBuf>,
    /// The Profile; `None`: the Instance's own.
    pub profile: Option<String>,
}

/// What one benchmark measured: the `result` line of the stream.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkResult {
    /// Unix seconds when it finished.
    pub at_secs: u64,
    /// Average frames per second.
    pub avg_fps: f64,
    /// The 1 % low, in frames per second: the engine works it out from the frame times of each place, and the run's is the
    /// lowest of the places' (the engine does not pool the frames of the whole run).
    pub low1_fps: f64,
    /// The average frame time in milliseconds.
    pub frame_ms: f64,
    /// The 99th percentile frame time in milliseconds: the worst place's.
    pub p99_ms: f64,
    /// Frames per second at each place of the run, in order: the line of the chart.
    pub samples: Vec<f64>,
}

impl BenchmarkResult {
    /// The result of `summary`, finished at `at_secs`.
    pub fn of(summary: &BenchSummary, at_secs: u64) -> Self {
        Self {
            at_secs,
            avg_fps: summary.avg_fps,
            low1_fps: summary.low1_fps,
            frame_ms: summary.frame_ms,
            p99_ms: summary.p99_ms,
            samples: summary.places.iter().map(|p| p.fps).collect(),
        }
    }
}

/// One benchmark run as the window keeps it: what it measured and the setup it measured.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BenchmarkRun {
    /// What the run measured.
    pub result: BenchmarkResult,
    /// The signature of the mod setup at the time (`raul_core::stability::signature`); empty for a run saved before the
    /// window kept it, which no setup change can be told from.
    pub signature: String,
    /// The mods that were on, in order, so a change of setup can say what changed.
    pub mods: Vec<String>,
}

/// A change of the mod setup between two runs of the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupChange {
    /// The run after the change: the change sits between it and the run before it.
    pub at: usize,
    /// Mods that are on now and were not.
    pub added: Vec<String>,
    /// Mods that were on and are not.
    pub removed: Vec<String>,
}

impl SetupChange {
    /// "Added A, B; removed C", or "Mods reordered" when the same mods are on in another order or plugins changed.
    pub fn text(&self) -> String {
        let mut parts = Vec::new();
        if !self.added.is_empty() {
            parts.push(format!("Added {}", self.added.join(", ")));
        }
        if !self.removed.is_empty() {
            parts.push(format!("removed {}", self.removed.join(", ")));
        }
        if parts.is_empty() {
            return "Setup changed".to_owned();
        }
        let text = parts.join("; ");
        let mut chars = text.chars();
        chars.next().map_or_else(String::new, |c| {
            c.to_uppercase().chain(chars).collect::<String>()
        })
    }
}

/// The most runs a profile keeps; the oldest go first.
pub const RUNS_MAX: usize = 200;

/// The benchmark runs of a profile, oldest first. A record saved before the history (the last run and the one before it)
/// reads as the first runs of the history.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "RecordOnDisk")]
pub struct BenchmarkRecord {
    /// Every kept run, oldest first.
    pub runs: Vec<BenchmarkRun>,
}

/// What is read from disk: the history, or the two runs older versions kept.
#[derive(Deserialize, Default)]
#[serde(default)]
struct RecordOnDisk {
    runs: Vec<BenchmarkRun>,
    last: Option<BenchmarkResult>,
    previous: Option<BenchmarkResult>,
}

impl From<RecordOnDisk> for BenchmarkRecord {
    fn from(disk: RecordOnDisk) -> Self {
        let mut runs = disk.runs;
        if runs.is_empty() {
            runs = disk
                .previous
                .into_iter()
                .chain(disk.last)
                .map(|result| BenchmarkRun {
                    result,
                    ..BenchmarkRun::default()
                })
                .collect();
        }
        Self { runs }
    }
}

impl BenchmarkRecord {
    /// Keeps `result` as the latest run, measured on the setup `signature` with `mods` on.
    pub fn push(&mut self, result: BenchmarkResult, signature: &str, mods: &[String]) {
        self.runs.push(BenchmarkRun {
            result,
            signature: signature.to_owned(),
            mods: mods.to_vec(),
        });
        if self.runs.len() > RUNS_MAX {
            self.runs.remove(0);
        }
    }

    /// The latest run.
    pub fn last(&self) -> Option<&BenchmarkResult> {
        self.runs.last().map(|r| &r.result)
    }

    /// The run before the latest.
    pub fn previous(&self) -> Option<&BenchmarkResult> {
        self.runs
            .len()
            .checked_sub(2)
            .and_then(|i| self.runs.get(i))
            .map(|r| &r.result)
    }

    /// How much the average frame rate changed since the previous run, in percent (positive: faster); `None` without a
    /// previous run, or one that ran at no frames.
    pub fn against_percent(&self) -> Option<f64> {
        let (last, previous) = (self.last()?, self.previous()?);
        (previous.avg_fps > 0.0)
            .then(|| (last.avg_fps - previous.avg_fps) / previous.avg_fps * 100.0)
    }

    /// Where the mod setup changed between two runs that both know theirs, oldest first.
    pub fn setup_changes(&self) -> Vec<SetupChange> {
        self.runs
            .windows(2)
            .enumerate()
            .filter(|(_, w)| {
                !w[0].signature.is_empty()
                    && !w[1].signature.is_empty()
                    && w[0].signature != w[1].signature
            })
            .map(|(i, w)| SetupChange {
                at: i + 1,
                added: w[1]
                    .mods
                    .iter()
                    .filter(|m| !w[0].mods.contains(m))
                    .cloned()
                    .collect(),
                removed: w[0]
                    .mods
                    .iter()
                    .filter(|m| !w[1].mods.contains(m))
                    .cloned()
                    .collect(),
            })
            .collect()
    }
}

/// The result a finished job printed, if it printed one.
pub fn parse_result(stdout: &str) -> Option<BenchmarkResult> {
    stdout.lines().find_map(|line| {
        let value: serde_json::Value = serde_json::from_str(line).ok()?;
        (value.get("event")?.as_str()? == "result")
            .then(|| serde_json::from_value(value.get("result")?.clone()).ok())?
    })
}

/// What runs the benchmark.
pub trait BenchRunner: Send + Sync {
    /// Runs the benchmark, ending it early when `stop` says so.
    ///
    /// # Errors
    /// Why it could not run at all (no game, no engine, the game lock is held).
    fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String>;

    /// [`BenchRunner::bench`] that tells `progress` the places measured and the places of the suite as it goes. A runner
    /// that cannot tell runs as [`BenchRunner::bench`], and the card's bar stays the moving one.
    ///
    /// # Errors
    /// As [`BenchRunner::bench`].
    fn bench_with_progress(
        &self,
        stop: &(dyn Fn() -> bool + Sync),
        progress: &mut dyn FnMut(u32, u32),
    ) -> Result<BenchEnd, String> {
        let _ = progress;
        self.bench(stop)
    }
}

/// The real run: the engine's tool, linked into `raul`, over the Profile of the Instance.
#[derive(Debug, Clone)]
pub struct EngineBench {
    context: Context,
    request: BenchmarkRequest,
}

impl EngineBench {
    /// The run over what `request` names, reading `raul config` from `context`.
    pub fn new(context: Context, request: &BenchmarkRequest) -> Self {
        Self {
            context,
            request: request.clone(),
        }
    }
}

impl BenchRunner for EngineBench {
    fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
        self.bench_with_progress(stop, &mut |_, _| {})
    }

    fn bench_with_progress(
        &self,
        stop: &(dyn Fn() -> bool + Sync),
        progress: &mut dyn FnMut(u32, u32),
    ) -> Result<BenchEnd, String> {
        raul_cli::scene::bench_built_in_observed(
            &self.context,
            self.request.instance.as_deref(),
            self.request.profile.as_deref(),
            SUITE,
            stop,
            progress,
        )
    }
}

/// The job that runs the benchmark with `runner`; `now` says the time a result is stamped with.
pub fn job(runner: Arc<dyn BenchRunner>, now: fn() -> u64) -> DirectJob {
    DirectJob::streaming(None, move |sink, cancel| {
        let stop = || cancel.is_cancelled();
        run(runner.as_ref(), &stop, now, sink)
    })
}

/// The seconds since the Unix epoch.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The `raul-events` lines of the run, and its exit code and the reason when it did not end well.
fn run(
    runner: &dyn BenchRunner,
    stop: &(dyn Fn() -> bool + Sync),
    now: fn() -> u64,
    sink: &mut dyn FnMut(&str),
) -> (u8, Option<String>) {
    let mut seq = 0u64;
    let mut say = |event: serde_json::Value| {
        seq += 1;
        let mut line = serde_json::json!({
            "schema_version": 1, "contract": "raul-events", "seq": seq, "command": "bench",
        });
        if let (Some(line), Some(event)) = (line.as_object_mut(), event.as_object()) {
            line.extend(event.clone());
        }
        sink(&line.to_string());
    };
    let finish =
        |say: &mut dyn FnMut(serde_json::Value), status: &str, exit: u8, why: Option<&str>| {
            say(serde_json::json!({
                "event": "finished", "status": status, "exit_code": exit, "code": null,
                "message": why, "resumable": false, "changed": false,
            }));
        };
    say(serde_json::json!({
        "event": "progress", "phase": "benchmark", "done": 0, "of": 1, "message": "Running the benchmark",
    }));
    // The places measured out of the suite's, as the runner tells them: the card's bar fills with them (A62).
    let mut places = |done: u32, of: u32| {
        say(serde_json::json!({
            "event": "progress", "phase": "benchmark", "done": done, "of": of, "message": "Running the benchmark",
        }));
    };
    match runner.bench_with_progress(stop, &mut places) {
        Err(why) => {
            finish(&mut say, "failed", 4, Some(&why));
            (4, Some(why))
        }
        Ok(BenchEnd::Stopped) => {
            let why = "the benchmark was stopped";
            finish(&mut say, "cancelled", 4, Some(why));
            (4, Some(why.to_owned()))
        }
        Ok(BenchEnd::Done(summary)) => {
            let result = BenchmarkResult::of(&summary, now());
            say(serde_json::json!({ "event": "result", "result": result }));
            finish(&mut say, "success", 0, None);
            (0, None)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::CancelHandle;
    use crate::jobs::JobSpec;
    use crate::registry::Action;
    use raul_cli::scene::BenchPlace;
    use raul_ui_model::job::{JobId, JobState, JobTable, Outcome};

    enum Script {
        Done,
        Refuse(&'static str),
        WaitForStop,
    }

    impl BenchRunner for Script {
        fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
            match self {
                Script::Done => Ok(BenchEnd::Done(BenchSummary {
                    name: "quick-1".into(),
                    avg_fps: 74.0,
                    low1_fps: 47.0,
                    frame_ms: 13.5,
                    p99_ms: 23.0,
                    places: vec![
                        BenchPlace {
                            place: "a".into(),
                            fps: 68.0,
                        },
                        BenchPlace {
                            place: "b".into(),
                            fps: 71.0,
                        },
                    ],
                })),
                Script::Refuse(why) => Err((*why).to_owned()),
                Script::WaitForStop => {
                    while !stop() {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    Ok(BenchEnd::Stopped)
                }
            }
        }
    }

    fn run_job(script: Script, cancel: &CancelHandle) -> (JobTable, crate::exec::Output) {
        let mut table = JobTable::default();
        let spec = JobSpec::new(JobId(1), Action::Scene, Vec::new());
        let out = crate::direct::run_direct(
            &spec,
            job(Arc::new(script), || 1_732_752_000),
            &mut |e| {
                table.apply(e);
            },
            cancel,
        );
        (table, out)
    }

    #[test]
    fn a_finished_run_is_the_result_with_the_frame_rate_of_each_place() {
        let (table, out) = run_job(Script::Done, &CancelHandle::new());
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Completed)
        );
        let r = parse_result(&out.stdout).unwrap();
        assert_eq!(
            (r.at_secs, r.avg_fps, r.low1_fps, r.frame_ms, r.p99_ms),
            (1_732_752_000, 74.0, 47.0, 13.5, 23.0)
        );
        assert_eq!(r.samples, [68.0, 71.0]);
        assert_eq!(out.code, Some(0));
    }

    /// A runner that measures three places, telling each one as the engine would, and then finishes as [`Script::Done`].
    struct ThreePlaces;

    impl BenchRunner for ThreePlaces {
        fn bench(&self, stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
            Script::Done.bench(stop)
        }

        fn bench_with_progress(
            &self,
            stop: &(dyn Fn() -> bool + Sync),
            progress: &mut dyn FnMut(u32, u32),
        ) -> Result<BenchEnd, String> {
            for done in 0..=3 {
                progress(done, 3);
            }
            self.bench(stop)
        }
    }

    /// The job carries the places measured out of the suite's, so the card's bar fills instead of moving (A62).
    #[test]
    fn the_job_reports_the_places_measured_out_of_the_suite() {
        let mut table = JobTable::default();
        let mut seen = Vec::new();
        let spec = JobSpec::new(JobId(1), Action::Bench, Vec::new());
        let out = crate::direct::run_direct(
            &spec,
            job(Arc::new(ThreePlaces), || 1),
            &mut |e| {
                table.apply(e);
                if let Some(j) = table.get(JobId(1)) {
                    seen.push((j.done, j.total));
                }
            },
            &CancelHandle::new(),
        );
        assert_eq!(out.code, Some(0));
        for step in [(1, Some(3)), (2, Some(3)), (3, Some(3))] {
            assert!(seen.contains(&step), "{step:?} in {seen:?}");
        }
    }

    #[test]
    fn a_run_that_cannot_start_fails_the_job_with_the_reason() {
        let (table, out) = run_job(Script::Refuse("no game folder"), &CancelHandle::new());
        assert_eq!(parse_result(&out.stdout), None);
        assert!(out.stderr.contains("no game folder"), "{}", out.stderr);
        assert!(matches!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(o) if o != Outcome::Completed
        ));
    }

    #[test]
    fn a_stop_ends_the_run_cancelled_with_no_result() {
        let cancel = CancelHandle::new();
        let asker = cancel.clone();
        let stopper = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(100));
            asker.request();
        });
        let (table, out) = run_job(Script::WaitForStop, &cancel);
        stopper.join().unwrap();
        assert_eq!(
            table.get(JobId(1)).unwrap().state,
            JobState::Finished(Outcome::Cancelled)
        );
        assert_eq!(parse_result(&out.stdout), None);
    }

    fn result(avg: f64) -> BenchmarkResult {
        BenchmarkResult {
            at_secs: 1,
            avg_fps: avg,
            low1_fps: 1.0,
            frame_ms: 1.0,
            p99_ms: 1.0,
            samples: vec![],
        }
    }

    fn pushed(record: &mut BenchmarkRecord, avg: f64, sig: &str, mods: &[&str]) {
        let mods: Vec<String> = mods.iter().map(|m| (*m).to_owned()).collect();
        record.push(result(avg), sig, &mods);
    }

    #[test]
    fn the_record_keeps_every_run_and_compares_with_the_one_before() {
        let mut record = BenchmarkRecord::default();
        assert_eq!(record.against_percent(), None);
        assert_eq!((record.last(), record.previous()), (None, None));
        pushed(&mut record, 50.0, "a", &[]);
        assert_eq!(record.against_percent(), None);
        assert_eq!(record.previous(), None);
        pushed(&mut record, 52.0, "a", &[]);
        assert_eq!(record.previous(), Some(&result(50.0)));
        assert!((record.against_percent().unwrap() - 4.0).abs() < 1e-9);
        pushed(&mut record, 0.0, "a", &[]);
        pushed(&mut record, 10.0, "a", &[]);
        assert_eq!(record.against_percent(), None, "no frames before it");
        assert_eq!(record.runs.len(), 4, "all of them are kept");
    }

    #[test]
    fn the_oldest_runs_go_when_the_history_is_full() {
        let mut record = BenchmarkRecord::default();
        for i in 0..RUNS_MAX + 3 {
            pushed(&mut record, f64::from(u32::try_from(i).unwrap()), "a", &[]);
        }
        assert_eq!(record.runs.len(), RUNS_MAX);
        assert!((record.runs[0].result.avg_fps - 3.0).abs() < 1e-9);
    }

    #[test]
    fn a_change_of_setup_between_two_runs_says_what_changed_and_unknown_setups_say_nothing() {
        let mut record = BenchmarkRecord::default();
        pushed(&mut record, 50.0, "", &[]);
        pushed(&mut record, 51.0, "s1", &["A", "B"]);
        pushed(&mut record, 52.0, "s1", &["A", "B"]);
        pushed(&mut record, 53.0, "s2", &["A", "C", "D"]);
        pushed(&mut record, 54.0, "s3", &["A", "C", "D"]);
        let changes = record.setup_changes();
        assert_eq!(
            changes.len(),
            2,
            "a run saved without a setup marks nothing"
        );
        assert_eq!(changes[0].at, 3);
        assert_eq!(changes[0].text(), "Added C, D; removed B");
        assert_eq!(changes[1].at, 4);
        assert_eq!(
            changes[1].text(),
            "Setup changed",
            "same mods, another order"
        );
        let only_removed = SetupChange {
            at: 1,
            added: vec![],
            removed: vec!["X".into()],
        };
        assert_eq!(only_removed.text(), "Removed X");
    }

    #[test]
    fn a_record_saved_before_the_history_reads_as_its_first_runs() {
        let old = r#"{"last":{"at_secs":2,"avg_fps":60.0,"low1_fps":40.0,"frame_ms":16.0,"p99_ms":25.0,"samples":[1.0]},
            "previous":{"at_secs":1,"avg_fps":50.0,"low1_fps":30.0,"frame_ms":20.0,"p99_ms":30.0,"samples":[]}}"#;
        let record: BenchmarkRecord = serde_json::from_str(old).unwrap();
        assert_eq!(record.runs.len(), 2);
        assert_eq!(record.previous().unwrap().at_secs, 1);
        assert_eq!(record.last().unwrap().samples, [1.0]);
        assert!(record.runs.iter().all(|r| r.signature.is_empty()));
        let again: BenchmarkRecord =
            serde_json::from_str(&serde_json::to_string(&record).unwrap()).unwrap();
        assert_eq!(again, record, "the new shape reads back as it was written");
        let none: BenchmarkRecord = serde_json::from_str("{}").unwrap();
        assert_eq!(none.runs.len(), 0);
    }

    #[test]
    fn the_engine_run_without_a_game_is_refused_and_the_clock_runs() {
        let runner = EngineBench::new(
            Context::new(),
            &BenchmarkRequest {
                instance: None,
                profile: Some("nope".into()),
            },
        );
        assert!(runner.bench(&|| false).is_err());
        assert!(now_secs() > 1_700_000_000);
    }
}
