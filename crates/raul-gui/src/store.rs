// SPDX-License-Identifier: GPL-3.0-only
//! What the window remembers between runs: one versioned JSON file, `state.json`, in the Toolbox's configuration
//! folder next to `config.toml` (which `raul config set` alone writes; this file is the window's own).
//!
//! The pure models (`Stability`, `Playtime`, `Profiles`, [`theme::Display`]) carry serde derives and no I/O; this
//! module is the only place that reads or writes the file. Shared and per-profile data are kept apart
//! (F-PROF-04): the appearance, the section folds, the profile list and the playtime sessions (which name their
//! profile themselves) are shared; the known-stable setups and dismissals belong to one profile each.
//!
//! Reading never fails the app: a missing, unreadable, damaged or newer file gives the defaults, and a file that
//! could not be read is moved aside to `state.json.bad` so the next save does not destroy it. A write goes to a
//! temporary file that is renamed over the old one, so a failed write leaves the old file whole.

use crate::theme::Display;
use raul_core::playtime::Playtime;
use raul_core::stability::Stability;
use raul_ui_model::pages::setup::Progress;
use raul_ui_model::profiles::Profiles;
use raul_ui_service::benchmark::BenchmarkRecord;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The file's name inside the configuration folder.
pub const FILE_NAME: &str = "state.json";

/// The format version this build writes and reads.
pub const VERSION: u32 = 1;

/// The profile whose data is kept while no profile list is known.
pub const DEFAULT_PROFILE: &str = "default";

/// Everything the window keeps between runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppState {
    /// The format version.
    pub version: u32,
    /// What all profiles share.
    pub shared: Shared,
    /// What belongs to one profile, by profile id.
    pub per_profile: BTreeMap<String, ProfileData>,
    /// The profile the pages read and write while the window moves its data in or out; `None`: the active one. It is
    /// not saved.
    #[serde(skip)]
    pub page_profile: Option<String>,
}

/// The data of all profiles together.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shared {
    /// The Appearance switches of Settings.
    pub appearance: Display,
    /// The height in points the person dragged the log of the Stability tests page to; `None`: its default.
    pub stability_log_height: Option<f32>,
    /// Whether each foldable Settings section is open, by section id; a section not named is open.
    pub folds: BTreeMap<String, bool>,
    /// The profiles, once a store of them exists.
    pub profiles: Option<Profiles>,
    /// The finished play sessions of every profile.
    pub playtime: Playtime,
    /// Where the first-run setup wizard was left and what it skipped, so it resumes there.
    pub setup: Progress,
    /// The Game settings page's options: one set for every Profile. `None` until the page has one.
    pub game: Option<raul_core::game_settings::Values>,
}

/// The data of one profile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileData {
    /// Known-stable setups and dismissed banners.
    pub stability: Stability,
    /// Every benchmark run of the profile, with the setup it measured.
    pub benchmark: BenchmarkRecord,
    /// The log of the Stability tests page: the warnings and errors of the last runs.
    pub test_log: Vec<raul_ui_model::pages::mods_test::LogLine>,
    /// The runs before the one the log holds, oldest first.
    pub test_runs: Vec<raul_ui_model::pages::mods_test::RunLog>,
    /// The facts of the run the log holds.
    pub test_run: Option<raul_ui_model::pages::mods_test::RunMeta>,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            version: VERSION,
            shared: Shared::default(),
            per_profile: BTreeMap::new(),
            page_profile: None,
        }
    }
}

impl AppState {
    /// The id of the profile whose data the pages read and write: the active one (or [`DEFAULT_PROFILE`]) unless
    /// [`AppState::page_profile`] names another.
    pub fn active_profile(&self) -> &str {
        if let Some(id) = &self.page_profile {
            return id;
        }
        self.shared
            .profiles
            .as_ref()
            .map_or(DEFAULT_PROFILE, |p| p.active().id.as_str())
    }

    /// The stability data of the active profile; empty when it has none yet.
    pub fn stability(&self) -> Stability {
        self.per_profile
            .get(self.active_profile())
            .map_or_else(Stability::default, |p| p.stability.clone())
    }

    /// The benchmarks of the active profile; empty when it has none yet.
    pub fn benchmark(&self) -> BenchmarkRecord {
        self.per_profile
            .get(self.active_profile())
            .map_or_else(BenchmarkRecord::default, |p| p.benchmark.clone())
    }

    /// Replaces the benchmarks of the active profile.
    pub fn set_benchmark(&mut self, benchmark: BenchmarkRecord) {
        let id = self.active_profile().to_owned();
        self.per_profile.entry(id).or_default().benchmark = benchmark;
    }

    /// The log of the Stability tests page of the active profile; empty when it has none yet.
    pub fn test_log(&self) -> Vec<raul_ui_model::pages::mods_test::LogLine> {
        self.per_profile
            .get(self.active_profile())
            .map_or_else(Vec::new, |p| p.test_log.clone())
    }

