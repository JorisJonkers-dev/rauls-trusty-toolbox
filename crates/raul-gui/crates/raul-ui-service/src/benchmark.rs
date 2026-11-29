// SPDX-License-Identifier: GPL-3.0-only
//! The in-engine benchmark as a typed job of the window (ADR-0016): `raul bench game` over the built-in `quick` suite, in
//! this process, with a Cancel that ends the game start and one result document.
//!
//! The job prints `raul-events` lines (a progress line, then `result` and `finished`) so the job table follows it like
//! the stability test; the `result` line is a [`BenchmarkResult`]. The Test tab keeps the last result and the one before
//! it per profile ([`BenchmarkRecord`]), which is what "Against 23 Nov" compares.
//!
//! The run is behind [`BenchRunner`], so a test runs the job with a script and no game.

use crate::direct::DirectJob;
use raul_cli::scene::{BenchEnd, BenchSummary};
use raul_core::context::Context;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

/// The suite the Test tab runs: a short walk over a few places.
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchmarkResult {
    /// Unix seconds when it finished.
    pub at_secs: u64,
    /// Average frames per second.
    pub avg_fps: f64,
    /// The 1 % low, in frames per second.
    pub low1_fps: f64,
    /// The average frame time in milliseconds.
    pub frame_ms: f64,
    /// The 99th percentile frame time in milliseconds.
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

/// The last benchmark of a profile and the one before it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BenchmarkRecord {
    /// The latest run.
    pub last: Option<BenchmarkResult>,
    /// The run before it: what the latest is compared with.
    pub previous: Option<BenchmarkResult>,
}

impl BenchmarkRecord {
    /// Keeps `result` as the latest run; the one it replaces becomes the previous one.
    pub fn push(&mut self, result: BenchmarkResult) {
        self.previous = self.last.replace(result);
    }

    /// How much the average frame rate changed since the previous run, in percent (positive: faster); `None` without a
    /// previous run, or one that ran at no frames.
    pub fn against_percent(&self) -> Option<f64> {
        let (last, previous) = (self.last.as_ref()?, self.previous.as_ref()?);
        (previous.avg_fps > 0.0)
            .then(|| (last.avg_fps - previous.avg_fps) / previous.avg_fps * 100.0)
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
        raul_cli::scene::bench_built_in(
            &self.context,
            self.request.instance.as_deref(),
            self.request.profile.as_deref(),
            SUITE,
            stop,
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
    match runner.bench(stop) {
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

    #[test]
    fn the_record_keeps_the_run_before_and_compares_with_it() {
        let mut record = BenchmarkRecord::default();
        assert_eq!(record.against_percent(), None);
        record.push(result(50.0));
        assert_eq!(record.against_percent(), None);
        record.push(result(52.0));
        assert_eq!(record.previous, Some(result(50.0)));
        assert!((record.against_percent().unwrap() - 4.0).abs() < 1e-9);
        record.push(result(0.0));
        record.push(result(10.0));
        assert_eq!(record.against_percent(), None, "no frames before it");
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
