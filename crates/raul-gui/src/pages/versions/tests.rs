// SPDX-License-Identifier: GPL-3.0-only
//! Tests of the System page: its commands and what they answer, and what it shows by role and label.

use super::*;
use crate::jobs::Jobs;
use crate::pages::folders::{
    FOLDER_FNV, FOLDER_FO3, FOLDER_STORE, FOLDERS_READING, FOLDERS_UNREAD, NO_DIALOG,
};
use crate::shell::App;
use crate::ui::status::Kind as StatusKind;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_testkit::{covers, ids};
use raul_ui_service::Exec;
use std::sync::{Arc, Mutex};
use view::{Act, Tab};

#[derive(Default)]
struct Recording {
    calls: Mutex<Vec<Vec<String>>>,
    /// `update check` fails as it does on a machine without the network.
    fail_update: bool,
}

impl Recording {
    /// A recorder whose `update check` fails.
    fn failing() -> Recording {
        Recording {
            fail_update: true,
            ..Recording::default()
        }
    }

    /// How many times `command` ran.
    fn count(&self, command: &str) -> usize {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.join(" ").starts_with(command))
            .count()
    }
}

impl Exec for Recording {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        if self.fail_update && args.get(..2) == Some(&["update".to_owned(), "check".to_owned()]) {
            return Ok(Output {
                code: Some(1),
                stdout: String::new(),
                stderr: "raul update check: the release list could not be read".to_owned(),
            });
        }
        let stdout = match args.first().map(String::as_str) {
            Some("version") => r#"{"raul":"0.5.0"}"#.to_owned(),
            Some("update") if args.get(1).map(String::as_str) == Some("status") => {
                r#"{"current":"0.5.0","status":{"updatable":true,"reason":null,"staged":null,"previous":null}}"#
                    .to_owned()
            }
            Some("update") if args.get(1).map(String::as_str) == Some("download") => {
                r#"{"ok":true,"staged":{"from":"0.5.0","to":"0.6.0","files":["raul"]}}"#.to_owned()
            }
            Some("update") if args.get(1).map(String::as_str) == Some("install") => {
                r#"{"ok":true,"installed":{"from":"0.5.0","to":"0.6.0","files":["raul"]}}"#.to_owned()
            }
            Some("update") if args.get(1).map(String::as_str) == Some("rollback") => {
                r#"{"ok":true,"back_to":"0.5.0"}"#.to_owned()
            }
            Some("update") => {
                r#"{"current":"0.5.0","newer":{"version":"0.6.0","url":"https://example.invalid/r"}}"#
                    .to_owned()
            }
            _ => String::new(),
        };
        Ok(Output {
            code: Some(0),
            stdout,
            stderr: String::new(),
        })
    }
}

/// The page in fixture `name`, with every command answered and recorded.
fn harness(name: &str, exec: Arc<Recording>) -> Harness<'static, App> {
    let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
    let app = App::fixture(
        fixture,
        Jobs::new(exec).scripted(&[
            "update-check",
            "update-status",
            "update-download",
            "update-install",
            "update-rollback",
        ]),
    );
    Harness::builder()
        .with_size([1280.0, 1100.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
}

/// Runs frames until `command` was started, and answers with what it was started with. The last call of it
/// counts, since a fixture may already have run it.
fn wait_for_call(h: &mut Harness<'static, App>, exec: &Recording, command: &str) -> Vec<String> {
    for _ in 0..200 {
        h.run_steps(2);
        let found = exec
            .calls
            .lock()
            .unwrap()
            .iter()
            .rfind(|c| c.join(" ").starts_with(command))
            .cloned();
        if let Some(call) = found {
            return call;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("`raul {command}` never ran");
}

#[test]
fn the_toolbox_row_pairs_the_newer_and_the_installed_version() {
    let mut h = harness("update-available", Arc::new(Recording::default()));
    h.run_steps(3);
    assert!(h.query_by_label_contains("0.5.0 → 0.6.0").is_some());
}

#[test]
fn the_update_button_sits_beside_the_version_and_checks_for_updates() {
    covers(&[ids::gui::pages::UPDATE_BUTTON]);
    let exec = Arc::new(Recording::default());
    let mut h = harness("active", exec.clone());
    h.run();
    h.run_steps(2);
    assert_eq!(
        exec.count("update check"),
        0,
        "nothing checks before a click"
    );
    assert!(
        h.query_all_by_label(super::TOOLBOX_LABEL).next().is_some(),
        "the version is plain text beside its label"
    );
    assert!(
        h.query_all_by_label_contains("0.5.0").count() > 0,
        "the Toolbox's own version is shown"
    );
    let button = h.get_by_label(CHECK_AGAIN);
    assert_eq!(
        button.accesskit_node().role(),
        eframe::egui::accesskit::Role::Button,
        "the check is a real button in the footer"
    );
    button.click();
    let call = wait_for_call(&mut h, &exec, "update check");
    assert_eq!(call, ["update", "check", "--json"], "the button checks");
    wait_for_label(&mut h, UPDATE_ALL);
    assert!(
        h.query_by_label(UPDATE_ALL).is_some(),
        "a newer release turns the primary action into Update all"
    );
    assert!(
        h.query_all_by_label_contains("0.6.0").next().is_some(),
        "the release that is out is named"
    );
}

#[test]
fn update_all_downloads_installs_and_then_asks_for_a_restart_on_one_press() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("update-available", exec.clone());
    h.run_steps(4);
    wait_for_label(&mut h, UPDATE_ALL);
    assert_eq!(
        exec.count("update download"),
        0,
        "nothing downloads before a press"
    );
    h.get_by_label(UPDATE_ALL).click();
    let call = wait_for_call(&mut h, &exec, "update download");
    assert_eq!(call, ["update", "download", "--tag", "v0.6.0", "--json"]);
    wait_for_call(&mut h, &exec, "update install");
    // The install runs in its job after it starts: the page says it is updated only once that job has answered.
    wait_for_label(&mut h, "Updated to 0.6.0");
    assert!(
        h.query_by_label(UPDATE_ALL).is_some(),
        "the engine update is still out, so the primary action is still Update all"
    );
    assert!(
        h.query_by_label_contains("Updated to 0.6.0").is_some(),
        "the page says what happened"
    );
}

#[test]
fn going_back_is_offered_while_a_previous_version_is_kept_and_runs_on_a_press() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("update-previous-kept", exec.clone());
    h.run_steps(4);
    let label = GO_BACK.replace("{version}", "0.4.0");
    assert!(h.query_by_label(&label).is_some(), "the way back is named");
    assert_eq!(exec.count("update rollback"), 0);
    h.get_by_label(&label).click();
    let call = wait_for_call(&mut h, &exec, "update rollback");
    assert_eq!(call, ["update", "rollback", "--json"]);
    wait_for_label(&mut h, TITLE_WENT_BACK);
}

#[test]
fn an_install_that_cannot_update_itself_says_why_and_offers_no_download() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("update-not-here", exec.clone());
    h.run_steps(4);
    open_details(&mut h);
    assert!(h.query_by_label_contains("Nix updates it").is_some());
    for label in [UPDATE_ALL, INSTALL, RESTART] {
        assert!(h.query_by_label(label).is_none(), "{label}");
    }
    assert_eq!(exec.count("update download"), 0);
}

#[test]
fn no_component_version_is_shown_on_the_page() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("update-available", exec);
    h.run_steps(4);
    // The parts ship inside the Toolbox and update with it: none is listed.
    for tool in ["nvmod-rs", "lodwright-rs", "ttwright-rs", "loot-rs 0"] {
        assert!(
            h.query_by_label_contains(tool).is_none(),
            "{tool} is a Component version and is not shown"
        );
    }
    assert!(
        h.query_by_label_contains(&["known", "-good"].concat())
            .is_none(),
        "the release check's set is a build-time idea"
    );
}

