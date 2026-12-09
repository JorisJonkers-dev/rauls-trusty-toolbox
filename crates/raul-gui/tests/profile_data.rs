// SPDX-License-Identifier: GPL-3.0-only
//! Each profile keeps its own benchmarks, test log and known stable setups: through a switch, a restart, a copy and a delete.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use nvmod_testkit::TempDir;
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_gui::store::{AppState, ProfileData, Store};
use raul_ui_model::pages::mods_test::{Level, LogLine};
use raul_ui_model::profiles::{Profile, Profiles};
use raul_ui_service::benchmark::BenchmarkResult;
use raul_ui_service::{Exec, Output};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Quiet;

impl Exec for Quiet {
    fn run(&self, _args: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

/// What a profile keeps: a benchmark of `fps`, a log line, and a known stable setup named `stable`.
fn data(fps: f64, stable: &str) -> ProfileData {
    let mut data = ProfileData::default();
    let result = BenchmarkResult {
        routes: Vec::new(),
        at_secs: 1,
        avg_fps: fps,
        low1_fps: 30.0,
        frame_ms: 18.0,
        p99_ms: 25.0,
        samples: vec![fps],
        capped: Vec::new(),
    };
    data.benchmark.push(result, stable, &[stable.to_owned()]);
    data.test_log
        .push(LogLine::new(Level::Error, "11:02", "Stopped", stable));
    data.stability
        .record_pass(stable.to_owned(), stable.to_owned(), 1);
    data
}

/// A state file with the profiles Default (active) and Hardcore, each with data of its own.
fn two_profiles(dir: &TempDir) -> PathBuf {
    let file = dir.path().join("state.json");
    let profile = |id: &str, name: &str| Profile {
        id: id.to_owned(),
        name: name.to_owned(),
        copied_from: None,
    };
    let mut state = AppState::default();
    state.shared.profiles = Some(Profiles::new(
        vec![
            profile("default", "Default"),
            profile("hardcore", "Hardcore"),
        ],
        "default".to_owned(),
    ));
    state
        .per_profile
        .insert("default".to_owned(), data(60.0, "stable-default"));
    state
        .per_profile
        .insert("hardcore".to_owned(), data(50.0, "stable-hardcore"));
    Store::at(file.clone()).save(&state);
    file
}

/// The window over the state file, as a start of the app opens it.
fn open(file: &Path) -> Harness<'static, App> {
    let file = file.to_path_buf();
    let jobs = Jobs::new(Arc::new(Quiet)).scripted(&[
        "config-list",
        "config-get",
        "update-check",
        "update-status",
    ]);
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| App::new(jobs).with_store(Store::at(file), &cc.egui_ctx));
    h.run_steps(4);
    h
}

fn saved(file: &Path) -> AppState {
    Store::at(file.to_path_buf()).load()
}

#[track_caller]
fn keeps(state: &AppState, id: &str, expected: &ProfileData) {
    assert_eq!(state.per_profile.get(id), Some(expected), "{id}");
}

#[test]
fn saving_keeps_the_data_of_the_profiles_that_are_not_active() {
    let dir = TempDir::new("profile-data-save");
    let file = two_profiles(&dir);
    let mut h = open(&file);
    // Any change of the window is a save of the whole file.
    h.state_mut()
        .profiles_mut()
        .rename("Main")
        .expect("a new name");
    h.run_steps(4);
    let state = saved(&file);
    let profiles = state.shared.profiles.clone().expect("the profiles");
    assert_eq!(profiles.active().name, "Main", "it was saved");
    keeps(&state, "default", &data(60.0, "stable-default"));
    keeps(&state, "hardcore", &data(50.0, "stable-hardcore"));
}

#[test]
fn each_profile_keeps_its_data_through_switches_and_restarts() {
    let dir = TempDir::new("profile-data-switch");
    let file = two_profiles(&dir);
    for (id, stays) in [
        ("hardcore", false),
        ("default", false),
        ("hardcore", true),
        ("default", true),
    ] {
        let mut h = open(&file);
        h.state_mut().profiles_mut().switch(id).expect("a switch");
        h.run_steps(4);
        if stays {
            // A window that stays open on the new profile, and saves again.
            h.state_mut().profiles_mut().rename(id).expect("a name");
            h.run_steps(4);
        }
        drop(h);
        let state = saved(&file);
        assert_eq!(state.active_profile(), id);
        keeps(&state, "default", &data(60.0, "stable-default"));
        keeps(&state, "hardcore", &data(50.0, "stable-hardcore"));
        // The next start shows the data of the active profile and saves nothing else over it.
        drop(open(&file));
        keeps(&saved(&file), "default", &data(60.0, "stable-default"));
        keeps(&saved(&file), "hardcore", &data(50.0, "stable-hardcore"));
    }
}

/// Opens the menu of the profile chip and picks the entry that starts with `entry`.
fn menu(h: &mut Harness<'static, App>, entry: &str) {
    h.get_all_by_label_contains("Profile ")
        .next()
        .expect("the profile chip")
        .click();
    h.run_steps(4);
    h.get_by_label_contains(entry).click();
    h.run_steps(4);
}

#[test]
fn a_copy_keeps_the_known_stable_setups_and_starts_its_test_history_fresh() {
    let dir = TempDir::new("profile-data-copy");
    let file = two_profiles(&dir);
    let mut h = open(&file);
    menu(&mut h, "Duplicate");
    h.key_press(egui::Key::Enter);
    h.run_steps(6);
    let copy = h.state().profiles().active().clone();
    assert_eq!(copy.copied_from.as_deref(), Some("Default"));
    drop(h);
    let state = saved(&file);
    let mut expected = data(60.0, "stable-default");
    expected.benchmark = ProfileData::default().benchmark;
    expected.test_log.clear();
    keeps(&state, &copy.id, &expected);
    keeps(&state, "default", &data(60.0, "stable-default"));
    keeps(&state, "hardcore", &data(50.0, "stable-hardcore"));
}

#[test]
fn a_deleted_profile_takes_its_data_along_and_a_new_one_starts_empty() {
    let dir = TempDir::new("profile-data-delete");
    let file = two_profiles(&dir);
    let mut h = open(&file);
    h.state_mut().profiles_mut().delete_active().expect("two");
    h.run_steps(4);
    let state = saved(&file);
    assert!(!state.per_profile.contains_key("default"));
    keeps(&state, "hardcore", &data(50.0, "stable-hardcore"));
    // The id of the deleted profile can be used again.
    h.state_mut()
        .profiles_mut()
        .create("Fresh", "default".to_owned())
        .expect("a new name");
    h.run_steps(4);
    drop(h);
    let state = saved(&file);
    let fresh = state.per_profile.get("default").cloned();
    assert_eq!(fresh.unwrap_or_default(), ProfileData::default());
    keeps(&state, "hardcore", &data(50.0, "stable-hardcore"));
}
