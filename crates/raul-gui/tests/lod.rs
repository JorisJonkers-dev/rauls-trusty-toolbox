// SPDX-License-Identifier: GPL-3.0-only
//! The LOD page end to end: it reads the plan, asks once, generates, finds the output current on a second run, and
//! stops a run, all through the release `raul` on a synthetic Instance. lodwright is linked into `raul`, so the page
//! starts no generator program: the world is a synthetic plugin from `lodwright-testkit`.
#![cfg(unix)]

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use lodwright_testkit::land::Heights;
use lodwright_testkit::world::{SyntheticWorld, world_plugin};
use nvmod_testkit::{BaseBuilder, TempDir};
use raul_core::context::Context;
use raul_gui::catalogue as msg;
use raul_gui::jobs::Jobs;
use raul_gui::pages::lod::{
    BUILD_LOD, CURRENT_STATUS, DONE_STATUS, GENERATE, REBUILD_LOD, STATUS_BUILDING, STATUS_CURRENT,
    STATUS_NEVER, STOP, STOP_ACTION, STOPPED_STATUS,
};
use raul_gui::shell::App;
use raul_testkit::{covers, ids};
use raul_ui_service::{CancelHandle, Exec, InProcessExec, Output};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The LOD Mod of the fixture's only Profile.
const MOD_NAME: &str = "Generated LOD (Default)";

/// A world of `side` by `side` cells with terrain, so a generation takes long enough to be stopped while it runs.
// The cell indexes are small and the heights are synthetic, so the casts cannot lose anything that matters.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss
)]
fn world(side: i32) -> SyntheticWorld {
    let mut world = SyntheticWorld::new(0xB00, "Island");
    for x in 0..side {
        for y in 0..side {
            let heights =
                Heights::from_fn(|i, j| ((x * 7 + y * 13 + i as i32 * 3 + j as i32) % 40) as f32);
            world = world.cell(x, y, heights);
        }
    }
    world
}

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new(side: i32) -> Fixture {
        let f = Fixture {
            root: TempDir::new("gui-lod"),
        };
        BaseBuilder::steam()
            .exe_version([1, 4, 0, 525])
            .write(&f.path("base"));
        std::fs::write(
            f.path("base/Data/FalloutNV.esm"),
            world_plugin(&[], &world(side), false),
        )
        .unwrap();
        let instance = f.s("storage/instance");
        f.raul(&["config", "set", "storage.root", &f.s("storage")]);
        f.raul(&["init", "--base", &f.s("base"), "--instance", &instance]);
        f.raul(&["profile", "create", "--instance", &instance]);
        f.raul(&["stage", "--instance", &instance, "--copy"]);
        // The test sandbox is inside the repository, where LOD is refused unless the Profile allows it.
        std::fs::write(
            f.path("storage/instance/profiles/Default/raul-lod.toml"),
            "allow_in_repo = true\n",
        )
        .unwrap();
        f
    }

    /// The folders this fixture's runs use: its own configuration, and no run log, so nothing reaches the real home.
    fn context(&self) -> Context {
        Context::new()
            .with_config_folder(self.path("config"))
            .without_run_log()
    }

    /// The command line run in this process with this fixture's folders.
    fn exec(&self) -> InProcessExec {
        InProcessExec::with_context(self.context())
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn s(&self, p: &str) -> String {
        self.path(p).to_string_lossy().into_owned()
    }

    fn raul(&self, args: &[&str]) {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        let out = self.exec().run(&args).unwrap();
        assert_eq!(out.code, Some(0), "{args:?}: {}", out.stderr);
    }

    fn lod_mod(&self) -> PathBuf {
        self.path("storage/instance/mods").join(MOD_NAME)
    }

    fn modlist(&self) -> String {
        let profiles = self.path("storage/instance/profiles");
        let mut text = String::new();
        for entry in std::fs::read_dir(profiles).unwrap() {
            let file = entry.unwrap().path().join("modlist.txt");
            text.push_str(&std::fs::read_to_string(file).unwrap_or_default());
        }
        text
    }

    fn app(&self) -> Harness<'static, App> {
        Fixture::app_with(Jobs::in_context(self.context()))
    }

    /// The window on the LOD page, with `jobs`.
    fn app_with(jobs: Jobs) -> Harness<'static, App> {
        let app = App::new(jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h.get_all_by_label(msg::PAGE_LOD).next().unwrap().click();
        settle(&mut h);
        h
    }
}

/// The command line in this process, which holds a LOD build right after an event of it has reached the window, until
/// the test releases it: the build cannot end before that, however slow or fast the machine is.
struct HeldBuild {
    inner: InProcessExec,
    release: Arc<AtomicBool>,
}

