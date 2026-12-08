// SPDX-License-Identifier: GPL-3.0-only
//! The in-engine benchmark as a call the window makes and a document the command line prints: `raul bench game` over a
//! built-in suite, read back from the engine's summary file.
//!
//! The numbers a person wants (average frames per second, the 1 % low, the frame time) are only in the engine's
//! `summary.json`; [`parse_summary`] reads them, and `raul bench game summary <file>` prints them as one JSON document.

use super::{Flags, Halt, SceneLauncher, lib_start, profile_start, setup, soak_request};
use fork_scene::tool;
use raul_core::context::Context;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// How often a stop is looked for.
const TICK: Duration = Duration::from_millis(200);

/// The frame rate of one place of the suite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchPlace {
    /// The place's name.
    pub place: String,
    /// Its average frames per second.
    pub fps: f64,
}

/// What a finished benchmark measured: the headline numbers over the whole run and the frame rate of each place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BenchSummary {
    /// The run's name, `<suite>-<stamp>`.
    pub name: String,
    /// Average frames per second over the run (frames weighted).
    pub avg_fps: f64,
    /// The 1 % low, in frames per second: the worst place's.
    pub low1_fps: f64,
    /// The average frame time in milliseconds.
    pub frame_ms: f64,
    /// The 99th percentile frame time in milliseconds: the worst place's.
    pub p99_ms: f64,
    /// The frame rate of each place, in the order the suite loads them.
    pub places: Vec<BenchPlace>,
}

/// Reads the engine's `summary.json`.
///
/// # Errors
/// What is wrong with the text: not JSON, or without the numbers of a run.
pub fn parse_summary(text: &str) -> Result<BenchSummary, String> {
    let doc: serde_json::Value =
        serde_json::from_str(text).map_err(|e| format!("not a bench summary: {e}"))?;
    let play = doc
        .pointer("/metrics/frame_time_play")
        .ok_or("not a bench summary: no metrics.frame_time_play")?;
    let num = |key: &str| {
        play.get(key)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("not a bench summary: no {key} in the frame time"))
    };
    let places = doc
        .pointer("/metrics/phases")
        .and_then(serde_json::Value::as_array)
        .map_or_else(Vec::new, |rows| {
            rows.iter()
                .filter_map(|row| {
                    let name = row.get("name")?.as_str()?;
                    Some(BenchPlace {
                        place: name.strip_suffix(".measured").unwrap_or(name).to_owned(),
                        fps: row.get("fps")?.as_f64()?,
                    })
                })
                .collect()
        });
    Ok(BenchSummary {
        name: doc
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        avg_fps: num("fps")?,
        low1_fps: num("low1_fps")?,
        frame_ms: num("avg_ms")?,
        p99_ms: num("p99_ms")?,
        places,
    })
}

