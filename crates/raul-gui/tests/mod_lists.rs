// SPDX-License-Identifier: GPL-3.0-only
//! The Mod lists tab end to end (ADR-0023, #690): it reads the lists raul carries, opens the plan of the bundled list
//! against a synthetic Instance, narrows it with a filter, and installs the one archive the downloads folder holds,
//! all through the release `raul` commands run in process. The archive is a synthetic file named as the list names it.
#![cfg(unix)]

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use nvmod_testkit::{BaseBuilder, TempDir, ZipBuilder};
use raul_core::context::Context;
use raul_gui::jobs::Jobs;
use raul_gui::pages::mod_lists::{ML_ADD_TTW, ML_BACK, ML_INSTALL_ONE, ML_SEARCH};
use raul_gui::pages::mod_lists_import::{
    MLI_CHECK, MLI_EXPORT, MLI_EXPORT_PROFILE, MLI_IMPORT_LIST, MLI_KEEP, MLI_REMOVE,
    MLI_REMOVE_ACTION,
};
use raul_gui::shell::App;
use raul_ui_service::{Exec, InProcessExec};
use std::path::PathBuf;
use std::time::Duration;

/// The archive the bundled list names for one of its Mods.
const ARCHIVE: &str = "ROOGNVSE-77415-3-3-3b-1736213734.7z";

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new() -> Fixture {
        let f = Fixture {
            root: TempDir::new("gui-mod-lists"),
        };
        BaseBuilder::steam()
            .exe_version([1, 4, 0, 525])
            .write(&f.path("base"));
        let instance = f.s("storage/instance");
        f.raul(&["config", "set", "storage.root", &f.s("storage")]);
        f.raul(&["init", "--base", &f.s("base"), "--instance", &instance]);
        f.raul(&["profile", "create", "--instance", &instance]);
        f.raul(&["stage", "--instance", &instance, "--copy"]);
        f
    }

    fn context(&self) -> Context {
        Context::new()
            .with_config_folder(self.path("config"))
            .without_run_log()
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn s(&self, p: &str) -> String {
        self.path(p).to_string_lossy().into_owned()
    }

    fn raul(&self, args: &[&str]) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let out = InProcessExec::with_context(self.context())
            .run(&args)
            .unwrap();
        assert_eq!(out.code, Some(0), "{args:?}: {}", out.stderr);
    }

    /// The app on the Mod lists tab of the Mods page.
    fn app(&self) -> Harness<'static, App> {
        let app = App::new(Jobs::in_context(self.context()));
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h.get_all_by_label("Mods").next().unwrap().click();
        settle(&mut h);
        h.get_by_label("Mod lists").click();
        settle(&mut h);
        h
    }
}

/// Runs frames until the jobs the page starts have ended and it has taken their answers.
fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..6 {
        h.run_steps(8);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(240)));
    }
    h.run_steps(8);
    // The first-run wizard fills the window without the sidebar: leave it as a player can.
    if h.query_by_label_contains("Setup · step").is_some() {
        h.key_press(eframe::egui::Key::Num1);
        h.run_steps(8);
    }
}

#[test]
fn the_tab_lists_the_bundled_list_and_opens_its_plan_with_every_mod_still_to_download() {
    let f = Fixture::new();
    let mut h = f.app();
    assert!(
        h.query_by_label("Beautiful").is_some(),
        "the bundled list is on the choose view"
    );
    h.get_by_label("Beautiful").click();
    settle(&mut h);
    // Nothing of it is in the profile and no archive is in the downloads folder.
    assert!(
        h.query_by_label(ML_ADD_TTW).is_some(),
        "the list says it needs Tale of Two Wastelands and offers to add it"
    );
    assert!(h.query_by_label(ML_SEARCH).is_some() || h.query_by_label_contains("Search").is_some());
    // The chips of the filter show how many are in each state.
    assert!(
        h.query_all_by_label_contains("To download ")
            .next()
            .is_some(),
        "the filter chip with its count"
    );
    assert!(h.query_by_label_contains("Present 0").is_some());
    assert!(h.query_by_label_contains("Ready 0").is_some());
}