    /// Replaces the log of the Stability tests page of the active profile.
    pub fn set_test_log(&mut self, log: Vec<raul_ui_model::pages::mods_test::LogLine>) {
        let id = self.active_profile().to_owned();
        self.per_profile.entry(id).or_default().test_log = log;
    }

    /// The older runs and the facts of the current one, of the active profile.
    pub fn test_runs(
        &self,
    ) -> (
        Vec<raul_ui_model::pages::mods_test::RunLog>,
        Option<raul_ui_model::pages::mods_test::RunMeta>,
    ) {
        self.per_profile
            .get(self.active_profile())
            .map_or_else(Default::default, |p| {
                (p.test_runs.clone(), p.test_run.clone())
            })
    }

    /// Replaces the older runs and the facts of the current one, of the active profile.
    pub fn set_test_runs(
        &mut self,
        runs: Vec<raul_ui_model::pages::mods_test::RunLog>,
        run: Option<raul_ui_model::pages::mods_test::RunMeta>,
    ) {
        let id = self.active_profile().to_owned();
        let data = self.per_profile.entry(id).or_default();
        data.test_runs = runs;
        data.test_run = run;
    }

    /// Replaces the stability data of the active profile.
    pub fn set_stability(&mut self, stability: Stability) {
        let id = self.active_profile().to_owned();
        self.per_profile.entry(id).or_default().stability = stability;
    }
}

/// The state file and what was last written to it.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    saved: Option<AppState>,
    complained: bool,
}

impl Store {
    /// The store in the configuration folder; `None` when the environment names none.
    pub fn standard() -> Option<Store> {
        raul_core::config::folder().map(|f| Store::at(f.join(FILE_NAME)))
    }

    /// The store in the file `path`.
    pub fn at(path: PathBuf) -> Store {
        Store {
            path,
            saved: None,
            complained: false,
        }
    }

