// SPDX-License-Identifier: GPL-3.0-only
//! The changes bar and its View changes dialog (ADR-0025), driven headless with `egui_kittest`: the bar on the pages
//! that show it, the dialog's sections, undo, discard, save, and the two ways to name a new version.

use raul_testkit as _;

use eframe::egui::accesskit::Role;
use eframe::egui::{self, Key};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::changes;
use raul_gui::jobs::Jobs;
use raul_gui::pages::{self, Fixture};
use raul_gui::shell::App;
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

/// The fixture `name` of the page `slug`, which the registry lists.
fn fixture(slug: &str, name: &str) -> Fixture {
    pages::fixtures()
        .into_iter()
        .chain(pages::dialog_fixtures())
        .find(|f| f.page.view().slug() == slug && f.name == name)
        .unwrap_or_else(|| panic!("no fixture {slug}-{name}"))
}

fn harness(width: f32, fixture: Fixture) -> Harness<'static, App> {
    let app = App::fixture(fixture, Jobs::new(Arc::new(Quiet)));
    Harness::builder()
        .with_size([width, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        })
}

/// The Installed page with the changes of [`changes::sample`] on its bar, at the usual window size.
fn installed() -> Harness<'static, App> {
    let mut h = harness(1280.0, fixture("mods", "changes-bar"));
    h.run_steps(8);
    h
}

fn open_list(h: &mut Harness<'_, App>) {
    h.get_by_label("View changes").click();
    h.run_steps(6);
}

#[test]
fn the_bar_names_the_unsaved_changes_and_offers_the_list() {
    let h = installed();
    assert!(h.query_by_label("You have unsaved changes").is_some());
    assert!(h.query_by_label("View changes").is_some());
}

#[test]
fn no_bar_when_nothing_differs_from_the_version() {
    let mut h = harness(1280.0, fixture("mods", "selected"));
    h.run_steps(8);
    assert!(h.query_by_label("View changes").is_none());
}

#[test]
fn no_bar_on_the_versions_page_or_doctor() {
    for page in [PageId::Versions, PageId::Doctor] {
        let mut f = pages::fixtures()
            .into_iter()
            .find(|f| f.page.view() == View::Page(page))
            .expect("a fixture of the page");
        f.shell.unsaved = Some(changes::sample());
        let mut h = harness(1280.0, f);
        h.run_steps(8);
        assert!(
            h.query_by_label("View changes").is_none(),
            "no changes bar on {page:?}"
        );
    }
}

#[test]
fn the_bar_is_centred_on_a_page_with_no_action_bar() {
    let mut f = pages::fixtures()
        .into_iter()
        .find(|f| f.page.view() == View::Page(PageId::Home))
        .expect("a Home fixture");
    f.shell.unsaved = Some(changes::sample());
    let mut h = harness(1280.0, f);
    h.run_steps(8);
    // The bar floats at the bottom right of the page (`UiActionBar`): it ends `RIGHT` and the gap of its card off the
    // right edge of the window.
    let bar = h
        .get_by_role_and_label(egui::accesskit::Role::Toolbar, raul_gui::changes::BAR_LABEL)
        .rect();
    assert!(h.query_by_label("You have unsaved changes").is_some());
    let edge = 1280.0 - raul_gui::ui::action_bar::RIGHT - raul_gui::ui::tokens::GAP_L;
    assert!(
        (bar.right() - edge).abs() < 1.5,
        "at the bottom right, ending at {}",
        bar.right()
    );
}

/// The bar floats at the bottom of the page and leaves the last thing of the list, the New group row, uncovered.
fn assert_bar_clears_the_list(h: &mut Harness<'_, App>) {
    // Scroll to the end of the page: the room the page leaves under the list is what keeps the row clear.
    h.hover_at(egui::pos2(300.0, 400.0));
    for _ in 0..10 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -400.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        });
        h.run_steps(2);
    }
    let bar = h.get_by_label("View changes").rect();
    let last = h.get_by_role_and_label(Role::Button, "New group").rect();
    assert!(
        last.max.y <= bar.min.y,
        "the bar ({bar:?}) does not cover the New group row ({last:?})"
    );
}

#[test]
fn the_bar_sits_below_the_list_in_a_wide_window() {
    let mut h = installed();
    assert_bar_clears_the_list(&mut h);
}

#[test]
fn the_bar_sits_below_the_list_in_a_narrow_window() {
    let mut h = harness(600.0, fixture("mods", "changes-bar"));
    h.run_steps(8);
    assert_bar_clears_the_list(&mut h);
}