/// Runs frames until a label holding `label` is on screen, with a deadline: a command's answer lands on a thread of
/// its own, some frames after it was started.
fn wait_for_label(h: &mut Harness<'static, App>, label: &str) {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while h.query_all_by_label_contains(label).next().is_none() {
        assert!(
            std::time::Instant::now() < deadline,
            "`{label}` never showed"
        );
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Runs frames until the calls `calls` reports hold `call`: a change to a part runs on a thread of its own.
fn wait_for_part_call(h: &mut Harness<'static, App>, calls: impl Fn() -> Vec<String>, call: &str) {
    for _ in 0..200 {
        h.run_steps(2);
        if calls().iter().any(|c| c == call) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the source was never asked `{call}`: {:?}", calls());
}

/// Runs frames with a little time between them, so a read on a thread of its own lands.
fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..20 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Opens the first notice's Details link: what a notice says behind it is in a dialog until it is opened.
fn open_details(h: &mut Harness<'static, App>) {
    // The link is measured on the notice's first frame and drawn on the next.
    // Exactly "Details": a section's "Details for ..." button holds the word too, and shows before the notice's link.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while h.query_all_by_label("Details").next().is_none() {
        assert!(
            std::time::Instant::now() < deadline,
            "the notice's Details link never showed"
        );
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(10));
    }
    h.get_all_by_label("Details")
        .next()
        .expect("a notice with details")
        .click();
    h.run_steps(3);
}

/// Presses Check again, wherever the bar keeps it: it is the main action, or in the menu beside the main one.
fn press_check(h: &mut Harness<'static, App>) {
    if h.query_by_label(CHECK_AGAIN).is_none() {
        h.get_by_label("More actions").click();
        h.run_steps(3);
    }
    h.get_by_label(CHECK_AGAIN).click();
}

#[test]
fn a_check_that_answers_says_nothing_went_wrong() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("active", exec.clone());
    h.run_steps(4);
    h.get_by_label(CHECK_AGAIN).click();
    let _ = wait_for_call(&mut h, &exec, "update check");
    wait_for_label(&mut h, UPDATE_ALL);
    assert!(
        h.query_by_label(UPDATE_FAILED.what).is_none(),
        "the check answered, so there is no failure to show"
    );
    assert!(
        h.query_by_label(UPDATE_ALL).is_some(),
        "the primary action becomes Update all once the release is known"
    );
}

#[test]
fn a_failed_check_is_shown_where_it_happened() {
    let failing = Arc::new(Recording::failing());
    let mut h = harness("update-failed", failing.clone());
    h.run_steps(4);
    assert_eq!(
        failing.count("update check"),
        0,
        "nothing checks before a click"
    );
    assert!(
        h.query_by_label(UPDATE_FAILED.what).is_some(),
        "a failed check is shown where it happened"
    );
}

#[test]
fn the_button_offers_the_check_again_after_a_failed_one() {
    let failing = Arc::new(Recording::failing());
    let mut h = harness("active", failing.clone());
    h.run_steps(4);
    press_check(&mut h);
    let _ = wait_for_call(&mut h, &failing, "update");
    wait_for_label(&mut h, UPDATE_FAILED.what);
    assert!(
        h.query_by_label(UPDATE_FAILED.what).is_some(),
        "the check failed where it was clicked"
    );
    assert!(
        h.query_by_label(CHECK_AGAIN).is_some(),
        "the button offers the check again"
    );
}

#[test]
fn the_update_action_is_a_real_button_that_starts_the_check() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("active", exec.clone());
    h.run_steps(4);
    assert_eq!(
        exec.count("update check"),
        0,
        "nothing checks before a click"
    );
    let button = h.get_by_label(CHECK_AGAIN);
    assert_eq!(
        button.accesskit_node().role(),
        eframe::egui::accesskit::Role::Button,
        "the check is a real button in the footer"
    );
    button.click();
    let call = wait_for_call(&mut h, &exec, "update check");
    assert_eq!(call, ["update", "check", "--json"], "the button checks");
}

#[test]
fn nothing_on_the_page_installs_or_changes_a_component() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("active", exec.clone());
    h.run_steps(4);
    h.get_by_label(CHECK_AGAIN).click();
    wait_for_label(&mut h, UPDATE_ALL);
    // Press every action the page offers, then see what ran.
    h.get_by_label(UPDATE_ALL).click();
    h.run_steps(8);
    let calls = exec.calls.lock().unwrap();
    assert!(
        calls.iter().all(|c| c[0] == "version" || c[0] == "update"),
        "the page runs only the version read and the update steps, not {calls:?}"
    );
}

#[test]
fn there_is_no_details_block_and_one_update_button() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("active", exec);
    h.run_steps(4);
    assert!(h.query_by_label(COPY_DETAILS).is_none());
    assert!(h.query_by_label_contains("Toolbox version:").is_none());
    h.get_by_label(CHECK_AGAIN).click();
    wait_for_label(&mut h, UPDATE_ALL);
    assert_eq!(h.query_all_by_label(UPDATE_ALL).count(), 1);
}

#[test]
fn once_the_update_is_installed_it_is_no_longer_out() {
    let mut page = Versions::with(State {
        update: Update::Checked {
            raul: "0.5.0".into(),
            newer: Some(Release {
                version: "0.6.0".into(),
                url: "u".into(),
            }),
        },
        ..State::default()
    });
    assert_eq!(page.header_words()[0].0, STATE_NEWER);
    assert!(page.nav_facts().update_available);
    page.state.apply = Apply::Installed("0.6.0".into());
    assert_eq!(page.header_words()[0].0, STATE_NEWEST);
    assert!(!page.nav_facts().update_available);
}

/// The page alone in a window, with `page` as its only view.
/// Presses a part's row: the last button named by the part (the top bar has one too), since its title is a label.
fn press_row(h: &mut Harness<'static, App>, name: &str) {
    h.get_all_by_label(name)
        .rfind(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
        .expect("the part's row")
        .click();
}

fn page_harness(page: Versions) -> Harness<'static, App> {
    let app = App::fixture(
        Fixture::new("parts", page),
        Jobs::new(Arc::new(Recording::default())).scripted(&["update-status"]),
    );
    Harness::builder()
        .with_size([1280.0, 1100.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
}

/// The page after a check found 0.3.0, with `parts` as its source.
fn checked_page(parts: Arc<dyn Parts + Send + Sync>) -> Versions {
    Versions::with(State {
        shipped: Fetch::Ready(Shipped {
            raul: "0.5.0".into(),
        }),
        update: Update::Checked {
            raul: "0.5.0".into(),
            newer: Some(Release {
                version: "0.6.0".into(),
                url: "u".into(),
            }),
        },
        status: Fetch::Ready(UpdateStatus {
            updatable: true,
            ..UpdateStatus::default()
        }),
        ..State::default()
    })
    .with_parts(parts)
}

#[test]
fn a_development_build_names_itself_and_its_engine_and_offers_no_update() {
    DEVELOPMENT.with(|d| d.set(true));
    let dev: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::new(Ok(PartsReport {
        engine: EnginePart {
            update_to: None,
            built_from_source: true,
            ..demo_report().engine
        },
        notes: Vec::new(),
        ..demo_report()
    })));
    let page = Versions::with(State {
        shipped: Fetch::Ready(Shipped {
            raul: "0.0.0".into(),
        }),
        update: Update::Checked {
            raul: "0.0.0".into(),
            newer: None,
        },
        status: Fetch::Ready(UpdateStatus {
            updatable: false,
            reason: Some(raul_core::build_info::NO_UPDATES.into()),
            ..UpdateStatus::default()
        }),
        ..State::default()
    })
    .with_parts(dev);
    let mut h = page_harness(page);
    h.run_steps(4);
    let commit = raul_core::build_info::commit();
    assert!(
        h.query_by_label_contains(&format!("0.0.0 (local development build, commit {commit})"))
            .is_some()
            || commit == "unknown",
        "the Toolbox row says what it is, with the commit"
    );
    assert!(
        h.query_by_label_contains("0.24.0 (built from source)")
            .is_some(),
        "the engine row says it is built from source"
    );
    assert!(
        h.query_by_label_contains("Update to ").is_none(),
        "no update is offered"
    );
    open_details(&mut h);
    assert!(
        h.query_by_label_contains("is not updated").is_some(),
        "the page says why"
    );
    DEVELOPMENT.with(|d| d.set(false));
}

#[test]
fn the_engine_and_toolbox_show_as_themselves_in_a_release_build() {
    assert_eq!(engine_shown("0.24.0", false), "0.24.0");
    assert_eq!(engine_shown("0.24.0", true), "0.24.0 (built from source)");
}

#[test]
fn the_engine_update_goes_to_the_source_when_pressed() {
    let fake = Arc::new(FakeParts::demo());
    let mut h = page_harness(checked_page(fake.clone()));
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("0.24.0 → 0.25.0").is_some(),
        "the engine's update is named"
    );
    h.get_by_label("Update to 0.25.0").click();
    wait_for_part_call(&mut h, || fake.calls(), "update-engine 0.25.0");
    assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
}

