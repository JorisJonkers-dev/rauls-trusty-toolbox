// SPDX-License-Identifier: GPL-3.0-only
//! The shell, driven headless with `egui_kittest` (no window, no GPU): routing, the sidebar, Play, the dialogs and
//! the narrow layout.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::catalogue as msg;
use raul_gui::jobs::Jobs;
use raul_gui::pages::versions::{CHECK_AGAIN, TOOLBOX_LABEL};
use raul_gui::shell::App;
use raul_gui::ui::top_bar;
use raul_testkit::{covers, ids};
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::{Exec, Output};
use std::sync::{Arc, Mutex};

/// Answers every command with success and an empty report.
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

fn app() -> App {
    App::new(Jobs::new(Arc::new(Quiet)).scripted(&[
        "config-list",
        "config-get",
        "config-set",
        "config-unset",
        "update-check",
        "update-status",
        "update-download",
        "update-install",
        "update-rollback",
    ]))
}

fn harness(width: f32, app: App) -> Harness<'static, App> {
    Harness::builder()
        .with_size([width, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        })
}

/// The text "Copy details" put on the clipboard: steps the frames after a click until one carries a copy, since a
/// frame's output is replaced by the next frame's.
fn copied<S>(h: &mut Harness<'_, S>) -> Option<String> {
    for _ in 0..8 {
        h.step();
        let found = h
            .output()
            .platform_output
            .commands
            .iter()
            .find_map(|c| match c {
                egui::OutputCommand::CopyText(text) => Some(text.clone()),
                _ => None,
            });
        if found.is_some() {
            return found;
        }
    }
    None
}

#[test]
fn the_shell_opens_on_home_with_the_six_pages_in_the_sidebar() {
    let h = harness(1280.0, app());
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    for title in [
        msg::PAGE_HOME,
        msg::PAGE_MODS,
        msg::PAGE_LOAD_ORDER,
        msg::PAGE_LOD,
        msg::PAGE_VERSIONS,
        msg::PAGE_DOCTOR,
        msg::PAGE_SETTINGS,
    ] {
        assert!(h.query_all_by_label(title).count() >= 1, "{title}");
    }
    assert!(h.query_by_label(msg::BRAND).is_some());
    assert!(h.query_by_label(msg::READY).is_some());
}

/// Holds every answer back until the gate opens.
#[derive(Default)]
struct Gated {
    open: Mutex<bool>,
    opened: std::sync::Condvar,
}

impl Gated {
    fn open(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }
}

impl Exec for Gated {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        let guard = self.open.lock().unwrap();
        drop(self.opened.wait_while(guard, |open| !*open).unwrap());
        // Home reads the settings first: a New Vegas folder (or the first run's setup opens) and an Instance folder that exists,
        // so its reads run.
        if args.iter().any(|a| a == "config") && args.iter().any(|a| a == "list") {
            return Ok(Output {
                code: Some(0),
                stdout: r#"{"contract":"raul-config","file":"","entries":[{"key":"game.newvegas","value":"/"},{"key":"instance","value":"/"}]}"#
                    .into(),
                stderr: String::new(),
            });
        }
        // Home reads the load order's errors from the Doctor report: one error, so the Load order item gets its badge
        // with the answer.
        if args.iter().any(|a| a == "doctor") {
            return Ok(Output {
                code: Some(0),
                stdout: r#"{"findings":[{"severity":"error","code":"loadorder.master"}]}"#.into(),
                stderr: String::new(),
            });
        }
        Quiet.run(args)
    }
}

/// The window at Home while its first read still waits for `gate`, so the Load order item has no badge yet, and the
/// rectangle of the Mods item below it.
fn home_still_reading(gate: &Arc<Gated>) -> (Harness<'static, App>, egui::Rect) {
    // The doctor is a job the app runs in process unless it is scripted, so it goes to the gate's answer.
    let jobs = Jobs::new(gate.clone()).scripted(&["config-list", "doctor"]);
    let mut h = harness(1280.0, App::new(jobs));
    h.run_steps(4);
    let order = side_item(&h, msg::PAGE_LOAD_ORDER);
    assert!(!has_badge(&h, order), "no badge before the read answers");
    let mods = side_item(&h, msg::PAGE_MODS);
    (h, mods)
}

