// SPDX-License-Identifier: GPL-3.0-only
//! Home's behaviour: what it shows for each state of the reads, the checks and the game, and what its buttons do.

use super::*;
use crate::jobs::Jobs;
use crate::pages::mods_test::TESTING_NOW;
use crate::shell::App;
use crate::ui::status::Kind as StatusKind;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_testkit::{covers, ids};
use raul_ui_service::{Exec, Output, registry};
use std::sync::{Arc, Mutex};

use crate::pages::parts::rec_snack::{
    HIDDEN_TOAST as NOT_NOW_TOAST, NOT_NOW, REVERT as REVERT_STABLE, RUN as RUN_STABILITY_TEST,
};

/// Whether the state hero says `words` in what it reads under its title.
fn hero_says(h: &Harness<'static, App>, words: &str) -> bool {
    h.query_all_by_role(egui::Role::Status).any(|n| {
        n.accesskit_node()
            .description()
            .is_some_and(|d| d.contains(words))
    })
}

const RUN_FAILED_PROBE: &str = "the game is not running";

#[derive(Default)]
struct Recording {
    calls: Mutex<Vec<Vec<String>>>,
    /// What every call answers; `None` is a success.
    answer: Mutex<Option<Result<Output, String>>>,
}

impl Exec for Recording {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        if let Some(answer) = self.answer.lock().unwrap().clone() {
            return answer;
        }
        Ok(Output {
            code: Some(0),
            stdout: String::new(),
            stderr: String::new(),
        })
    }
}

fn harness(name: &str, exec: Arc<Recording>) -> Harness<'static, App> {
    let fixture = fixtures().into_iter().find(|f| f.name == name).unwrap();
    let app = App::fixture(fixture, Jobs::new(exec));
    Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
}

#[test]
fn play_runs_the_game_through_raul_run_or_says_it_cannot_yet() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("ready", exec.clone());
    h.run();
    h.get_by_label(msg::PLAY).click();
    for _ in 0..100 {
        h.run_steps(2);
        if !exec.calls.lock().unwrap().is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let waiting = registry::command("run").is_some_and(|c| c.awaits.is_some());
    let calls = exec.calls.lock().unwrap().clone();
    if waiting {
        assert!(calls.is_empty(), "a waiting command is never started");
        assert!(
            h.query_by_label(super::super::shared::WAITING.what)
                .is_some()
        );
    } else {
        assert_eq!(
            calls[0],
            [
                "run",
                "nv-rs",
                "--instance",
                "/users/player/raul-storage/instance",
                "--json"
            ]
        );
    }
}

#[test]
fn the_top_bar_says_starting_and_offers_no_play_while_raul_run_is_on_its_way() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("starting", exec.clone());
    // The busy Play turns while the run is on its way, so the window does not settle.
    h.run_steps(6);
    // A busy button's dots stand for the ellipsis, so its name is the word alone.
    assert!(
        h.query_all_by_label(PLAY_STARTING.trim_end_matches('\u{2026}'))
            .any(|n| n.rect().bottom() <= crate::ui::top_bar::ROW_H),
        "the top bar says the game is starting"
    );
    assert!(
        h.query_by_label("Play").is_none(),
        "Play would start nothing while the run is on its way, so it is not offered"
    );
    assert_eq!(runs(&exec), 0, "no game was started by looking at it");
}

fn click_stop(name_answer: Option<Result<Output, String>>) -> (Vec<Vec<String>>, bool, bool) {
    let exec = Arc::new(Recording::default());
    *exec.answer.lock().unwrap() = name_answer;
    let mut h = harness("started", exec.clone());
    h.run();
    h.state_mut().shell_mut().stop_requested = true;
    for _ in 0..100 {
        h.run_steps(2);
        if !exec.calls.lock().unwrap().is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // The answer arrives on a worker thread: wait for the page to show it rather than
    // assuming a fixed number of frames is enough on a slow machine.
    for _ in 0..200 {
        h.run_steps(2);
        if h.query_by_label(STOP_ASKED_STATUS).is_some()
            || h.query_by_label(RUN_FAILED_PROBE).is_some()
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let calls = exec.calls.lock().unwrap().clone();
    let asked = h.query_by_label(STOP_ASKED_STATUS).is_some();
    let failed = h.query_by_label(RUN_FAILED_PROBE).is_some();
    (calls, asked, failed)
}

#[test]
fn stop_asks_the_running_game_to_stop_through_raul_run_stop() {
    let (calls, asked, _) = click_stop(None);
    let waiting = registry::command("run-stop").is_some_and(|c| c.awaits.is_some());
    if !waiting {
        assert_eq!(
            calls[0],
            [
                "run",
                "--stop",
                "--instance",
                "/users/player/raul-storage/instance",
                "--profile",
                "Default",
                "--json"
            ]
        );
        assert!(asked, "the status says the game was asked to stop");
    }
}

#[test]
fn a_refused_or_failed_stop_is_shown_as_a_failed_launch() {
    let refused = Output {
        code: Some(1),
        stdout: String::new(),
        stderr: RUN_FAILED_PROBE.to_owned(),
    };
    let (_, asked, _) = click_stop(Some(Ok(refused)));
    assert!(!asked);
    let (_, asked, _) = click_stop(Some(Err(RUN_FAILED_PROBE.to_owned())));
    assert!(!asked);
}

#[test]
fn a_blocked_play_explains_on_the_page_and_its_fix_opens_the_owning_page() {
    covers(&[ids::gui::pages::PLAY_BLOCKED]);
    let exec = Arc::new(Recording::default());
    let mut h = harness("no-storage", exec.clone());
    h.run();
    h.get_by_label(msg::PLAY).click();
    h.run();
    assert!(h.state().dialogs().current().is_none(), "no dialog opens");
    assert!(h.query_by_label("Play stopped: 1 check failed").is_some());
    assert!(h.query_by_label(CHECK_AGAIN).is_some());
    assert!(h.query_by_label(STATE_STOPPED).is_some());
    h.get_all_by_label(FIX).last().unwrap().click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Settings));
    assert!(
        exec.calls.lock().unwrap().iter().all(|c| c[0] != "run"),
        "the game was not started"
    );
}

#[test]
fn a_play_stopped_by_two_checks_lists_both_and_counts_them() {
    covers(&[ids::gui::pages::PLAY_BLOCKED]);
    // No storage folder is set although an Instance is named, and the load order does not read: two checks.
    let config = Config::with(
        "/c.toml",
        &[(Key::NewVegas, "/g"), (Key::Instance, "/s/instance")],
    );
    let mut home = Home::with(State {
        offered_setup: true,
        load_order: Fetch::Failed("no list".to_owned()),
        ..State::ready(config)
    });
    home.visits.loaded = true;
    let exec = Arc::new(Recording::default());
    let mut h = app_in(home, exec.clone(), [1280.0, 800.0]);
    h.run();
    h.get_by_label(msg::PLAY).click();
    h.run_steps(4);
    assert!(h.query_by_label("Play stopped: 2 checks failed").is_some());
    assert_eq!(
        h.query_all_by_label(FIX).count(),
        3,
        "one Fix on each of the two rows, and the card's own"
    );
    assert!(h.query_by_label(WHY_ORDER).is_some(), "the load order row");
    assert!(
        h.query_all_by_label(ROW_STORAGE).count() >= 2,
        "the storage row, on the check card and on the Setup card"
    );
    assert_eq!(runs(&exec), 0, "the game was not started");
}

/// A Home with a stale LOD and an untested setup, ready for the warned check card.
fn stale_lod_home() -> Home {
    let config = Config::with(
        "/c.toml",
        &[
            (Key::NewVegas, "/g"),
            (Key::StorageRoot, "/s"),
            (Key::Instance, "/s/instance"),
        ],
    );
    let mut home = untested_home(&config);
    home.state.lod_generated = Some(true);
    home.visits.loaded = true;
    home.check = Some(PlayCheck::Warned);
    home
}

fn warned_card(exec: &Arc<Recording>) -> Harness<'static, App> {
    // The LOD page keeps the shared freshness while it has no plan, so the Stale answer stays.
    let fixture = Fixture {
        name: "stale-lod",
        page: Box::new(stale_lod_home()),
        shell: ShellState {
            instance: Some("/s/instance".to_owned()),
            lod_freshness: Some(raul_ui_model::pages::lod::Freshness::Stale),
            ..ShellState::default()
        },
    };
    let app = App::fixture(fixture, Jobs::new(exec.clone()));
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(4);
    assert!(h.query_by_label("Before you play: 2 warnings").is_some());
    h
}