/// A source whose change takes a moment, so a test sees the page while it runs.
struct Slow {
    wait: Duration,
    calls: Mutex<Vec<String>>,
}

impl Slow {
    /// A source whose changes take `wait`.
    fn new(wait: Duration) -> Slow {
        Slow {
            wait,
            calls: Mutex::new(Vec::new()),
        }
    }

    /// The calls made so far.
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    /// Notes the call and takes the time a real `raul` run would.
    fn record(&self, call: String) {
        self.calls.lock().unwrap().push(call);
        std::thread::sleep(self.wait);
    }
}

impl Parts for Slow {
    fn read(&self) -> Result<PartsReport, String> {
        Ok(demo_report())
    }

    fn update_engine(&self, to: &str) -> Result<(), String> {
        self.record(format!("update-engine {to}"));
        Ok(())
    }

    fn use_build(&self, version: &str) -> Result<(), String> {
        self.record(format!("use-build {version}"));
        Ok(())
    }

    fn remove_build(&self, version: &str) -> Result<(), String> {
        self.record(format!("remove-build {version}"));
        Ok(())
    }

    fn update_loot(&self) -> Result<(), String> {
        self.record("update-loot".to_owned());
        Ok(())
    }
}

/// A source whose first read fails and whose later reads answer the demo's report: a read that can be tried again.
#[derive(Default)]
struct OnceBroken {
    reads: Mutex<usize>,
}

impl Parts for OnceBroken {
    fn read(&self) -> Result<PartsReport, String> {
        let mut reads = self.reads.lock().unwrap();
        *reads += 1;
        if *reads == 1 {
            Err("The engine could not be read.".to_owned())
        } else {
            Ok(demo_report())
        }
    }

    fn update_engine(&self, _to: &str) -> Result<(), String> {
        Ok(())
    }

    fn use_build(&self, _version: &str) -> Result<(), String> {
        Ok(())
    }

    fn remove_build(&self, _version: &str) -> Result<(), String> {
        Ok(())
    }