/// The sidebar's item called `title`: the one at the left edge.
fn side_item(h: &Harness<'_, App>, title: &str) -> egui::Rect {
    h.query_all_by_label(title)
        .map(|n| n.rect())
        .find(|r| r.right() < 260.0)
        .unwrap_or_else(|| panic!("{title} is in the sidebar"))
}

/// Whether an attention dot (a warning or a problem) is drawn inside the sidebar item `item`.
fn has_badge(h: &Harness<'_, App>, item: egui::Rect) -> bool {
    h.query_all_by_role(egui::Role::Image).any(|n| {
        let words = n.accesskit_node().label().unwrap_or_default();
        (words.contains("warning") || words.contains("problem")) && item.contains_rect(n.rect())
    })
}

#[test]
fn a_badge_that_appears_during_a_press_does_not_lose_the_click_on_an_item_below_it() {
    let gate = Arc::new(Gated::default());
    let (mut h, mods) = home_still_reading(&gate);
    let button = |pressed| egui::Event::PointerButton {
        pos: mods.center(),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    h.hover_at(mods.center());
    h.step();
    h.event(button(true));
    h.step();
    // Home's answers arrive while the button is down. The release is the frame the click lands on the item below; the
    // answers that show the badge follow it, however many frames they take.
    gate.open();
    assert!(
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10))
    );
    h.step();
    h.event(button(false));
    h.step();
    assert_eq!(h.state().view(), View::Page(PageId::Mods));
    let order = side_item(&h, msg::PAGE_LOAD_ORDER);
    for _ in 0..10 {
        if has_badge(&h, order) {
            break;
        }
        let _ = h
            .state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10));
        h.step();
    }
    assert!(has_badge(&h, order), "the badge came after the release");
}

#[test]
fn a_badge_that_appears_keeps_the_keyboard_focus_on_the_item_below_it() {
    let gate = Arc::new(Gated::default());
    let (mut h, mods) = home_still_reading(&gate);
    h.query_all_by_label(msg::PAGE_MODS)
        .find(|n| n.rect() == mods)
        .unwrap()
        .focus();
    h.run_steps(2);
    gate.open();
    assert!(
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10))
    );
    // The badge's answers come in several rounds of jobs, each started by the frame after the last one answered.
    for _ in 0..10 {
        let _ = h
            .state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10));
        h.step();
    }
    let order = side_item(&h, msg::PAGE_LOAD_ORDER);
    assert!(has_badge(&h, order), "the badge is there");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().view(), View::Page(PageId::Mods));
}

#[test]
fn number_keys_open_the_pages_in_order() {
    covers(&[ids::gui::shell::NUMBER_KEYS]);
    let mut h = harness(1280.0, app());
    let keys = [
        egui::Key::Num1,
        egui::Key::Num2,
        egui::Key::Num3,
        egui::Key::Num4,
        egui::Key::Num5,
        egui::Key::Num6,
        egui::Key::Num7,
        egui::Key::Num8,
        egui::Key::Num9,
        egui::Key::Num0,
    ];
    for page in PageId::ALL.into_iter().rev() {
        let Some(digit) = page.key() else {
            continue;
        };
        let key = keys[if digit == 0 {
            9
        } else {
            usize::from(digit) - 1
        }];
        h.key_press(key);
        // A page that opens starts its reads, which keep repainting while they run: a fixed number of frames is
        // enough to see the page change, and `run` would wait for the reads to settle.
        h.run_steps(8);
        assert_eq!(h.state().view(), View::Page(page));
    }
}

