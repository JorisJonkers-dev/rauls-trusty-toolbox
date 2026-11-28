// SPDX-License-Identifier: GPL-3.0-only
//! The stability sweeps as a call the window makes: `raul scene sweep` over the place lists nv-rs keeps, with the
//! place it is at reported while it runs, and a stop that reaches the game start.
//!
//! The engine's sweep library reports no place while it works: it appends one row per finished place to `sweep.md`
//! (about every three seconds) and says the rest at its end. This reads that report as it grows, so the place is known to
//! within a few seconds and a place that stopped the game is known when the sweep ends. A per-place call in
//! `fork_scene::tool::sweep` would make both exact (nv-rs change, not made here).

use super::{Flags, Halt, SWEEP_PLACES, SceneLauncher, profile_start, setup, sweep_soak};
use fork_scene::tool;
use raul_core::context::Context;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// How often the report is read and a stop is looked for.
const TICK: Duration = Duration::from_millis(200);

/// One of the two sweeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweepList {
    /// The Mojave places.
    Mojave,
    /// The Capital Wasteland places, which Tale of Two Wastelands adds.
    CapitalWasteland,
}

impl SweepList {
    /// The name `--places` takes for it.
    #[must_use]
    pub fn places_name(self) -> &'static str {
        match self {
            SweepList::Mojave => "sweep-mojave",
            SweepList::CapitalWasteland => "sweep-capital",
        }
    }

    fn text(self) -> &'static str {
        SWEEP_PLACES
            .iter()
            .find(|(n, _)| *n == self.places_name())
            .map_or("", |(_, t)| *t)
    }

    /// The names of its places, in the order the sweep loads them.
    #[must_use]
    pub fn places(self) -> Vec<String> {
        fork_scene::PlaceFile::parse(self.text()).map_or_else(
            |_| Vec::new(),
            |f| f.places.into_iter().map(|p| p.name).collect(),
        )
    }
}

/// Where a sweep is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepWhere {
    /// The place being loaded, from 1.
    pub place: usize,
    /// The places of the list.
    pub of: usize,
    /// Its name.
    pub name: String,
}

/// How a sweep ended.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SweepEnd {
    /// The places of the list.
    pub places: usize,
    /// The places that loaded and held their frames.
    pub passed: usize,
    /// The places that stopped the game, hung it or were put back, each with why: one line, the log's path, the last lines.
    pub failed: Vec<(String, String)>,
    /// Hitches the game logged.
    pub hitches: u32,
    /// The report, `sweep.md`.
    pub report: PathBuf,
    /// The sweep was stopped before it ended.
    pub stopped: bool,
}

/// Runs the sweep `list` over the Profile of the Instance (the game's own data without one), handing the place it is at to
/// `on_place` whenever it moves on. `stop` is asked about every fifth of a second; when it says yes the game start is ended
/// and the sweep ends with [`SweepEnd::stopped`].
///
/// # Errors
/// Why the sweep could not be started or could not go on: no game folder, no engine in this build, the Instance is in use.
pub fn sweep_built_in(
    ctx: &Context,
    instance: Option<&Path>,
    profile: Option<&str>,
    list: SweepList,
    stop: &(dyn Fn() -> bool + Sync),
    on_place: &mut dyn FnMut(&SweepWhere),
) -> Result<SweepEnd, String> {
    let flags = Flags {
        instance: instance.map(Path::to_path_buf),
        profile: profile.map(str::to_owned),
        places: Some(list.places_name().to_owned()),
        ..Flags::default()
    };
    let s = setup(ctx, "sweep", &flags)?;
    let start = profile_start(&s)?;
    let halt = Arc::new(Halt::default());
    let mut launcher = SceneLauncher::new(&start);
    launcher.halt = Some(Arc::clone(&halt));
    let request = tool::SweepRequest {
        soak: sweep_soak(&start),
    };
    let names = list.places();
    let out = start.out.clone();
    let report = out.join("sweep.md");
    let say = |_: &str| {};
    let mut shown: Option<SweepWhere> = None;
    let ended = std::thread::scope(|scope| {
        let worker = scope.spawn(|| tool::sweep(&request, &launcher, &say));
        let mut asked = false;
        while !worker.is_finished() {
            if !asked && stop() {
                asked = true;
                halt.stopped.store(true, Ordering::SeqCst);
                end_start(halt.pid.load(Ordering::SeqCst));
            }
            let at = place_at(&names, &report);
            if shown.as_ref() != Some(&at) {
                on_place(&at);
                shown = Some(at);
            }
            std::thread::sleep(TICK);
        }
        worker.join()
    });
    let stopped = halt.stopped.load(Ordering::SeqCst);
    let Ok(result) = ended else {
        return Err("the sweep stopped unexpectedly".to_owned());
    };
    match result {
        Ok(r) => Ok(SweepEnd {
            places: r.places,
            passed: r.passed.len(),
            failed: r.failed,
            hitches: hitches_under(&out),
            report: r.report,
            stopped,
        }),
        Err(_) if stopped => Ok(SweepEnd {
            places: names.len(),
            report,
            stopped,
            ..SweepEnd::default()
        }),
        Err(e) => Err(e),
    }
}

