// SPDX-License-Identifier: GPL-3.0-only
//! The Toolbox GUI on egui (ADR-0012), built into the release `raul` (ADR-0004).
//!
//! * [`shell`]: the window: top bar, sidebar, page header, footer, routing and the dialog layer.
//! * [`pages`]: the page registry, one file per page or flow.
//! * [`theme`], [`fonts`] and [`catalogue`]: the colours, the bundled Inter and every string.
//! * [`dialog`] and [`jobs`]: modal dialogs, and `raul` commands running in the background.
//! * [`widgets`]: the redesign's widget kit, the cards, rows, buttons, tags and bars of the spec's section 4.
//! * [`ui`]: the design demo's component set, one component per `Ui*.vue` of `docs/design/demo-vue/src/ui`.
//!
//! The GUI renders the toolkit-free view model of `raul-ui-model` and changes nothing itself: every write is a
//! `raul` command started through `raul-ui-service`.

#![allow(clippy::must_use_candidate, clippy::module_name_repetitions)]

#[cfg(test)]
use raul_testkit as _;

pub mod app_icon;
pub mod blocks;
pub mod catalogue;
pub mod changes;
pub mod dialog;
pub mod engine_check;
pub mod fonts;
pub mod icons;
pub mod jobs;
pub mod layout;
pub mod live;
pub mod local_time;
pub mod mark;
pub mod overlays;
pub mod pages;
pub mod picker;
pub mod play_state;
pub mod shell;
pub mod stepper;
pub mod store;
pub mod theme;
pub mod ui;
pub mod widgets;

use std::process::ExitCode;

/// Set once the window drew the frames the smoke test waits for; `open` reports success only then.
pub static SMOKE_FRAMES_DRAWN: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// The environment variable that makes the window close after its first frames: the headless smoke test.
pub const SMOKE_ENV: &str = "RAUL_GUI_SMOKE";

/// Makes `raul run` start the game in this binary's play mode when the build links the engine (ADR-0016). `main`
/// calls it before anything else runs a command: the command line and the Play button, which runs `raul run` in
/// process, both ask `raul_cli::play::enabled`.
pub fn enable_play_mode() {
    enable_play_mode_if(raul_engine::ENGINE_LINKED);
}

fn enable_play_mode_if(engine_linked: bool) {
    if engine_linked {
        raul_cli::play::enable();
    }
}

/// Installs the fonts and the default display (the dark theme, 14 px text) in `ctx`. They apply from the next
/// frame, so a host calls this before the first one (eframe's creation closure, a test harness's context setup);
/// [`shell::App`] does it itself otherwise.
pub fn set_up(ctx: &eframe::egui::Context) {
    set_up_with(ctx, theme::Display::default());
}

/// [`set_up`] with the display the person left on, as the state file holds it.
pub fn set_up_with(ctx: &eframe::egui::Context, display: theme::Display) {
    fonts::install(ctx);
    theme::apply(ctx, display);
    ctx.data_mut(|d| d.insert_temp(set_up_id(), true));
}

/// Whether [`set_up`] ran on `ctx`.
pub fn is_set_up(ctx: &eframe::egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(set_up_id()).unwrap_or(false))
}

fn set_up_id() -> eframe::egui::Id {
    eframe::egui::Id::unique("raul-gui-set-up")
}

/// The window's native options: 1280 by 800 (the Steam Deck), down to the narrow layout's 402 px.
pub fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(catalogue::BRAND)
            .with_icon(std::sync::Arc::new(app_icon::window_icon()))
            .with_app_id("dev.jorisjonkers.raul")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([402.0, 480.0]),
        // Metal on macOS and Direct3D on Windows; OpenGL (which software rendering covers) elsewhere.
        renderer: if cfg!(any(target_os = "macos", target_os = "windows")) {
            eframe::Renderer::Wgpu
        } else {
            eframe::Renderer::Glow
        },
        ..eframe::NativeOptions::default()
    }
}

/// Opens the window and returns when it is closed. With [`SMOKE_ENV`] set, it closes itself after a few frames
/// and says so on standard output.
pub fn open() -> ExitCode {
    // Every program the window starts ends with it, even when it is killed (#989).
    raul_runner::become_owner();
    let smoke = std::env::var_os(SMOKE_ENV).is_some();
    let result = eframe::run_native(
        catalogue::BRAND,
        native_options(),
        Box::new(move |cc| {
            quit_on_signals(&cc.egui_ctx);
            let mut app = shell::App::new(jobs::Jobs::real());
            app.shell_mut().picker = picker::Picker::native();
            app.shell_mut().home = shell::home();
            let app = if let Some(store) = store::Store::standard() {
                app.with_store(store, &cc.egui_ctx)
            } else {
                set_up(&cc.egui_ctx);
                app
            };
            Ok(Box::new(if smoke { app.closing_after(3) } else { app }))
        }),
    );
    match result {
        Ok(()) if smoke && !SMOKE_FRAMES_DRAWN.load(std::sync::atomic::Ordering::SeqCst) => {
            eprintln!("raul: the window closed before it drew a frame");
            ExitCode::from(raul_cli::FOUND)
        }
        Ok(()) => {
            if smoke {
                println!("raul: the window opened and closed");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("raul: the window could not be opened: {e}");
            eprintln!("raul: every command still works from a terminal; `raul help` lists them");
            ExitCode::from(raul_cli::FOUND)
        }
    }
}

/// Set when the process was asked to end: SIGTERM, SIGINT, SIGHUP (a logout), or the console's Ctrl+C on Windows.
static QUIT_SIGNAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// How long after a signal the process ends even when the window does not answer (it is stuck): what it started ends
/// with it ([`raul_runner::exit_with_owner`]).
const SIGNAL_DEADLINE: std::time::Duration = std::time::Duration::from_secs(15);

/// Whether the process was asked to end by a signal. The window then stops its jobs without asking and closes.
#[must_use]
pub fn signalled() -> bool {
    QUIT_SIGNAL.load(std::sync::atomic::Ordering::SeqCst)
}

/// Asks the window to quit as a signal would (what the handler does, and what a test does).
pub fn signal_quit(ctx: &eframe::egui::Context) {
    QUIT_SIGNAL.store(true, std::sync::atomic::Ordering::SeqCst);
    ctx.request_repaint();
}

/// Handles SIGTERM, SIGINT and SIGHUP as a quit, which the window does without asking (#989). Before, the window
/// ignored them.
fn quit_on_signals(ctx: &eframe::egui::Context) {
    let ctx = ctx.clone();
    let _ = ctrlc::set_handler(move || {
        signal_quit(&ctx);
        std::thread::sleep(SIGNAL_DEADLINE);
        std::process::exit(143);
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn raul_run_uses_the_play_mode_only_once_a_build_that_links_the_engine_turns_it_on() {
        super::enable_play_mode_if(false);
        assert!(!raul_cli::play::enabled());
        super::enable_play_mode_if(true);
        assert!(raul_cli::play::enabled());
    }
}