#[test]
fn a_sidebar_entry_opens_its_page() {
    let mut h = harness(1280.0, app());
    h.get_all_by_label(msg::PAGE_LOD).next().unwrap().click();
    h.run_steps(8);
    assert_eq!(h.state().view(), View::Page(PageId::Lod));
}

/// Answers `version` and records every command that ran.
struct Versions {
    calls: Mutex<Vec<Vec<String>>>,
}

impl Exec for Versions {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let stdout = match args.first().map(String::as_str) {
            Some("version") => r#"{"raul":"0.2.0"}"#.to_owned(),
            Some("update") if args.get(1).map(String::as_str) == Some("status") => {
                r#"{"current":"0.2.0","status":{"updatable":true,"reason":null,"staged":null,"previous":null}}"#
                    .to_owned()
            }
            Some("update") => r#"{"current":"0.2.0","newer":null}"#.to_owned(),
            _ => "{}".to_owned(),
        };
        Ok(Output {
            code: Some(0),
            stdout,
            stderr: String::new(),
        })
    }
}

#[test]
fn the_update_button_sits_beside_the_version_and_starts_the_check() {
    let exec = Arc::new(Versions {
        calls: Mutex::new(Vec::new()),
    });
    let mut app = App::new(Jobs::new(exec.clone()).scripted(&[
        "version",
        "update-check",
        "update-status",
        "update-download",
        "update-install",
        "update-rollback",
    ]));
    app.open(View::Page(PageId::Versions));
    let mut h = harness(1280.0, app);
    // The version is read once, and nothing reaches the network before a click.
    let seen = |h: &mut Harness<'static, App>, command: &str| -> bool {
        for _ in 0..200 {
            h.run_steps(2);
            if exec.calls.lock().unwrap().iter().any(|c| c[0] == command) {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        false
    };
    assert!(seen(&mut h, "version"), "the version is read");
    assert!(
        !exec
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c[0] == "update" && c.get(1).is_some_and(|w| w != "status")),
        "nothing reaches the network before a click (the status is read from this machine only)"
    );
    // The call is made before its answer is drawn: give the page the frames to show it.
    // This program is built from the source tree: its version shows as a development build, with the commit.
    let shown = raul_core::build_info::label_for(
        "0.2.0",
        raul_core::build_info::development(),
        raul_core::build_info::commit(),
    );
    for _ in 0..200 {
        h.run_steps(2);
        if h.query_all_by_label_contains(&shown).next().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        h.query_all_by_label(TOOLBOX_LABEL).next().is_some()
            && h.query_all_by_label_contains(&shown).next().is_some(),
        "the Toolbox's own version is plain text, as a development build says it"
    );
    for tool in ["nvmod-rs", "lodwright-rs", "ttwright-rs"] {
        assert!(
            h.query_by_label_contains(tool).is_none(),
            "{tool} is a Component version and is not shown"
        );
    }
    let button = h.get_by_role_and_label(egui::accesskit::Role::Button, CHECK_AGAIN);
    button.click();
    // Wait for the check itself: other `update` words (the install's status) may be read first, and the call is made
    // on a worker thread, so on a slow machine it can arrive after the first one.
    let check = vec!["update".to_owned(), "check".to_owned(), "--json".to_owned()];
    let mut started = false;
    for _ in 0..300 {
        h.run_steps(2);
        if exec.calls.lock().unwrap().contains(&check) {
            started = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        started,
        "Check for updates runs `raul update check`: {:?}",
        exec.calls.lock().unwrap()
    );
}

#[test]
fn play_with_a_game_asks_home_to_start_it() {
    let mut app = app();
    app.shell_mut().new_vegas = Some("/games/New Vegas".into());
    app.open(View::Page(PageId::Versions));
    let mut h = harness(1280.0, app);
    h.get_by_label(msg::PLAY).click();
    // Home reads the setup on threads, so the frames to settle depend on the runner: wait for the reads, not frames.
    h.run_steps(4);
    assert!(
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10))
    );
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    // Home has the press now. The game folder is known, but in this fixture the setup is not complete, so Home
    // says on the page what is missing instead of opening a dialog, and that is not the game folder.
    assert!(h.state().dialogs().current().is_none());
    assert!(h.query_by_label("Play stopped: 1 check failed").is_some());
}