#[test]
fn clicking_the_lod_row_of_the_warned_card_opens_the_lod_page() {
    let exec = Arc::new(Recording::default());
    let mut h = warned_card(&exec);
    h.get_all_by_label(ROW_LOD).next().unwrap().click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Lod));
}

#[test]
fn rebuild_lod_on_the_warned_card_opens_the_lod_page() {
    let exec = Arc::new(Recording::default());
    let mut h = warned_card(&exec);
    h.get_by_label(REBUILD_LOD).click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Lod));
}

#[test]
fn clicking_the_mod_setup_row_of_the_warned_card_opens_the_stability_tests() {
    let exec = Arc::new(Recording::default());
    let mut h = warned_card(&exec);
    h.get_all_by_label(ROW_MOD_SETUP).next().unwrap().click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Stability));
}

#[test]
fn warned_rows_are_click_targets_that_take_a_pointing_hand_on_hover() {
    // `Row` answers a hover with the pointing hand (tested in the widgets); here each warned row is that row.
    let exec = Arc::new(Recording::default());
    let h = warned_card(&exec);
    for name in [ROW_LOD, ROW_MOD_SETUP] {
        let node = h.get_all_by_label(name).next().unwrap();
        assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::Button);
    }
}

#[test]
fn the_stability_nav_dot_follows_the_same_fact_as_the_mod_setup_row() {
    use crate::pages::Page;
    use crate::shell::nav::nav_dot;
    use crate::ui::types::Sev;
    let mut home = stale_lod_home();
    let facts = home.nav_facts();
    assert_eq!(
        nav_dot(PageId::Stability, None, &facts).map(|d| d.sev),
        Some(Sev::Warn),
        "an untested setup"
    );
    let setup = home.setup().unwrap();
    home.stability
        .record_pass(signature(&setup), "run".into(), 1);
    assert_eq!(nav_dot(PageId::Stability, None, &home.nav_facts()), None);
}

#[test]
fn check_again_clears_the_card_and_presses_play_again() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("no-instance", exec);
    h.run();
    h.get_by_label(msg::PLAY).click();
    h.run();
    h.get_by_label(CHECK_AGAIN).click();
    h.run_steps(6);
    assert!(h.query_by_label(CHECK_AGAIN).is_some(), "stopped again");
}

#[test]
fn warnings_show_on_the_page_before_the_game_starts() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("untested", exec.clone());
    h.run();
    assert!(h.query_all_by_label(STATE_WARNINGS).count() > 0);
    h.get_by_label(msg::PLAY).click();
    h.run_steps(4);
    assert!(h.query_by_label("Before you play: 1 warning").is_some());
    assert!(h.query_by_label(PLAY_ANYWAY).is_some());
    assert!(exec.calls.lock().unwrap().iter().all(|c| c[0] != "run"));
    h.get_by_label(CANCEL).click();
    h.run_steps(4);
    assert!(h.query_by_label(PLAY_ANYWAY).is_none());
    h.get_by_label(msg::PLAY).click();
    h.run_steps(4);
    h.get_by_label(PLAY_ANYWAY).click();
    for _ in 0..100 {
        h.run_steps(2);
        if exec.calls.lock().unwrap().iter().any(|c| c[0] == "run") {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let waiting = registry::command("run").is_some_and(|c| c.awaits.is_some());
    assert!(waiting, "Play anyway starts the game");
}

#[test]
fn storage_and_the_engine_show_only_when_they_need_a_look() {
    // Everything fine: neither row.
    let mut h = harness("ready", Arc::new(Recording::default()));
    h.state_mut().shell_mut().engine_version = Some("0.24.0".to_owned());
    h.run_steps(4);
    assert!(h.query_by_label(ROW_STORAGE).is_none());
    // Only the LOD row is "Not checked".
    assert_eq!(h.query_all_by_label(MARK_NOT_CHECKED).count(), 1);
    // No engine version: the Engine row shows, not checked, beside the LOD row.
    let mut h = harness("ready", Arc::new(Recording::default()));
    h.state_mut().shell_mut().engine_version = None;
    h.run_steps(4);
    assert_eq!(h.query_all_by_label(MARK_NOT_CHECKED).count(), 2);
    // No storage folder: the Toolbox storage row shows.
    let mut h = harness("no-storage", Arc::new(Recording::default()));
    h.run_steps(4);
    assert!(h.query_all_by_label(ROW_STORAGE).count() >= 1);
}

#[test]
fn the_engine_row_sits_second_among_the_checks_and_the_failed_ones_come_first() {
    // No engine version: the row shows second, as the demo orders the checks (A72).
    let mut h = harness("ready", Arc::new(Recording::default()));
    h.state_mut().shell_mut().engine_version = None;
    h.run_steps(4);
    let engine = h.get_all_by_label(ROW_ENGINE).last().unwrap().rect().top();
    let game = h.get_by_label(ROW_NEW_VEGAS).rect().top();
    let ttw = h.get_by_label(ROW_TTW).rect().top();
    assert!(
        game < engine && engine < ttw,
        "the Engine row comes after the game folder and before Tale of Two Wastelands"
    );
    // A check that failed goes above every other one, the Engine's too.
    let mut h = harness("no-storage", Arc::new(Recording::default()));
    h.state_mut().shell_mut().engine_version = None;
    h.run_steps(4);
    let engine = h.get_all_by_label(ROW_ENGINE).last().unwrap().rect().top();
    let storage = h.get_by_label(ROW_STORAGE).rect().top();
    assert!(
        storage < engine,
        "the failed Toolbox storage row comes before the Engine row"
    );
}

#[test]
fn a_failed_launch_never_says_ready() {
    let exec = Arc::new(Recording::default());
    let mut h = harness("run-failed", exec);
    h.run();
    assert!(h.query_all_by_label(STATE_STOPPED).count() > 0);
    assert!(hero_says(&h, LINE_PLAY_STOPPED));
    assert!(h.query_by_label(STATE_READY).is_none());
    assert!(!hero_says(&h, RAUL_READY));
    let home = Home::with(State {
        launch: Launch::Failed("no".into()),
        ..State::default()
    });
    assert_eq!(home.state_line(), STATE_STOPPED_HEADER);
}

/// Home as it is a few seconds after a game was started from it in `instance`.
fn running_home(instance: &std::path::Path, stop_asked: bool) -> Home {
    let config = Config::with(
        "/users/player/.config/raul/config.toml",
        &[
            (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, instance.to_str().unwrap()),
        ],
    );
    let mut home = Home::with(State {
        offered_setup: true,
        launch: Launch::Started,
        ..State::ready(config)
    });
    home.visits.loaded = true;
    home.stop_asked = stop_asked;
    let ago = std::time::Instant::now()
        .checked_sub(GRACE + std::time::Duration::from_secs(1))
        .unwrap();
    home.watching = Some(Watch {
        started: ago,
        last: None,
    });
    home
}

fn running_in(instance: &std::path::Path, stop_asked: bool) -> Fixture {
    Fixture::new("running", running_home(instance, stop_asked))
}

fn lock(instance: &std::path::Path, pid: u32, command: &str) {
    std::fs::create_dir_all(instance.join(".nvmod")).unwrap();
    std::fs::write(
        instance.join(nvmod_run::LOCK_FILE),
        format!(r#"{{"pid":{pid},"started":0,"command":"{command}"}}"#),
    )
    .unwrap();
}

fn scratch(label: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("raul-home-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn show(fixture: Fixture) -> Harness<'static, App> {
    let app = App::fixture(
        fixture,
        Jobs::new(Arc::new(Recording::default())).scripted(&[
            "config-list",
            "config-get",
            "config-set",
            "config-unset",
        ]),
    );
    Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        })
}

/// A Home that is ready to play from `instance`, as the reads leave it.
fn playable_home(instance: &std::path::Path) -> Home {
    let config = Config::with(
        "/users/player/.config/raul/config.toml",
        &[
            (Key::NewVegas, "/games/steamapps/common/Fallout New Vegas"),
            (Key::StorageRoot, "/users/player/raul-storage"),
            (Key::Instance, instance.to_str().unwrap()),
        ],
    );
    let mut home = Home::with(State {
        offered_setup: true,
        ..State::ready(config)
    });
    home.visits.loaded = true;
    home
}

/// The app with `home` as its Home page in a window of `size`, its jobs recorded in `exec`.
fn app_in(home: Home, exec: Arc<Recording>, size: [f32; 2]) -> Harness<'static, App> {
    let app = App::fixture(Fixture::new("ready", home), Jobs::new(exec));
    Harness::builder().with_size(size).build_eframe(|cc| {
        crate::set_up(&cc.egui_ctx);
        app
    })
}

fn runs(exec: &Recording) -> usize {
    exec.calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c[0] == "run" && !c.iter().any(|a| a == "--stop"))
        .count()
}

