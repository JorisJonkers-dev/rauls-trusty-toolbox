// SPDX-License-Identifier: GPL-3.0-only
//! Steps of start.feature that run a job: the Engine install, the TTW install and its installer file (found in
//! Downloads, or watched for), and the LOD build. The jobs run for real in this process (`InProcessExec`) on the
//! synthetic world of the scenario: the Steam copy of New Vegas, a Fallout 3 copy and a TTW package from
//! `ttwright-testkit`, and the Downloads folder of a synthetic home. Nothing is downloaded.

use super::super::world::{Fixture, World};
use cucumber::{given, then, when};
use egui_kittest::kittest::Queryable;
use raul_gui::store::{AppState, Shared};
use raul_ui_model::pages::setup::{Progress, Step};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

/// The line of the TTW stream the install holds at, so a step can see its progress. Every TTW install parks there
/// until the feature lets it go on ("When the install finishes").
pub const TTW_HOLD: &str = "\"package\"";

/// The situation of a storage folder with less than 25 GB free.
const LOW_SPACE: &str = "the storage folder has less than 25 GB free";

/// The name the TTW package has in Downloads (the demo's `ttwFile`).
const TTW_FILE: &str = "TTW_3.4.0.mpi";

/// Makes the world a scenario starts on: the wizard's state file (set to `at`, started), the Instance when the Engine
/// step is done, the Fallout 3 copy and the TTW package, unless the situations take them away.
pub fn prepare(f: &Fixture, situations: &BTreeSet<String>, at: Option<Step>) {
    let Some(step) = at else { return };
    let game_found = !situations.contains("Game folder missing");
    let library = f.steam_root().join("steamapps/common");
    if game_found {
        f.raul(&[
            "config",
            "set",
            "game.newvegas",
            &f.steam_game().to_string_lossy(),
        ]);
    }
    if step >= Step::Ttw && game_found {
        let instance = f.s("storage/instance");
        let game = f.steam_game().to_string_lossy().into_owned();
        f.raul(&["init", "--base", &game, "--instance", &instance]);
        f.raul(&["profile", "create", "--instance", &instance]);
        f.raul(&["target", "nv-rs", "--instance", &instance]);
    }
    if situations.contains(LOW_SPACE) {
        f.space.set(f.path("storage"), 20_000_000_000);
    }
    let ttw = ttwright_testkit::Fixture::new("gui-start-ttw");
    if !situations.contains("Fallout 3 not found") {
        copy_tree(&ttw.fallout3, &library.join("Fallout 3 goty"));
    }
    if !situations.contains("TTW file not in Downloads") {
        let downloads = f.path("home/Downloads");
        fs::create_dir_all(&downloads).expect("the Downloads folder");
        fs::write(downloads.join(TTW_FILE), package_bytes()).expect("the TTW package");
    }
    let state = AppState {
        shared: Shared {
            setup: Progress {
                step,
                started: true,
                ..Progress::default()
            },
            ..Shared::default()
        },
        ..AppState::default()
    };
    let path = f.path("state/state.json");
    fs::create_dir_all(path.parent().expect("a folder")).expect("the state folder");
    fs::write(path, serde_json::to_vec(&state).expect("the state")).expect("the state file");
}

/// The TTW package of the scenarios: the ttwright fixture's package, with a file of its own that makes it as large as a
/// finished package is (the app takes a smaller file for a download that has only begun).
fn package_bytes() -> Vec<u8> {
    use ttwright_testkit::{Fixture as Ttw, PATCH_SOURCE, PATCH_TARGET, mpi_package, vcdiff};
    mpi_package(
        &Ttw::manifest().build(),
        &[
            ("new.txt", b"new synthetic file"),
            ("patched.bin.xd3", &vcdiff(PATCH_SOURCE, PATCH_TARGET)),
            ("padding.bin", &vec![0_u8; 1_100_000]),
        ],
    )
}

/// Copies a folder tree; the fixture folders are small.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("a folder to copy into");
    for entry in fs::read_dir(from).expect("a folder to copy") {
        let entry = entry.expect("an entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("a file to copy");
        }
    }
}