/// About is no longer in the status bar: the palette opens it.
fn open_about(h: &mut Harness<'_, App>) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run_steps(3);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text(msg::ABOUT);
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
}

#[test]
fn about_lists_inter_and_esc_closes_it() {
    let mut h = harness(1280.0, app());
    open_about(&mut h);
    let body = h.state().dialogs().current().unwrap().body.join("\n");
    assert!(body.contains("Inter") && body.contains("OFL-1.1"), "{body}");
    assert!(
        body.contains(&format!(
            "{} {}",
            msg::ABOUT_VERSION,
            raul_core::build_info::label()
        )),
        "About names the Toolbox's own version: {body}"
    );
    assert!(
        body.contains("local development build, commit "),
        "a build from a checkout says so in About, with its commit: {body}"
    );
    assert!(
        !body.contains("nv-rs ") && !body.contains("loot-rs") && !body.contains("known"),
        "About names no Component version and no release check's set: {body}"
    );
    h.key_press(egui::Key::Escape);
    h.run();
    assert!(!h.state().dialogs().is_open());
}

#[test]
fn keys_do_nothing_while_a_dialog_is_open() {
    let mut h = harness(1280.0, app());
    open_about(&mut h);
    h.key_press(egui::Key::Num3);
    h.run();
    assert_eq!(h.state().view(), View::Page(PageId::Home));
}

#[test]
fn a_narrow_window_puts_the_pages_in_a_bar_without_group_labels() {
    let h = harness(600.0, app());
    for title in [msg::PAGE_HOME, msg::PAGE_SETTINGS] {
        assert!(h.query_all_by_label(title).count() >= 1, "{title}");
    }
    assert!(
        h.query_by_label(&msg::GROUP_SYSTEM.to_uppercase())
            .is_none()
    );
    let wide = harness(1280.0, app());
    assert!(
        wide.query_by_label(&msg::GROUP_SYSTEM.to_uppercase())
            .is_some()
    );
}

#[test]
fn a_page_can_ask_the_shell_to_open_another_view() {
    let mut app = app();
    app.shell_mut().go_to = Some(View::Page(PageId::LoadOrder));
    let mut h = harness(1280.0, app);
    h.run();
    assert_eq!(h.state().view(), View::Page(PageId::LoadOrder));
}

