// SPDX-License-Identifier: GPL-3.0-only
//! Draws every page fixture, and the overlays of the shell, as PNG files in a folder, for a person to look at:
//! `cargo run --example pictures -- <folder>`. Nothing compares them and CI does not run this; what the pages do is
//! tested by the tests.

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_gui::catalogue as msg;
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_service::{Exec, Output};
use std::path::{Path, PathBuf};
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

fn jobs() -> Jobs {
    Jobs::new(Arc::new(Quiet)).scripted(&[
        "config-list",
        "config-get",
        "config-set",
        "config-unset",
        "update-check",
        "update-status",
        "update-download",
        "update-install",
        "update-rollback",
    ])
}

fn harness(app: App) -> Harness<'static, App> {
    Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        })
}

fn save(h: &mut Harness<'_, App>, folder: &Path, name: &str) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    h.render()?
        .save(folder.join(format!("{name}.png")))
        .map_err(|e| format!("{name}: {e}"))
}

fn main() -> Result<(), String> {
    let out: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: pictures <folder>")?
        .into();
    for fixture in pages::fixtures() {
        let slug = fixture.page.view().slug();
        let name = format!("{slug}-{}", fixture.name);
        let mut h = harness(App::fixture(fixture, jobs()));
        // A page with a moving progress bar never settles; take the frame after the allowed steps.
        let _ = h.try_run();
        save(&mut h, &out.join(slug), &name)?;
    }
    for name in [
        "about",
        "play-blocked",
        "profile-menu",
        "palette",
        "shortcuts",
    ] {
        let mut h = harness(App::new(jobs()));
        h.run();
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10));
        h.run();
        match name {
            "about" => {
                h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K);
                h.run();
                h.get_by_role(egui::accesskit::Role::TextInput)
                    .type_text(msg::ABOUT);
                h.run();
                h.key_press(egui::Key::Enter);
            }
            "play-blocked" => h.get_by_label(msg::PLAY).click(),
            "profile-menu" => h
                .get_all_by_label_contains("Profile ")
                .next()
                .ok_or("no profile chip")?
                .click(),
            "palette" => h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K),
            _ => h.get_by_label(msg::SHORTCUTS).click(),
        }
        h.run_steps(4);
        save(&mut h, &out.join("shell"), &format!("shell-{name}"))?;
    }
    Ok(())
}