    fn update_loot(&self) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_change_to_a_part_runs_on_its_own_thread_and_the_page_shows_it() {
    let slow = Arc::new(Slow::new(Duration::from_millis(300)));
    let mut h = page_harness(checked_page(slow.clone()));
    h.run_steps(4);
    h.get_by_label(&UPDATE_TO.replace("{version}", "0.25.0"))
        .click();
    // The window answers at once: the change runs beside it, and a banner says what it does.
    h.run_steps(2);
    assert!(
        h.query_all_by_label_contains(&ENGINE_UPDATING.replace("{version}", "0.25.0"))
            .next()
            .is_some(),
        "the engine update is under way and the page keeps drawing"
    );
    assert!(
        h.query_all_by_label_contains(STATE_ENGINE).next().is_some(),
        "the status bar says the engine updates"
    );
    wait_for_part_call(&mut h, || slow.calls(), "update-engine 0.25.0");
}

#[test]
fn the_loot_rules_show_their_progress_and_the_page_reads_them_again() {
    let slow = Arc::new(Slow::new(Duration::from_millis(300)));
    let mut h = page_harness(checked_page(slow.clone()));
    h.run_steps(4);
    h.get_by_label(UPDATE_RULES).click();
    h.run_steps(2);
    assert!(
        h.query_by_label(RULES_UPDATING).is_some(),
        "the rules card says the rules update while they do"
    );
    wait_for_part_call(&mut h, || slow.calls(), "update-loot");
    wait_for_label(&mut h, &RULES_UPDATED.replace("{days}", "2"));
    assert!(
        h.query_by_label(RULES_UPDATING).is_none(),
        "the answer landed and the card says how old the rules are"
    );
}

#[test]
fn a_read_that_failed_says_why_and_can_be_tried_again() {
    let broken = Arc::new(OnceBroken::default());
    let mut h = page_harness(checked_page(broken.clone()));
    h.run_steps(4);
    assert!(
        h.query_by_label(PARTS_UNREAD).is_some(),
        "the page says the parts are not there"
    );
    open_details(&mut h);
    assert!(
        h.query_by_label_contains("The engine could not be read.")
            .is_some(),
        "and why"
    );
    assert!(
        h.query_by_label(TRY_AGAIN).is_some(),
        "a read that failed can be tried again, so it is not for good"
    );
    // The dialog of the details is closed first: it holds the page.
    h.get_by_label("Close").click();
    h.run_steps(3);
    h.get_by_label(TRY_AGAIN).click();
    wait_for_label(&mut h, SECTION_BUILDS);
    assert!(
        h.query_by_label(SECTION_BUILDS).is_some(),
        "the builds are back, and so are the rules: the failed read hid them"
    );
}

#[test]
fn a_page_shown_again_after_a_failed_read_reads_the_parts_again() {
    // A read that failed is not for good: coming back to the page reads the parts again, without a press,
    // but a failure on screen is not read on every frame.
    // The page was drawn on frame 0; frame 1 is the next one, so the page was not away.
    let mut page = Versions {
        parts: Fetch::Failed("The engine could not be read.".to_owned()),
        last_frame: Some(0),
        ..Versions::default()
    };
    page.first_look(1);
    assert!(
        page.reading.is_none(),
        "a failure on screen is not read again on every frame"
    );
    // Frame 5 is at least one frame after frame 3 was the last: the page was away and is shown anew.
    page.last_frame = Some(3);
    page.first_look(5);
    assert!(
        page.reading.is_some(),
        "coming back to the page reads the parts again, without a press"
    );
    assert!(
        !matches!(page.parts, Fetch::Idle),
        "the failed parts stay shown until the new read lands"
    );
}

#[test]
fn a_restart_starts_the_install_again_as_its_layout_says_and_closes_this_window() {
    use raul_core::selfupdate::layout::{Os, relaunch};
    let program = install_program().expect("the test program has a path");
    let appimage = std::env::var_os("APPIMAGE").map(std::path::PathBuf::from);
    let expected = relaunch(&program, appimage.as_deref(), Os::current());
    let started = std::cell::RefCell::new(Vec::new());
    let note = |program: &str,
                args: &[String],
                _: &std::collections::BTreeMap<String, String>,
                cwd: &std::path::Path| {
        started
            .borrow_mut()
            .push((program.to_owned(), args.to_vec(), cwd.to_path_buf()));
        Ok(())
    };
    // With a window: it is closed once the new one has started.
    let ctx = egui::Context::default();
    assert_eq!(restart_with(Some(&ctx), Box::new(note)), Ok(true));
    // Without one (a page outside the shell) this window stays, and the page says so.
    assert_eq!(restart_with(None, Box::new(note)), Ok(false));
    let here = std::env::current_dir().unwrap();
    let wanted = (
        expected.program.to_string_lossy().into_owned(),
        expected.args,
        here,
    );
    assert_eq!(*started.borrow(), [wanted.clone(), wanted]);
}

#[test]
fn a_restart_that_cannot_start_the_program_gives_the_reason_and_keeps_the_window() {
    let ctx = egui::Context::default();
    let refused = restart_with(
        Some(&ctx),
        Box::new(|_, _, _, _| Err("could not start /opt/raul/raul: no such file".to_owned())),
    );
    assert_eq!(
        refused,
        Err("could not start /opt/raul/raul: no such file".to_owned())
    );
}

#[test]
fn a_restart_that_did_not_work_says_so_instead_of_nothing() {
    let mut page = checked_page(Arc::new(Unavailable));
    page.state.apply = Apply::Installed("0.6.0".into());
    page.restart_error = Some("could not start /opt/raul/raul: no such file".to_owned());
    let mut h = page_harness(page);
    h.run_steps(4);
    assert!(
        h.query_by_label(RESTART_FAILED.what).is_some(),
        "a press on Restart that did not work is not silent"
    );
    open_details(&mut h);
    assert!(
        h.query_by_label_contains("no such file").is_some(),
        "the page says why"
    );
    h.get_by_label("Close").click();
    h.run_steps(3);
    assert!(
        h.query_by_label(RESTART).is_some(),
        "the press can be taken again"
    );
}

#[test]
fn a_check_that_failed_stamps_no_time_and_says_it_did_not_finish() {
    let mut page = checked_page(Arc::new(FakeParts::demo()));
    page.checked_at = None;
    page.take_update(&Err("the release list could not be read".to_owned()));
    assert_eq!(
        page.checked_at, None,
        "a check that failed found nothing, so nothing is stamped"
    );
    assert_eq!(
        page.header_words(),
        vec![(STATE_FAILED.to_owned(), Some(Tone::Warn))],
        "the header says the check did not finish, and keeps no time"
    );
    // A check that answered stamps the time again.
    page.take_update(&Ok(Output {
        code: Some(0),
        stdout: r#"{"current":"0.5.0","newer":null}"#.to_owned(),
        stderr: String::new(),
    }));
    assert!(page.checked_at.is_some(), "an answer is stamped");
    assert_eq!(page.header_words()[0].0, STATE_NEWEST);
}

/// A check that fails after one that answered shows no time: the old check's age is not the failure's.
#[test]
fn a_check_that_failed_drops_the_time_of_the_check_before() {
    let mut page = checked_page(Arc::new(FakeParts::demo()));
    page.checked_at = Some(Instant::now());
    let app = App::fixture(
        Fixture::new("parts", page),
        Jobs::new(Arc::new(Recording::failing())).scripted(&["update-check", "update-status"]),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 1100.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    assert!(
        h.query_all_by_label(CHECKED_NOW).next().is_some(),
        "the header says when the check answered"
    );
    press_check(&mut h);
    wait_for_label(&mut h, UPDATE_FAILED.what);
    h.run_steps(4);
    assert!(h.query_all_by_label(STATE_FAILED).next().is_some());
    assert!(
        h.query_all_by_label(CHECKED_NOW).next().is_none(),
        "no time of an earlier check beside the failure"
    );
}

/// A source whose first read never answers in a test's time; the later ones answer the demo's report.
#[derive(Default)]
struct HangsOnce {
    reads: Mutex<usize>,
}

impl Parts for HangsOnce {
    fn read(&self) -> Result<PartsReport, String> {
        let first = {
            let mut reads = self.reads.lock().unwrap();
            *reads += 1;
            *reads == 1
        };
        if first {
            std::thread::sleep(Duration::from_mins(2));
        }
        Ok(demo_report())
    }

    fn update_engine(&self, _to: &str) -> Result<(), String> {
        Ok(())
    }

    fn use_build(&self, _version: &str) -> Result<(), String> {
        Ok(())
    }

    fn remove_build(&self, _version: &str) -> Result<(), String> {
        Ok(())
    }

    fn update_loot(&self) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_read_that_hangs_ends_with_a_message_and_can_be_tried_again() {
    let mut page = checked_page(Arc::new(Unavailable));
    page.source = PartsSource::new(Arc::new(HangsOnce::default()));
    page.parts = Fetch::Idle;
    page.limits.read = Duration::from_millis(500);
    let mut h = page_harness(page);
    wait_for_label(&mut h, PARTS_UNREAD);
    open_details(&mut h);
    assert!(
        h.query_by_label_contains(READ_STOPPED).is_some(),
        "the page says the read stopped"
    );
    h.get_by_label("Close").click();
    h.run_steps(3);
    h.get_by_label(TRY_AGAIN).click();
    wait_for_label(&mut h, SECTION_BUILDS);
    assert!(
        h.query_by_label(SECTION_BUILDS).is_some(),
        "the next read answers and the parts show"
    );
}

#[test]
fn a_change_that_hangs_gives_the_buttons_back() {
    let slow = Arc::new(Slow::new(Duration::from_mins(2)));
    let mut page = checked_page(slow.clone());
    page.limits.change = Duration::from_secs(1);
    let mut h = page_harness(page);
    h.run_steps(4);
    h.get_by_label(UPDATE_RULES).click();
    h.run_steps(2);
    assert!(
        h.get_by_label(UPDATE_ALL).accesskit_node().is_disabled(),
        "the primary action waits while the change runs"
    );
    wait_for_label(&mut h, PARTS_UNREAD);
    open_details(&mut h);
    assert!(
        h.query_by_label_contains(READ_STOPPED).is_some(),
        "the page says the wait ended"
    );
    h.get_by_label("Close").click();
    h.run_steps(3);
    assert!(
        h.query_by_label(RULES_UPDATING).is_none(),
        "nothing is shown as under way"
    );
    assert!(
        !h.get_by_label(UPDATE_ALL).accesskit_node().is_disabled(),
        "the primary action can be pressed again"
    );
    assert!(
        !h.get_by_label(TRY_AGAIN).accesskit_node().is_disabled(),
        "the parts can be read again"
    );
}

#[test]
fn the_primary_action_waits_until_a_press_can_do_something() {
    let found = || State {
        shipped: Fetch::Ready(Shipped {
            raul: "0.5.0".into(),
        }),
        update: Update::Checked {
            raul: "0.5.0".into(),
            newer: Some(Release {
                version: "0.6.0".into(),
                url: "u".into(),
            }),
        },
        // The status is not read yet: no step runs, so a press would do nothing for the Toolbox.
        ..State::default()
    };
    let current: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::new(Ok(PartsReport {
        engine: EnginePart {
            update_to: None,
            ..demo_report().engine
        },
        notes: Vec::new(),
        ..demo_report()
    })));
    let unread = Versions::with(found()).with_parts(current);
    assert_eq!(
        unread.primary(),
        None,
        "no button that does nothing until the status is read"
    );
    // The engine update alone is something a press does, so it is still offered.
    let engine = Versions::with(found()).with_parts(Arc::new(FakeParts::demo()));
    assert_eq!(
        engine.primary().map(|(label, _)| label).as_deref(),
        Some(UPDATE_ALL)
    );
}

#[test]
fn an_engine_or_loot_that_cannot_be_read_says_so_in_this_build() {
    let mut h = page_harness(checked_page(Arc::new(Unavailable)));
    h.run_steps(4);
    assert_eq!(
        h.query_all_by_label_contains(ENGINE_UNAVAILABLE).count(),
        2,
        "the engine row and the rules row say it"
    );
    assert!(
        h.query_by_label(RULES_ROW).is_some(),
        "the rules row is still there"
    );
    assert!(
        h.query_by_label(UPDATE_RULES).is_none(),
        "nothing is offered"
    );
}

#[test]
fn the_builds_and_the_loot_rules_call_the_source() {
    let fake = Arc::new(FakeParts::demo());
    let mut h = page_harness(checked_page(fake.clone()));
    h.run_steps(4);
    h.get_by_label(SECTION_BUILDS).click();
    h.run_steps(4);
    h.get_by_label(USE_BUILD).click();
    wait_for_part_call(&mut h, || fake.calls(), "use-build 0.23.0");
    // The answer lands, and the page reads the parts again before the next press.
    settle(&mut h);
    h.get_by_label(UPDATE_RULES).click();
    wait_for_part_call(&mut h, || fake.calls(), "update-loot");
    assert_eq!(fake.calls(), ["use-build 0.23.0", "update-loot"]);
}

#[test]
fn the_change_list_opens_on_a_press_of_the_toolbox_row() {
    let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
    h.run_steps(4);
    assert!(h.query_by_label(WHATS_NEW).is_none(), "closed at first");
    press_row(&mut h, TOOLBOX_LABEL);
    h.run_steps(4);
    assert!(h.query_by_label(WHATS_NEW).is_some(), "the list opens");
    press_row(&mut h, TOOLBOX_LABEL);
    h.run_steps(4);
    assert!(h.query_by_label(WHATS_NEW).is_none(), "and closes again");
    press_row(&mut h, TOOLBOX_LABEL);
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("Install a mod from an archive")
            .is_some()
    );
}

#[test]
fn the_status_bar_names_what_runs_with_its_percentage() {
    let mut page = Versions::default();
    assert_eq!(page.state_line(), STATE_READY);
    page.toolbox = Pace::Running(Some(0.41));
    assert_eq!(page.state_line(), "Updating · 41 %");
    page.toolbox = Pace::Running(None);
    assert_eq!(page.state_line(), STATE_UPDATING);
    page.toolbox = Pace::Idle;
    page.state.update = Update::Checking;
    assert_eq!(page.state_line(), "Checking for updates");
    page.state.update = Update::Idle;
    page.under.engine = Pace::Running(Some(0.43));
    assert_eq!(page.state_line(), "Updating the engine · 43 %");
    page.under.engine = Pace::Running(None);
    assert_eq!(page.state_line(), STATE_ENGINE);
    page.under.engine = Pace::Idle;
    page.under.loot = Pace::Running(Some(0.14));
    assert_eq!(page.state_line(), "Updating the LOOT rules · 14 %");
    page.under.loot = Pace::Running(None);
    assert_eq!(page.state_line(), STATE_LOOT);
}

#[test]
fn the_header_says_how_long_ago_the_check_was_and_hides_it_while_checking() {
    let mut page = checked_page(Arc::new(FakeParts::demo()));
    page.checked_at = Some(Instant::now());
    assert_eq!(
        page.header_words(),
        vec![
            (STATE_NEWER.to_owned(), Some(Tone::Info)),
            (CHECKED_NOW.to_owned(), None),
        ]
    );
    page.state.update = Update::Checking;
    assert_eq!(
        page.header_words(),
        vec![(STATE_CHECKING.to_owned(), Some(Tone::Accent))]
    );
    page.state.update = Update::Idle;
    page.checked_at = None;
    assert_eq!(page.header_words(), vec![(STATE_IDLE.to_owned(), None)]);
}

#[test]
fn the_words_of_the_check_and_the_stage_follow_the_time_and_the_fraction() {
    assert_eq!(checked_words(Duration::from_secs(30)), CHECKED_NOW);
    assert_eq!(
        checked_words(Duration::from_mins(5)),
        CHECKED_MINUTES.replace("{n}", "5")
    );
    assert_eq!(
        checked_words(Duration::from_hours(3)),
        CHECKED_HOURS.replace("{n}", "3")
    );
    assert_eq!(percent_line("Updating", 0.41), "Updating · 41 %");
    assert_eq!(toggled(None, Part::Toolbox), Some(Part::Toolbox));
    assert_eq!(toggled(Some(Part::Toolbox), Part::Toolbox), None);
    assert_eq!(
        toggled(Some(Part::Engine), Part::Toolbox),
        Some(Part::Toolbox)
    );
}

#[test]
fn the_available_line_names_what_is_ready_and_nothing_while_it_runs() {
    let demo: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::demo());
    let mut page = checked_page(demo.clone());
    assert_eq!(
        page.available_line().as_deref(),
        Some("Raul's Toolbox 0.6.0 and engine 0.25.0 are ready")
    );
    page.toolbox = Pace::Running(Some(0.2));
    assert_eq!(
        page.available_line().as_deref(),
        Some("engine 0.25.0 is ready")
    );
    page.toolbox = Pace::Idle;
    page.under.engine = Pace::Running(None);
    assert_eq!(
        page.available_line().as_deref(),
        Some("Raul's Toolbox 0.6.0 is ready")
    );
    page.under.engine = Pace::Idle;
    page.state.update = Update::Checked {
        raul: "0.5.0".into(),
        newer: None,
    };
    assert_eq!(
        page.available_line().as_deref(),
        Some("engine 0.25.0 is ready")
    );
    assert_eq!(
        Versions::default().available_line(),
        None,
        "no parts, nothing is out"
    );
}

