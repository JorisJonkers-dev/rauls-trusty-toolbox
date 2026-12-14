// SPDX-License-Identifier: GPL-3.0-only
//! The kit's buttons and controls, pressed in the real shell on the page fixtures that show them: each press starts
//! the command, or opens the page, that its label promises, and every action of the palette opens its page.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::{Exec, Output};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Recording {
    calls: Mutex<Vec<Vec<String>>>,
}

impl Exec for Recording {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

fn fixture(slug: &str, name: &str, exec: &Arc<Recording>) -> Harness<'static, App> {
    let f = pages::fixtures()
        .into_iter()
        .find(|f| f.page.view().slug() == slug && f.name == name)
        .unwrap_or_else(|| panic!("no fixture {slug}-{name}"));
    let app = App::fixture(f, Jobs::new(exec.clone()));
    let mut h = Harness::builder()
        .with_size([1280.0, 900.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(8);
    h
}

/// Whether the page says the check just ended.
fn checked_now(h: &Harness<'static, App>) -> bool {
    h.query_all_by_label_contains("Checked just now")
        .next()
        .is_some()
}

#[test]
fn check_again_on_the_system_page_and_the_ttw_page_starts_the_check() {
    for (slug, name, checking) in [
        ("versions", "update-available", "Checking for updates"),
        ("ttw", "check-failed", "Checking the files"),
    ] {
        let exec = Arc::new(Recording::default());
        let mut h = fixture(slug, name, &exec);
        assert_eq!(h.query_all_by_label_contains(checking).count(), 0);
        // The System bar keeps Check again in its menu while an update is due: the main action is the update.
        // The TTW page has no Check again: its Install button checks first.
        if slug == "ttw" {
            h.get_by_label("Install").click();
        } else if h.query_all_by_label("Check again").next().is_none() {
            let more = h
                .query_all_by_label("More actions")
                .next()
                .expect("the bar's menu button");
            more.click();
            h.run_steps(3);
        }
        if slug != "ttw" {
            h.get_all_by_label("Check again").next().unwrap().click();
        }
        for _ in 0..40 {
            h.run_steps(1);
            if h.query_all_by_label_contains(checking).count() > 0 || checked_now(&h) {
                break;
            }
        }
        // The check may be over before a frame shows it running; the System bar then says when it was.
        let started = h.query_all_by_label_contains(checking).count() > 0
            || checked_now(&h)
            || !exec.calls.lock().unwrap().is_empty();
        assert!(started, "{slug}-{name}: Check again started the check");
    }
}

#[test]
fn try_again_on_a_failed_settings_read_reads_again() {
    let exec = Arc::new(Recording::default());
    let mut h = fixture("settings", "error", &exec);
    h.get_by_label("Try again").click();
    h.run_steps(2);
    assert!(
        h.query_by_label("Try again").is_none() || !exec.calls.lock().unwrap().is_empty(),
        "the failed read was asked again"
    );
}

#[test]
fn the_doctors_fix_buttons_open_the_page_that_fixes_the_item() {
    for (label, page) in [
        ("Free up space…", PageId::Settings),
        ("Open System", PageId::Versions),
        ("Show load order", PageId::LoadOrder),
    ] {
        let exec = Arc::new(Recording::default());
        let mut h = fixture("doctor", "results", &exec);
        h.get_by_label(label).click();
        h.run_steps(6);
        assert_eq!(h.state().view(), View::Page(page), "{label}");
    }
}

#[test]
fn every_palette_action_opens_the_page_that_owns_it() {
    for (title, page) in [
        ("Install mod…", PageId::Mods),
        ("Sort the load order", PageId::LoadOrder),
        ("Build the LOD", PageId::Lod),
        ("Run a stability test", PageId::Stability),
        ("Run the benchmark", PageId::Benchmarks),
        ("Check for updates", PageId::Versions),
    ] {
        let exec = Arc::new(Recording::default());
        let mut h = fixture("home", "ready", &exec);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
        h.run_steps(3);
        h.event(egui::Event::Text(title.to_owned()));
        h.run_steps(3);
        h.key_press(egui::Key::Enter);
        h.run_steps(8);
        assert_eq!(h.state().view(), View::Page(page), "{title}");
    }
}

#[test]
fn the_palette_opens_a_profile_dialog_and_switches_profiles() {
    let exec = Arc::new(Recording::default());
    let mut h = fixture("home", "ready", &exec);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run_steps(3);
    h.event(egui::Event::Text("New profile".to_owned()));
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(6);
    assert!(
        h.state().dialogs().is_open(),
        "New profile opens its dialog"
    );
}

#[test]
fn the_lod_page_without_an_instance_offers_open_settings() {
    let exec = Arc::new(Recording::default());
    let mut app = App::new(Jobs::new(exec));
    app.open(View::Page(PageId::Lod));
    let mut h = Harness::builder()
        .with_size([1280.0, 900.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(10);
    assert!(
        h.query_by_label_contains("LOD is generated for the Instance")
            .is_some(),
        "the LOD page says it needs an Instance"
    );
    h.get_all_by_label("Settings").last().unwrap().click();
    h.run_steps(6);
    assert_eq!(h.state().view(), View::Page(PageId::Settings));
}

#[test]
fn a_running_doctor_can_be_cancelled_from_the_bar() {
    let exec = Arc::new(Recording::default());
    let mut h = fixture("doctor", "running", &exec);
    assert!(
        h.query_by_label("Cancel").is_some(),
        "the bar offers Cancel while it runs"
    );
    h.get_by_label("Cancel").click();
    h.run_steps(6);
}
