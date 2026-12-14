// SPDX-License-Identifier: GPL-3.0-only
//! SIGTERM, SIGINT and a logout quit the window without asking (#989). The signal flag is process-wide, so this is the
//! only test of its binary.

use eframe::egui;
use egui_kittest::Harness;
use raul_gui::jobs::Jobs;
use raul_gui::shell::App;
use raul_testkit as _;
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

#[test]
fn a_signal_quits_the_window_without_asking() {
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            App::new(Jobs::new(Arc::new(Quiet)))
        });
    h.run_steps(3);
    assert!(!raul_gui::signalled());
    assert!(!h.state().quitting());
    raul_gui::signal_quit(&egui::Context::default());
    h.run_steps(5);
    assert!(h.state().quitting(), "the window quits");
    assert!(!h.state().dialogs().is_open(), "and does not ask");
}