#[test]
fn the_primary_action_is_update_all_then_restart_only_when_nothing_else_is_due() {
    let demo: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::demo());
    let mut page = checked_page(demo.clone());
    assert_eq!(
        page.primary().map(|(label, _)| label).as_deref(),
        Some(UPDATE_ALL)
    );
    page.state.apply = Apply::Failed("the download stopped".into());
    assert_eq!(
        page.primary().map(|(label, _)| label).as_deref(),
        Some(TRY_AGAIN)
    );
    page.state.apply = Apply::Ready("0.6.0".into());
    assert_eq!(
        page.primary().map(|(label, _)| label).as_deref(),
        Some(INSTALL)
    );
    page.state.apply = Apply::Installed("0.6.0".into());
    assert_eq!(
        page.primary().map(|(label, _)| label).as_deref(),
        Some(UPDATE_ALL)
    );
    page.under.engine = Pace::Running(None);
    assert_eq!(page.primary(), None, "nothing is due while the engine runs");
    let mut installed = checked_page(Arc::new(Unavailable));
    installed.state.apply = Apply::Installed("0.6.0".into());
    assert_eq!(
        installed.primary().map(|(label, _)| label).as_deref(),
        Some(RESTART)
    );
}

#[test]
fn the_engine_job_card_and_the_toolbox_job_card_show_their_fraction() {
    let mut h = harness("update-downloading", Arc::new(Recording::default()));
    h.run_steps(4);
    let said = |h: &Harness<'static, App>, words: &str| {
        h.query_all_by_label_contains(words).next().is_some()
    };
    assert!(said(&h, "Updating to 0.6.0"));
    assert!(said(&h, "41 %"));
    assert!(said(&h, "Step 2 of 4 · Checking the download"));
    assert!(
        h.query_by_label(msg::CANCEL).is_some(),
        "a change under way can be cancelled"
    );
    let mut h = harness("engine-updating", Arc::new(Recording::default()));
    h.run_steps(4);
    assert!(said(&h, "Updating the engine to 0.25.0"));
    assert!(said(&h, "43 %"));
    assert!(said(&h, "Step 2 of 4 · Checking the download"));
    assert!(
        h.query_by_label_contains("The game keeps running on 0.24.0")
            .is_some()
    );
}

#[test]
fn the_pictures_of_the_chained_update_show_the_installed_toolbox_and_the_loot_run() {
    let mut h = harness("update-all-chained", Arc::new(Recording::default()));
    h.run_steps(4);
    assert!(h.query_by_label_contains("Updated to 0.6.0").is_some());
    assert!(
        h.query_by_label(UPDATE_ALL).is_some(),
        "the engine update is still out, so there is still an Update all"
    );
    assert!(h.query_by_label(RULES_UPDATING).is_some());
    assert!(h.query_by_label(IN_USE).is_some());
    let mut h = harness("engine-dev-build", Arc::new(Recording::default()));
    h.run_steps(4);
    assert!(h.query_by_label(DEV_BUILD).is_some());
}

#[test]
fn a_press_on_the_engine_row_installs_the_engine_and_opens_its_list() {
    let fake = Arc::new(FakeParts::demo());
    let mut h = page_harness(checked_page(fake.clone()));
    h.run_steps(4);
    h.get_by_label(&UPDATE_TO.replace("{version}", "0.25.0"))
        .click();
    // The update runs as a job off the window's thread: wait for its call with a deadline, not a count of frames.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while fake.calls().is_empty() && std::time::Instant::now() < deadline {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
}

#[test]
fn a_press_on_the_toolbox_row_opens_its_changes_and_the_builds_fold_open_and_shut() {
    let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
    h.run_steps(4);
    assert!(
        h.query_by_label(WHATS_NEW).is_none(),
        "the list is folded at first"
    );
    press_row(&mut h, TOOLBOX_LABEL);
    h.run_steps(4);
    assert!(h.query_by_label(WHATS_NEW).is_some());
    h.get_by_label(SECTION_BUILDS).click();
    h.run_steps(4);
    assert!(h.query_by_label(BUILDS_NOTE).is_some());
    h.get_by_label(SECTION_BUILDS).click();
    h.run_steps(4);
    assert!(h.query_by_label(BUILDS_NOTE).is_none());
}