/// `raul bench game summary <file>`: the numbers of a summary file as one JSON document.
pub(crate) fn print_summary(
    file: &Path,
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> u8 {
    let read = std::fs::read_to_string(file)
        .map_err(|e| format!("{}: {e}", file.display()))
        .and_then(|text| parse_summary(&text));
    match read {
        Ok(summary) => {
            let _ = writeln!(out, "{}", serde_json::json!(summary));
            crate::OK
        }
        Err(why) => {
            let _ = writeln!(err, "raul bench game: {why}");
            crate::REFUSED
        }
    }
}

/// How a benchmark ended.
#[derive(Debug, Clone, PartialEq)]
pub enum BenchEnd {
    /// The run finished and its summary was read.
    Done(BenchSummary),
    /// The run was stopped before it ended.
    Stopped,
}

/// Runs the benchmark `suite` over the Profile of the Instance (the game's own data without one), under the machine's
/// game lock. `stop` is asked about every fifth of a second; when it says yes the game start is ended.
///
/// # Errors
/// Why the benchmark could not be started or could not go on: no game folder, no engine in this build, the game lock is
/// held, or the run left no summary.
pub fn bench_built_in(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    suite: &str,
    stop: &(dyn Fn() -> bool + Sync),
) -> Result<BenchEnd, String> {
    bench_built_in_observed(ctx, instance, profile, suite, stop, &mut |_, _| {})
}

/// The places of the built-in `suite`, if it is one and has any.
fn suite_places(suite: &str) -> Option<u32> {
    tool::SUITES
        .iter()
        .find(|(name, _)| *name == suite)
        .map(|(_, text)| u32::try_from(text.matches("[[place]]").count()).unwrap_or(u32::MAX))
        .filter(|n| *n > 0)
}

/// The places the engine has measured so far: it appends one row to the report for each place it finishes.
fn measured(report: &Path) -> u32 {
    std::fs::read_to_string(report).map_or(0, |text| {
        u32::try_from(text.lines().filter(|l| l.starts_with("| ")).count()).unwrap_or(u32::MAX)
    })
}

/// The count of a run's measured places against the suite's, told once for each new count.
struct Places {
    /// The report the engine appends a row to per finished place.
    file: PathBuf,
    /// The places of the suite.
    of: u32,
    /// The count told last.
    told: Option<u32>,
}

impl Places {
    /// The empty report in `out` for the built-in `suite`: `None` when the suite's places are not known or the file
    /// cannot be made, and the run then tells nothing. The engine only appends, so the file is made before the run.
    fn start(out: &Path, suite: &str) -> Option<Self> {
        let of = suite_places(suite)?;
        let file = out.join("progress.md");
        std::fs::create_dir_all(out)
            .and_then(|()| std::fs::write(&file, ""))
            .ok()?;
        Some(Self {
            file,
            of,
            told: None,
        })
    }

    /// Tells `progress` the places measured, out of the suite's, when the count changed since it last told.
    fn tell(&mut self, progress: &mut dyn FnMut(u32, u32)) {
        let done = measured(&self.file).min(self.of);
        if self.told != Some(done) {
            self.told = Some(done);
            progress(done, self.of);
        }
    }
}

/// [`bench_built_in`] that tells `progress` how many of the suite's places are measured, out of how many, as the engine
/// finishes each one (A62): first with none done, then after every place. A suite whose places are not known tells
/// nothing, and the bar stays the moving one.
///
/// # Errors
/// As [`bench_built_in`].
pub fn bench_built_in_observed(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    suite: &str,
    stop: &(dyn Fn() -> bool + Sync),
    progress: &mut dyn FnMut(u32, u32),
) -> Result<BenchEnd, String> {
    let flags = Flags {
        instance: instance.map(Path::to_path_buf),
        profile: profile.map(str::to_owned),
        suite: Some(suite.to_owned()),
        ..Flags::default()
    };
    let s = setup(ctx, "bench", &flags)?;
    let start = profile_start(&s)?;
    let Some(lock) = start.lock.clone() else {
        return Err("a bench needs the game lock file (a data folder for raul)".into());
    };
    let halt = Arc::new(Halt::default());
    let mut launcher = SceneLauncher::new(&start);
    launcher.halt = Some(Arc::clone(&halt));
    let mut request = tool::BenchRequest::new(lib_start(&start), lock);
    request.soak = soak_request(&start);
    request.soak.realtime = true;
    request.soak.exclusive = true;
    request.soak.passes = Some(5);
    request.suite = Some(suite.to_owned());
    // The engine appends a row to this report as it finishes a place; the rows are the progress.
    let mut places = Places::start(&request.soak.start.out, suite);
    request.soak.progress = places.as_ref().map(|p| p.file.clone());
    let mut tell = |progress: &mut dyn FnMut(u32, u32)| {
        if let Some(places) = places.as_mut() {
            places.tell(progress);
        }
    };
    tell(progress);
    let say = |_: &str| {};
    let ended = std::thread::scope(|scope| {
        let worker = scope.spawn(|| tool::bench(&request, &launcher, &say));
        let mut asked = false;
        loop {
            let finished = worker.is_finished();
            if !asked && stop() {
                asked = true;
                halt.stopped.store(true, Ordering::SeqCst);
                super::stability::end_start(halt.pid.load(Ordering::SeqCst));
            }
            tell(progress);
            if finished {
                break;
            }
            std::thread::sleep(TICK);
        }
        worker.join()
    });
    if halt.stopped.load(Ordering::SeqCst) {
        return Ok(BenchEnd::Stopped);
    }
    let Ok(result) = ended else {
        return Err("the benchmark stopped unexpectedly".to_owned());
    };
    let result = result?;
    summary_of(&result.summary).map(BenchEnd::Done)
}

/// The summary a run wrote.
fn summary_of(file: &PathBuf) -> Result<BenchSummary, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    parse_summary(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A summary in the engine's shape, with only the fields the reader uses and made-up numbers.
    const SUMMARY: &str = r#"{"schema_version":1,"name":"quick-20260101T000000","scenario":"quick",
        "metrics":{"frame_time_play":{"fps":74.0,"avg_ms":13.5,"p50_ms":12.0,"p99_ms":23.0,"low1_fps":47.0,"low01_fps":40.0,"max_ms":30.0},
        "phases":[{"name":"a.measured","fps":68.0},{"name":"b.measured","fps":71.5},{"fps":1.0}]}}"#;

    #[test]
    fn the_numbers_of_a_summary_are_read_with_the_fps_of_each_place() {
        let s = parse_summary(SUMMARY).unwrap();
        assert_eq!(s.name, "quick-20260101T000000");
        assert_eq!(
            (s.avg_fps, s.low1_fps, s.frame_ms, s.p99_ms),
            (74.0, 47.0, 13.5, 23.0)
        );
        assert_eq!(
            s.places,
            [
                BenchPlace {
                    place: "a".into(),
                    fps: 68.0
                },
                BenchPlace {
                    place: "b".into(),
                    fps: 71.5
                },
            ]
        );
    }

    #[test]
    fn a_summary_without_a_frame_time_or_that_is_not_json_is_refused() {
        assert!(
            parse_summary("nope")
                .unwrap_err()
                .contains("not a bench summary")
        );
        assert!(parse_summary("{}").unwrap_err().contains("frame_time_play"));
        let no_fps = r#"{"metrics":{"frame_time_play":{"avg_ms":1.0}}}"#;
        assert!(parse_summary(no_fps).unwrap_err().contains("no fps"));
        let bare = r#"{"metrics":{"frame_time_play":{"fps":1.0,"avg_ms":1.0,"p99_ms":2.0,"low1_fps":1.0}}}"#;
        let s = parse_summary(bare).unwrap();
        assert_eq!((s.name.as_str(), s.places.len()), ("", 0));
    }

    #[test]
    fn the_summary_command_prints_one_json_document_or_refuses_a_missing_file() {
        let dir = nvmod_testkit::TempDir::new("bench-summary");
        let file = dir.path().join("summary.json");
        std::fs::write(&file, SUMMARY).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(print_summary(&file, &mut out, &mut err), crate::OK);
        let doc: serde_json::Value = serde_json::from_slice(&out).unwrap();
        assert_eq!(doc["avg_fps"], 74.0);
        assert_eq!(doc["places"][1]["place"], "b");
        assert_eq!(summary_of(&file).unwrap().low1_fps, 47.0);
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let missing = dir.path().join("none.json");
        assert_eq!(print_summary(&missing, &mut out, &mut err), crate::REFUSED);
        assert!(String::from_utf8(err).unwrap().contains("none.json"));
    }

    #[test]
    fn the_quick_suite_has_places_to_count_and_an_unknown_suite_has_none() {
        assert!(suite_places("quick").is_some_and(|n| n > 0));
        assert_eq!(suite_places("no-such-suite"), None);
    }

    #[test]
    fn the_places_measured_are_the_rows_the_engine_appended() {
        let dir = nvmod_testkit::TempDir::new("bench-progress");
        let report = dir.path().join("progress.md");
        assert_eq!(measured(&report), 0, "no report yet is none measured");
        std::fs::write(&report, "").unwrap();
        assert_eq!(measured(&report), 0);
        std::fs::write(
            &report,
            "| a | ok: a frames 10 |\n| b | ok: b frames 10 |\n",
        )
        .unwrap();
        assert_eq!(measured(&report), 2);
    }

    /// The run makes the empty report before the engine starts, tells none measured first, then each new count once,
    /// never more than the suite has (A62).
    #[test]
    fn the_places_are_told_once_for_each_new_count_and_never_past_the_suite() {
        let dir = nvmod_testkit::TempDir::new("bench-places");
        let out = dir.path().join("run");
        assert!(
            Places::start(&out, "no-such-suite").is_none(),
            "a suite whose places are not known tells nothing"
        );
        let mut places = Places::start(&out, "quick").expect("the quick suite's report");
        let of = suite_places("quick").unwrap();
        assert_eq!(
            std::fs::read_to_string(&places.file).unwrap(),
            "",
            "made empty before the run"
        );
        let mut heard = Vec::new();
        places.tell(&mut |done, of| heard.push((done, of)));
        places.tell(&mut |done, of| heard.push((done, of)));
        let row = "| a | ok: a frames 10 |\n";
        std::fs::write(&places.file, row).unwrap();
        places.tell(&mut |done, of| heard.push((done, of)));
        std::fs::write(&places.file, row.repeat(usize::try_from(of).unwrap() + 3)).unwrap();
        places.tell(&mut |done, of| heard.push((done, of)));
        assert_eq!(heard, vec![(0, of), (1, of), (of, of)]);
    }

    #[test]
    fn a_benchmark_over_a_profile_that_is_not_there_is_refused_before_any_start() {
        let ctx = Context::new();
        let r = bench_built_in(&ctx, None, Some("nope"), "quick", &|| false);
        assert!(r.is_err());
    }
}
