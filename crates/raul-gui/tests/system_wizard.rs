// SPDX-License-Identifier: GPL-3.0-only
//! The first run through the window, with the real job executor, on a synthetic world: the Setup wizard's steps are
//! clicked, then the Load order is sorted and the LOD built from their own pages.
//!
//! The App is the one the release window opens (`Jobs::real`, the Toolbox's own configuration and storage folders
//! through `Store::standard`), and every command it starts runs for real in this process. The world is generated at
//! test time (`raul_systest::world`); the New Vegas copy is in the Steam library of the sandbox home, where the game
//! lookup finds it, as on a person's machine. Nothing reaches the real home, data folders or keychain (`isolate::run`).

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::catalogue as msg;
use raul_gui::jobs::Jobs;
use raul_gui::pages::setup::{
    DONE_NOT_BUILT, FINISH, LABEL_GAME_FIND, LABEL_PROFILES, LABEL_STORAGE_FIND, LOD_HERO_HEAD,
    SET_UP_ENGINE, ST_ADDED, START, TTW_TITLE,
};
use raul_gui::picker::{
    Picker, Reply,
    fake::{Answers, until_answered},
};
use raul_gui::shell::App;
use raul_gui::store::Store;
use raul_systest::isolate;
use raul_systest::world::World;
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::{
    CliService, DoctorRequest, InProcessExec, InstallRequest, Service, SortRequest, TtwRequest,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// The words of the step nav and of a folder's Browse, as the shared components say them.
const NEXT: &str = "Next";
const SKIP: &str = "Skip";
const TTW_SKIP: &str = SKIP;
const BROWSE: &str = "Browse for the folder";

/// The window, as the release app builds it, with the picker answering `picker`.
fn window(picker: Picker) -> Harness<'static, App> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(move |cc| {
            let mut app = App::new(Jobs::real());
            app.shell_mut().picker = picker;
            app.shell_mut().home = home;
            if let Some(store) = Store::standard() {
                app.with_store(store, &cc.egui_ctx)
            } else {
                raul_gui::set_up(&cc.egui_ctx);
                app
            }
        });
    settle(&mut h);
    h
}

fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..6 {
        h.run_steps(6);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(120)));
    }
    h.run_steps(6);
}

fn press(h: &mut Harness<'static, App>, label: &str) {
    h.get_by_label(label).click();
    settle(h);
}