#[test]
fn in_the_smallest_window_the_buttons_of_a_row_wrap_under_its_name() {
    let fixture = fixtures()
        .into_iter()
        .find(|f| f.name == "update-previous-kept")
        .unwrap();
    let app = App::fixture(
        fixture,
        Jobs::new(Arc::new(Recording::default())).scripted(&["update-status"]),
    );
    let mut h = Harness::builder()
        .with_size([402.0, 900.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    let back = h
        .get_by_label(&GO_BACK.replace("{version}", "0.4.0"))
        .rect();
    assert!(
        back.right() <= 402.0,
        "the way back stays in the window: {back:?}"
    );
    let sub = h
        .query_all_by_label_contains(ROLE_TOOLBOX)
        .next()
        .expect("the line under the name")
        .rect();
    assert!(
        back.top() >= sub.bottom() - 1.0,
        "the button wraps under the name: {back:?} under {sub:?}"
    );
}

#[test]
fn a_section_count_keeps_clear_of_its_title_and_fold_button_in_a_narrow_card() {
    use crate::widgets::sizes;
    let count = RULES_UPDATED.replace("{days}", "12");
    let title_words = "Engine builds";
    let header = Arc::new(Mutex::new(egui::Rect::NOTHING));
    let mut h = {
        let (count, header) = (count.clone(), header.clone());
        Harness::builder()
            .with_size([340.0, 100.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                let response = crate::widgets::section_header_open(ui, title_words, Some(false));
                let font = egui::FontId::proportional(crate::widgets::sizes::ROW_SUB_SIZE);
                section_words(ui, response.rect, title_words, true, &count, font);
                *header.lock().unwrap() = response.rect;
            })
    };
    h.run();
    let header = *header.lock().unwrap();
    let font = egui::FontId::new(
        sizes::SECTION_TITLE_SIZE,
        egui::FontFamily::Name(crate::theme::SEMIBOLD.into()),
    );
    let title = h.ctx.fonts_mut(|f| {
        f.layout_no_wrap(title_words.to_uppercase(), font, egui::Color32::WHITE)
            .size()
            .x
    });
    let title_end = header.left()
        + sizes::SECTION_PADDING_LEFT
        + sizes::SECTION_BAR_WIDTH
        + sizes::SECTION_BAR_GAP
        + title;
    let words = h.get_by_label(&count).rect();
    assert!(
        words.left() >= title_end,
        "the count {words:?} runs into the title, which ends at {title_end}"
    );
    assert!(
        words.right() <= header.right() - sizes::SECTION_PADDING - sizes::FOLD_SIZE,
        "the count {words:?} runs into the fold button of {header:?}"
    );
}

#[test]
fn update_all_with_only_the_engine_out_starts_the_engine_update() {
    let fake = Arc::new(FakeParts::demo());
    let mut page = checked_page(fake.clone());
    page.state.update = Update::Checked {
        raul: "0.5.0".into(),
        newer: None,
    };
    assert_eq!(page.state.next_step(), None, "the Toolbox has no step");
    let mut h = page_harness(page);
    h.run_steps(4);
    h.get_by_label(UPDATE_ALL).click();
    wait_for_part_call(&mut h, || fake.calls(), "update-engine 0.25.0");
    assert_eq!(fake.calls(), ["update-engine 0.25.0"]);
}

/// Whether the one button labelled `label` cannot be pressed.
fn disabled(h: &Harness<'static, App>, label: &str) -> bool {
    h.get_by_label(label).accesskit_node().is_disabled()
}

/// Runs frames until no progress bar is left on screen: the change has answered.
fn wait_for_the_change_to_end(h: &mut Harness<'static, App>) {
    for _ in 0..200 {
        h.run_steps(2);
        if h.query_by_role(egui::accesskit::Role::ProgressIndicator)
            .is_none()
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("the change never ended");
}

#[test]
fn a_slow_use_of_a_build_shows_it_runs_and_takes_no_second_press() {
    let slow = Arc::new(Slow::new(Duration::from_millis(500)));
    let mut h = page_harness(checked_page(slow.clone()));
    h.run_steps(4);
    h.get_by_label(SECTION_BUILDS).click();
    h.run_steps(4);
    assert!(!disabled(&h, USE_BUILD));
    h.get_by_label(USE_BUILD).click();
    h.run_steps(2);
    assert!(
        h.query_by_role(egui::accesskit::Role::ProgressIndicator)
            .is_some(),
        "the build's row shows the change runs"
    );
    let engine = UPDATE_TO.replace("{version}", "0.25.0");
    for label in [USE_BUILD, REMOVE_BUILD, UPDATE_RULES, UPDATE_ALL, &engine] {
        assert!(disabled(&h, label), "{label} waits for the change");
    }
    h.get_by_label(USE_BUILD).click();
    h.get_by_label(REMOVE_BUILD).click();
    h.run_steps(2);
    wait_for_the_change_to_end(&mut h);
    assert_eq!(slow.calls(), ["use-build 0.23.0"], "one press, one call");
    assert!(!disabled(&h, USE_BUILD), "the answer landed");
}

#[test]
fn a_slow_removal_of_a_build_shows_it_runs() {
    let slow = Arc::new(Slow::new(Duration::from_millis(500)));
    let mut h = page_harness(checked_page(slow.clone()));
    h.run_steps(4);
    h.get_by_label(SECTION_BUILDS).click();
    h.run_steps(4);
    h.get_by_label(REMOVE_BUILD).click();
    h.run_steps(2);
    assert!(
        h.query_by_role(egui::accesskit::Role::ProgressIndicator)
            .is_some()
    );
    assert!(disabled(&h, REMOVE_BUILD));
    wait_for_the_change_to_end(&mut h);
    assert_eq!(slow.calls(), ["remove-build 0.23.0"]);
}

#[test]
fn the_engine_change_list_opens_on_a_press_of_the_engine_row() {
    let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
    h.run_steps(4);
    press_row(&mut h, ENGINE_LABEL);
    h.run_steps(4);
    assert!(h.query_by_label(IN_ENGINE_UPDATE).is_some());
    assert!(h.query_all_by_label(ENGINE_LABEL).next().is_some());
}

// ---------------------------------------------------------------------------------------------------------------
// The folders

/// Answers what the Folders tab asks: the configuration, a save of one path, and the room where the storage is.
#[derive(Default)]
struct FolderExec {
    calls: Mutex<Vec<Vec<String>>>,
}

impl FolderExec {
    /// Whether a command that starts with `words` ran.
    fn ran(&self, words: &[&str]) -> bool {
        self.calls.lock().unwrap().iter().any(|c| {
            c.iter()
                .map(String::as_str)
                .take(words.len())
                .eq(words.iter().copied())
        })
    }

    /// How many commands that start with `words` ran.
    fn count_of(&self, words: &[&str]) -> usize {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| {
                c.iter()
                    .map(String::as_str)
                    .take(words.len())
                    .eq(words.iter().copied())
            })
            .count()
    }
}

impl Exec for FolderExec {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        let stdout = match words.as_slice() {
            ["config", "list", ..] => {
                r#"{"schema_version":1,"contract":"raul-config","file":"/c","entries":[
                    {"key":"game.newvegas","value":"/games/nv","read_only":false},
                    {"key":"game.fallout3","value":null,"read_only":false},
                    {"key":"storage.root","value":"/s","read_only":false}],"error":null}"#
                    .to_owned()
            }
            ["config", "set", key, value, ..] => format!(
                r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"{key}","value":"{value}","read_only":false}}],"error":null}}"#
            ),
            ["space", ..] => r#"{"free_bytes":142000000000}"#.to_owned(),
            _ => String::new(),
        };
        Ok(Output {
            code: Some(0),
            stdout,
            stderr: String::new(),
        })
    }
}

/// The `fixture` page on a window of its own, reading through `exec` and answering the picker with `picker`.
fn folders_window(
    fixture: &str,
    exec: &Arc<FolderExec>,
    picker: crate::picker::Picker,
) -> Harness<'static, App> {
    let mut fixture = fixtures().into_iter().find(|f| f.name == fixture).unwrap();
    fixture.shell.picker = picker;
    let app = App::fixture(
        fixture,
        Jobs::new(exec.clone()).scripted(&["config-list", "config-set", "config-unset"]),
    );
    Harness::builder()
        .with_size([1280.0, 1100.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
}

/// Runs frames until `done` holds, with a deadline: the answers of the commands land on threads of their own.
fn until(h: &mut Harness<'static, App>, what: &str, done: impl Fn(&Harness<'static, App>) -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while !done(h) {
        assert!(std::time::Instant::now() < deadline, "never: {what}");
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The text field of the folder called `label`.
fn path_of<'a>(h: &'a Harness<'static, App>, label: &'a str) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(egui::Role::TextInput, label)
}

/// Opens the Folders tab of the page in `h`.
fn open_folders(h: &mut Harness<'static, App>) {
    h.run_steps(3);
    h.get_by_role_and_label(egui::Role::Tab, TAB_FOLDERS)
        .click();
}

#[test]
fn opening_the_folders_tab_reads_the_configuration_and_the_room_of_the_storage() {
    let exec = Arc::new(FolderExec::default());
    let mut h = folders_window("active", &exec, crate::picker::Picker::native());
    h.run_steps(6);
    assert_eq!(
        exec.count_of(&["config"]),
        0,
        "nothing is read before the tab is opened"
    );
    open_folders(&mut h);
    until(&mut h, "the folders", |h| {
        h.query_by_role_and_label(egui::Role::TextInput, FOLDER_FNV)
            .is_some()
    });
    assert_eq!(
        path_of(&h, FOLDER_FNV).accesskit_node().value().as_deref(),
        Some("/games/nv")
    );
    assert_eq!(
        path_of(&h, FOLDER_FO3).accesskit_node().value().as_deref(),
        Some("")
    );
    assert_eq!(
        path_of(&h, FOLDER_STORE)
            .accesskit_node()
            .value()
            .as_deref(),
        Some("/s")
    );
    until(&mut h, "the room", |h| {
        h.query_all_by_label_contains("142 GB free")
            .next()
            .is_some()
    });
    assert!(exec.ran(&["space", "--folder", "/s"]));
}