    /// The file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads the state: the defaults when the file is missing, unreadable or newer than this build. A file that
    /// exists but cannot be used is moved aside and said so once.
    pub fn load(&mut self) -> AppState {
        let state = match std::fs::read_to_string(&self.path) {
            Ok(text) => match serde_json::from_str::<AppState>(&text) {
                Ok(s) if s.version <= VERSION => s,
                Ok(s) => {
                    self.set_aside(&format!(
                        "it is version {}, this build reads {VERSION}",
                        s.version
                    ));
                    AppState::default()
                }
                Err(e) => {
                    self.set_aside(&e.to_string());
                    AppState::default()
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => AppState::default(),
            Err(e) => {
                self.complain(&format!("{} could not be read: {e}", self.path.display()));
                AppState::default()
            }
        };
        self.saved = Some(state.clone());
        state
    }

    /// Writes `state` when it differs from what was last read or written. A failure is said once; the next change
    /// tries again.
    pub fn save(&mut self, state: &AppState) {
        if self.saved.as_ref() == Some(state) {
            return;
        }
        match write_atomic(&self.path, state) {
            Ok(()) => self.saved = Some(state.clone()),
            Err(e) => self.complain(&format!("{} could not be saved: {e}", self.path.display())),
        }
    }

    fn set_aside(&mut self, why: &str) {
        let bad = self.path.with_extension("json.bad");
        let moved = std::fs::rename(&self.path, &bad).is_ok();
        let note = if moved {
            format!("; kept as {}", bad.display())
        } else {
            String::new()
        };
        self.complain(&format!(
            "{} is not used, starting with the defaults ({why}){note}",
            self.path.display()
        ));
    }

    fn complain(&mut self, what: &str) {
        if !self.complained {
            self.complained = true;
            eprintln!("raul: {what}");
        }
    }
}

/// Writes `state` to `path` through a temporary file in the same folder, renamed over the old file.
fn write_atomic(path: &Path, state: &AppState) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(state).map_err(std::io::Error::other)?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let result = (|| {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::profiles::Profile;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("raul-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample() -> AppState {
        let mut s = AppState::default();
        s.shared.appearance.larger_text = true;
        s.shared.folds.insert("appearance".into(), false);
        s.shared.profiles = Some(Profiles::new(
            vec![Profile {
                id: "p1".into(),
                name: "Hardcore".into(),
                copied_from: None,
            }],
            "p1".into(),
        ));
        let mut stab = Stability::default();
        stab.dismiss("sig".into());
        s.set_stability(stab);
        let mut play = Playtime::default();
        let run = play.start("Hardcore", 10);
        play.stop(run, 100);
        s.shared.playtime = play;
        s
    }

    #[test]
    fn a_state_round_trips_through_the_file() {
        let path = dir("round").join(FILE_NAME);
        let state = sample();
        Store::at(path.clone()).save(&state);
        assert_eq!(Store::at(path).load(), state);
    }

    fn run(avg: f64) -> raul_ui_service::benchmark::BenchmarkResult {
        raul_ui_service::benchmark::BenchmarkResult {
            routes: Vec::new(),
            at_secs: 1,
            avg_fps: avg,
            low1_fps: 30.0,
            frame_ms: 18.0,
            p99_ms: 25.0,
            samples: vec![avg],
            capped: Vec::new(),
        }
    }

    #[test]
    fn the_benchmarks_of_a_profile_are_kept_in_the_file() {
        let path = dir("bench").join(FILE_NAME);
        let mut record = BenchmarkRecord::default();
        for avg in [50.0, 55.0] {
            record.push(run(avg), "sig", &["A".to_owned()]);
        }
        let mut state = AppState::default();
        assert_eq!(state.benchmark(), BenchmarkRecord::default());
        state.set_benchmark(record.clone());
        Store::at(path.clone()).save(&state);
        let loaded = Store::at(path).load();
        assert_eq!(loaded.benchmark(), record);
        assert!((loaded.benchmark().against_percent().unwrap() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn a_state_saved_with_the_last_two_benchmarks_still_loads_as_the_start_of_the_history() {
        let path = dir("bench-old").join(FILE_NAME);
        let old = r#"{"version":1,"per_profile":{"default":{"benchmark":{
            "last":{"at_secs":2,"avg_fps":60.0,"low1_fps":40.0,"frame_ms":16.0,"p99_ms":25.0,"samples":[]},
            "previous":{"at_secs":1,"avg_fps":50.0,"low1_fps":30.0,"frame_ms":20.0,"p99_ms":30.0,"samples":[]}}}}}"#;
        std::fs::write(&path, old).unwrap();
        let state = Store::at(path).load();
        let record = state.benchmark();
        assert_eq!(record.runs.len(), 2, "kept, not thrown away as damaged");
        assert!((record.against_percent().unwrap() - 20.0).abs() < 1e-9);
        assert_eq!(state.test_log().len(), 0);
    }

    #[test]
    fn the_log_of_the_test_tab_is_kept_per_profile_in_the_file() {
        use raul_ui_model::pages::mods_test::{Level, LogLine};
        let path = dir("test-log").join(FILE_NAME);
        let mut state = AppState::default();
        assert_eq!(state.test_log().len(), 0);
        let log = vec![
            LogLine::new(Level::Warning, "03:12", "Missing texture", "grey"),
            LogLine::new(Level::Error, "11:02", "Stopped in Freeside", ""),
        ];
        state.set_test_log(log.clone());
        Store::at(path.clone()).save(&state);
        assert_eq!(Store::at(path).load().test_log(), log);
    }

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let mut store = Store::at(dir("missing").join(FILE_NAME));
        assert_eq!(store.load(), AppState::default());
    }

    #[test]
    fn a_damaged_file_gives_the_defaults_and_is_kept_aside() {
        let d = dir("damaged");
        let path = d.join(FILE_NAME);
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Store::at(path.clone()).load(), AppState::default());
        assert!(!path.exists());
        assert_eq!(
            std::fs::read_to_string(d.join("state.json.bad")).unwrap(),
            "{ not json"
        );
    }

    #[test]
    fn a_profile_list_that_names_no_active_profile_is_refused() {
        let path = dir("badprofiles").join(FILE_NAME);
        let text = r#"{"version":1,"shared":{"profiles":{"list":[],"active":"x"}}}"#;
        std::fs::write(&path, text).unwrap();
        assert_eq!(Store::at(path).load(), AppState::default());
    }

    #[test]
    fn a_newer_file_is_not_used_and_not_overwritten() {
        let d = dir("newer");
        let path = d.join(FILE_NAME);
        std::fs::write(&path, r#"{"version":99}"#).unwrap();
        assert_eq!(Store::at(path).load(), AppState::default());
        assert!(d.join("state.json.bad").exists());
    }

    #[test]
    fn a_failed_write_leaves_the_old_file_whole() {
        let d = dir("atomic");
        let path = d.join(FILE_NAME);
        let old = sample();
        let mut store = Store::at(path.clone());
        store.save(&old);
        // The temporary file's name is taken by a folder, so the write cannot start.
        std::fs::create_dir(d.join("state.json.tmp")).unwrap();
        let mut newer = old.clone();
        newer.shared.appearance.high_contrast = true;
        store.save(&newer);
        assert_eq!(Store::at(path).load(), old);
    }

    #[test]
    fn an_unchanged_state_is_not_written_again() {
        let d = dir("quiet");
        let path = d.join(FILE_NAME);
        let mut store = Store::at(path.clone());
        let state = store.load();
        store.save(&state);
        assert!(!path.exists());
    }
}