fn stops(exec: &Recording) -> usize {
    exec.calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.iter().any(|a| a == "--stop"))
        .count()
}

/// Waits, running frames, until `done` holds or ten seconds have passed.
fn until(h: &mut Harness<'static, App>, what: &str, done: impl Fn(&Harness<'static, App>) -> bool) {
    for _ in 0..1000 {
        h.run_steps(2);
        if done(h) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("never happened: {what}");
}

/// Presses the top bar's Play in the real shell, with the game's lock held by this process (the game took the
/// lock over from `raul run`), and waits until the top bar offers Stop.
fn start_game(
    instance: &std::path::Path,
    exec: &Arc<Recording>,
    size: [f32; 2],
) -> Harness<'static, App> {
    assert!(
        registry::command("run").is_some_and(|c| c.awaits.is_none()),
        "the run command must be startable for the game journeys"
    );
    lock(instance, std::process::id(), "run nv-rs");
    let mut h = app_in(playable_home(instance), exec.clone(), size);
    h.run();
    h.get_by_label("Play").click();
    until(&mut h, "the top bar offers Stop", |h| {
        h.query_by_label_contains("Stop ·").is_some()
    });
    assert_eq!(runs(exec), 1, "the game was started once, with raul run");
    h
}

#[test]
fn play_in_the_top_bar_starts_one_game_and_turns_into_stop_with_the_status_bar_saying_what_plays() {
    let dir = scratch("play-journey");
    let exec = Arc::new(Recording::default());
    let h = start_game(&dir, &exec, [1280.0, 800.0]);
    assert!(h.query_by_label_contains("Playing ·").is_some());
    assert!(
        h.query_by_label("Play").is_none(),
        "Play is gone while it plays"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// #950: the game is a real process that `raul run` started in this process and let go of (as the Play button
/// does); when it ends, Home is ready again, whatever page is open.
#[cfg(unix)]
#[test]
fn when_the_game_process_ends_the_app_notices_and_home_is_ready_again() {
    use nvmod_run::{LaunchSpec, Launcher};
    let dir = scratch("game-exits");
    let exec = Arc::new(Recording::default());
    assert!(registry::command("run").is_some_and(|c| c.awaits.is_none()));
    let spec = LaunchSpec {
        program: "sleep".to_owned(),
        args: vec!["3".to_owned()],
        env: std::collections::BTreeMap::new(),
        working_dir: dir.clone(),
        log: None,
    };
    let running = raul_cli::play::RaulLauncher.start(&spec, false).unwrap();
    let pid = running.pid();
    lock(&dir, pid, "run nv-rs (program)");
    drop(running);
    let mut h = app_in(playable_home(&dir), exec.clone(), [1280.0, 800.0]);
    h.run();
    h.get_by_label("Play").click();
    until(&mut h, "the top bar offers Stop", |h| {
        h.query_by_label_contains("Stop ·").is_some()
    });
    assert!(h.query_by_label("Play").is_none());
    // The game ends by itself: the watcher looks every two seconds after a three-second grace.
    let end = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while h.query_by_label("Play").is_none() {
        assert!(
            std::time::Instant::now() < end,
            "Home never noticed that the game ended"
        );
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(h.query_by_label_contains("Stop ·").is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stop_in_the_top_bar_sends_one_stop_from_another_page() {
    let dir = scratch("stop-elsewhere");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(3);
    h.get_by_label_contains("Stop ·").click();
    until(&mut h, "the stop was sent", |_| stops(&exec) > 0);
    h.run_steps(10);
    assert_eq!(stops(&exec), 1, "the stop was sent once, from Settings");
    let stop = exec
        .calls
        .lock()
        .unwrap()
        .iter()
        .find(|c| c.iter().any(|a| a == "--stop"))
        .cloned()
        .unwrap();
    assert_eq!(stop[..2], ["run", "--stop"]);
    assert_eq!(h.state().view(), View::Page(PageId::Settings));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stop_works_from_the_keyboard_on_another_page() {
    let dir = scratch("stop-keys");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(3);
    h.get_by_label_contains("Stop ·").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    until(&mut h, "the stop was sent", |_| stops(&exec) > 0);
    h.run_steps(6);
    assert_eq!(stops(&exec), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_stop_that_fails_is_told_on_the_page_that_is_open_and_the_game_still_shows_as_running() {
    let dir = scratch("stop-fails");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    *exec.answer.lock().unwrap() = Some(Err(RUN_FAILED_PROBE.to_owned()));
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(3);
    h.get_by_label_contains("Stop ·").click();
    until(&mut h, "the failure shows", |h| {
        h.query_by_label(STOP_FAILED_TOAST).is_some()
    });
    assert!(
        h.query_by_label_contains("Stop ·").is_some(),
        "the game still runs, so the top bar still offers Stop"
    );
    assert_eq!(runs(&exec), 1, "no second game was started");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stop_can_be_pressed_again_after_it_failed_and_the_page_says_the_game_runs() {
    let dir = scratch("stop-retry");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    *exec.answer.lock().unwrap() = Some(Err(RUN_FAILED_PROBE.to_owned()));
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(3);
    h.get_by_label_contains("Stop ·").click();
    until(&mut h, "the failure shows", |h| {
        h.query_by_label(STOP_FAILED_TOAST).is_some()
    });
    assert_eq!(stops(&exec), 1);
    *exec.answer.lock().unwrap() = None;
    h.get_by_label_contains("Stop ·").click();
    until(&mut h, "the second Stop is sent", |_| stops(&exec) == 2);
    h.state_mut().open(View::Page(PageId::Home));
    until(&mut h, "Home says the game runs", |h| {
        h.query_all_by_label(STATE_RUNNING).count() > 0
    });
    assert_eq!(runs(&exec), 1, "no second game was started");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Runs the shell's background frames for `home` until `done` holds or ten seconds have passed.
fn background_until(
    home: &mut Home,
    shell: &mut super::super::ShellState,
    jobs: &mut Jobs,
    what: &str,
    done: impl Fn(&Home) -> bool,
) {
    let tokens = crate::theme::Display::default().tokens();
    for _ in 0..1000 {
        jobs.poll();
        home.background(&mut PageCx {
            tokens: &tokens,
            shell: &mut *shell,
            dialogs: &mut crate::dialog::Dialogs::default(),
            jobs: &mut *jobs,
            repaint: None,
        });
        if done(home) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("never happened: {what}");
}

#[test]
fn stop_and_the_end_of_the_game_use_the_instance_it_started_in_whatever_the_settings_say_now() {
    for readable in [false, true] {
        let dir = scratch("stop-instance");
        let other = scratch("stop-other-instance");
        lock(&dir, std::process::id(), "run nv-rs");
        // The other Instance is busy too: it must neither be stopped nor keep this game's session open.
        lock(&other, std::process::id(), "run nv-rs");
        let exec = Arc::new(Recording::default());
        let mut jobs = Jobs::new(exec.clone());
        let mut shell = super::super::ShellState::default();
        let mut home = playable_home(&dir);
        let tokens = crate::theme::Display::default().tokens();
        home.play(
            &mut PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut crate::dialog::Dialogs::default(),
                jobs: &mut jobs,
                repaint: None,
            },
            false,
        );
        background_until(&mut home, &mut shell, &mut jobs, "the game starts", |h| {
            h.state.launch == Launch::Started
        });
        // What a reload of the settings leaves: nothing yet, or another Instance.
        home.state.config = if readable {
            playable_home(&other).state.config
        } else {
            Fetch::Loading
        };
        shell.stop_requested = true;
        background_until(&mut home, &mut shell, &mut jobs, "Stop is answered", |h| {
            h.stop_asked
        });
        let calls = exec.calls.lock().unwrap().clone();
        assert_eq!(stops(&exec), 1);
        assert!(
            calls
                .iter()
                .filter(|c| c.iter().any(|a| a == "--stop"))
                .all(|c| c.iter().any(|a| a == dir.to_str().unwrap())),
            "{calls:?}"
        );
        lock(&dir, i32::MAX as u32, "run nv-rs");
        background_until(&mut home, &mut shell, &mut jobs, "the game ends", |h| {
            h.state.launch == Launch::Ended { stopped: true }
        });
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&other);
    }
}

#[test]
fn leaving_and_returning_to_home_keeps_the_game_running_and_play_off() {
    let dir = scratch("return");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(4);
    h.state_mut().open(View::Page(PageId::Home));
    h.run_steps(6);
    assert!(
        h.query_all_by_label(STATE_RUNNING).count() > 0,
        "still playing"
    );
    assert!(h.query_by_label_contains("Stop ·").is_some());
    assert!(h.query_by_label_contains("Playing ·").is_some());
    assert!(
        h.query_by_label(msg::PLAY).is_none(),
        "Play gives way to Stop"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn play_from_the_palette_does_not_start_a_second_game_while_one_runs() {
    let dir = scratch("second");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(3);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
    h.run_steps(3);
    h.event(egui::Event::Text("Play".to_owned()));
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(12);
    assert_eq!(runs(&exec), 1, "the palette started no second game");
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_game_that_ends_while_another_page_is_open_is_recorded_once_and_the_top_bar_offers_play() {
    let dir = scratch("ends-elsewhere");
    let exec = Arc::new(Recording::default());
    let mut h = start_game(&dir, &exec, [1280.0, 800.0]);
    h.state_mut().open(View::Page(PageId::Settings));
    h.run_steps(3);
    // The game exits: its lock names a process that is gone.
    lock(&dir, i32::MAX as u32, "run nv-rs");
    until(&mut h, "the top bar goes back to Play", |h| {
        h.query_by_label_contains("Stop ·").is_none()
    });
    assert!(
        h.query_by_label("Play").is_some(),
        "the top bar offers Play"
    );
    h.run_steps(10);
    assert_eq!(
        h.query_all_by_label_contains("Added to your playtime")
            .count(),
        1,
        "the session was recorded once"
    );
    h.state_mut().open(View::Page(PageId::Home));
    h.run_steps(6);
    assert!(
        h.query_by_label("Last played").is_some(),
        "Home lists the session that was just played"
    );
    assert!(hero_says(&h, RAUL_ENDED), "Home says it ended");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn at_the_smallest_window_the_stop_button_still_fits() {
    let dir = scratch("small-stop");
    let exec = Arc::new(Recording::default());
    let h = start_game(&dir, &exec, [402.0, 480.0]);
    let stop = h.get_by_label_contains("Stop ·");
    let bounds = stop.accesskit_node().raw_bounds().unwrap();
    assert!(
        bounds.x1 <= 402.0,
        "Stop reaches past the window: {bounds:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_status_bar_says_working_while_a_job_runs_and_ready_after() {
    struct Slow;
    impl Exec for Slow {
        fn run(&self, _args: &[String]) -> Result<Output, String> {
            std::thread::sleep(std::time::Duration::from_millis(900));
            Ok(Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })
        }
    }
    let dir = scratch("working");
    lock(&dir, std::process::id(), "run nv-rs");
    let app = App::fixture(
        Fixture::new("ready", playable_home(&dir)),
        Jobs::new(Arc::new(Slow)),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run();
    assert!(h.query_by_label(msg::READY).is_some(), "idle says Ready");
    h.get_by_label("Play").click();
    until(&mut h, "Working shows", |h| {
        h.query_by_label(msg::WORKING).is_some()
    });
    until(&mut h, "the game is up", |h| {
        h.query_by_label_contains("Playing ·").is_some()
    });
    assert!(h.query_by_label(msg::WORKING).is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

// Windows cannot tell a gone process from a live one here (the lock is never taken over), so only Unix ends.
#[cfg(unix)]
#[test]
fn home_leaves_the_running_state_when_the_game_has_ended() {
    let dir = scratch("ended");
    // A process id above any the system hands out is never a running process.
    let gone = i32::MAX as u32;
    lock(&dir, gone, "run nv-rs");
    let mut h = show(running_in(&dir, false));
    h.run();
    assert!(hero_says(&h, RAUL_ENDED), "says it ended");
    assert!(
        h.query_by_label_contains("Stop ·").is_none(),
        "no Stop for a game that is gone"
    );
    assert!(h.query_by_label(STATE_RUNNING).is_none());
}

// The title line and the panel say the same once the game is gone (#459). The shell asks for one more frame when
// the page changes the line while it draws; the test harness runs extra passes by itself, so this checks the
// outcome, not the request.
#[cfg(unix)]
#[test]
fn the_title_line_follows_the_panel_in_the_frame_that_sees_the_game_gone() {
    let dir = scratch("ended-line");
    lock(&dir, i32::MAX as u32, "run nv-rs");
    let mut h = show(running_in(&dir, false));
    h.step();
    assert!(hero_says(&h, RAUL_ENDED), "the panel says it ended");
    assert!(
        h.query_by_label(STATE_RUNNING).is_none(),
        "the title line no longer says running"
    );
    std::fs::remove_dir_all(&dir).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_game_that_was_stopped_as_asked_says_so() {
    let dir = scratch("stopped");
    let mut h = show(running_in(&dir, true));
    h.run();
    assert!(hero_says(&h, RAUL_ENDED_STOPPED));
    assert!(h.query_by_label(msg::PLAY).is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_game_that_still_runs_keeps_home_running_and_play_off() {
    let dir = scratch("runs");
    lock(&dir, std::process::id(), "run nv-rs");
    let mut h = show(running_in(&dir, false));
    h.run();
    assert!(h.query_all_by_label(STATE_RUNNING).count() > 0);
    assert!(h.query_by_label_contains("Stop ·").is_some());
    assert!(
        h.query_by_label(msg::PLAY).is_none(),
        "Play is not offered while a game of this Instance runs"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_lock_of_another_command_is_not_a_game() {
    let dir = scratch("stage");
    lock(&dir, std::process::id(), "stage");
    assert!(!game_runs(dir.to_str().unwrap()));
    lock(&dir, std::process::id(), "run nv-rs");
    assert!(game_runs(dir.to_str().unwrap()));
    let _ = std::fs::remove_dir_all(&dir);
}

fn ready_home(mods: &[(&str, bool)]) -> Home {
    let state = State::ready(Config::with(
        "/c.toml",
        &[
            (Key::NewVegas, "/g"),
            (Key::StorageRoot, "/s"),
            (Key::Instance, "/s/instance"),
        ],
    ));
    let mut home = Home::with(State {
        offered_setup: true,
        ..state
    });
    home.mod_list = Some(mods.iter().map(|(n, on)| ((*n).to_owned(), *on)).collect());
    home
}

fn profiles(name: &str) -> Profiles {
    Profiles::new(
        vec![raul_ui_model::profiles::Profile {
            id: "p".into(),
            name: name.into(),
            copied_from: None,
        }],
        "p".into(),
    )
}

fn show_home(home: Home) -> Harness<'static, App> {
    let app = App::fixture(
        Fixture::new("wire", home),
        Jobs::new(Arc::new(Recording::default())),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run();
    h
}

#[test]
fn the_profile_is_named_by_the_active_profile_and_default_without_a_list() {
    let home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
    assert_eq!(home.profile_name(), "Hardcore");
    assert_eq!(Home::default().profile_name(), "Default");
}

/// The snapshot of `home` drawn in a shell that knows nothing else.
fn snapshot_of(home: &Home, now: u64) -> view::Snapshot {
    let tokens = crate::theme::Display::default().tokens();
    let mut shell = ShellState::default();
    let mut jobs = Jobs::new(Arc::new(Recording::default()));
    let cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut crate::dialog::Dialogs::default(),
        jobs: &mut jobs,
        repaint: None,
    };
    home.snapshot(&cx, now, 0)
}

#[test]
fn last_played_is_left_out_before_a_first_game_and_lists_the_sessions_of_every_profile_after() {
    let mut home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
    assert_eq!(snapshot_of(&home, 1_000).sessions, None);
    let run = home.playtime.start("Hardcore", 1_000);
    home.playtime.stop(run, 1_000 + 95 * 60);
    let other = home.playtime.start("Other", 0);
    home.playtime.stop(other, 9_999);
    let sessions = snapshot_of(&home, 10_000).sessions.unwrap();
    let rows: Vec<(&str, &str, &str)> = sessions
        .rows
        .iter()
        .map(|s| (s.name.as_str(), s.day.as_str(), s.time.as_str()))
        .collect();
    assert_eq!(
        rows,
        [
            ("Other", "Today", "2 h 46 min"),
            ("Hardcore", "Today", "1 h 35 min")
        ]
    );
    assert_eq!(sessions.total, "4 h 21 min in all");
}

#[test]
fn an_untested_setup_is_a_warning_on_the_status_card_until_it_passes() {
    let mut home = ready_home(&[("A", true)]);
    let before = home.warnings();
    assert!(before >= 1, "an untested setup counts as a warning");
    assert_ne!(home.state_line(), STATE_READY);
    let sig = signature(&home.setup().unwrap());
    home.stability.record_pass(sig, "ok".into(), 1);
    assert_eq!(home.warnings(), before - 1);
    assert_eq!(ready_home(&[("A", false)]).warnings(), 0);
}

#[test]
fn the_banner_shows_for_an_untested_setup_and_not_for_a_tested_or_empty_one() {
    let mut home = ready_home(&[("A", true), ("B", false)]);
    assert!(home.banner_shows());
    assert_eq!(home.stable_tag(), Some(false));
    let sig = signature(&home.setup().unwrap());
    home.stability.record_pass(sig, "ok".into(), 1);
    assert!(!home.banner_shows());
    assert_eq!(home.stable_tag(), Some(true));
    let none = ready_home(&[("A", false)]);
    assert!(!none.banner_shows());
    assert_eq!(none.stable_tag(), None);
    assert!(!Home::default().banner_shows(), "nothing is read yet");
}

#[test]
fn the_mods_row_counts_the_mods_that_are_on() {
    let home = ready_home(&[("A", true), ("B", false), ("C", true)]);
    let (sub, m, word) = home.mods_row().unwrap();
    assert_eq!(sub, "2 of 3 on");
    assert_eq!(m, Mark::Ok);
    assert_eq!(word, MARK_OK);
    assert!(Home::default().mods_row().is_none());
}

#[test]
fn a_mod_list_that_could_not_be_read_says_so_instead_of_a_list_of_nothing() {
    // The read failed: the Mods row stays and says it was not read, instead of vanishing (A53).
    let mut home = ready_home(&[("A", true)]);
    home.mods_error = Some("the mod list could not be read".to_owned());
    let (sub, m, word) = home.mods_row().unwrap();
    assert_eq!(sub, "the mod list could not be read");
    assert_eq!(m, Mark::Warning);
    assert_eq!(word, WHY_UNREADABLE);
    // A page that never had a list draws the row too.
    let mut none = Home::with(State::default());
    assert!(none.mods_row().is_none());
    none.mods_error = Some("no answer".to_owned());
    assert!(none.mods_row().is_some());
    // On the card the Mods row is drawn, and the TTW fact the same read would have answered is not claimed
    // either way: the row says "Not checked", never "Not installed".
    let h = show_home(home);
    assert_eq!(h.query_all_by_label(ROW_MODS).count(), 1, "the Mods row");
    assert!(
        h.query_all_by_label(WHY_UNREADABLE).count() >= 1,
        "the Mods row says the list was not read"
    );
    assert!(
        h.query_all_by_label(MARK_NOT_CHECKED).count() >= 1,
        "the TTW row does not call what it has not read Not installed"
    );
}

#[test]
fn a_generated_lod_read_that_failed_says_so_on_its_row() {
    // The generated LOD could not be read: the LOD row says that, instead of a "Not checked" that a read nobody
    // asked for says as well (A53).
    let mut home = ready_home(&[("A", true)]);
    home.lod_error = Some("the generated LOD could not be read".to_owned());
    let lod = |home: &Home| {
        home.state
            .rows()
            .into_iter()
            .find(|r| r.id == RowId::Lod)
            .unwrap()
    };
    let (m, detail, word) = home.row_view(&lod(&home));
    assert_eq!(m, Mark::Warning);
    assert_eq!(detail, "the generated LOD could not be read");
    assert_eq!(word, WHY_UNREADABLE);
    let h = show_home(home);
    let said = h.query_all_by_label(WHY_UNREADABLE).count();
    assert_eq!(said, 1, "the LOD row says the read failed");
    // With nothing wrong, the row stays the one its own page answers for.
    let plain = ready_home(&[("A", true)]);
    let (m, detail, word) = plain.row_view(&lod(&plain));
    assert_eq!(m, Mark::Unset);
    assert_eq!(detail, DETAIL_LOD);
    assert_eq!(word, MARK_NOT_CHECKED);
}

#[test]
fn the_load_order_row_says_how_many_are_out_of_order() {
    let mut home = ready_home(&[("A", true)]);
    let row = Row {
        id: RowId::LoadOrder,
        level: Level::Warning,
        why: Why::OnItsPage,
    };
    assert_eq!(home.out_of_order_word(&row), None);
    home.state.order_errors = Fetch::Ready(4);
    assert_eq!(
        home.out_of_order_word(&row).as_deref(),
        Some("4 out of order")
    );
}

#[test]
fn not_now_hides_the_banner_for_that_setup() {
    let mut h = show_home(ready_home(&[("A", true)]));
    assert!(h.query_by_label(NOT_NOW).is_some());
    assert!(h.query_by_label(RUN_STABILITY_TEST).is_some());
    assert!(
        !h.get_by_label(RUN_STABILITY_TEST)
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(h.query_all_by_label(ROW_MODS).count(), 1, "the row");
    assert_eq!(
        h.query_all_by_label(msg::PAGE_MODS).count(),
        1,
        "the sidebar entry for the Mods page"
    );
    h.get_by_label(NOT_NOW).click();
    h.run_steps(3);
    assert!(h.query_by_label(NOT_NOW).is_none());
    assert!(h.query_by_label(NOT_NOW_TOAST).is_some());
}

#[test]
fn run_stability_test_opens_the_test_tab_and_asks_for_the_run() {
    let mut h = show_home(ready_home(&[("A", true)]));
    h.get_by_label(RUN_STABILITY_TEST).click();
    h.run_steps(3);
    assert_eq!(h.state().view(), View::Page(PageId::Stability));
}

#[test]
fn revert_is_offered_only_with_a_stable_point_and_no_revert_running() {
    assert!(revert_offered(true, false));
    assert!(!revert_offered(false, false), "no stable point");
    assert!(!revert_offered(true, true), "a revert is already running");
    assert!(!revert_offered(false, true));
}

#[test]
fn a_failed_revert_says_what_the_command_said() {
    let doc = Output {
        code: Some(2),
        stdout: r#"{"ok":false,"summary":"Profile Default has no stable point yet."}"#.into(),
        stderr: "raul: other".into(),
    };
    assert_eq!(
        revert_failure(&doc),
        "Profile Default has no stable point yet."
    );
    let text = Output {
        code: Some(2),
        stdout: String::new(),
        stderr: "raul: it broke\n".into(),
    };
    assert_eq!(revert_failure(&text), "raul: it broke");
}

#[test]
fn the_banner_hides_revert_without_a_stable_point() {
    let h = show_home(ready_home(&[("A", true)]));
    assert!(h.query_by_label(RUN_STABILITY_TEST).is_some());
    assert!(h.query_by_label(REVERT_STABLE).is_none());
}

#[test]
fn revert_asks_first_then_runs_raul_stable_revert_and_toasts() {
    let exec = Arc::new(Recording::default());
    let home = ready_home(&[("A", true)]);
    let mut fixture = Fixture::new("wire", home);
    // The shell owns whether a stable point exists; Home reads it.
    fixture.shell.can_revert_stable = true;
    let app = App::fixture(
        fixture,
        Jobs::new(exec.clone()).scripted(&["stable-revert"]),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run();
    h.get_by_label(REVERT_STABLE).click();
    h.run_steps(3);
    assert_eq!(h.state().dialogs().current().unwrap().title, REVERT_TITLE);
    assert!(
        exec.calls.lock().unwrap().is_empty(),
        "nothing runs before the answer"
    );
    h.get_by_label(REVERT_ACTION).click();
    for _ in 0..200 {
        h.run_steps(2);
        if h.query_by_label(REVERT_DONE_TOAST).is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let calls = exec.calls.lock().unwrap().clone();
    assert_eq!(
        calls[0],
        [
            "stable",
            "revert",
            "--instance",
            "/s/instance",
            "--profile",
            "Default",
            "--json"
        ]
    );
    assert!(h.query_by_label(REVERT_DONE_TOAST).is_some());
}

#[test]
fn cancelling_the_revert_dialog_runs_nothing() {
    let exec = Arc::new(Recording::default());
    let home = ready_home(&[("A", true)]);
    let mut fixture = Fixture::new("wire", home);
    fixture.shell.can_revert_stable = true;
    let app = App::fixture(fixture, Jobs::new(exec.clone()));
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    h.run();
    h.get_by_label(REVERT_STABLE).click();
    h.run_steps(3);
    h.get_by_label("Cancel").click();
    h.run_steps(5);
    assert!(exec.calls.lock().unwrap().is_empty());
}

/// A sweep that passes every place of its list, once `go` says so.
#[cfg(unix)]
struct HeldSweep(Arc<std::sync::atomic::AtomicBool>);

#[cfg(unix)]
impl raul_ui_service::stability::SweepRunner for HeldSweep {
    fn sweep(
        &self,
        list: raul_cli::scene::SweepList,
        stop: &(dyn Fn() -> bool + Sync),
        on_place: &mut dyn FnMut(&raul_cli::scene::SweepWhere),
        _on_line: &mut dyn FnMut(&raul_cli::scene::StreamLine),
    ) -> Result<raul_cli::scene::SweepEnd, String> {
        let names = list.places();
        on_place(&raul_cli::scene::SweepWhere {
            place: 1,
            of: names.len(),
            name: names.first().cloned().unwrap_or_default(),
        });
        while !self.0.load(std::sync::atomic::Ordering::SeqCst) && !stop() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        Ok(raul_cli::scene::SweepEnd {
            places: names.len(),
            passed: names.len(),
            ..raul_cli::scene::SweepEnd::default()
        })
    }
}

/// A synthetic Instance made by `raul init`, with a configuration of its own.
#[cfg(unix)]
fn real_instance() -> (
    nvmod_testkit::TempDir,
    raul_core::context::Context,
    std::path::PathBuf,
) {
    use nvmod_testkit::{BaseBuilder, PluginBuilder, TempDir, write_file};
    const HEADER: &str = "# This file was automatically generated by Mod Organizer.\r\n";
    let root = TempDir::new("gui-home-revert");
    let context = raul_core::context::Context::new()
        .with_config_folder(root.path().join("config"))
        .without_run_log();
    let base = root.path().join("base");
    BaseBuilder::steam().write(&base);
    write_file(
        &base,
        "Data/FalloutNV.esm",
        &PluginBuilder::master().build(),
    );
    let storage = root.path().join("storage");
    let instance = storage.join("instance");
    let text = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let (from, root_of, at) = (text(&base), text(&storage), text(&instance));
    for args in [
        vec!["config", "set", "storage.root", &root_of],
        vec!["init", "--base", &from, "--instance", &at],
    ] {
        let args: Vec<String> = args.into_iter().map(str::to_owned).collect();
        let out = raul_ui_service::InProcessExec::with_context(context.clone())
            .run(&args)
            .unwrap();
        assert_eq!(out.code, Some(0), "{args:?}: {}", out.stderr);
    }
    // A mod is on, so the Stability tests page has a setup to test, as the Mods page shares it.
    write_file(&instance, "mods/Sample/readme.txt", b"sample");
    // `raul init` makes the skeleton only: a Profile, which a stable point belongs to, is its lists. The window of
    // these tests shows "Hardcore", beside the Instance's "Default".
    for profile in ["Default", "Hardcore"] {
        for (name, line) in [
            ("modlist.txt", "+Sample\r\n"),
            ("plugins.txt", "FalloutNV.esm\r\n"),
            ("loadorder.txt", "FalloutNV.esm\r\n"),
        ] {
            let list = format!("{HEADER}{line}");
            write_file(
                &instance,
                &format!("profiles/{profile}/{name}"),
                list.as_bytes(),
            );
        }
    }
    (root, context, instance)
}

/// The window on the Stability tests page around the untested Home, which is never drawn, with the reads the
/// other pages start for `instance` done.
#[cfg(unix)]
fn on_stability_with_home_undrawn(jobs: Jobs, instance: &std::path::Path) -> Harness<'static, App> {
    let mut fixture = fixtures()
        .into_iter()
        .find(|f| f.name == "untested")
        .unwrap();
    fixture.shell.instance = Some(instance.to_string_lossy().into_owned());
    let mut app = App::fixture(fixture, jobs);
    app.open(View::Page(PageId::Stability));
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
    for _ in 0..4 {
        h.run_steps(4);
        assert!(
            h.state_mut()
                .wait_for_jobs(std::time::Duration::from_secs(60))
        );
    }
    h.run_steps(4);
    h
}

#[cfg(unix)]
#[test]
fn home_says_how_far_a_running_test_is_and_show_test_opens_it() {
    let (_root, context, instance) = real_instance();
    let go = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let jobs = Jobs::in_context(context).with_sweep(Arc::new(HeldSweep(go.clone())));
    let mut h = on_stability_with_home_undrawn(jobs, &instance);
    h.state_mut().shell_mut().task = Some(Task::RunStabilityTest);
    // The Stability page offers Cancel in its bar while its test runs.
    until(&mut h, "the test runs", |h| {
        h.query_by_label(crate::pages::mods_test::CANCEL_RUN)
            .is_some()
    });
    h.state_mut().open(View::Page(PageId::Home));
    until(&mut h, "Home says how far the test is", |h| {
        h.query_by_label_contains("Stability test · ").is_some()
    });
    assert!(
        h.query_by_label_contains("Being tested · ").is_none(),
        "one snackbar, the job's"
    );
    assert!(
        h.query_by_label(RUN_STABILITY_TEST).is_none(),
        "no second test is offered"
    );
    h.get_by_label("Show test").click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Stability));
    go.store(true, std::sync::atomic::Ordering::SeqCst);
}

#[cfg(unix)]
#[test]
fn revert_appears_after_a_pass_without_visiting_home() {
    let (_root, context, instance) = real_instance();
    let go = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let jobs = Jobs::in_context(context).with_sweep(Arc::new(HeldSweep(go.clone())));
    let mut h = on_stability_with_home_undrawn(jobs, &instance);
    h.state_mut().shell_mut().task = Some(Task::RunStabilityTest);
    // The Stability page offers Cancel in its bar while its test runs.
    until(&mut h, "the test runs", |h| {
        h.query_by_label(crate::pages::mods_test::CANCEL_RUN)
            .is_some()
    });
    h.state_mut().open(View::Page(PageId::Mods));
    h.run_steps(8);
    assert!(
        h.query_by_label(crate::pages::parts::rec_snack::REVERT)
            .is_none()
    );
    go.store(true, std::sync::atomic::Ordering::SeqCst);
    until(&mut h, "Revert is offered", |h| {
        h.query_by_label(crate::pages::parts::rec_snack::REVERT)
            .is_some()
    });
}

#[cfg(unix)]
#[test]
fn revert_follows_the_stable_point_on_another_page_as_it_comes_and_goes() {
    let (root, context, instance) = real_instance();
    raul_core::stable_point::record(&instance, "Hardcore", 1).unwrap();
    let mut h = on_stability_with_home_undrawn(Jobs::in_context(context), &instance);
    h.state_mut().open(View::Page(PageId::Mods));
    h.run_steps(8);
    until(&mut h, "Revert is offered with Home never drawn", |h| {
        h.query_by_label(crate::pages::parts::rec_snack::REVERT)
            .is_some()
    });
    // The point goes, and a job that writes ends: Revert goes with it.
    std::fs::remove_file(
        instance
            .join(".raul")
            .join(raul_core::stable_point::FILE_NAME),
    )
    .unwrap();
    let set = registry::command("config-set").unwrap();
    let storage = root.path().join("storage").to_string_lossy().into_owned();
    h.state_mut()
        .start_job(set, vec!["storage.root".to_owned(), storage])
        .unwrap();
    until(&mut h, "Revert is gone", |h| {
        h.query_by_label(crate::pages::parts::rec_snack::REVERT)
            .is_none()
    });
}

#[cfg(unix)]
#[test]
fn revert_is_offered_for_the_stable_point_of_the_profile_the_window_shows() {
    let (_root, context, instance) = real_instance();
    raul_core::stable_point::record(&instance, "Default", 1).unwrap();
    let mut h = on_stability_with_home_undrawn(Jobs::in_context(context), &instance);
    h.state_mut().open(View::Page(PageId::Mods));
    h.run_steps(8);
    assert!(h.query_by_label(NOT_NOW).is_some(), "the banner shows");
    assert!(
        h.query_by_label(crate::pages::parts::rec_snack::REVERT)
            .is_none(),
        "Hardcore has no stable point: the one of Default is not its own"
    );
    h.state_mut()
        .profiles_mut()
        .create("Default", "default".to_owned())
        .unwrap();
    until(&mut h, "Revert is offered on Default", |h| {
        h.query_by_label(crate::pages::parts::rec_snack::REVERT)
            .is_some()
    });
}

// ---------------------------------------------------------------------------------------------------------------
// What the snapshot says

/// Home that has read `config` and nothing else.
fn home_of(config: Config) -> Home {
    let mut home = Home::with(State {
        offered_setup: true,
        ..State::ready(config)
    });
    home.visits.loaded = true;
    home
}

fn all_set() -> Config {
    Config::with(
        "/c.toml",
        &[
            (Key::NewVegas, "/g"),
            (Key::StorageRoot, "/s"),
            (Key::Instance, "/s/instance"),
        ],
    )
}

fn check<'a>(snap: &'a view::Snapshot, name: &str) -> &'a view::Check {
    snap.checks
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no check called {name}: {:?}", snap.checks))
}

#[test]
fn a_first_run_has_the_game_folder_as_its_next_thing_to_do() {
    let home = home_of(Config::with("/c.toml", &[]));
    let snap = snapshot_of(&home, 0);
    assert_eq!(snap.hero.title, STATE_ATTENTION);
    assert_eq!(snap.hero.kind, view::Kind::Fail);
    let next = snap.hero.next.clone().expect("a next thing to do");
    assert_eq!(next.label, FIX);
    assert_eq!(next.aside, format!("{ROW_NEW_VEGAS}: {WHY_NOT_SET}"));
    assert_eq!(next.go, View::Page(PageId::Settings));
    let game = check(&snap, ROW_NEW_VEGAS);
    assert_eq!(game.kind, StatusKind::Fail);
    assert_eq!(game.fix.as_ref().map(|f| f.label.as_str()), Some(FIX));
    assert_eq!(
        snap.checks[0].name, ROW_NEW_VEGAS,
        "the failed check is first"
    );
}

#[test]
fn a_stale_lod_is_a_warning_with_a_review_button_and_the_next_thing_to_do() {
    let mut home = home_of(all_set());
    home.state.lod_generated = Some(true);
    home.state.lod_freshness = Some(raul_ui_model::pages::lod::Freshness::Stale);
    let snap = snapshot_of(&home, 0);
    let lod = check(&snap, ROW_LOD);
    assert_eq!(lod.kind, StatusKind::Warn);
    assert_eq!(lod.words, WORD_LOD_STALE);
    let fix = lod.fix.as_ref().unwrap();
    assert_eq!(
        (fix.label.as_str(), fix.go),
        (REVIEW, View::Page(PageId::Lod))
    );
    assert_eq!(snap.hero.kind, view::Kind::Warn);
    let next = snap.hero.next.unwrap();
    assert_eq!(next.label, REVIEW);
    assert_eq!(next.aside, format!("{ROW_LOD}: {WORD_LOD_STALE}"));
}

#[test]
fn a_lod_that_is_not_built_is_offered_to_build_when_nothing_else_is_to_do() {
    let mut home = home_of(all_set());
    home.state.lod_generated = Some(false);
    let next = snapshot_of(&home, 0).hero.next.unwrap();
    assert_eq!(next.label, BUILD_LOD);
    assert_eq!(next.aside, format!("{ROW_LOD}: {LOD_NOT_BUILT}"));
    assert_eq!(next.go, View::Page(PageId::Lod));
    home.state.lod_generated = Some(true);
    assert_eq!(
        snapshot_of(&home, 0).hero.next,
        None,
        "a built LOD needs nothing"
    );
}

#[test]
fn nothing_is_to_do_next_while_the_game_starts_or_runs() {
    let mut home = home_of(Config::with("/c.toml", &[]));
    home.state.launch = Launch::Started;
    let snap = snapshot_of(&home, 0);
    assert_eq!(snap.hero.next, None);
    assert_eq!(snap.hero.kind, view::Kind::Ok);
    assert!(snap.hero.sub.starts_with("Default · "), "{}", snap.hero.sub);
    home.state.launch = Launch::Starting;
    let snap = snapshot_of(&home, 0);
    assert_eq!(snap.hero.next, None);
    assert_eq!(snap.hero.kind, view::Kind::Run);
    assert_eq!(snap.hero.aside.as_deref(), Some(LINE_STARTING));
}

#[test]
fn the_hero_names_the_profile_and_how_its_setup_was_tested() {
    let mut home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
    assert_eq!(
        snapshot_of(&home, 0).hero.sub,
        format!("Hardcore · {TAG_UNTESTED}")
    );
    let setup = home.setup().unwrap();
    home.stability
        .record_pass(signature(&setup), "run".into(), 1);
    assert_eq!(
        snapshot_of(&home, 0).hero.sub,
        format!("Hardcore · {TAG_STABLE}")
    );
    let nothing_on = ready_home(&[("A", false)]).with_profiles(profiles("Hardcore"));
    assert_eq!(snapshot_of(&nothing_on, 0).hero.sub, "Hardcore");
}

#[test]
fn the_hero_names_the_version_the_profile_is_on() {
    let mut home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
    home.version_name = Some("Before the patch".to_owned());
    assert_eq!(
        snapshot_of(&home, 0).hero.sub,
        format!("Hardcore · Before the patch · {TAG_UNTESTED}")
    );
    let nothing_on = ready_home(&[("A", false)]).with_profiles(profiles("Hardcore"));
    let mut named = nothing_on;
    named.version_name = Some("Base".to_owned());
    assert_eq!(snapshot_of(&named, 0).hero.sub, "Hardcore · Base");
}

#[test]
fn a_toolbox_update_is_a_row_after_the_checks_and_the_next_thing_to_do() {
    let mut home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
    let plain = snapshot_of(&home, 0);
    assert!(plain.checks.iter().all(|c| c.name != ROW_TOOLBOX));
    home.toolbox_update = Some("9.9.9".to_owned());
    let snap = snapshot_of(&home, 0);
    let row = snap.checks.last().expect("the update row is last");
    assert_eq!(row.name, ROW_TOOLBOX);
    assert_eq!(row.words, "9.9.9 available");
    assert_eq!(row.kind, StatusKind::Warn);
    let fix = row.fix.as_ref().expect("the row offers the update");
    assert_eq!(
        (fix.label.as_str(), fix.go),
        (UPDATE, View::Page(PageId::Versions))
    );
    let next = snap.hero.next.expect("an update is the next thing to do");
    assert_eq!(next.aside, "Raul's Toolbox 9.9.9: Update available");
    assert_eq!(next.label, UPDATE);
    assert_eq!(next.go, View::Page(PageId::Versions));
}

#[test]
fn a_running_test_is_said_in_the_hero_and_hides_the_untested_notice() {
    let home = ready_home(&[("A", true)]).with_profiles(profiles("Hardcore"));
    assert_eq!(snapshot_of(&home, 0).snack, Some(false));
    let tokens = crate::theme::Display::default().tokens();
    let mut shell = ShellState {
        stability_running: Some(0.3),
        can_revert_stable: true,
        ..ShellState::default()
    };
    let mut jobs = Jobs::new(Arc::new(Recording::default()));
    let cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut crate::dialog::Dialogs::default(),
        jobs: &mut jobs,
        repaint: None,
    };
    let snap = home.snapshot(&cx, 0, 0);
    assert_eq!(snap.snack, None, "the job's own snackbar is the shell's");
    assert_eq!(snap.hero.sub, format!("Hardcore · {TESTING_NOW}"));
}

#[test]
fn the_untested_notice_offers_the_way_back_when_there_is_a_stable_point() {
    let home = ready_home(&[("A", true)]);
    let tokens = crate::theme::Display::default().tokens();
    let mut shell = ShellState {
        can_revert_stable: true,
        ..ShellState::default()
    };
    let mut jobs = Jobs::new(Arc::new(Recording::default()));
    let cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut crate::dialog::Dialogs::default(),
        jobs: &mut jobs,
        repaint: None,
    };
    assert_eq!(home.snapshot(&cx, 0, 0).snack, Some(true));
}

#[test]
fn the_mod_setup_is_not_one_of_the_checks_and_tale_of_two_wastelands_can_be_added() {
    let home = home_of(all_set());
    let snap = snapshot_of(&home, 0);
    assert!(snap.checks.iter().all(|c| c.name != ROW_MOD_SETUP));
    let ttw = check(&snap, ROW_TTW);
    assert_eq!(ttw.words, MARK_NOT_ADDED);
    let add = ttw.fix.as_ref().expect("a way to add it");
    assert_eq!(add.label, ADD);
    assert_eq!(add.icon, Some(crate::ui::types::IconName::Plus));
    assert_eq!(add.go, RowId::Ttw.home());
    let mut home = home_of(all_set());
    home.state.ttw_installed = Some(true);
    assert_eq!(check(&snapshot_of(&home, 0), ROW_TTW).fix, None);
    home.state.ttw_installed = None;
    home.mods_error = Some("no list".to_owned());
    assert_eq!(
        check(&snapshot_of(&home, 0), ROW_TTW).fix,
        None,
        "a mod list that was not read says nothing of TTW"
    );
}

#[test]
fn a_stopped_play_lists_what_stopped_it_with_the_first_fix_and_the_details() {
    let mut home = home_of(Config::with(
        "/c.toml",
        &[(Key::NewVegas, "/g"), (Key::Instance, "/s/instance")],
    ));
    home.state.load_order = Fetch::Failed("no list".to_owned());
    home.check = Some(PlayCheck::Stopped {
        rows: home.failed_checks(),
    });
    let stop = snapshot_of(&home, 0).stop.expect("the stop");
    assert_eq!(stop.head, "Play stopped: 2 checks failed");
    assert!(!stop.warn);
    let names: Vec<&str> = stop.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(
        names,
        [ROW_LOAD_ORDER, ROW_STORAGE],
        "the step readiness names first"
    );
    let first = stop.first.unwrap();
    assert_eq!(
        (first.label.as_str(), first.go),
        (FIX, View::Page(PageId::LoadOrder))
    );
    assert_eq!(
        stop.details,
        format!(
            "Play stopped: 2 checks failed\n{ROW_LOAD_ORDER}: {WHY_ORDER}\n{ROW_STORAGE}: {MARK_PROBLEM}"
        )
    );
    home.check = Some(PlayCheck::Stopped {
        rows: vec![(ROW_STORAGE, WHY_NOT_SET, View::Page(PageId::Settings))],
    });
    assert_eq!(
        snapshot_of(&home, 0).stop.unwrap().head,
        "Play stopped: 1 check failed"
    );
}

#[test]
fn the_warnings_before_play_come_with_their_buttons() {
    let mut home = stale_lod_home();
    home.state.lod_freshness = Some(raul_ui_model::pages::lod::Freshness::Stale);
    let tokens = crate::theme::Display::default().tokens();
    let mut shell = ShellState {
        can_revert_stable: true,
        ..ShellState::default()
    };
    let mut jobs = Jobs::new(Arc::new(Recording::default()));
    let cx = PageCx {
        tokens: &tokens,
        shell: &mut shell,
        dialogs: &mut crate::dialog::Dialogs::default(),
        jobs: &mut jobs,
        repaint: None,
    };
    let stop = home.snapshot(&cx, 0, 0).stop.expect("the warnings");
    assert_eq!(stop.head, "Before you play: 2 warnings");
    assert!(stop.warn);
    assert_eq!(stop.first, None);
    let lod = &stop.rows[0];
    assert_eq!(
        (lod.name.as_str(), lod.button),
        (ROW_LOD, Some(REBUILD_LOD))
    );
    assert_eq!(lod.go, View::Page(PageId::Lod));
    let setup = &stop.rows[1];
    assert_eq!(setup.name, ROW_MOD_SETUP);
    assert!(setup.test && setup.revert, "the run and the way back");
    assert_eq!(setup.why, TAG_UNTESTED);
    assert_eq!(setup.go, View::Page(PageId::Stability));
    // A LOD that was never built is built, not rebuilt; any other warned check is reviewed.
    home.state.lod_generated = Some(false);
    home.state.lod_masters = 2;
    let stop = home.snapshot(&cx, 0, 0).stop.unwrap();
    assert_eq!(stop.rows[0].button, Some(BUILD_LOD));
    home.state.lod_masters = 0;
    home.state.lod_generated = Some(true);
    home.check = Some(PlayCheck::Warned);
    assert_eq!(
        home.snapshot(&cx, 0, 0).stop.unwrap().rows[0].button,
        Some(REBUILD_LOD)
    );
}

#[test]
fn the_checks_before_play_count_the_reads_that_came_in() {
    let mut home = home_of(all_set());
    assert_eq!(
        snapshot_of(&home, 0).job,
        None,
        "nothing waits for the checks"
    );
    home.state.config = Fetch::Loading;
    home.play_waiting = true;
    let job = snapshot_of(&home, 0).job.expect("the job");
    assert_eq!(job.bar.label.as_deref(), Some("Check 1 of 5"));
    home.state.config = Fetch::Ready(all_set());
    home.state.order_errors = Fetch::Loading;
    home.state.instance_exists = None;
    let job = snapshot_of(&home, 0).job.expect("the job");
    assert_eq!(job.bar.label.as_deref(), Some("Check 3 of 5"));
    home.state.instance_exists = Some(true);
    let job = snapshot_of(&home, 0).job.expect("the job");
    assert_eq!(job.bar.label.as_deref(), Some("Check 5 of 5"));
    home.state.order_errors = Fetch::Ready(0);
    assert_eq!(
        snapshot_of(&home, 0).job,
        None,
        "the reads are in, so Play goes on"
    );
}

#[test]
fn a_game_that_did_not_start_says_what_the_command_said_without_its_command_line_hints() {
    let mut home = home_of(all_set());
    assert_eq!(snapshot_of(&home, 0).failed, None);
    home.state.launch = Launch::Failed("refused; run `nvmod rollback`".to_owned());
    let failed = snapshot_of(&home, 0).failed.expect("the failure");
    assert_eq!(failed.what, RUN_FAILED.what);
    assert!(
        failed.detail.starts_with(RUN_FAILED.detail),
        "{}",
        failed.detail
    );
    assert!(failed.detail.contains("Check the Instance with the Doctor"));
    assert!(!failed.detail.contains("nvmod rollback"));
}

// ---------------------------------------------------------------------------------------------------------------
// What the buttons do

/// The window with the fixture `name` of this page shown, its jobs recorded in `exec`.
fn open(name: &str, exec: &Arc<Recording>) -> Harness<'static, App> {
    let mut h = harness(name, exec.clone());
    h.run_steps(4);
    h
}

#[test]
fn cancel_on_the_checks_before_play_drops_the_play_that_waited() {
    let exec = Arc::new(Recording::default());
    let mut h = open("play-checking", &exec);
    assert!(
        h.query_all_by_label_contains(JOB_TITLE).count() > 0,
        "the job card"
    );
    assert!(hero_says(&h, LINE_ATTENTION) || h.query_by_label(STATE_CHECKING).is_some());
    h.state_mut().shell_mut().play_requested = true;
    h.get_by_label(CANCEL).click();
    h.run_steps(4);
    assert_eq!(h.query_all_by_label_contains(JOB_TITLE).count(), 0, "gone");
    assert!(
        !h.state_mut().shell_mut().play_requested,
        "no game starts later without a click"
    );
}

#[test]
fn a_stopped_play_lists_its_checks_and_each_row_and_the_fix_open_their_page() {
    let exec = Arc::new(Recording::default());
    let mut h = open("play-stopped", &exec);
    assert!(h.query_by_label("Play stopped: 2 checks failed").is_some());
    assert!(h.query_by_label(WHY_NOT_SET).is_some());
    assert!(h.query_by_label(WHY_ORDER).is_some());
    h.get_all_by_label(ROW_LOAD_ORDER).next().unwrap().click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::LoadOrder));
    let mut h = open("play-stopped", &exec);
    h.get_by_role_and_label(egui::Role::Button, FIX).click();
    h.run_steps(4);
    assert_eq!(
        h.state().view(),
        View::Page(PageId::Settings),
        "the fix of the first check"
    );
}

#[test]
fn copy_details_puts_the_stopped_checks_on_the_clipboard() {
    let exec = Arc::new(Recording::default());
    let mut h = open("play-stopped", &exec);
    h.get_by_role_and_label(egui::Role::Button, msg::COPY_DETAILS)
        .click();
    let mut text = None;
    for _ in 0..8 {
        h.step();
        text = text.or_else(|| {
            h.output()
                .platform_output
                .commands
                .iter()
                .find_map(|c| match c {
                    egui::OutputCommand::CopyText(text) => Some(text.clone()),
                    _ => None,
                })
        });
    }
    let text = text.expect("copied");
    assert!(
        text.starts_with("Play stopped: 2 checks failed\n"),
        "{text}"
    );
    assert!(
        text.contains(&format!("{ROW_LOAD_ORDER}: {WHY_ORDER}")),
        "{text}"
    );
}

#[test]
fn the_warned_checks_have_their_own_buttons_and_play_anyway() {
    let exec = Arc::new(Recording::default());
    let mut h = open("play-warned", &exec);
    assert!(h.query_by_label("Before you play: 1 warning").is_some());
    assert!(h.query_by_label("Before you play: 1 warning").is_some());
    h.get_all_by_role_and_label(egui::Role::Button, RUN_STABILITY_TEST)
        .next()
        .unwrap()
        .click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Stability));
}

#[test]
fn the_checks_fix_button_opens_the_page_of_the_check() {
    let exec = Arc::new(Recording::default());
    let mut h = open("no-storage", &exec);
    h.get_all_by_role_and_label(egui::Role::Button, FIX)
        .next()
        .unwrap()
        .click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Settings));
}

#[test]
fn the_state_hero_has_a_button_for_the_next_thing_to_do() {
    let exec = Arc::new(Recording::default());
    let mut h = open("first-run", &exec);
    assert!(
        hero_says(&h, &format!("{ROW_NEW_VEGAS}: {WHY_NOT_SET}"))
            || h.query_by_label(FIX).is_some()
    );
    h.get_all_by_role_and_label(egui::Role::Button, FIX)
        .next()
        .unwrap()
        .click();
    h.run_steps(4);
    assert_eq!(h.state().view(), View::Page(PageId::Settings));
}
