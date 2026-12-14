// SPDX-License-Identifier: GPL-3.0-only
//! The command palette (F-OVERLAY-08) and the Shortcuts overlay, driven headless with `egui_kittest`.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_testkit::{covers, ids};
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::{Exec, Output};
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

fn harness() -> Harness<'static, App> {
    let app = App::new(Jobs::new(Arc::new(Quiet)).scripted(&[
        "config-list",
        "config-get",
        "update-check",
        "update-status",
    ]));
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    h
}

fn ctrl_k(h: &mut Harness<'_, App>) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run_steps(3);
}

#[test]
fn ctrl_k_opens_the_palette_and_escape_closes_it() {
    covers(&[ids::gui::shell::OVERLAYS_BY_KEYBOARD]);
    let mut h = harness();
    assert!(h.query_by_label_contains("Install mod…").is_none());
    ctrl_k(&mut h);
    assert!(h.query_by_label_contains("Install mod…").is_some());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.query_by_label_contains("Install mod…").is_none());
}

#[test]
fn clicking_the_top_bar_search_opens_the_palette() {
    let mut h = harness();
    h.get_by_label(raul_gui::ui::top_bar::SEARCH).click();
    h.run_steps(3);
    assert!(h.query_by_label_contains("Install mod…").is_some());
}

#[test]
fn about_is_reachable_from_the_palette_now_that_the_status_bar_has_no_button_for_it() {
    let mut h = harness();
    assert!(
        h.query_by_label("About").is_none(),
        "the status bar carries no About button"
    );
    ctrl_k(&mut h);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text("About");
    h.run_steps(3);
    assert!(
        h.query_by_label_contains("About").is_some(),
        "the palette lists About"
    );
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert!(
        h.state().dialogs().is_open(),
        "running the row opens the About dialog"
    );
}

#[test]
fn typing_filters_and_enter_opens_the_page() {
    let mut h = harness();
    ctrl_k(&mut h);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text("settings");
    h.run_steps(3);
    assert!(h.query_by_label_contains("Install mod…").is_none());
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Settings));
    assert!(h.query_by_label("Pages, actions, profiles, mods").is_none());
}

#[test]
fn the_palette_opens_the_doctor_page() {
    let mut h = harness();
    ctrl_k(&mut h);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text("doctor");
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Doctor));
}

#[test]
fn the_arrow_keys_move_the_pick() {
    let mut h = harness();
    ctrl_k(&mut h);
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Mods));
}

#[test]
fn a_query_that_matches_nothing_says_so() {
    let mut h = harness();
    ctrl_k(&mut h);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text("zzzzqq");
    h.run_steps(3);
    assert!(h.query_by_label("Nothing found.").is_some());
}

#[test]
fn a_profile_row_switches_the_profile() {
    let mut h = harness();
    h.state_mut()
        .profiles_mut()
        .create("Hardcore", "hardcore".to_owned())
        .expect("a new name");
    h.state_mut().profiles_mut().switch("default");
    h.run_steps(2);
    ctrl_k(&mut h);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text("switch to hard");
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().profiles().active().id, "hardcore");
}

#[test]
fn the_question_mark_opens_the_shortcuts_and_close_or_escape_ends_them() {
    covers(&[ids::gui::shell::OVERLAYS_BY_KEYBOARD]);
    let mut h = harness();
    h.key_press(egui::Key::Questionmark);
    h.run_steps(3);
    assert!(h.query_by_label("Search or go to a page").is_some());
    h.get_by_label("Close").click();
    h.run_steps(3);
    assert!(h.query_by_label("Search or go to a page").is_none());
    h.key_press(egui::Key::Questionmark);
    h.run_steps(3);
    assert!(h.query_by_label("Search or go to a page").is_some());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.query_by_label("Search or go to a page").is_none());
}

#[test]
fn the_status_line_button_opens_the_shortcuts() {
    let mut h = harness();
    h.get_by_label("Shortcuts").click();
    h.run_steps(3);
    assert!(h.query_by_label("Search or go to a page").is_some());
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.query_by_label("Search or go to a page").is_none());
}
