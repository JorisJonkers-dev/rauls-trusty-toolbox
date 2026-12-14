// SPDX-License-Identifier: GPL-3.0-only
//! The toast layer and the name and confirm dialogs, driven headless with `egui_kittest`.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_gui::ui::field::HEIGHT as FIELD_HEIGHT;
use raul_gui::ui::toast::{DISMISS, MIN_H};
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
    h.get_by_label(DISMISS).click();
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
    // The name is typed in the shared field of the components (`UiField`, `FIELD_HEIGHT` tall): its text edit is the
    // field less the room the floating label takes above it and the padding below it.
    let input = h
        .get_by_role_and_label(egui::accesskit::Role::TextInput, "Name")
        .rect();
    let room = FIELD_HEIGHT
        - (raul_gui::ui::field::INPUT_PAD.0 - 1.0)
        - (raul_gui::ui::field::INPUT_PAD.1 - 1.0);
    assert!(
        (input.height() - room).abs() < 4.0,
        "the text edit fits the demo's {FIELD_HEIGHT} point field: {} against {room}",
        input.height()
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
    assert!(h.query_by_role(egui::accesskit::Role::Alert).is_some());
    assert!(
        h.get_by_label("Create").accesskit_node().is_disabled(),
        "the action waits for an acceptable name"
    );
    h.get_by_role(egui::accesskit::Role::TextInput)
        .type_text("2");
    h.run_steps(3);
    assert!(h.query_by_role(egui::accesskit::Role::Alert).is_none());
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
        h.query_by_role_and_label(
            egui::accesskit::Role::Dialog,
            "Duplicate \u{201c}Default\u{201d}"
        )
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
        h.query_by_role_and_label(
            egui::accesskit::Role::Dialog,
            "Delete \u{201c}Default\u{201d}?"
        )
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

/// A harness at `width` by 800.
fn harness_wide(width: f32) -> Harness<'static, App> {
    Harness::builder()
        .with_size([width, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app()
        })
}

const LONG_TOAST: &str =
    "Installed 212 mods from the collection and moved the 14 that needed a newer engine to the end";

#[test]
fn a_long_snackbar_in_a_wide_window_is_one_row_and_wider_than_the_old_fixed_width() {
    let mut h = harness_wide(1600.0);
    h.run_steps(4);
    h.state_mut().shell_mut().toast(LONG_TOAST);
    // The stack takes the width its toast asks for a frame later.
    h.run_steps(6);
    let rect = h.get_by_label_contains("Installed 212 mods").rect();
    assert!(
        rect.width() > 440.0,
        "the toast is wider than the old 440: {}",
        rect.width()
    );
    assert!(
        rect.height() <= MIN_H + 0.5,
        "one row, not wrapped: {}",
        rect.height()
    );
    // It stays centred.
    assert!((rect.center().x - 800.0).abs() < 80.0, "centred: {rect:?}");
}

#[test]
fn a_snackbar_wraps_only_past_the_maximum_width_or_in_a_narrow_window() {
    let mut h = harness_wide(1600.0);
    h.run_steps(4);
    h.state_mut().shell_mut().toast(LONG_TOAST.repeat(3));
    h.run_steps(6);
    let rect = h.get_by_label_contains("Installed 212 mods").rect();
    assert!(rect.width() <= 720.0, "capped: {}", rect.width());
    assert!(rect.height() > MIN_H, "wrapped: {}", rect.height());

    let mut narrow = harness_wide(500.0);
    narrow.run_steps(4);
    narrow.state_mut().shell_mut().toast(LONG_TOAST);
    narrow.run_steps(6);
    let rect = narrow.get_by_label_contains("Installed 212 mods").rect();
    assert!(rect.width() <= 468.0, "inside the window: {}", rect.width());
}