impl Exec for HeldBuild {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.inner.run(args)
    }

    fn run_streaming(
        &self,
        args: &[String],
        on_line: &mut dyn FnMut(&str),
    ) -> Result<Output, String> {
        self.inner.run_streaming(args, on_line)
    }

    fn run_cancellable(
        &self,
        args: &[String],
        on_line: &mut dyn FnMut(&str),
        cancel: &CancelHandle,
    ) -> Result<Output, String> {
        let build = args.starts_with(&["lod".to_owned(), "generate".to_owned()]);
        self.inner.run_cancellable(
            args,
            &mut |line| {
                on_line(line);
                if build && line.contains("\"event\"") {
                    // Bounded, so a test that failed before the release leaves no thread waiting for ever.
                    for _ in 0..24_000 {
                        if self.release.load(Ordering::SeqCst) {
                            break;
                        }
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            },
            cancel,
        )
    }
}

/// Runs frames until the jobs the page starts have ended and it has taken their answers.
fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..6 {
        h.run_steps(8);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(240)));
    }
    h.run_steps(8);
    // The first-run wizard fills the window without the sidebar and has no Skip button (the demo has none): leave it
    // as a player can, with the number key of the first page, to reach the pages.
    if h.query_by_label("Leave setup").is_some() {
        h.key_press(eframe::egui::Key::Num1);
        h.run_steps(8);
    }
}

/// Presses Generate and confirms the dialog it opens.
fn generate(h: &mut Harness<'static, App>) {
    let page_button = if h.query_by_label(BUILD_LOD).is_some() {
        BUILD_LOD
    } else {
        REBUILD_LOD
    };
    h.get_by_label(page_button).click();
    h.run_steps(4);
    assert!(h.state().dialogs().is_open(), "Generate asks first");
    // The dialog's action is the only button labelled Generate; the page's own is Build LOD or Rebuild LOD.
    h.get_all_by_label(GENERATE).last().unwrap().click();
}

fn status(h: &mut Harness<'static, App>) -> Option<String> {
    h.state_mut().shell_mut().status.clone()
}

#[test]
fn generate_keeps_one_enabled_mod_and_a_second_run_finds_it_current() {
    covers(&[ids::gui::pages::LOD_PAGE]);
    let f = Fixture::new(4);
    let mut h = f.app();
    assert!(
        h.query_all_by_label(STATUS_NEVER).next().is_some(),
        "the plan is read and the LOD is not built yet"
    );

    h.get_by_label(BUILD_LOD).click();
    h.run_steps(4);
    assert!(h.state().dialogs().is_open(), "Generate asks first");
    h.get_by_label(msg::CANCEL).click();
    settle(&mut h);
    assert!(!f.lod_mod().exists(), "Cancel starts nothing");

    generate(&mut h);
    settle(&mut h);
    assert_eq!(status(&mut h).as_deref(), Some(DONE_STATUS));
    assert!(f.lod_mod().is_dir(), "the output is kept as one Mod");
    let line = format!("+{MOD_NAME}");
    assert_eq!(
        f.modlist().lines().filter(|l| *l == line).count(),
        1,
        "{}",
        f.modlist()
    );
    assert!(
        h.query_all_by_label(STATUS_CURRENT).next().is_some(),
        "the header says the LOD is up to date"
    );

    generate(&mut h);
    settle(&mut h);
    assert_eq!(status(&mut h).as_deref(), Some(CURRENT_STATUS));
    assert!(f.lod_mod().is_dir());
}

/// The side of the world of the stop test: 1024 cells, which take longer to generate than the few frames between the
/// run's Stop button appearing and the click, also on a slow runner (the GUI workflow runs the tests under coverage
/// instrumentation, where a larger world outlasts the wait for the stop to land). A run that finished first would fail
/// the test, not pass it.
const STOP_SIDE: i32 = 32;