#[test]
fn an_error_block_offers_copy_details_and_puts_the_fixed_text_on_the_clipboard() {
    let e = msg::PLAY_NO_GAME;
    let mut h = Harness::builder()
        .with_size([600.0, 300.0])
        .with_context_setup(raul_gui::set_up)
        .build_ui(|ui| {
            let t = raul_gui::theme::DARK;
            raul_gui::shell::error_widget(ui, &t, "Starting the game", e.what, e.detail);
        });
    h.run();
    assert!(h.query_by_label(msg::COPY_DETAILS).is_some());
    assert!(h.query_by_label(e.what).is_some());
    assert!(h.query_by_label(e.detail).is_some());
    h.get_by_label(msg::COPY_DETAILS).click();
    let text = copied(&mut h).expect("Copy details put the text on the clipboard");
    let expected = format!(
        "What: Starting the game\nError: {}\nDetail:\n{}\nraul: {}\nSystem: {} {}\n",
        e.what,
        e.detail,
        raul_core::build_info::label(),
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    assert_eq!(text, expected);
}

#[test]
fn a_blocked_play_dialog_can_copy_its_details() {
    // The top bar's Play is off without a game; the palette's Play still explains why.
    let mut h = harness(1280.0, app());
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run_steps(3);
    h.get_by_role(egui::accesskit::Role::SearchInput)
        .type_text(msg::PLAY);
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(4);
    assert!(h.query_all_by_label(msg::COPY_DETAILS).next().is_some());
    h.get_all_by_label(msg::COPY_DETAILS)
        .last()
        .expect("a Copy details button")
        .click();
    let text = copied(&mut h).expect("the dialog put its details on the clipboard");
    assert!(text.starts_with("What: "), "{text}");
    assert!(text.contains("\nError: "), "{text}");
    assert!(text.contains("\nDetail:\n"), "{text}");
    assert!(
        text.contains(&format!("raul: {}", raul_core::build_info::label())),
        "{text}"
    );
}

#[test]
fn a_failed_status_line_can_copy_its_details() {
    let mut app = app();
    app.shell_mut().status = Some(msg::STATUS_FAILED.what.into());
    app.shell_mut().status_error = Some(msg::STATUS_FAILED);
    let mut h = harness(1280.0, app);
    h.run();
    h.get_all_by_label(msg::COPY_DETAILS)
        .last()
        .expect("a Copy details button")
        .click();
    let text = copied(&mut h).expect("the status line put its details on the clipboard");
    assert!(text.contains("System: "), "{text}");
}

#[test]
fn raul_speaks_in_his_own_colour_with_the_line_given() {
    let h = Harness::builder()
        .with_size([600.0, 100.0])
        .with_context_setup(raul_gui::set_up)
        .build_ui(|ui| raul_gui::shell::raul_line(ui, &raul_gui::theme::DARK, msg::RAUL_HOME));
    assert!(h.query_by_label(msg::RAUL_HOME).is_some());
    assert!(h.query_by_label(&msg::RAUL.to_uppercase()).is_some());
}

#[test]
fn helpers_draw_a_command_and_a_section_label() {
    let h = Harness::builder()
        .with_size([600.0, 200.0])
        .with_context_setup(raul_gui::set_up)
        .build_ui(|ui| {
            let t = raul_gui::theme::DARK;
            raul_gui::shell::section_label(ui, &t, "Masterlist", true);
            raul_gui::shell::command_line(ui, &t, "raul sort --apply");
            ui.add(raul_gui::shell::danger_button(&t, "Remove"));
            raul_gui::shell::hairline(ui, &t);
        });
    assert!(h.query_by_label("MASTERLIST").is_some());
    assert!(h.query_by_label("raul sort --apply").is_some());
    assert!(h.query_by_label("Remove").is_some());
}

/// Answers `config get instance` with the Instance it holds, and `config set` by changing it.
struct Config {
    instance: std::sync::Mutex<Option<String>>,
    calls: std::sync::Mutex<Vec<Vec<String>>>,
}

impl Exec for Config {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let mut instance = self.instance.lock().unwrap();
        if args.get(1).map(String::as_str) == Some("set") {
            *instance = Some("/synthetic/second/instance".into());
        }
        let doc = serde_json::json!({
            "schema_version": 1,
            "contract": "raul-config",
            "file": "/synthetic/config.toml",
            "entries": [{ "key": "instance", "value": *instance, "read_only": true }],
            "error": null,
        });
        Ok(Output {
            code: Some(0),
            stdout: doc.to_string(),
            stderr: String::new(),
        })
    }
}

