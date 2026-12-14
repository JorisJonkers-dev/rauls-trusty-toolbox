// SPDX-License-Identifier: GPL-3.0-only
//! The gallery's "Shell and pages" section (`examples/ui_gallery/shell.rs`) draws the window's frame around every
//! page fixture, and its first entries are the shell's own states. It is checked through what the drawn shell
//! reports, not by its pixels.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_testkit as _;

#[path = "../examples/ui_gallery/shell.rs"]
mod shell;

/// Draws `entry` as the gallery does, in a gallery window larger than the entry's window.
fn drawn(entry: &shell::Entry) -> Harness<'static, raul_gui::shell::App> {
    let size = entry.size;
    let mut h = Harness::builder()
        .with_size([size[0] + 100.0, size[1] + 100.0])
        .build_ui_state(
            move |ui, app: &mut raul_gui::shell::App| shell::draw(ui, app, size),
            shell::app(entry),
        );
    h.run_steps(4);
    h
}

#[test]
fn the_section_opens_with_the_wizard_the_main_state_a_job_and_the_smallest_window() {
    let entries = shell::entries();
    let first: Vec<_> = entries
        .iter()
        .take(4)
        .map(|e| (e.label.as_str(), e.view.as_str(), e.state, e.size))
        .collect();
    assert_eq!(
        first,
        vec![
            ("The wizard", "setup", "welcome", shell::WINDOW),
            ("The main state", "home", "ready", shell::WINDOW),
            ("A job running", "lod", "generating", shell::WINDOW),
            ("The smallest window", "home", "ready", shell::SMALLEST),
        ]
    );
    assert_eq!(
        entries.len(),
        4 + raul_gui::pages::fixtures().len(),
        "every page fixture has its entry"
    );
}

#[test]
fn every_entry_draws_the_shell_around_its_page_inside_its_window() {
    for entry in shell::entries() {
        let h = drawn(&entry);
        let main = h
            .query_by_role(egui::accesskit::Role::Main)
            .unwrap_or_else(|| panic!("{}: the shell's main area is drawn", entry.label));
        // The harness puts the gallery's stage inside a margin of 8 points.
        let window = egui::Rect::from_min_size(
            egui::pos2(8.0, 8.0),
            egui::vec2(entry.size[0], entry.size[1]),
        )
        .expand(0.5);
        assert!(
            window.contains_rect(main.rect()),
            "{}: {:?} in {window:?}",
            entry.label,
            main.rect()
        );
    }
}

#[test]
fn the_wizard_shows_setup_and_the_main_state_shows_its_pages() {
    let entries = shell::entries();
    let wizard = drawn(&entries[0]);
    assert!(
        wizard
            .query_by_role_and_label(egui::accesskit::Role::Main, "Setup")
            .is_some()
    );
    let home = drawn(&entries[1]);
    assert!(home.query_all_by_label("Load order").next().is_some());
    let smallest = drawn(&entries[3]);
    let right = smallest
        .query_all_by_role(egui::accesskit::Role::Button)
        .map(|n| n.rect().right())
        .fold(0.0_f32, f32::max);
    assert!(
        right <= 8.0 + shell::SMALLEST[0] + 0.5,
        "the smallest window's buttons stay in it: {right}"
    );
}