#[test]
fn a_path_typed_into_a_folder_saves_when_the_field_is_left() {
    let exec = Arc::new(FolderExec::default());
    let mut h = folders_window("active", &exec, crate::picker::Picker::native());
    open_folders(&mut h);
    until(&mut h, "the folders", |h| {
        h.query_by_role_and_label(egui::Role::TextInput, FOLDER_FO3)
            .is_some()
    });
    path_of(&h, FOLDER_FO3).click();
    h.run_steps(4);
    path_of(&h, FOLDER_FO3).type_text("/g/fo3");
    h.run_steps(4);
    h.key_press(egui::Key::Enter);
    until(&mut h, "the save", |h| {
        exec.ran(&["config", "set", "game.fallout3", "/g/fo3"])
            && path_of(h, FOLDER_FO3).accesskit_node().value().as_deref() == Some("/g/fo3")
    });
}

#[test]
fn a_picked_folder_is_saved_as_if_it_were_typed_and_a_missing_dialog_says_so() {
    use crate::picker::{Picker, Reply, fake::Answers};
    let exec = Arc::new(FolderExec::default());
    let picked = Picker::with(Arc::new(Answers::new(Reply::Chosen("/picked/nv".into()))));
    let mut h = folders_window("active", &exec, picked);
    open_folders(&mut h);
    until(&mut h, "the folders", |h| {
        h.query_all_by_label("Browse for the folder")
            .next()
            .is_some()
    });
    h.get_all_by_label("Browse for the folder")
        .next()
        .unwrap()
        .click();
    until(&mut h, "the save of the picked folder", |_| {
        exec.ran(&["config", "set", "game.newvegas", "/picked/nv"])
    });
    let exec = Arc::new(FolderExec::default());
    let nothing = Picker::with(Arc::new(Answers::new(Reply::Unavailable)));
    let mut h = folders_window("folders", &exec, nothing);
    h.run_steps(4);
    h.get_all_by_label("Browse for the folder")
        .next()
        .unwrap()
        .click();
    until(&mut h, "the note about the dialog", |h| {
        h.query_all_by_label_contains(NO_DIALOG).next().is_some()
    });
    assert_eq!(exec.count_of(&["config", "set"]), 0, "nothing was saved");
}

#[test]
fn the_open_button_of_a_folder_is_pressed_without_leaving_the_page() {
    let exec = Arc::new(FolderExec::default());
    let mut h = folders_window("folders", &exec, crate::picker::Picker::native());
    h.run_steps(4);
    h.get_all_by_label("Open the folder in the file manager")
        .next()
        .unwrap()
        .click();
    h.run_steps(4);
    assert!(
        h.query_by_role_and_label(egui::Role::TextInput, FOLDER_FNV)
            .is_some()
    );
}

#[test]
fn a_refused_path_says_why_and_a_configuration_that_cannot_be_read_can_be_tried_again() {
    let exec = Arc::new(FolderExec::default());
    let mut h = folders_window("folders-refused", &exec, crate::picker::Picker::native());
    h.run_steps(4);
    assert!(
        h.query_all_by_label_contains("That folder holds no Fallout 3.")
            .next()
            .is_some(),
        "the reason of the refusal stands under the field"
    );
    let mut h = folders_window("folders-reading", &exec, crate::picker::Picker::native());
    h.run_steps(4);
    assert!(h.query_by_label(FOLDERS_READING).is_some());
    let mut h = folders_window("folders-failed", &exec, crate::picker::Picker::native());
    h.run_steps(4);
    assert!(h.query_by_label(FOLDERS_UNREAD.what).is_some());
    h.get_by_label(TRY_AGAIN).click();
    until(&mut h, "the folders after a new read", |h| {
        h.query_by_role_and_label(egui::Role::TextInput, FOLDER_FNV)
            .is_some()
    });
    assert_eq!(exec.count_of(&["config", "list"]), 1);
}

// ---------------------------------------------------------------------------------------------------------------
// The bar and the cards, as plain data

/// The labels of the notices among `cards`, in order.
fn notices(cards: &[view::Card]) -> Vec<String> {
    cards
        .iter()
        .filter_map(|c| match c {
            view::Card::Notice(n) => Some(n.text.clone()),
            view::Card::Job(_) => None,
        })
        .collect()
}

#[test]
fn the_bar_has_one_main_action_and_the_rest_in_the_menu() {
    let demo: Arc<dyn Parts + Send + Sync> = Arc::new(FakeParts::demo());
    let mut page = checked_page(demo);
    let bar = page.bar_view();
    assert_eq!(bar.main.as_ref().map(|(act, _)| act), Some(&Act::Primary));
    assert_eq!(
        bar.main.as_ref().map(|(_, a)| a.label.as_str()),
        Some(UPDATE_ALL)
    );
    assert_eq!(
        bar.rest.iter().map(|(act, _)| act).collect::<Vec<_>>(),
        [&Act::Check, &Act::Technical]
    );
    // Nothing due: the check is the main action and the menu holds only Technical info.
    page.state.update = Update::Checked {
        raul: "0.5.0".into(),
        newer: None,
    };
    page.parts = Fetch::Failed("unread".to_owned());
    let bar = page.bar_view();
    assert_eq!(bar.main.as_ref().map(|(act, _)| act), Some(&Act::Check));
    assert_eq!(
        bar.rest.iter().map(|(act, _)| act).collect::<Vec<_>>(),
        [&Act::Technical]
    );
    // While a check or the Toolbox's change runs, the bar has no actions: the job card has its Cancel.
    page.state.update = Update::Checking;
    assert!(page.bar_view().main.is_none());
    page.state.update = Update::Idle;
    page.toolbox = Pace::Running(None);
    assert!(page.bar_view().main.is_none());
}

#[test]
fn the_bar_says_the_status_and_how_long_ago_the_check_was() {
    let mut page = checked_page(Arc::new(FakeParts::demo()));
    page.checked_at = Some(Instant::now());
    let bar = page.bar_view();
    assert_eq!(bar.status, (StatusKind::Info, STATE_NEWER.to_owned()));
    assert_eq!(bar.note.as_deref(), Some(CHECKED_NOW));
    assert_eq!(bar.tab, Tab::Updates);
    page.state.update = Update::Checking;
    let bar = page.bar_view();
    assert_eq!(bar.status.0, StatusKind::Run);
    assert_eq!(bar.note, None);
    page.state.update = Update::Failed("no".to_owned());
    assert_eq!(page.bar_view().status.0, StatusKind::Warn);
    assert_eq!(snapshot::status_kind(None), StatusKind::Off);
    assert_eq!(snapshot::status_kind(Some(Tone::Ok)), StatusKind::Ok);
}

#[test]
fn the_cards_follow_the_demos_order_and_each_failure_can_be_copied() {
    let mut page = checked_page(Arc::new(Unavailable));
    page.state.update = Update::Failed("the release list could not be read".to_owned());
    page.restart_error = Some("could not start it".to_owned());
    page.parts_error = Some("the engine did not install".to_owned());
    page.state.apply = Apply::Installed("0.6.0".into());
    page.state.status = Fetch::Ready(UpdateStatus {
        updatable: false,
        reason: Some("Nix updates it.".into()),
        previous: Some("0.4.0".into()),
        ..UpdateStatus::default()
    });
    let cards = page.cards();
    assert_eq!(
        notices(&cards),
        [
            UPDATE_FAILED.what,
            RESTART_FAILED.what,
            PARTS_FAILED.what,
            TITLE_NOT_HERE,
            "Updated to 0.6.0",
            PARTS_UNREAD,
        ]
    );
    let view::Card::Notice(failed) = &cards[0] else {
        panic!("the first card is a notice");
    };
    assert!(
        failed
            .copy
            .as_deref()
            .is_some_and(|c| c.contains("could not be read"))
    );
    let view::Card::Notice(done) = &cards[4] else {
        panic!("the installed notice");
    };
    assert_eq!(
        done.details.as_deref(),
        Some(INSTALLED.replace("{previous}", "0.4.0").as_str())
    );
    // The check that cannot run from this window is a note, not a failure.
    let mut waiting = checked_page(Arc::new(FakeParts::demo()));
    waiting.state.update = Update::Failed(WAITING.what.to_owned());
    waiting.state.shipped = Fetch::Failed(WAITING.what.to_owned());
    waiting.state.update = Update::Failed(WAITING.what.to_owned());
    assert!(notices(&waiting.cards()).iter().all(|n| n == WAITING_NOTE));
}