#[test]
fn a_downloaded_archive_is_ready_and_the_install_puts_it_in() {
    let f = Fixture::new();
    // The list needs Tale of Two Wastelands: with it in the profile Install is on.
    f.raul(&[
        "mods",
        "create",
        "Tale of Two Wastelands",
        "--instance",
        &f.s("storage/instance"),
    ]);
    let downloads = f.path("storage/instance/downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    ZipBuilder::new()
        .file("Data/Synthetic.esp", b"TES4")
        .write(&downloads.join(ARCHIVE));
    let mut h = f.app();
    h.get_by_label("Beautiful").click();
    settle(&mut h);
    assert!(
        h.query_by_label_contains("Ready 1").is_some(),
        "the archive in the downloads folder is ready"
    );
    h.get_by_label(ML_INSTALL_ONE).click();
    h.run_steps(4);
    assert!(h.state().dialogs().is_open(), "Install asks first");
    h.get_all_by_label("Install").last().unwrap().click();
    settle(&mut h);
    assert!(
        h.query_by_label_contains("1 mod installed").is_some(),
        "the run card says what went in"
    );
    assert!(
        h.query_by_label_contains("Ready 0").is_some(),
        "nothing is left to install"
    );
}

const OWN_LIST: &str = r#"
schema = "raul-modlist/1"
id = "my-own"
name = "My own list"
description = "Made up for the test."
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "only-one"
name = "Only One"
source = { type = "manual", note = "Ask the author." }
"#;

fn type_into(h: &mut Harness<'static, App>, at: usize, text: &str) {
    let fields: Vec<_> = h
        .query_all_by_role(eframe::egui::accesskit::Role::TextInput)
        .collect();
    fields[at].click();
    fields[at].type_text(text);
    h.run_steps(2);
}

#[test]
fn a_toml_file_is_checked_kept_in_my_lists_and_taken_out_again() {
    let f = Fixture::new();
    let file = f.path("my-own.toml");
    std::fs::write(&file, OWN_LIST).unwrap();
    let mut h = f.app();
    h.get_by_label(MLI_IMPORT_LIST).click();
    h.run_steps(3);
    type_into(&mut h, 0, &file.to_string_lossy());
    h.get_by_label(MLI_CHECK).click();
    settle(&mut h);
    assert!(
        h.query_by_label("My own list").is_some(),
        "the preview names the list"
    );
    h.get_by_label(MLI_KEEP).click();
    settle(&mut h);
    assert!(
        f.path("storage/instance/lists/my-own.toml").is_file(),
        "the file is kept in the Instance"
    );
    assert!(
        h.query_by_label("My own list").is_some(),
        "it is a row of My lists"
    );
    h.get_by_label("My own list").click();
    settle(&mut h);
    assert!(h.query_by_label(ML_BACK).is_some(), "its plan opens");
    h.get_by_label(MLI_REMOVE).click();
    h.run_steps(3);
    h.get_all_by_label(MLI_REMOVE_ACTION)
        .last()
        .unwrap()
        .click();
    settle(&mut h);
    assert!(!f.path("storage/instance/lists/my-own.toml").exists());
    assert!(file.is_file(), "the file that was imported is not touched");
}

#[test]
fn a_file_that_is_not_a_list_is_refused_with_its_reason_and_nothing_is_kept() {
    let f = Fixture::new();
    let file = f.path("shopping.toml");
    std::fs::write(&file, "Shopping list\n- bread\n").unwrap();
    let mut h = f.app();
    h.get_by_label(MLI_IMPORT_LIST).click();
    h.run_steps(3);
    type_into(&mut h, 0, &file.to_string_lossy());
    h.get_by_label(MLI_CHECK).click();
    settle(&mut h);
    assert!(h.query_by_label("This is not a Mod list file").is_some());
    assert!(!f.path("storage/instance/lists").exists());
}

#[test]
fn the_profile_is_exported_to_a_folder_as_a_mod_list_file() {
    let f = Fixture::new();
    let out = f.path("exports");
    std::fs::create_dir_all(&out).unwrap();
    let mut h = f.app();
    h.get_by_label(MLI_EXPORT_PROFILE).click();
    h.run_steps(3);
    // The name is the profile's with "list"; the folder is typed (no dialog opens in a test).
    type_into(&mut h, 1, &out.to_string_lossy());
    h.get_by_label(MLI_EXPORT).click();
    settle(&mut h);
    let written = std::fs::read_dir(&out)
        .unwrap()
        .flatten()
        .next()
        .expect("a file was written");
    let text = std::fs::read_to_string(written.path()).unwrap();
    assert!(text.contains("raul-modlist/1"), "{text}");
}