/// Asks the game start of this process id to end, as a signal from the terminal would.
fn end_start(pid: u32) {
    if pid == 0 {
        return;
    }
    let _ = raul_runner::start_program(
        "kill",
        &["-TERM".to_owned(), pid.to_string()],
        &std::collections::BTreeMap::new(),
        Path::new("."),
        false,
        None,
    );
}

/// The place the sweep is loading, from the rows its report holds: the one after the last place it finished.
fn place_at(names: &[String], report: &Path) -> SweepWhere {
    let text = std::fs::read_to_string(report).unwrap_or_default();
    let done = text
        .lines()
        .filter_map(|l| l.strip_prefix("| "))
        .filter_map(|l| l.split(" | ").next())
        .filter_map(|n| names.iter().position(|p| p == n))
        .max();
    let at = done.map_or(0, |i| i + 1).min(names.len().saturating_sub(1));
    SweepWhere {
        place: at + 1,
        of: names.len(),
        name: names.get(at).cloned().unwrap_or_default(),
    }
}

/// The hitches the game logged in a sweep's folders: the `hitch:` lines of each start's `run.log`.
fn hitches_under(out: &Path) -> u32 {
    let mut n = 0;
    let Ok(runs) = std::fs::read_dir(out) else {
        return 0;
    };
    for run in runs.flatten().filter(|e| e.path().is_dir()) {
        let Ok(inner) = std::fs::read_dir(run.path()) else {
            continue;
        };
        for e in inner.flatten() {
            if let Ok(log) = std::fs::read_to_string(e.path().join("run.log")) {
                n += log.lines().filter(|l| l.starts_with("hitch:")).count();
            }
        }
    }
    u32::try_from(n).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lists_are_the_ones_nv_rs_keeps() {
        assert_eq!(SweepList::Mojave.places().len(), 80);
        assert_eq!(SweepList::CapitalWasteland.places().len(), 42);
        assert_ne!(super::super::STOPPED, "");
    }

    #[test]
    fn the_place_after_the_last_row_of_the_report_is_the_one_loading() {
        let names: Vec<String> = ["a", "b", "c"].map(str::to_owned).to_vec();
        let dir = std::env::temp_dir().join(format!("raul-sweep-at-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let report = dir.join("sweep.md");
        assert_eq!(place_at(&names, &report).name, "a");
        std::fs::write(
            &report,
            "# Sweep\n\n| place | result |\n| --- | --- |\n| a | ok: x |\n",
        )
        .unwrap();
        assert_eq!(
            place_at(&names, &report),
            SweepWhere {
                place: 2,
                of: 3,
                name: "b".into()
            }
        );
        // A place the engine skipped after a stop is passed over.
        std::fs::write(&report, "| a | ok: x |\n| c | ok: y |\n").unwrap();
        assert_eq!(place_at(&names, &report).place, 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
