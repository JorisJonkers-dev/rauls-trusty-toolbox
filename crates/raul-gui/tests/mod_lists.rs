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
use raul_gui::pages::mod_lists::{ML_ADD_TTW, ML_INSTALL_ONE, ML_SEARCH};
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

    /// The app on the Mod lists tab of the Installed page.
    fn app(&self) -> Harness<'static, App> {
        let app = App::new(Jobs::in_context(self.context()));
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        // The window reads its configuration first; under load the sidebar can come a few frames late.
        for _ in 0..200 {
            if h.query_all_by_label("Installed").next().is_some() {
                break;
            }
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        settle(&mut h);
        h.get_all_by_label("Installed").next().unwrap().click();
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