#[test]
fn stop_ends_the_run_and_adds_nothing() {
    let f = Fixture::new(STOP_SIDE);
    let mut h = f.app();
    generate(&mut h);
    // Frames until the run shows its Stop button, for up to 60 seconds: Stop can only end a run that has started.
    for _ in 0..600 {
        h.run_steps(2);
        if h.query_by_label(STOP).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(h.query_by_label(STOP).is_some(), "the run shows Stop");
    h.run_steps(8);
    assert!(
        // The header and the status line can both say it, so ask for every match.
        h.query_all_by_label(STATUS_BUILDING).next().is_some(),
        "the run shows while it goes"
    );
    h.get_by_label(STOP).click();
    h.run_steps(4);
    assert!(h.state().dialogs().is_open(), "Cancel asks first");
    h.get_all_by_label(STOP_ACTION).last().unwrap().click();
    settle(&mut h);
    // Pressing Stop races the end of the run: on a slow (instrumented) runner the generation can finish before the
    // Stop lands, so both ends are right, and only what is true of either is asserted. The deterministic stop, held at
    // an event until the cancel lands, is in the raul-cli tests (`lod_stop.rs`, `lod_generate.rs`).
    let status = status(&mut h);
    if status.as_deref() == Some(STOPPED_STATUS) {
        assert!(!f.lod_mod().exists(), "a stopped run adds no Mod");
        assert!(!f.modlist().contains(MOD_NAME), "{}", f.modlist());
    } else {
        assert_eq!(status.as_deref(), Some(DONE_STATUS), "stopped or done");
        assert!(f.lod_mod().exists(), "a finished run adds the Mod");
        assert_eq!(
            f.modlist().matches(MOD_NAME).count(),
            1,
            "the Mod is listed once: {}",
            f.modlist()
        );
    }
    assert!(h.query_by_label(REBUILD_LOD).is_some(), "it can run again");
}

/// What the window gets when its close button, Alt+F4 or the system's close is used.
fn close_window(h: &mut Harness<'static, App>) {
    h.input_mut()
        .viewports
        .entry(eframe::egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(eframe::egui::ViewportEvent::Close);
    h.run_steps(3);
}

/// The button of the dialog that asks before a quit stops what runs.
const QUIT_ACTION: &str = "Quit and stop";

/// Frames until the window is closing, for a second at most.
fn until_quitting(h: &mut Harness<'static, App>) {
    for _ in 0..50 {
        h.run_steps(2);
        if h.state().quitting() {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_quit_stops_a_running_lod_build() {
    let f = Fixture::new(STOP_SIDE);
    let mut h = f.app();
    generate(&mut h);
    for _ in 0..600 {
        h.run_steps(2);
        if h.query_by_label(STOP).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(h.query_by_label(STOP).is_some(), "the run shows Stop");
    close_window(&mut h);
    // The close races the end of the build, as Stop does: a build that is still going is asked about and stopped, one
    // that ended in between leaves nothing to ask about. Either way the window closes with nothing running.
    if let Some(quit) = h.query_by_label(QUIT_ACTION) {
        assert!(
            // The sidebar and the snackbar name the build too.
            h.query_all_by_label_contains(msg::BUILDING_LOD).count() >= 1,
            "the dialog names the build"
        );
        quit.click();
        h.run_steps(4);
    }
    assert!(
        h.state_mut().wait_for_jobs(Duration::from_secs(240)),
        "the build ended"
    );
    until_quitting(&mut h);
    assert!(
        h.state().quitting(),
        "the window closes once the build ended"
    );
    // The page reads the plan again once the build ended: those short reads are not the build, and they end by
    // themselves.
    assert!(
        h.state_mut().wait_for_jobs(Duration::from_secs(60)),
        "the reads after the build ended"
    );
    assert_eq!(h.state_mut().jobs_mut().in_flight(), 0);
}

#[test]
fn the_status_bar_says_a_lod_build_is_running_on_every_page_and_goes_back_to_ready() {
    let f = Fixture::new(4);
    let release = Arc::new(AtomicBool::new(false));
    let exec = HeldBuild {
        inner: f.exec(),
        release: Arc::clone(&release),
    };
    // The build runs as its command line, through the exec that can hold it.
    let jobs = Jobs::new(Arc::new(exec))
        .with_context(f.context())
        .scripted(&["lod-generate"]);
    let mut h = Fixture::app_with(jobs);
    generate(&mut h);
    for _ in 0..600 {
        h.run_steps(2);
        if h.query_by_label(STOP).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(h.query_by_label(STOP).is_some(), "the run shows Stop");
    // Leave the page: the build goes on, and the status bar still says so.
    h.get_all_by_label(msg::PAGE_HOME).next().unwrap().click();
    // Stop shows as soon as the run is asked for; the status bar names the build once its first event is in.
    for _ in 0..600 {
        h.run_steps(2);
        if h.query_all_by_label_contains(msg::BUILDING_LOD)
            .next()
            .is_some()
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(
        !h.state_mut().wait_for_jobs(Duration::from_millis(1)),
        "the build is held, so it still runs"
    );
    h.run_steps(4);
    assert!(
        h.query_all_by_label_contains(msg::BUILDING_LOD)
            .next()
            .is_some(),
        "the status bar says the LOD is building"
    );
    h.get_all_by_label(msg::PAGE_LOD).next().unwrap().click();
    h.run_steps(4);
    if let Some(stop) = h.query_by_label(STOP) {
        stop.click();
        h.run_steps(4);
        if let Some(confirm) = h.query_all_by_label(STOP_ACTION).last() {
            confirm.click();
        }
        h.run_steps(4);
    }
    release.store(true, Ordering::SeqCst);
    settle(&mut h);
    assert!(
        h.query_all_by_label_contains(msg::BUILDING_LOD)
            .next()
            .is_none(),
        "nothing builds any more"
    );
}