#[test]
fn the_list_names_each_section_with_its_count_and_its_lines() {
    let mut h = installed();
    open_list(&mut h);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Changes to Mine")
            .is_some()
    );
    assert!(h.query_by_label("Enabled or disabled (1)").is_some());
    assert!(h.query_by_label("Tale of Two Wastelands (1)").is_some());
    assert!(h.query_by_label("Wasteland Flora Overhaul").is_some());
    assert!(h.query_by_label("Discard all").is_some());
    assert!(h.query_by_label("Create new version…").is_some());
    assert!(h.query_by_label("Save to First version").is_some());
}

#[test]
fn a_section_folds_shut_and_hides_its_lines() {
    let mut h = installed();
    open_list(&mut h);
    h.get_by_label("Enabled or disabled (1)").click();
    h.run_steps(4);
    assert!(h.query_by_label("Wasteland Flora Overhaul").is_none());
    assert!(
        h.query_by_label("Enabled or disabled (1)").is_some(),
        "the header stays"
    );
    h.get_by_label("Enabled or disabled (1)").click();
    h.run_steps(4);
    assert!(h.query_by_label("Wasteland Flora Overhaul").is_some());
}

#[test]
fn a_long_list_opens_with_its_later_sections_folded() {
    let mut f = fixture("mods", "changes-bar");
    let mut u = changes::sample();
    u.live
        .mods
        .extend((0..10).map(|i| raul_ui_model::mods::ModRow {
            name: format!("Mod {i}"),
            enabled: true,
        }));
    u.live.lod = vec![("Quality".to_owned(), "High".to_owned())];
    u.current.lod = vec![("Quality".to_owned(), "Balanced".to_owned())];
    f.shell.unsaved = Some(u);
    let mut h = harness(1280.0, f);
    h.run_steps(8);
    open_list(&mut h);
    assert!(h.query_by_label("Mods installed (10)").is_some());
    assert!(
        h.query_by_label("Wasteland Flora Overhaul").is_some(),
        "the first two sections are open"
    );
    assert!(
        h.query_by_label("LOD settings (1)").is_some(),
        "its header stays"
    );
    assert!(
        h.query_by_label("Quality").is_none(),
        "the list is too long to open in full, so the later sections are folded"
    );
}

#[test]
fn undo_takes_one_change_back_and_the_rest_stay() {
    let mut h = installed();
    open_list(&mut h);
    h.get_all_by_label("Undo this change")
        .next()
        .expect("an undo")
        .click();
    h.run_steps(6);
    assert!(h.query_by_label("Enabled or disabled (1)").is_none());
    assert!(h.query_by_label("Tale of Two Wastelands (1)").is_some());
    assert!(h.query_by_label("View changes").is_some(), "the bar stays");
}

#[test]
fn undoing_every_change_leaves_nothing_to_list() {
    let mut h = installed();
    open_list(&mut h);
    for _ in 0..2 {
        h.get_all_by_label("Undo this change")
            .next()
            .expect("an undo")
            .click();
        h.run_steps(6);
    }
    assert!(h.query_by_label("No changes left.").is_some());
    h.get_by_label("Close").click();
    h.run_steps(6);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Changes to Mine")
            .is_none()
    );
}

#[test]
fn discard_all_drops_every_change_and_closes_the_list() {
    let mut h = installed();
    open_list(&mut h);
    h.get_by_label("Discard all").click();
    h.run_steps(6);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Changes to Mine")
            .is_none()
    );
    assert!(
        h.query_by_label("View changes").is_none(),
        "the bar is gone"
    );
}

#[test]
fn save_to_the_current_version_closes_the_bar() {
    let mut h = installed();
    open_list(&mut h);
    h.get_by_label("Save to First version").click();
    h.run_steps(6);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Changes to Mine")
            .is_none()
    );
    assert!(
        h.query_by_label("View changes").is_none(),
        "the bar is gone"
    );
}

#[test]
fn escape_closes_the_list_and_the_bar_stays() {
    let mut h = installed();
    open_list(&mut h);
    h.key_press(Key::Escape);
    h.run_steps(6);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Changes to Mine")
            .is_none()
    );
    assert!(h.query_by_label("View changes").is_some());
}