fn has(h: &Harness<'static, App>, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

/// Runs frames, giving the window's jobs time, until `text` is on screen.
///
/// # Panics
/// When the text does not come up within a minute.
fn until_has(h: &mut Harness<'static, App>, text: &str) {
    for _ in 0..600 {
        if has(h, text) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
        h.run_steps(2);
    }
    assert!(has(h, text), "{text:?} is not on screen after a minute");
}

/// Clicks `label`, waits until `shows` is on screen.
fn go(h: &mut Harness<'static, App>, label: &str, shows: &str) {
    press(h, label);
    until_has(h, shows);
    assert!(has(h, shows), "after {label}: {shows} is not shown");
}

/// Presses the `nth` Browse of the page with `picker` answering `path`, and lets what it started finish.
///
/// Browse opens the picker dialog first: its "Other" row opens the system dialog, and the folder or file it answers is
/// selected in the picker dialog, where its "Use" button saves it.
fn browse(h: &mut Harness<'static, App>, nth: usize, path: &Path) {
    h.state_mut().shell_mut().picker = picks(path);
    h.get_all_by_label(BROWSE).nth(nth).unwrap().click();
    h.run_steps(2);
    for other in ["Other folder…", "Other file…"] {
        if h.query_by_label(other).is_some() {
            h.get_by_label(other).click();
            h.run_steps(2);
            break;
        }
    }
    until_answered(|| {
        h.run_steps(1);
        h.state_mut().shell_mut().picker.is_open()
    });
    h.run_steps(4);
    settle(h);
    for use_it in ["Use this folder", "Use this file"] {
        if h.query_by_label(use_it).is_some() {
            h.get_by_label(use_it).click();
            break;
        }
    }
    settle(h);
}

/// A picker that answers every question with `path`.
fn picks(path: &Path) -> Picker {
    Picker::with(Arc::new(Answers::new(Reply::Chosen(path.to_path_buf()))))
}

/// The file of `path` with the folders resolved, so a path under a symbolic link compares with its target.
fn same_folder(a: &Path, b: &Path) -> bool {
    std::fs::canonicalize(a).expect("a folder that exists") == std::fs::canonicalize(b).expect("b")
}

/// What a finished wizard leaves behind: the Instance, its storage folder and the world it was made from.
struct Done {
    h: Harness<'static, App>,
    world: World,
    instance: PathBuf,
}

/// The first run through the window, with the TTW install (`ttw`) or without it, and the profile named `My profile`.
///
/// The steps are clicked as a person clicks them: Start, the game found by the lookup, the storage folder, the engine,
/// TTW, the starting profile, the Mods, the LOD later, and Go to Home.
fn first_run(sandbox: &isolate::Sandbox, ttw: bool) -> Done {
    let world = World::in_steam_library(&sandbox.work(), &sandbox.home()).with_terrain_world();
    let world = if ttw {
        world.with_fallout3().with_ttw_package()
    } else {
        world
    };
    let storage = world.storage().to_path_buf();
    let instance = storage.join("instance");

    // First launch: no configuration, the game found in the Steam library of the home.
    let mut h = window(picks(&storage));
    assert_eq!(
        h.state().view(),
        View::Flow(Flow::Setup),
        "a first run opens the wizard"
    );
    go(&mut h, START, LABEL_GAME_FIND);
    // On Windows the lookup reads the registry and Program Files, which a sandboxed home does not redirect, so the
    // game folder is picked there as a person picks it.
    if cfg!(windows) {
        browse(&mut h, 0, world.game());
    }
    go(&mut h, NEXT, LABEL_STORAGE_FIND);
    browse(&mut h, 0, &storage);
    go(&mut h, NEXT, SET_UP_ENGINE);
    press(&mut h, SET_UP_ENGINE);
    until_has(&mut h, "Installed");
    go(&mut h, NEXT, TTW_TITLE);
    if ttw {
        let fo3 = world.fallout3().expect("the Fallout 3 copy").to_path_buf();
        let mpi = world.package().expect("the TTW package").to_path_buf();
        browse(&mut h, 0, &fo3);
        browse(&mut h, 1, &mpi);
        press(&mut h, "Install");
        until_has(&mut h, ST_ADDED);
        go(&mut h, NEXT, LABEL_PROFILES);
    } else {
        go(&mut h, TTW_SKIP, LABEL_PROFILES);
    }
    // Profile: Empty, so nothing is downloaded. Its card names the profile `My profile`.
    h.get_by_role_and_label(egui::accesskit::Role::RadioButton, "Empty")
        .click();
    settle(&mut h);
    go(&mut h, NEXT, LOD_HERO_HEAD);
    go(&mut h, SKIP, DONE_NOT_BUILT);
    assert!(
        has(&h, FIRST_NAME),
        "the Done step shows the profile {FIRST_NAME:?}"
    );
    press(&mut h, FINISH);
    assert_eq!(h.state().view(), View::Page(PageId::Home), "Home");
    Done { h, world, instance }
}

/// The name the Profile step's Empty card gives the first profile, as the Done step and the top bar show it.
const FIRST_NAME: &str = "My profile";

/// The profile the Instance has is the one the wizard named: its `selected_profile` and its `profiles/` folder carry
/// the name the top bar shows on Home.
fn assert_profile_agrees(done: &Done) {
    let json = std::fs::read_to_string(done.instance.join("nvmod-instance.json"))
        .expect("the Instance file is written");
    let file = serde_json::from_str::<serde_json::Value>(&json).expect("the Instance file is JSON");
    let top_bar = done.h.state().profiles().active().name.clone();
    assert_eq!(top_bar, FIRST_NAME, "the top bar shows the named profile");
    assert_eq!(
        file["selected_profile"].as_str(),
        Some(top_bar.as_str()),
        "the Instance selects the profile the top bar shows"
    );
    assert!(
        done.instance.join("profiles").join(&top_bar).is_dir(),
        "the Instance has the profile folder {top_bar:?}"
    );
}

/// The base of the Instance is the game copy the wizard found.
fn assert_base_is_the_game(instance: &Path, game: &Path) {
    let json = std::fs::read_to_string(instance.join("nvmod-instance.json"))
        .expect("the Instance file is written");
    let base = serde_json::from_str::<serde_json::Value>(&json).expect("the Instance file is JSON")
        ["base"]
        .as_str()
        .map(PathBuf::from)
        .expect("the base is named");
    assert!(
        same_folder(&base, game),
        "the base must be the synthetic game folder, got {}",
        base.display()
    );
    assert!(base.join("Data").is_dir(), "the base has a Data folder");
}

/// Load order: Sort on its page, then the LOD page: Build LOD and Generate in its question.
fn sort_then_build_lod(h: &mut Harness<'static, App>, instance: &Path) {
    h.get_all_by_label(msg::PAGE_LOAD_ORDER)
        .next()
        .unwrap()
        .click();
    settle(h);
    press(h, "Sort…");
    let said = settle_sort(h);
    assert_ne!(
        said,
        "Staging tree",
        "the sort: {}",
        label_with(h, "Staging tree")
    );
    // The test sandbox is inside the repository, where LOD is refused unless the Profile allows it.
    for profile in std::fs::read_dir(instance.join("profiles")).unwrap() {
        let settings = profile.unwrap().path().join("raul-lod.toml");
        std::fs::write(settings, "allow_in_repo = true\n").unwrap();
    }
    h.get_all_by_label(msg::PAGE_LOD).next().unwrap().click();
    settle(h);
    press(h, "Build LOD");
    press(h, "Generate");
}

/// Waits for the Load order to say what the sort did. Returns the word that came up, or panics with the labels on
/// screen when nothing came up within a minute.
fn settle_sort(h: &mut Harness<'static, App>) -> &'static str {
    for _ in 0..600 {
        for word in ["Staging tree", "Already sorted", "Preview", "Applied"] {
            if has(h, word) {
                return word;
            }
        }
        std::thread::sleep(Duration::from_millis(100));
        h.run_steps(2);
    }
    let shown: Vec<String> = h
        .query_all_by_label_contains("")
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    panic!("the sort said nothing in a minute; labels on screen: {shown:#?}");
}

/// The text of the label that says `word`, as the window shows it.
fn label_with(h: &Harness<'static, App>, word: &str) -> String {
    h.query_all_by_label_contains(word)
        .find_map(|n| n.accesskit_node().label())
        .unwrap_or_default()
}

#[test]
fn wizard_with_ttw_then_load_order_sort_and_lod_build() {
    isolate::run(
        "wizard_with_ttw_then_load_order_sort_and_lod_build",
        |sandbox| {
            let mut done = first_run(sandbox, true);
            assert_base_is_the_game(&done.instance, done.world.game());
            assert_profile_agrees(&done);
            sort_then_build_lod(&mut done.h, &done.instance);
            assert!(
                done.instance.join("staging").is_dir(),
                "the Staging tree is built"
            );
            assert!(
                done.instance.join("mods/Tale of Two Wastelands").is_dir(),
                "the TTW files are installed"
            );
            assert!(
                done.instance.join(".raul/lod").is_dir(),
                "the LOD output is written"
            );
        },
    );
}

#[test]
fn wizard_without_ttw_names_the_profile_and_load_order_sort_finds_its_staging() {
    isolate::run(
        "wizard_without_ttw_names_the_profile_and_load_order_sort_finds_its_staging",
        |sandbox| {
            let mut done = first_run(sandbox, false);
            assert_base_is_the_game(&done.instance, done.world.game());
            assert_profile_agrees(&done);
            assert_eq!(done.h.state().profiles().active().name, "My profile");
            done.h
                .get_all_by_label(msg::PAGE_LOAD_ORDER)
                .next()
                .unwrap()
                .click();
            settle(&mut done.h);
            press(&mut done.h, "Sort…");
            let said = settle_sort(&mut done.h);
            assert_ne!(
                said,
                "Staging tree",
                "the sort: {}",
                label_with(&done.h, "Staging tree")
            );
        },
    );
}

/// A plugin that needs the master, as a mod archive's content.
fn mod_plugin() -> Vec<u8> {
    nvmod_testkit::PluginBuilder::new()
        .requires("FalloutNV.esm")
        .build()
}

/// The pages' own service calls, on the profile the wizard named: a mod install, a load order sort, the Doctor, and a
/// TTW install when the wizard skipped it. Each refusal fails the test with the refusal in the panic.
fn page_actions_on_the_named_profile(done: &Done, ttw_skipped: bool) {
    let svc = CliService::new(InProcessExec::new());
    let instance = done.instance.to_string_lossy().into_owned();
    let profile = Some(FIRST_NAME.to_owned());
    let archive = done
        .world
        .mod_archive("Example Mod.zip", &[("Example Mod.esp", &mod_plugin())]);
    svc.install_mod(&InstallRequest {
        archive: archive.to_string_lossy().into_owned(),
        instance: instance.clone(),
        profile: profile.clone(),
        name: None,
        dry_run: false,
        answers: None,
    })
    .unwrap_or_else(|e| panic!("the mod install on {FIRST_NAME:?} failed: {e:?}"));
    svc.sort(&SortRequest {
        instance: instance.clone(),
        profile: profile.clone(),
        masterlist: done.world.masterlist().to_string_lossy().into_owned(),
        apply: true,
    })
    .unwrap_or_else(|e| panic!("the load order sort on {FIRST_NAME:?} failed: {e:?}"));
    svc.doctor(&DoctorRequest {
        instance: instance.clone(),
        profile: profile.clone(),
        masterlist: Some(done.world.masterlist().to_string_lossy().into_owned()),
    })
    .unwrap_or_else(|e| panic!("the Doctor on {FIRST_NAME:?} failed: {e:?}"));
    if ttw_skipped {
        svc.ttw(&TtwRequest {
            instance: Some(instance.clone()),
            profile,
            fallout3: done
                .world
                .fallout3()
                .map(|p| p.to_string_lossy().into_owned()),
            newvegas: None,
            package: done
                .world
                .package()
                .map(|p| p.to_string_lossy().into_owned()),
            dry_run: false,
            resume: false,
        })
        .unwrap_or_else(|e| panic!("the TTW install on {FIRST_NAME:?} failed: {e:?}"));
    }
}

#[test]
fn page_actions_after_the_wizard_with_ttw_use_the_named_profile() {
    isolate::run(
        "page_actions_after_the_wizard_with_ttw_use_the_named_profile",
        |sandbox| {
            let done = first_run(sandbox, true);
            assert_profile_agrees(&done);
            page_actions_on_the_named_profile(&done, false);
            assert_profile_agrees(&done);
        },
    );
}

#[test]
fn page_actions_after_the_wizard_without_ttw_use_the_named_profile() {
    isolate::run(
        "page_actions_after_the_wizard_without_ttw_use_the_named_profile",
        |sandbox| {
            let done = first_run(sandbox, false);
            assert_profile_agrees(&done);
            page_actions_on_the_named_profile(&done, true);
            assert_profile_agrees(&done);
        },
    );
}

/// The words a page says when the Instance or its profile is missing. None of them may show after the wizard.
const REFUSALS: &[&str] = &[
    "No Instance yet",
    "no mod list yet",
    "has no profile",
    "no Instance",
    "no staging tree",
];

/// Opens each page the wizard's work touches and returns the refusal words on screen, if any.
fn refusals_on_the_pages(h: &mut Harness<'static, App>) -> Vec<String> {
    let mut shown = Vec::new();
    for page in [msg::PAGE_MODS, msg::PAGE_LOAD_ORDER, msg::PAGE_LOD] {
        h.get_all_by_label(page).next().unwrap().click();
        settle(h);
        for word in REFUSALS {
            if has(h, word) {
                shown.push(format!("{page}: {word}"));
            }
        }
    }
    shown
}

#[test]
fn the_pages_show_no_refusal_after_the_wizard_with_ttw() {
    isolate::run(
        "the_pages_show_no_refusal_after_the_wizard_with_ttw",
        |sandbox| {
            let mut done = first_run(sandbox, true);
            let shown = refusals_on_the_pages(&mut done.h);
            assert!(
                shown.is_empty(),
                "the pages refuse after the wizard: {shown:?}"
            );
        },
    );
}

#[test]
fn the_pages_show_no_refusal_after_the_wizard_without_ttw() {
    isolate::run(
        "the_pages_show_no_refusal_after_the_wizard_without_ttw",
        |sandbox| {
            let mut done = first_run(sandbox, false);
            let shown = refusals_on_the_pages(&mut done.h);

            assert!(
                shown.is_empty(),
                "the pages refuse after the wizard: {shown:?}"
            );
        },
    );
}