#[test]
fn stacked_snackbars_share_one_width() {
    let mut h = harness_wide(1600.0);
    h.run_steps(4);
    h.state_mut().shell_mut().toast(LONG_TOAST);
    h.state_mut().shell_mut().toast("Saved");
    h.run_steps(12);
    let long = h.get_by_label_contains("Installed 212 mods").rect();
    let dismiss: Vec<_> = h.get_all_by_label(DISMISS).map(|n| n.rect()).collect();
    assert_eq!(dismiss.len(), 2);
    assert!(
        (dismiss[0].right() - dismiss[1].right()).abs() < 1.0,
        "their close buttons line up: {dismiss:?}"
    );
    assert!(long.width() > 440.0);
}

/// The height of the toasts area: the box that holds the close X of the first toast and what is under it.
fn first_close_bottom(h: &Harness<'_, App>) -> f32 {
    h.query_all_by_label(DISMISS)
        .map(|n| n.rect().bottom())
        .fold(0.0, f32::max)
}

#[test]
fn the_close_x_is_a_32_point_target_and_closing_leaves_no_strip() {
    let mut h = harness_wide(1600.0);
    h.run_steps(4);
    h.state_mut().shell_mut().toast("Saved the thing");
    h.run_steps(3);
    let close = h.get_by_label(DISMISS).rect();
    assert!(close.width() >= 32.0 && close.height() >= 32.0, "{close:?}");
    // The toast is as tall as its row, not the window.
    assert!(close.top() > 600.0, "near the bottom: {close:?}");
    h.get_by_label(DISMISS).click();
    h.run_steps(3);
    assert!(h.query_by_label(DISMISS).is_none());
    assert!(h.query_by_label("Saved the thing").is_none());
    assert_eq!(first_close_bottom(&h), 0.0);
}

#[test]
fn closing_one_of_two_toasts_leaves_the_other_no_taller_than_its_row() {
    let mut h = harness_wide(1600.0);
    h.run_steps(4);
    h.state_mut().shell_mut().toast("First");
    h.state_mut().shell_mut().toast("Second");
    h.run_steps(3);
    let before = h
        .get_by_role_and_label(egui::accesskit::Role::Status, "Second")
        .rect();
    h.get_all_by_label(DISMISS).next().expect("a close").click();
    h.run_steps(3);
    let left = h.get_all_by_label(DISMISS).count();
    assert_eq!(left, 1);
    let after = h
        .query_by_role_and_label(egui::accesskit::Role::Status, "First")
        .or_else(|| h.query_by_role_and_label(egui::accesskit::Role::Status, "Second"))
        .expect("one toast is left")
        .rect();
    assert!(after.height() <= MIN_H + 0.5, "{after:?} (was {before:?})");
    let close = h.get_by_label(DISMISS).rect();
    assert!(close.bottom() < 800.0 && close.top() > 600.0, "{close:?}");
}

#[test]
fn a_running_job_an_error_and_a_plain_toast_share_their_edges_and_text_start() {
    let mut h = harness_wide(1600.0);
    h.run_steps(4);
    h.state_mut().shell_mut().toast("Could not save the thing");
    h.state_mut().shell_mut().toast("Saved the other thing");
    h.run_steps(3);
    let bad = h.get_by_label("Could not save the thing").rect();
    let good = h.get_by_label("Saved the other thing").rect();
    assert!(
        (bad.left() - good.left()).abs() < 0.5 && (bad.right() - good.right()).abs() < 0.5,
        "the toasts, and so their words, start at one x: {bad:?} {good:?}"
    );
    let closes: Vec<_> = h.get_all_by_label(DISMISS).map(|n| n.rect()).collect();
    assert_eq!(closes.len(), 2);
    assert!(
        (closes[0].right() - closes[1].right()).abs() < 0.5,
        "the controls end at one inset: {closes:?}"
    );
    assert!(
        (closes[0].width() - raul_gui::ui::tokens::BTN_H).abs() < 0.5,
        "{closes:?}"
    );
}