#[test]
fn the_shell_reads_the_instance_at_start_and_after_a_config_change() {
    let exec = Arc::new(Config {
        instance: std::sync::Mutex::new(Some("/synthetic/instance".into())),
        calls: std::sync::Mutex::new(Vec::new()),
    });
    let mut app = App::new(Jobs::new(exec.clone()).scripted(&[
        "version",
        "update-check",
        "update-status",
        "update-download",
        "update-install",
        "update-rollback",
    ]));
    // A window on Home of a machine that has left setup: the Instance is read outside setup (a first run opens the
    // wizard, which reads none until it is left).
    app.shell_mut().setup = raul_gui::pages::SetupOffer::Left;
    app.open(View::Page(PageId::Home));
    let mut h = harness(1280.0, app);
    let settle = |h: &mut Harness<'static, App>| {
        // A finishing job asks for a repaint, so how many frames it takes to settle varies with timing; run a fixed
        // number instead of asserting that the page settles within four.
        for _ in 0..3 {
            h.run_steps(6);
            assert!(
                h.state_mut()
                    .wait_for_jobs(std::time::Duration::from_secs(10))
            );
        }
        h.run_steps(6);
    };
    settle(&mut h);
    assert_eq!(
        h.state_mut().shell_mut().instance.as_deref(),
        Some("/synthetic/instance")
    );
    assert_eq!(
        exec.calls.lock().unwrap()[0],
        ["config", "get", "instance", "--json"]
    );
    let set = raul_ui_service::registry::command("config-set").unwrap();
    h.state_mut()
        .start_job(set, vec!["storage.root".into(), "/synthetic/second".into()])
        .unwrap();
    settle(&mut h);
    assert_eq!(
        h.state_mut().shell_mut().instance.as_deref(),
        Some("/synthetic/second/instance")
    );
    let gets = exec
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c[1] == "get")
        .count();
    assert_eq!(gets, 2, "one lookup at start and one after the change");
}

