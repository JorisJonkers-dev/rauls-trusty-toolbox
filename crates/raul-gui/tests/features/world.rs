// SPDX-License-Identifier: GPL-3.0-only
//! The state one scenario carries: the app window and what the steps have asked of it.
//!
//! Every scenario gets a fresh window with no state file (`App::new` without a store), a job runner that answers
//! from a script, and the keychain stub of `common`, so nothing reaches the owner's home, data or keychain.

use crate::common::no_nexus;
use egui_kittest::Harness;
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_ui_service::{Exec, Output};
use std::sync::Arc;

/// Answers every command with an empty success report, as a fixture with no setup does.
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

/// The window of one scenario.
pub struct Window {
    pub harness: Harness<'static, App>,
}

#[derive(Default, cucumber::World)]
pub struct World {
    pub window: Option<Window>,
}

impl std::fmt::Debug for World {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("World")
            .field("open", &self.window.is_some())
            .finish()
    }
}

impl World {
    /// Opens a fresh window on Home with its state cleared.
    pub fn open_fresh(&mut self) {
        let app = App::new(
            Jobs::new(Arc::new(Quiet))
                .scripted(&["config-list", "config-get", "config-set", "config-unset"])
                .with_nexus(no_nexus()),
        );
        let harness = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        self.window = Some(Window { harness });
    }

    /// The window, which a step needs open.
    ///
    /// # Panics
    /// When no scenario step opened it; the feature's Background does that.
    pub fn win(&mut self) -> &mut Window {
        self.window
            .as_mut()
            .expect("the Background opens the demo window first")
    }
}
