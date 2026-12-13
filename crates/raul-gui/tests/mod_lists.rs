// SPDX-License-Identifier: GPL-3.0-only
//! The Collections page end to end (ADR-0023, #690): it reads the lists raul carries, opens the plan of the bundled list
//! against a synthetic Instance, narrows it with a filter, and installs the one archive the downloads folder holds,
//! all through the release `raul` commands run in process. The archive is a synthetic file named as the list names it.
#![cfg(unix)]

use raul_testkit as _;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use nvmod_testkit::{BaseBuilder, TempDir, ZipBuilder};
use raul_core::context::Context;
use raul_gui::jobs::Jobs;
use raul_gui::pages::mod_lists::{ML_ADD_TTW, ML_INSTALL_ONE, ML_SEARCH};
use raul_gui::shell::App;
use raul_ui_service::{Exec, InProcessExec};
use std::path::PathBuf;
use std::sync::Arc;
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
        std::fs::write(f.path("masterlist.yaml"), "plugins: []\n").unwrap();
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

    /// The app on the Collections page. The read of the load order after an install asks for the pinned masterlist:
    /// it stays a command line, which is handed the fixture's masterlist file there, so nothing is fetched.
    fn app(&self) -> Harness<'static, App> {
        let exec = InProcessExec::with_context(self.context()).with_argument_replaced(
            "--fetch-masterlist",
            &["--masterlist", &self.s("masterlist.yaml")],
        );
        let jobs = Jobs::new(Arc::new(exec))
            .with_context(self.context())
            .scripted(&["sort-preview"]);
        let app = App::new(jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        // The window reads its configuration first; under load the sidebar can come a few frames late.
        for _ in 0..200 {
            if h.query_all_by_label("Collections").next().is_some() {
                break;
            }
            h.run_steps(2);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        settle(&mut h);
        h.get_all_by_label("Collections").next().unwrap().click();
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
    if h.query_by_label("Leave setup").is_some() {
        h.key_press(eframe::egui::Key::Num1);
        h.run_steps(8);
    }
}

#[test]
fn the_tab_offers_all_four_bundled_collections_by_name() {
    let f = Fixture::new();
    let mut h = f.app();
    settle(&mut h);
    for name in ["Beautiful", "Essentials", "Beautiful Lite", "Vanilla+"] {
        assert!(
            h.query_by_label(name).is_some(),
            "{name} is on the choose view"
        );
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
        h.query_all_by_label_contains(" To download")
            .next()
            .is_some(),
        "the overview's count of the mods to download"
    );
    assert!(h.query_by_label_contains("0 Installed").is_some());
    assert!(h.query_by_label_contains("0 Not installed").is_some());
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
        h.query_by_label_contains("1 Not installed").is_some(),
        "the archive in the downloads folder is ready"
    );
    // The install is on the Not installed tab.
    h.get_by_role_and_label(eframe::egui::accesskit::Role::Tab, "Not installed")
        .click();
    h.run_steps(4);
    h.get_by_label(ML_INSTALL_ONE).click();
    h.run_steps(4);
    assert!(h.state().dialogs().is_open(), "Install asks first");
    h.get_all_by_label("Install").last().unwrap().click();
    settle(&mut h);
    assert!(
        h.query_by_label_contains("1 mod installed").is_some(),
        "the run card says what went in"
    );
    h.get_by_role_and_label(eframe::egui::accesskit::Role::Tab, "Overview")
        .click();
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("0 Not installed").is_some(),
        "nothing is left to install"
    );
}
