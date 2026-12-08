// SPDX-License-Identifier: GPL-3.0-only
//! What the LOD builds of a Profile really took on this machine. Every full build that finishes writes one
//! [`RunRecord`]: its settings, the time of each step, and the size of what it wrote, next to the figures lodwright's
//! plan gave for the same settings. The next estimate scales the plan's figures by what the records measured
//! ([`calibrate`]), so a machine that builds three times faster than the plan assumes sees the estimate follow it, and
//! the same settings give the time they took.
//!
//! With no record yet, the plan's figures are scaled by built-in factors ([`FALLBACK_TIME_FACTOR`],
//! [`FALLBACK_SIZE_FACTOR`]) read from a measured build, and the estimate says it is a first estimate.
//!
//! The records live in `<instance>/.raul/lod-runs/<Profile>.json`, newest last, at most [`KEEP`] of them.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The folder of the record files, under the Instance.
pub const DIR: &str = ".raul/lod-runs";

/// The built-in time factor: what a build takes, over what lodwright's plan says. Measured on an Apple silicon Mac
/// (16 threads) with the Beautiful list at 1024 px terrain textures: the plan said 88 minutes, the build took 5 minutes
/// (five minutes, 300 s, over 5250 s). Rounded up a little, since other machines are more often slower than faster.
pub const FALLBACK_TIME_FACTOR: f64 = 0.06;

/// The built-in size factor: the bytes of the whole output, over the bytes of the terrain the plan counts. Measured on
/// the same build: the plan said 10.6 GB, the five archives hold 9.58 GB (9.58 over 10.6 is 0.90).
pub const FALLBACK_SIZE_FACTOR: f64 = 0.9;

/// The version of a record file.
const VERSION: u32 = 1;

/// How many records a file keeps.
pub const KEEP: usize = 20;

/// How many of the newest records an estimate reads: older builds say less about this machine and these settings.
pub const USE: usize = 5;

/// How an estimate was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// Built-in factors only: no build of this Profile has been recorded yet.
    #[default]
    FirstEstimate,
    /// Scaled from the builds recorded on this machine.
    Measured,
}

/// The time of one step of a build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepTime {
    /// The step: `read_plugins`, `terrain`, `objects`, `trees`, `pack`, `manifest`, or the Toolbox's `add_mod`.
    pub step: String,
    /// Wall clock seconds, the worlds added up.
    pub seconds: f64,
}

/// The terrain settings of one level a build used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelSetting {
    /// Cells per block edge.
    pub level: u32,
    /// Edge of the diffuse map in pixels.
    pub diffuse_size: u32,
    /// Edge of the normal map in pixels.
    pub normal_size: u32,
    /// Vertex cap per block.
    pub max_vertices: u32,
}

/// One finished build.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    /// When it finished, in seconds since the Unix epoch.
    pub finished_at: u64,
    /// lodwright's digest of the request (the same settings and Load order give the same one).
    pub request_digest: String,
    /// The worlds it built.
    pub worlds: Vec<String>,
    /// The terrain settings it used; empty for lodwright's defaults.
    pub levels: Vec<LevelSetting>,
    /// The workers it had.
    pub threads: u32,
    /// What lodwright's plan said these settings would take, in seconds, before any scaling.
    pub model_seconds: u64,
    /// What lodwright's plan said these settings would write, in bytes, before any scaling.
    pub model_bytes: u64,
    /// What the build took, in seconds, from its start to the Mod being in place.
    pub seconds: f64,
    /// The time of each step.
    pub steps: Vec<StepTime>,
    /// The bytes of everything it wrote (the manifest's files).
    pub output_bytes: u64,
}

impl RunRecord {
    /// Whether the record can scale an estimate: every figure it divides by is there.
    fn usable(&self) -> bool {
        self.model_seconds > 0
            && self.model_bytes > 0
            && self.seconds > 0.0
            && self.output_bytes > 0
    }
}

/// The record file.
#[derive(Debug, Serialize, Deserialize)]
struct File {
    schema_version: u32,
    runs: Vec<RunRecord>,
}

/// The record file of `profile`.
#[must_use]
pub fn file_of(root: &Path, profile: &str) -> PathBuf {
    root.join(DIR).join(format!("{profile}.json"))
}

/// The recorded builds of `profile`, oldest first; none when there is no file or it is not one this build reads.
#[must_use]
pub fn load(root: &Path, profile: &str) -> Vec<RunRecord> {
    std::fs::read_to_string(file_of(root, profile))
        .ok()
        .and_then(|text| serde_json::from_str::<File>(&text).ok())
        .filter(|f| f.schema_version == VERSION)
        .map_or_else(Vec::new, |f| f.runs)
}

/// Add `record` to the builds of `profile`, keeping the newest [`KEEP`].
///
/// # Errors
/// The file could not be written.
pub fn append(root: &Path, profile: &str, record: RunRecord) -> std::io::Result<()> {
    let mut runs = load(root, profile);
    runs.push(record);
    let extra = runs.len().saturating_sub(KEEP);
    runs.drain(..extra);
    let file = file_of(root, profile);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let text = serde_json::to_string_pretty(&File {
        schema_version: VERSION,
        runs,
    })
    .map_err(std::io::Error::other)?;
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &file)
}

/// What the recorded builds say about this machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Calibration {
    /// Seconds a build took over the seconds the plan said, in the middle of the builds read.
    pub time_factor: f64,
    /// Bytes a build wrote over the bytes the plan counted, in the middle of the builds read.
    pub size_factor: f64,
    /// How many builds were read.
    pub runs: u32,
    /// The share of the build each step took, in the order the steps ran; the shares add up to 1.
    pub shares: Vec<(String, f64)>,
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        f64::midpoint(values[mid - 1], values[mid])
    }
}

