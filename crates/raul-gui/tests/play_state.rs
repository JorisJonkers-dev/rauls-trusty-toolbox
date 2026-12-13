// SPDX-License-Identifier: GPL-3.0-only
//! What the top bar's Play shows in each state (#963): Play, Starting, Stop while the game runs, the job that holds
//! the game with a way to it, and a disabled Play that says why the game cannot start.

use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_cli::scene::{BenchEnd, BenchSummary};
use raul_gui::catalogue as msg;
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_testkit as _;
use raul_ui_model::pages::{PageId, View};
use raul_ui_service::benchmark::{BenchRunner, BenchmarkRequest};
use raul_ui_service::{Exec, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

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

/// A benchmark that holds the game until it is let go.
struct HeldBench(Arc<AtomicBool>);

impl BenchRunner for HeldBench {
    fn bench(&self, _stop: &(dyn Fn() -> bool + Sync)) -> Result<BenchEnd, String> {
        while !self.0.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(BenchEnd::Done(BenchSummary {
            routes: Vec::new(),
            name: "quick-1".into(),
            avg_fps: 50.0,
            low1_fps: 30.0,
            frame_ms: 20.0,
            p99_ms: 25.0,
            places: Vec::new(),
        }))
    }
}

fn app(jobs: Jobs, game: bool) -> App {
    let mut app =
        App::new(jobs.scripted(&["config-list", "config-get", "config-set", "config-unset"]));
    app.shell_mut().new_vegas = game.then(|| "/games/New Vegas".to_owned());
    app
}

fn harness(app: App) -> Harness<'static, App> {
    Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        })
}

fn quiet() -> Jobs {
    Jobs::new(Arc::new(Quiet))
}

#[test]
fn play_is_available_when_nothing_is_in_the_way() {
    let mut h = harness(app(quiet(), true));
    h.run_steps(3);
    let play = h.get_by_label(msg::PLAY);
    assert!(!play.accesskit_node().is_disabled());
}

#[test]
fn play_without_a_game_folder_is_off_and_says_why_in_its_tooltip() {
    let mut h = harness(app(quiet(), false));
    h.run_steps(3);
    assert!(h.get_by_label(msg::PLAY).accesskit_node().is_disabled());
    h.get_by_label(msg::PLAY).hover();
    h.run_steps(30);
    assert!(
        h.query_by_label_contains(msg::PLAY_NO_GAME.what).is_some(),
        "the tooltip names the reason"
    );
    // A press does nothing and opens nothing.
    h.get_by_label(msg::PLAY).click();
    h.run_steps(3);
    assert!(!h.state().dialogs().is_open());
}

// Starting and Stop come from Home's own state every frame; their journeys are in the Home page tests
// (`play_in_the_top_bar_starts_one_game_and_turns_into_stop...`), and the rule itself in `play_state`'s tests.

#[test]
fn a_job_that_holds_the_game_is_shown_with_a_way_to_it_and_play_returns_when_it_ends() {
    let go = Arc::new(AtomicBool::new(false));
    let jobs = quiet().with_bench(Arc::new(HeldBench(go.clone())));
    let mut app = app(jobs, true);
    app.jobs_mut()
        .start_benchmark(&BenchmarkRequest {
            instance: None,
            profile: None,
            window: None,
            settings: None,
        })
        .unwrap();
    let mut h = harness(app);
    h.run_steps(3);
    let held = "Benchmark running (Go to)";
    for _ in 0..200 {
        if h.query_by_label(held).is_some() {
            break;
        }
        h.run_steps(2);
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(h.query_by_label(held).is_some(), "the bar shows the job");
    assert!(
        h.query_by_label(msg::PLAY).is_none(),
        "no play icon that does nothing"
    );
    h.get_by_label(held).click();
    h.run_steps(3);
    assert_eq!(h.state().view(), View::Page(PageId::Benchmarks));
    go.store(true, Ordering::SeqCst);
    for _ in 0..500 {
        h.run_steps(2);
        if h.query_by_label(msg::PLAY).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        h.query_by_label(msg::PLAY).is_some(),
        "Play is back once the job ended"
    );
    assert!(h.query_by_label(held).is_none());
}