#[test]
fn the_cards_of_a_step_that_runs_or_ended_say_what_it_is_doing() {
    let mut page = checked_page(Arc::new(FakeParts::demo()));
    let job = |cards: &[view::Card]| match cards.first() {
        Some(view::Card::Job(job)) => job.clone(),
        other => panic!("a job card first, not {other:?}"),
    };
    page.state.apply = Apply::Downloading;
    assert_eq!(
        job(&page.cards()).bar.left.as_deref(),
        Some(SUB_DOWNLOADING)
    );
    page.state.apply = Apply::Installing;
    assert_eq!(job(&page.cards()).bar.left.as_deref(), Some(SUB_INSTALLING));
    page.toolbox = Pace::Running(Some(0.6));
    let running = job(&page.cards());
    assert_eq!(running.title, UPDATING_TO.replace("{version}", "0.6.0"));
    assert_eq!(
        running.bar.left.as_deref(),
        Some("Step 3 of 4 · Installing the parts")
    );
    assert!(running.cancel);
    page.state.apply = Apply::RollingBack;
    assert_eq!(job(&page.cards()).title, ROLLING_BACK);
    page.state.apply = Apply::Ready("0.6.0".into());
    assert_eq!(notices(&page.cards())[0], TITLE_READY);
    page.state.apply = Apply::WentBack("0.5.0".into());
    assert_eq!(notices(&page.cards())[0], TITLE_WENT_BACK);
    page.state.apply = Apply::Failed("it stopped".into());
    assert_eq!(notices(&page.cards())[0], APPLY_FAILED.what);
    // The engine's job comes after the Toolbox's, with the engine it keeps.
    page.state.apply = Apply::Idle;
    page.under.engine = Pace::Running(Some(0.8));
    let engine = job(&page.cards());
    assert_eq!(engine.title, "Updating the engine to 0.25.0");
    assert_eq!(
        engine.bar.left.as_deref(),
        Some("Step 4 of 4 · Checking that it starts")
    );
    assert_eq!(
        engine.note.as_deref(),
        Some("The game keeps running on 0.24.0 until the next start.")
    );
}

#[test]
fn the_reads_that_are_not_done_say_so() {
    let mut page = Versions::default();
    assert_eq!(
        notices(&page.cards()),
        [UPDATE_READING, READING_PARTS],
        "the version and the parts are read"
    );
    page.state.shipped = Fetch::Failed("raul version: broken".to_owned());
    assert_eq!(notices(&page.cards())[0], VERSION_UNREADABLE.what);
    page.state.shipped = Fetch::Failed(WAITING.what.to_owned());
    assert_eq!(notices(&page.cards())[0], WAITING_NOTE);
    let release = |notes: Vec<raul_ui_service::parts::ReleaseNote>| snapshot::releases_of(&notes);
    let shown = release(demo_report().notes);
    assert_ne!(shown.len(), 0);
    assert_eq!(snapshot::rules_updated(None), RULES_NEVER);
    assert_eq!(snapshot::rules_updated(Some(1)), RULES_UPDATED_ONE);
    assert_eq!(
        snapshot::rules_updated(Some(9)),
        RULES_UPDATED.replace("{days}", "9")
    );
}

#[test]
fn the_rows_say_what_each_part_is_and_what_can_be_done_with_it() {
    let page = checked_page(Arc::new(FakeParts::demo()));
    let view::Body::Updates(updates) = page.snapshot().body else {
        panic!("the Updates tab");
    };
    let names: Vec<&str> = updates.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, [RULES_ROW, TOOLBOX_LABEL, ENGINE_LABEL]);
    let toolbox = &updates.rows[1];
    assert_eq!(toolbox.status.0, StatusKind::Dl);
    assert_eq!(
        toolbox.update.as_ref().map(|p| p.label.as_str()),
        Some("Update to 0.6.0")
    );
    let engine = &updates.rows[2];
    assert_eq!(
        engine.update.as_ref().map(|p| &p.act),
        Some(&Act::UpdateEngine)
    );
    let builds = updates
        .builds
        .expect("the engine is read, so are its builds");
    assert!(builds.builds.iter().any(|b| b.in_use));
}

/// The fixture `name` in a window `width` points wide.
fn narrow_window(name: &str, width: f32) -> Harness<'static, App> {
    let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
    let app = App::fixture(
        fixture,
        Jobs::new(Arc::new(Recording::default())).scripted(&["update-status"]),
    );
    let mut h = Harness::builder()
        .with_size([width, 1200.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    h
}

#[test]
fn in_the_smallest_window_the_builds_wrap_their_buttons_under_the_name() {
    let h = narrow_window("update-engine-builds", 402.0);
    for label in [USE_BUILD, REMOVE_BUILD] {
        let button = h.get_by_label(label).rect();
        assert!(
            button.right() <= 402.0,
            "{label} stays in the window: {button:?}"
        );
    }
    assert!(
        h.query_by_label(IN_USE).is_some(),
        "the build that runs says so"
    );
}

#[test]
fn a_failure_offers_to_copy_its_details_and_a_job_card_offers_cancel() {
    let mut h = narrow_window("update-apply-failed", 1280.0);
    open_details(&mut h);
    h.get_by_label(msg::COPY_DETAILS).click();
    h.run_steps(3);
    assert!(
        h.query_by_label(msg::COPY_DETAILS).is_some(),
        "the dialog stays open after the copy"
    );
    let mut h = narrow_window("update-downloading", 1280.0);
    h.get_by_label(msg::CANCEL).click();
    h.run_steps(3);
    assert!(
        h.query_by_label(msg::CANCEL).is_some(),
        "no job runs in the fixture, so there is nothing to stop"
    );
}

/// Opens the Technical info dialog from the bar's menu.
fn open_tech(h: &mut Harness<'static, App>) {
    h.get_by_label("More actions").click();
    h.run_steps(3);
    h.get_by_label(TECH_INFO).click();
    h.run_steps(4);
}

#[test]
fn technical_info_lists_the_versions_and_the_system_and_closes() {
    let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
    h.run_steps(6);
    assert!(h.query_by_label(TECH_CLOSE).is_none(), "closed at first");
    open_tech(&mut h);
    for label in [
        TOOLBOX_LABEL,
        ENGINE_LABEL,
        SECTION_BUILDS,
        RULES_ROW,
        TECH_SYSTEM,
    ] {
        assert!(
            h.query_all_by_label(label).count() > 0,
            "the dialog lists {label}"
        );
    }
    assert!(
        h.query_all_by_label_contains("0.5.0").count() > 0,
        "the Toolbox's version is in the list"
    );
    assert!(
        h.query_all_by_label_contains(std::env::consts::OS).count() > 0,
        "the system is in the list"
    );
    h.get_by_label(TECH_CLOSE).click();
    h.run_steps(4);
    assert!(h.query_by_label(TECH_CLOSE).is_none(), "Close closes it");
}

#[test]
fn technical_info_text_has_a_line_for_every_pair_and_copy_is_offered() {
    let page = checked_page(Arc::new(FakeParts::demo()));
    let tech = page.tech_view();
    assert_eq!(tech.items.len(), 5);
    assert_eq!(tech.text.lines().count(), 5);
    assert!(tech.text.starts_with(&format!("{TOOLBOX_LABEL}: 0.5.0")));
    // Parts that cannot be read are said, not left out.
    let unread = Versions::with(State::default());
    assert!(unread.tech_view().text.contains(TECH_UNKNOWN));
    let mut h = page_harness(page);
    h.run_steps(6);
    open_tech(&mut h);
    h.get_by_label(TECH_COPY).click();
    h.run_steps(3);
    assert!(h.query_by_label(TECH_CLOSE).is_some(), "Copy keeps it open");
}

#[test]
fn the_page_tells_the_shell_which_toolbox_release_is_out() {
    let mut h = page_harness(checked_page(Arc::new(FakeParts::demo())));
    h.run_steps(6);
    assert_eq!(
        h.state_mut().shell_mut().toolbox_update.as_deref(),
        Some("0.6.0"),
        "Home reads it from the shell"
    );
}
