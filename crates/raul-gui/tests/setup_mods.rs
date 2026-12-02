// SPDX-License-Identifier: GPL-3.0-only
//! The Mods step of the setup wizard: its key row (the Nexus key) and its counts, and what the key row does when a
//! key is typed, saved and asked for.

use raul_testkit as _;

mod common;

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_service::{Exec, Output};
use std::sync::Arc;

struct Quiet;

impl Exec for Quiet {
    fn run(&self, _: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

fn harness(name: &str) -> Harness<'static, App> {
    let fixture = pages::fixtures()
        .into_iter()
        .find(|f| f.page.view().slug() == "setup" && f.name == name)
        .expect("the fixture exists");
    let app = App::fixture(
        fixture,
        Jobs::new(Arc::new(Quiet))
            .scripted(&["config-list", "config-get"])
            .with_nexus(common::no_nexus()),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(12);
    settle(&mut h);
    h
}

/// Runs frames until the jobs the step starts have ended and the page has taken their answers: the Nexus key is read,
/// saved and checked off the UI thread, so a fixed count of frames races the job and would catch the row mid-flight
/// (the status still being read, or the key still being saved).
fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..4 {
        h.run_steps(4);
        assert!(
            h.state_mut()
                .wait_for_jobs(std::time::Duration::from_secs(30))
        );
    }
    h.run_steps(4);
}

/// Types `key` into the masked Nexus key field, the way a person would: the field is clicked first.
fn type_key(h: &mut Harness<'static, App>, key: &str) {
    let field = h
        .get_all_by_role(Role::PasswordInput)
        .next()
        .expect("the key field");
    field.click();
    h.run_steps(2);
    h.get_all_by_role(Role::PasswordInput)
        .next()
        .expect("the key field")
        .type_text(key);
}

#[test]
fn the_mods_states_show_the_nexus_key_row_and_the_four_counts() {
    for name in ["mods", "mods-installing"] {
        let h = harness(name);
        assert!(
            h.get_all_by_label("Nexus key").next().is_some(),
            "{name}: the key row is drawn"
        );
        for tile in [
            "Present",
            "Ready to install",
            "To download",
            "Needs a choice",
        ] {
            assert!(
                h.get_all_by_label(tile).next().is_some(),
                "{name}: the {tile} count is drawn"
            );
        }
    }
}

#[test]
fn save_is_off_until_a_key_is_typed_and_takes_the_key_when_pressed() {
    let mut h = harness("mods");
    assert!(
        h.get_by_label("Save").accesskit_node().is_disabled(),
        "Save waits for a key"
    );
    type_key(&mut h, "synthetic-key-0123");
    h.run_steps(4);
    assert!(
        !h.get_by_label("Save").accesskit_node().is_disabled(),
        "Save is on once a key is typed"
    );
    h.get_by_label("Save").click();
    // The key is taken out of the field at the press, and the row shows the save off the UI thread: wait for it, or
    // the row is still saying it saves and has no Save to look at.
    settle(&mut h);
    assert!(
        h.get_by_label("Save").accesskit_node().is_disabled(),
        "Save takes the key out of the field, so nothing is left to save"
    );
}

#[test]
fn a_key_with_a_space_is_refused_and_the_reason_is_shown() {
    let mut h = harness("mods");
    type_key(&mut h, "not a key");
    h.run_steps(4);
    h.get_by_label("Save").click();
    h.run_steps(4);
    assert!(
        h.query_all(By::new()).any(|n| {
            let a = n.accesskit_node();
            a.label()
                .into_iter()
                .chain(a.value())
                .any(|text| text.contains("a space, quote, backslash"))
        }),
        "the refusal names the character"
    );
}

#[test]
fn get_your_key_opens_the_nexus_key_page_in_a_new_tab() {
    let mut h = harness("mods");
    h.get_by_label("Get your key").click();
    h.step();
    let opened = h
        .output()
        .platform_output
        .commands
        .iter()
        .any(|c| matches!(c, eframe::egui::OutputCommand::OpenUrl(u) if u.url.contains("nexusmods.com") && u.new_tab));
    assert!(opened, "the key page opens in a new tab");
}

#[test]
fn a_page_without_its_own_top_line_shows_its_state_line() {
    for page in pages::registry() {
        if page.view().slug() == "setup" {
            continue;
        }
        assert_eq!(
            page.top_line(),
            page.state_line(),
            "{}: the default top line is the state line",
            page.view().slug()
        );
    }
}