#[test]
fn only_a_raul_config_document_names_the_instance() {
    use raul_gui::shell::instance_of;
    let doc = |value: &str| {
        format!(
            r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{{"key":"instance","value":{value},"read_only":true}}],"error":null}}"#
        )
    };
    assert_eq!(instance_of(&doc(r#""/i""#)), Some(Some("/i".into())));
    assert_eq!(instance_of(&doc("null")), Some(None));
    assert_eq!(instance_of("{}"), None);
    assert_eq!(
        instance_of(&doc(r#""/i""#).replace("\"error\":null", "\"error\":\"no config\"")),
        None,
        "a document with an error names nothing"
    );
    assert_eq!(instance_of("not json"), None);
    assert_eq!(
        instance_of(&doc(r#""/i""#).replace("\"schema_version\":1", "\"schema_version\":2")),
        None
    );
}

/// A second profile, so the menu has something to switch to.
fn with_two_profiles() -> App {
    let mut app = app();
    app.profiles_mut()
        .create("Hardcore", "hardcore".to_owned())
        .expect("a new name");
    app.profiles_mut().switch("default");
    app
}

#[test]
fn the_top_bar_shows_the_profile_chip_and_its_menu_switches_profiles() {
    let mut h = harness(1280.0, with_two_profiles());
    h.run_steps(4);
    h.get_all_by_label_contains("Profile Default")
        .next()
        .unwrap()
        .click();
    h.run_steps(4);
    // The profiles, the active one checked, then the four actions.
    assert!(h.query_by_label("Hardcore").is_some());
    assert!(h.query_by_label("New profile\u{2026}").is_some());
    // The menu holds its items while the window's first reads run; a click on a held item does nothing.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h
        .query_by_label("Hardcore")
        .is_none_or(|n| n.accesskit_node().is_disabled())
        && std::time::Instant::now() < deadline
    {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.get_by_label("Hardcore").click();
    // The switch is written by a job: wait for it with a deadline rather than a count of frames, which a busy runner
    // outruns.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while h.state().profiles().active().name != "Hardcore" && std::time::Instant::now() < deadline {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(h.state().profiles().active().name, "Hardcore");
    assert!(
        h.query_by_label("Switched to Hardcore: mods, load order, settings, LOD and tests")
            .is_none(),
        "a switch shows no toast, as in the demo"
    );
    assert!(h.query_by_label_contains("Profile Hardcore").is_some());
}

#[test]
fn every_page_header_but_homes_carries_the_profile_chip() {
    let mut h = harness(1280.0, app());
    h.run_steps(4);
    // Home: the top bar's chip only.
    assert_eq!(h.query_all_by_label_contains("Profile Default").count(), 1);
    h.get_all_by_label(msg::PAGE_MODS).next().unwrap().click();
    h.run_steps(8);
    // The Installed page does not repeat the Profile picker: the top bar's chip is the only one.
    assert_eq!(h.query_all_by_label_contains("Profile Default").count(), 1);
}

#[test]
fn an_appearance_change_survives_a_restart_of_the_window() {
    use raul_gui::store::Store;
    let dir = std::env::temp_dir().join(format!("raul-restart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("state.json");
    let settings = || {
        let fixture = raul_gui::pages::settings::fixtures()
            .into_iter()
            .find(|f| f.name == "full")
            .unwrap();
        App::fixture(fixture, Jobs::new(Arc::new(Quiet)))
    };
    let mut first = Harness::builder()
        .with_size([1280.0, 1800.0])
        .build_eframe(|cc| settings().with_store(Store::at(file.clone()), &cc.egui_ctx));
    first.run_steps(8);
    // Appearance is a group of the More tab, open as the demo has it.
    first.get_by_role_and_label(egui::Role::Tab, "More").click();
    first.run_steps(8);
    first
        .get_by_role_and_label(
            egui::Role::Switch,
            raul_gui::pages::settings::LABEL_LARGER_TEXT,
        )
        .click();
    first.run_steps(4);
    assert!(raul_gui::theme::display(&first.ctx).larger_text);
    drop(first);
    let second = Harness::builder()
        .with_size([1280.0, 1800.0])
        .build_eframe(|cc| settings().with_store(Store::at(file.clone()), &cc.egui_ctx));
    assert_eq!(
        raul_gui::theme::display(&second.ctx),
        raul_gui::theme::Display {
            larger_text: true,
            ..Default::default()
        }
    );
}

/// The app showing the fixture `name` of the page `slug`, drawn once.
fn fixture_app(slug: &str, name: &str) -> Harness<'static, App> {
    let fixture = raul_gui::pages::fixtures()
        .into_iter()
        .find(|f| f.page.view().slug() == slug && f.name == name)
        .unwrap_or_else(|| panic!("no fixture {slug}-{name}"));
    let mut h = harness(1280.0, App::fixture(fixture, Jobs::new(Arc::new(Quiet))));
    h.run_steps(8);
    h
}

#[test]
fn the_sidebar_dots_come_from_what_each_page_knows() {
    // LOD: never built, or out of date, is one warning; a current LOD has none.
    let h = fixture_app("lod", "never-built");
    assert!(
        has_badge(&h, side_item(&h, msg::PAGE_LOD)),
        "LOD never built has a dot"
    );
    let h = fixture_app("lod", "far-current");
    assert!(
        !has_badge(&h, side_item(&h, msg::PAGE_LOD)),
        "a current LOD has none"
    );
    // Installed: what needs attention, as in the demo.
    let h = fixture_app("mods", "listed");
    assert!(
        !has_badge(&h, side_item(&h, msg::PAGE_MODS)),
        "nothing needs attention"
    );
    // System: a warning that says why, only once a newer release is known.
    let h = fixture_app("versions", "update-available");
    assert!(
        h.query_all_by_label_contains(raul_gui::shell::nav::WHY_UPDATE)
            .next()
            .is_some(),
        "the update dot shows"
    );
    let h = fixture_app("versions", "up-to-date");
    assert!(
        h.query_all_by_label_contains(raul_gui::shell::nav::WHY_UPDATE)
            .next()
            .is_none()
    );
}

#[test]
fn search_is_one_button_that_opens_the_palette_and_every_top_bar_control_has_a_name() {
    let mut h = harness(1280.0, app());
    h.run_steps(4);
    for name in [top_bar::SEARCH, msg::PLAY, top_bar::BACK, top_bar::FORWARD] {
        assert!(
            h.query_all_by_label(name).next().is_some(),
            "{name} has an accessible name"
        );
    }
    h.get_by_label(top_bar::SEARCH).click();
    h.run_steps(3);
    assert!(
        h.query_by_role(egui::accesskit::Role::SearchInput)
            .is_some(),
        "the palette opened"
    );
}

#[test]
fn both_install_buttons_offer_the_archives_of_the_home_folder_of_the_window() {
    use egui_kittest::kittest::NodeT;
    let home = nvmod_testkit::TempDir::new("install-buttons-home");
    let downloads = home.path().join("Downloads");
    std::fs::create_dir_all(&downloads).unwrap();
    std::fs::write(downloads.join("Only here.zip"), b"x").unwrap();
    // The floating bar's button opens the dialog; with no Mods, the button of the empty list opens it too.
    for fixture in ["listed", "empty"] {
        let mut h = fixture_app("mods", fixture);
        h.state_mut().shell_mut().home = Some(home.path().to_path_buf());
        assert!(h.query_by_label_contains("Only here.zip").is_none());
        h.get_all_by_label(raul_gui::pages::mods_install::INSTALL)
            .find(|n| !n.accesskit_node().is_disabled())
            .expect("an Install button that can be pressed")
            .click();
        // The archives are looked for on a thread of their own: wait for what it found.
        for _ in 0..200 {
            h.run_steps(2);
            if h.query_by_label_contains("Only here.zip").is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            h.query_by_label_contains("Only here.zip").is_some(),
            "{fixture}"
        );
    }
}

#[test]
fn every_page_is_reached_from_its_sidebar_item() {
    let mut h = harness(1280.0, app());
    h.run_steps(4);
    for page in PageId::ALL {
        let title = raul_gui::shell::nav::page_title(page);
        h.query_all_by_role_and_label(egui::Role::Button, title)
            .find(|n| n.rect().right() <= raul_gui::shell::frame::SIDEBAR_W)
            .unwrap_or_else(|| panic!("{title} is in the sidebar"))
            .click();
        h.run_steps(6);
        assert_eq!(h.state().view(), View::Page(page), "{title}");
    }
}

#[test]
fn back_and_forward_return_through_the_pages_by_button_and_by_alt_and_the_arrows() {
    let mut h = harness(1280.0, app());
    h.run_steps(4);
    let back = |h: &Harness<'_, App>| h.get_by_label(top_bar::BACK).accesskit_node().is_disabled();
    assert!(back(&h), "nowhere to go back to at first");
    for key in [egui::Key::Num2, egui::Key::Num3] {
        h.key_press(key);
        h.run_steps(6);
    }
    let third = h.state().view();
    h.get_by_label(top_bar::BACK).click();
    h.run_steps(6);
    let second = h.state().view();
    assert_ne!(second, third);
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowLeft);
    h.run_steps(6);
    assert_eq!(h.state().view(), View::Page(PageId::Home));
    assert!(back(&h), "Home was the first page");
    h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowRight);
    h.run_steps(6);
    assert_eq!(h.state().view(), second);
    h.get_by_label(top_bar::FORWARD).click();
    h.run_steps(6);
    assert_eq!(h.state().view(), third);
}

#[test]
fn the_profile_chip_opens_the_menu_and_says_so() {
    let mut h = harness(1280.0, with_two_profiles());
    h.run_steps(4);
    let chip = |h: &Harness<'_, App>| {
        h.get_by_role_and_label(egui::Role::Button, "Profile Default")
            .accesskit_node()
            .data()
            .is_expanded()
    };
    assert_eq!(chip(&h), Some(false));
    h.get_by_role_and_label(egui::Role::Button, "Profile Default")
        .click();
    h.run_steps(4);
    assert!(h.query_by_label("Hardcore").is_some(), "the menu is open");
    assert_eq!(chip(&h), Some(true), "the chip says its menu is open");
}