/// The factors the newest [`USE`] usable records give; `None` when there is none.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn calibrate(records: &[RunRecord]) -> Option<Calibration> {
    let used: Vec<&RunRecord> = records
        .iter()
        .filter(|r| r.usable())
        .rev()
        .take(USE)
        .collect();
    if used.is_empty() {
        return None;
    }
    let time = used.iter().map(|r| r.seconds / r.model_seconds as f64);
    let size = used
        .iter()
        .map(|r| r.output_bytes as f64 / r.model_bytes as f64);
    // The steps in the order the newest build ran them, then any step only an older one had.
    let mut order: Vec<String> = Vec::new();
    for r in &used {
        for s in &r.steps {
            if !order.contains(&s.step) {
                order.push(s.step.clone());
            }
        }
    }
    let mut shares: Vec<(String, f64)> = order
        .into_iter()
        .map(|step| {
            let total: f64 = used
                .iter()
                .map(|r| {
                    let of: f64 = r
                        .steps
                        .iter()
                        .filter(|s| s.step == step)
                        .map(|s| s.seconds)
                        .sum();
                    of / r.seconds
                })
                .sum();
            (step, total / used.len() as f64)
        })
        .collect();
    let sum: f64 = shares.iter().map(|(_, s)| s).sum();
    if sum > 0.0 {
        for (_, share) in &mut shares {
            *share /= sum;
        }
    }
    Some(Calibration {
        time_factor: median(time.collect()),
        size_factor: median(size.collect()),
        runs: u32::try_from(used.len()).unwrap_or(u32::MAX),
        shares,
    })
}

#[cfg(test)]
#[allow(clippy::cast_precision_loss)]
pub(crate) mod tests {
    use super::*;

    /// A build that took `seconds` and wrote `bytes` where the plan said `model_seconds` and `model_bytes`.
    pub(crate) fn run(model_seconds: u64, seconds: f64, model_bytes: u64, bytes: u64) -> RunRecord {
        RunRecord {
            finished_at: 1,
            request_digest: "sha256:a".to_owned(),
            worlds: vec!["WastelandNV".to_owned()],
            levels: vec![LevelSetting {
                level: 4,
                diffuse_size: 1024,
                normal_size: 1024,
                max_vertices: 8000,
            }],
            threads: 16,
            model_seconds,
            model_bytes,
            seconds,
            steps: vec![
                StepTime {
                    step: "terrain".to_owned(),
                    seconds: seconds * 0.6,
                },
                StepTime {
                    step: "pack".to_owned(),
                    seconds: seconds * 0.3,
                },
                StepTime {
                    step: "add_mod".to_owned(),
                    seconds: seconds * 0.1,
                },
            ],
            output_bytes: bytes,
        }
    }

    #[test]
    fn no_record_gives_no_calibration() {
        assert_eq!(calibrate(&[]), None);
        // A record without a time or a size cannot scale anything.
        assert_eq!(calibrate(&[run(0, 10.0, 5, 5), run(5, 0.0, 5, 5)]), None);
    }

    #[test]
    fn the_factors_are_what_the_builds_took_over_what_the_plan_said() {
        let c = calibrate(&[run(5250, 300.0, 10_600, 9_580)]).expect("one build");
        assert!((c.time_factor - 300.0 / 5250.0).abs() < 1e-9);
        assert!((c.size_factor - 9580.0 / 10_600.0).abs() < 1e-9);
        assert_eq!(c.runs, 1);
        let shares: Vec<&str> = c.shares.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(shares, ["terrain", "pack", "add_mod"]);
        assert!((c.shares.iter().map(|(_, s)| s).sum::<f64>() - 1.0).abs() < 1e-9);
        assert!((c.shares[0].1 - 0.6).abs() < 1e-9);
    }

    #[test]
    fn the_middle_of_the_newest_builds_wins_over_one_odd_run() {
        let mut runs = vec![run(1000, 10_000.0, 100, 100)]; // too old to be read
        runs.extend((0..4).map(|_| run(1000, 100.0, 100, 100)));
        runs.push(run(1000, 900.0, 100, 100)); // a slow one: the middle ignores it
        let c = calibrate(&runs).expect("builds");
        assert_eq!(c.runs, 5);
        assert!((c.time_factor - 0.1).abs() < 1e-9);
    }

    #[test]
    fn the_records_are_kept_between_runs_and_only_the_newest_stay() {
        let dir = nvmod_testkit::TempDir::new("lod-history");
        assert_eq!(load(dir.path(), "Beautiful"), Vec::new());
        for n in 0..(KEEP + 3) {
            append(dir.path(), "Beautiful", run(10, n as f64 + 1.0, 10, 10)).expect("written");
        }
        let runs = load(dir.path(), "Beautiful");
        assert_eq!(runs.len(), KEEP);
        assert!((runs[KEEP - 1].seconds - (KEEP as f64 + 3.0)).abs() < 1e-9);
        // Another Profile has its own.
        assert_eq!(load(dir.path(), "Other"), Vec::new());
    }

    #[test]
    fn a_file_of_another_version_or_not_json_reads_as_no_records() {
        let dir = nvmod_testkit::TempDir::new("lod-history-bad");
        let file = file_of(dir.path(), "P");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "not json").unwrap();
        assert_eq!(load(dir.path(), "P"), Vec::new());
        std::fs::write(&file, r#"{"schema_version":99,"runs":[]}"#).unwrap();
        assert_eq!(load(dir.path(), "P"), Vec::new());
    }
}