impl World {
    /// Lets the window run until `text` is on screen, for up to half a minute: for what a job shows while it runs.
    fn eventually_shows(&mut self, text: &str) {
        let start = Instant::now();
        loop {
            let h = &mut self.win().harness;
            h.run_steps(2);
            if h.query_by_label_contains(text).is_some() {
                return;
            }
            if start.elapsed() > Duration::from_secs(30) {
                self.shows(text);
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Lets a job finish: releases the held TTW install, and waits for the jobs.
    fn finish_jobs(&mut self) {
        if let Some(hold) = self.ttw_hold.clone() {
            hold.release();
        }
        self.settle_frames();
    }
}

#[given("I am on the Profile step")]
fn on_profile(w: &mut World) {
    go_to(w, Step::Profile);
}

#[given("I am on the Done step")]
fn on_done(w: &mut World) {
    go_to(w, Step::Done);
}

/// `the summary rows include "Profile" and "LOD"`: each text is on screen.
#[then(regex = r"^the summary rows include (.+)$")]
fn summary_rows(w: &mut World, list: String) {
    for text in super::quoted(&list) {
        w.shows(&text);
    }
}

#[given("I am on the Engine step")]
fn on_engine(w: &mut World) {
    go_to(w, Step::Engine);
}

#[given("I am on the TTW step")]
fn on_ttw(w: &mut World) {
    go_to(w, Step::Ttw);
}

#[given(regex = r"^I am on the TTW step with .*$")]
fn on_ttw_with(w: &mut World) {
    go_to(w, Step::Ttw);
}

#[given("I am on the LOD step")]
fn on_lod(w: &mut World) {
    go_to(w, Step::Lod);
}

/// Puts the wizard on `step` when the window opens (the setup is started), and drops a window that is open already.
fn go_to(w: &mut World, step: Step) {
    w.at_step = Some(step);
    if w.window.is_some() {
        w.reopen();
    }
}

#[then(regex = r#"^the progress card shows "(.*)"$"#)]
fn progress_shows(w: &mut World, text: String) {
    w.eventually_shows(&text);
}

#[then(regex = r#"^(?:the )?(?:button )?"([^"]*)"(?: button)? is shown$"#)]
fn button_shown(w: &mut World, label: String) {
    w.shows(&label);
}

/// The LOD build of the feature is for a profile named Hardcore, which the setup does not offer (its starting profiles
/// are Beautiful and Empty: `Starting::ALL` in `raul-ui-model`). The scenario cannot start where it says.
#[given(regex = r#"^I am on the LOD step with profile "(.*)"$"#)]
fn on_lod_with_profile(_w: &mut World, profile: String) {
    panic!(
        "the setup offers no {profile:?} profile to start on: its starting profiles are Beautiful and Empty"
    );
}

#[then(regex = r#"^the heading reads "(.*)" with the tag "(.*)"$"#)]
fn heading_reads(w: &mut World, title: String, tag: String) {
    w.shows(&title);
    w.shows(&tag);
}

#[then(regex = r#"^the text reads "(.*)"$"#)]
fn text_reads(w: &mut World, text: String) {
    w.shows(&text);
}

/// `"Next" is disabled`, `"Install TTW" is enabled`: a button named in quotes alone.
#[then(regex = r#"^"([^"]*)" is (enabled|disabled)$"#)]
fn named_button_state(w: &mut World, label: String, state: String) {
    let disabled = w.disabled(&label);
    assert_eq!(
        disabled,
        state == "disabled",
        "the {label:?} button is not {state}"
    );
}

#[when(regex = r"^the install finishes$")]
fn install_finishes(w: &mut World) {
    w.finish_jobs();
}

#[when(regex = r"^the build finishes$")]
fn build_finishes(w: &mut World) {
    w.finish_jobs();
}

/// The download of the engine. The Engine step of this app makes the Instance on the engine built into `raul` and
/// downloads nothing, so the percentage never shows: the step waits for it and fails.
#[when(regex = r"^the download reaches (\d+) %$")]
fn download_reaches(w: &mut World, percent: String) {
    w.eventually_shows(&format!("{percent} %"));
}

#[when(regex = r#"^I turn "(.*)" (on|off) and press "(.*)"$"#)]
fn turn_situation_and_press(w: &mut World, name: String, state: String, label: String) {
    if state == "off" {
        w.situations.remove(&name);
        w.reopen();
    } else {
        w.situations.insert(name);
    }
    w.press(&label);
}

/// `the row reads "Found" and "Install TTW" is enabled`: the first text on screen, and the button is enabled.
#[then(regex = r#"^the row reads "([^"]*)" and "([^"]*)" is (enabled|disabled)$"#)]
fn row_text_and_button(w: &mut World, text: String, label: String, state: String) {
    w.shows(&text);
    named_button_state(w, label, state);
}

#[when(regex = r#"^when the file arrives the toast reads "(.*)"$"#)]
fn file_arrives(w: &mut World, toast: String) {
    let downloads = w.scene.as_ref().expect("the world").path("home/Downloads");
    fs::create_dir_all(&downloads).expect("the Downloads folder");
    fs::write(downloads.join(TTW_FILE), package_bytes()).expect("the package arrives");
    w.eventually_shows(&toast);
}

/// The storage folder has less than the 25 GB TTW needs: the world reports 20 GB free for it (the space is a seam of
/// the synthetic world, so the disk is not read).
#[given(regex = r"^the storage folder has less than 25 GB free$")]
fn storage_low(w: &mut World) {
    w.situations.insert(LOW_SPACE.to_owned());
    if w.window.is_some() {
        w.reopen();
    }
}

#[then(regex = r#"^the banner text says it "(.*)" and names the free space$"#)]
fn banner_names_space(w: &mut World, text: String) {
    w.shows(&text);
    w.shows("GB free");
}
