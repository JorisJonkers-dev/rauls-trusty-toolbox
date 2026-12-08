// SPDX-License-Identifier: GPL-3.0-only
//! The toast layer and the name and confirm dialogs, driven headless with `egui_kittest`.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_gui::widgets::{FIELD_HEIGHT, FieldGeometry};
use raul_ui_model::toast::UndoTarget;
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

fn harness(app: App) -> Harness<'static, App> {
    Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        })
}

fn app() -> App {
    App::new(Jobs::new(Arc::new(Quiet)).scripted(&[
        "config-list",
        "config-get",
        "update-check",
        "update-status",
    ]))
}

/// An app with a second profile, "Hardcore", after the active "Default".
fn two_profiles() -> App {
    let mut app = app();
    app.profiles_mut()
        .create("Hardcore", "hardcore".to_owned())
        .expect("a new name");
    app.profiles_mut().switch("default");
    app
}

fn open_profile_menu(h: &mut Harness<'_, App>) {
    h.get_all_by_label_contains("Profile ")
        .next()
        .expect("the profile chip")
        .click();
    h.run_steps(4);
}

/// Runs frames until the menu item `label` can be pressed, up to ten seconds: the profile menu holds its actions
/// while the first reads of the window are still running, and a slow runner takes longer for them.
fn until_enabled(h: &mut Harness<'static, App>, label: &str) {
    let start = std::time::Instant::now();
    while h
        .query_by_label(label)
        .is_none_or(|n| n.accesskit_node().is_disabled())
    {
        assert!(
            start.elapsed() < std::time::Duration::from_secs(10),
            "waited for {label} to be enabled"
        );
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn type_name(h: &mut Harness<'_, App>, text: &str) {
    h.get_by_role(egui::accesskit::Role::TextInput)
        .type_text(text);
    h.run_steps(3);
}

#[test]
fn a_toast_appears_and_expires_on_its_own() {
    let mut h = harness(app());
    h.run_steps(4);
    h.state_mut().shell_mut().toast("Saved the thing");
    h.run_steps(2);
    assert!(h.query_by_label("Saved the thing").is_some());
    // The harness advances a quarter of a second per frame: well past the 3.5 seconds of a plain toast.
    h.run_steps(24);
    assert!(h.query_by_label("Saved the thing").is_none());
}

#[test]
fn a_toast_can_be_dismissed() {
    let mut h = harness(app());
    h.run_steps(4);
    h.state_mut().shell_mut().toast("Saved the thing");
    h.run_steps(2);
    h.get_by_label("\u{d7}").click();
    h.run_steps(2);
    assert!(h.query_by_label("Saved the thing").is_none());
}

#[test]
fn undo_on_a_toast_calls_back_with_its_change() {
    let mut h = harness(app());
    h.run_steps(4);
    let target = UndoTarget {
        change_id: "move".into(),
        label: "Moved a mod".into(),
    };
    {
        let shell = h.state_mut().shell_mut();
        let now = shell.now;
        shell.toasts.push("Moved a mod", Some(target.clone()), now);
    }
    h.run_steps(2);
    h.get_by_label("Undo").click();
    h.run_steps(2);
    assert_eq!(h.state_mut().take_undone(), vec![target]);
    assert!(h.query_by_label("Moved a mod").is_none(), "the toast goes");
}

#[test]
fn toasts_wait_while_a_dialog_is_open() {
    let mut h = harness(two_profiles());
    h.run_steps(4);
    open_profile_menu(&mut h);
    h.get_by_label("New profile\u{2026}").click();
    h.run_steps(3);
    h.state_mut().shell_mut().toast("Waiting");
    h.run_steps(30);
    assert!(
        h.query_by_label("Waiting").is_none(),
        "hidden under the dialog"
    );
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(
        h.query_by_label("Waiting").is_some(),
        "back, with its time kept"
    );
}

#[test]
fn the_new_profile_name_sits_centred_in_a_field_of_the_demo_height() {
    let mut h = harness(two_profiles());
    h.run_steps(4);
    open_profile_menu(&mut h);
    h.get_by_label("New profile\u{2026}").click();
    h.run_steps(3);
    let geometry = h
        .ctx
        .data(|d| d.get_temp::<FieldGeometry>(raul_gui::dialog::name_field_id()))
        .expect("the name field is drawn");
    assert!(
        (geometry.field.height() - FIELD_HEIGHT).abs() < 0.5,
        "the field is {FIELD_HEIGHT} points tall like the demo's input, found {}",
        geometry.field.height()
    );
    assert!(
        (geometry.text.center().y - geometry.field.center().y).abs() <= 0.5,
        "the hint sits on the field's middle line: text {:?}, field {:?}",
        geometry.text,
        geometry.field
    );
    let left = geometry.text.left() - geometry.field.left();
    assert!(
        (left - raul_gui::widgets::FIELD_PADDING_X).abs() <= 1.0,
        "the text starts {} points in, like the demo's input padding; found {left}",
        raul_gui::widgets::FIELD_PADDING_X
    );
}

#[test]
fn the_name_dialog_refuses_a_name_in_use_and_then_creates_the_profile() {
    let mut h = harness(two_profiles());
    h.run_steps(4);
    open_profile_menu(&mut h);
    h.get_by_label("New profile\u{2026}").click();
    h.run_steps(3);
    type_name(&mut h, "hardcore");
    assert!(
        h.query_by_label("A profile with that name exists.")
            .is_some()
    );
    assert!(
        h.get_by_label("Create").accesskit_node().is_disabled(),
        "the action waits for an acceptable name"
    );
    h.get_by_role(egui::accesskit::Role::TextInput)
        .type_text("2");
    h.run_steps(3);
    assert!(
        h.query_by_label("A profile with that name exists.")
            .is_none()
    );
    h.get_by_label("Create").click();
    h.run_steps(3);
    assert_eq!(h.state().profiles().active().name, "hardcore2");
    assert_eq!(h.state().profiles().list().len(), 3);
    assert!(
        h.query_by_label("Created hardcore2").is_none(),
        "no toast for a new profile"
    );
}

#[test]
fn enter_in_the_name_field_takes_the_action_and_escape_closes() {
    let mut h = harness(app());
    h.run_steps(4);
    open_profile_menu(&mut h);
    h.get_by_label("New profile\u{2026}").click();
    h.run_steps(3);
    h.key_press(egui::Key::Escape);
    h.run_steps(3);
    assert!(h.state().dialogs().current().is_none());
    assert_eq!(h.state().profiles().list().len(), 1);
    open_profile_menu(&mut h);
    h.get_by_label("New profile\u{2026}").click();
    h.run_steps(3);
    type_name(&mut h, "Quick");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().profiles().active().name, "Quick");
}

#[test]
fn duplicate_and_rename_name_the_active_profile() {
    let mut h = harness(two_profiles());
    h.run_steps(4);
    open_profile_menu(&mut h);
    until_enabled(&mut h, "Duplicate \u{201c}Default\u{201d}\u{2026}");
    h.get_by_label("Duplicate \u{201c}Default\u{201d}\u{2026}")
        .click();
    h.run_steps(3);
    assert!(
        h.query_by_label("Duplicate \u{201c}Default\u{201d}")
            .is_some()
    );
    h.get_by_label("Duplicate").click();
    h.run_steps(3);
    assert_eq!(h.state().profiles().active().name, "Default copy");
    assert!(
        h.query_by_label("Duplicated as Default copy").is_none(),
        "no toast for a duplicate"
    );
    open_profile_menu(&mut h);
    until_enabled(&mut h, "Rename \u{201c}Default copy\u{201d}\u{2026}");
    h.get_by_label("Rename \u{201c}Default copy\u{201d}\u{2026}")
        .click();
    h.run_steps(3);
    type_name(&mut h, "!");
    h.get_by_label("Rename").click();
    h.run_steps(3);
    assert_eq!(h.state().profiles().active().name, "Default copy!");
}

#[test]
fn the_delete_confirm_switches_to_the_neighbour() {
    let mut h = harness(two_profiles());
    h.run_steps(4);
    open_profile_menu(&mut h);
    until_enabled(&mut h, "Delete \u{201c}Default\u{201d}\u{2026}");
    h.get_by_label("Delete \u{201c}Default\u{201d}\u{2026}")
        .click();
    h.run_steps(3);
    assert!(
        h.query_by_label("Delete \u{201c}Default\u{201d}?")
            .is_some()
    );
    h.get_by_label("Delete profile").click();
    h.run_steps(3);
    assert_eq!(h.state().profiles().active().name, "Hardcore");
    assert_eq!(h.state().profiles().list().len(), 1);
    assert!(
        h.query_by_label("Deleted Default. Now on Hardcore")
            .is_some()
    );
}