#[test]
fn a_new_version_needs_a_free_name_and_is_made_with_create() {
    let mut h = installed();
    open_list(&mut h);
    h.get_by_label("Create new version…").click();
    h.run_steps(6);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Create new version")
            .is_some()
    );
    assert!(
        h.get_by_label("Create").accesskit_node().is_disabled(),
        "Create waits for a name"
    );
    h.get_all_by_role(Role::TextInput)
        .last()
        .expect("the name field")
        .type_text("First version");
    h.run_steps(4);
    assert!(
        h.query_by_role(egui::accesskit::Role::Alert).is_some(),
        "a taken name says so"
    );
    assert!(h.get_by_label("Create").accesskit_node().is_disabled());
    h.get_all_by_role(Role::TextInput)
        .last()
        .expect("the name field")
        .type_text("Without flora");
    h.run_steps(4);
    h.get_by_label("Create").click();
    h.run_steps(6);
    assert!(
        h.query_by_label("View changes").is_none(),
        "the bar is gone"
    );
}

#[test]
fn enter_makes_the_new_version_when_the_name_is_free() {
    let mut h = harness(1280.0, fixture("mods", "changes-create"));
    h.run_steps(8);
    h.key_press(Key::Enter);
    h.run_steps(6);
    assert!(
        h.query_by_label("View changes").is_none(),
        "the bar is gone"
    );
}

#[test]
fn back_returns_to_the_list_of_changes() {
    let mut h = installed();
    open_list(&mut h);
    h.get_by_label("Create new version…").click();
    h.run_steps(6);
    h.get_by_label("Back").click();
    h.run_steps(6);
    assert!(h.query_by_label("Enabled or disabled (1)").is_some());
    assert!(
        h.query_by_label("Create new version").is_none(),
        "the name step is gone"
    );
}

#[test]
fn the_name_step_says_what_stays_and_escape_closes_the_dialog() {
    let mut h = harness(1280.0, fixture("mods", "changes-create"));
    h.run_steps(8);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Create new version")
            .is_some()
    );
    assert!(
        h.query_by_label_contains("First version stays as it was.")
            .is_some()
    );
    h.key_press(Key::Escape);
    h.run_steps(6);
    assert!(h.query_by_label("Create new version").is_none());
    assert!(h.query_by_label("View changes").is_some(), "the bar stays");
}

#[test]
fn discard_all_after_one_change_of_each_kind_leaves_no_changes_and_no_bar() {
    use raul_ui_model::changes::Group;
    use raul_ui_model::mods::ModRow;
    let row = |name: &str, enabled: bool| ModRow {
        name: name.to_owned(),
        enabled,
    };
    let mut f = fixture("mods", "changes-bar");
    let mut u = changes::sample();
    // The version: two mods, two plugins, a LOD setting, and a mod that is later removed.
    u.current.mods = vec![
        row("Wasteland Flora Overhaul", false),
        row("Other", true),
        row("Gone", true),
    ];
    u.current.plugins = vec![("A.esp".to_owned(), true), ("B.esp".to_owned(), true)];
    u.current.lod = vec![("Quality".to_owned(), "Balanced".to_owned())];
    // The live profile: one change of each kind on top of it.
    u.live.mods = vec![
        row("Other", true),
        row("Wasteland Flora Overhaul", true), // enabled, and moved below Other
        row("New", true),                      // installed
    ];
    u.live.groups.push(Group {
        id: "tg".to_owned(),
        name: "Test".to_owned(),
    }); // group added
    u.live.membership = vec![("Other".to_owned(), "tg".to_owned())]; // group membership
    u.live.plugins = vec![("B.esp".to_owned(), false), ("A.esp".to_owned(), true)]; // plugin enabled and moved
    u.live.lod = vec![("Quality".to_owned(), "High".to_owned())];
    u.live.tale = true;
    f.shell.unsaved = Some(u);
    let mut h = harness(1280.0, f);
    h.run_steps(8);
    open_list(&mut h);
    for line in [
        "Mods installed (1)",
        "Mods removed (1)",
        "Enabled or disabled (1)",
        "Load order (1)",
        "Groups (2)",
        "Plugins (2)",
        "LOD settings (1)",
        "Tale of Two Wastelands (1)",
    ] {
        assert!(
            h.query_by_label(line).is_some(),
            "the section {line} is listed"
        );
    }
    h.get_by_label("Discard all").click();
    h.run_steps(6);
    assert!(
        h.query_by_role_and_label(egui::accesskit::Role::Dialog, "Changes to Mine")
            .is_none(),
        "the list is closed"
    );
    assert!(h.query_by_label("View changes").is_none(), "no changes bar");
}
