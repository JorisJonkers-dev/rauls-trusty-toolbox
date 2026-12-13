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
        "profile-new",
        "profile-duplicate",
        "profile-rename",
        "profile-delete",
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
            "profile-new" | "profile-duplicate" | "profile-rename" | "profile-delete" => {
                if name == "profile-delete" {
                    // The last profile cannot be deleted: make a second one first.
                    h.get_all_by_label_contains("Profile ")
                        .next()
                        .ok_or("no profile chip")?
                        .click();
                    h.run_steps(4);
                    h.get_all_by_label_contains("New profile")
                        .next()
                        .ok_or("no menu row")?
                        .click();
                    h.run_steps(4);
                    h.get_by_role(egui::accesskit::Role::TextInput)
                        .type_text("Hardcore");
                    h.key_press(egui::Key::Enter);
                    h.run_steps(4);
                }
                h.get_all_by_label_contains("Profile ")
                    .next()
                    .ok_or("no profile chip")?
                    .click();
                h.run_steps(4);
                let word = match name {
                    "profile-new" => "New profile",
                    "profile-duplicate" => "Duplicate",
                    "profile-rename" => "Rename",
                    _ => "Delete",
                };
                h.get_all_by_label_contains(word)
                    .next()
                    .ok_or("no menu row")?
                    .click();
            }
            "palette" => h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::K),
            _ => h.get_by_label(msg::SHORTCUTS).click(),
        }
        h.run_steps(4);
        save(&mut h, &out.join("shell"), &format!("shell-{name}"))?;
    }
    scenes(&out)?;
    brand_mark_pictures(&out)?;
    Ok(())
}

/// The brand mark at 160 points as the top bar draws it, and the window icon at 256 pixels, for judging the shape.
fn brand_mark_pictures(out: &Path) -> Result<(), String> {
    use raul_gui::icons::{self, Icon};
    let folder = out.join("shell");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let mut h = Harness::builder().with_size([200.0, 200.0]).build_ui(|ui| {
        raul_gui::set_up(ui.ctx());
        let t = raul_gui::theme::DARK;
        ui.painter().rect_filled(ui.max_rect(), 0.0, t.bg.color());
        icons::show(ui, Icon::App, 160.0, t.brand.color());
    });
    h.run();
    h.render()?
        .save(folder.join("brand-mark-large.png"))
        .map_err(|e| e.to_string())?;
    let size = raul_gui::app_icon::WINDOW_SIZE;
    image::save_buffer(
        folder.join("window-icon.png"),
        &raul_gui::app_icon::rgba(size),
        size,
        size,
        image::ColorType::Rgba8,
    )
    .map_err(|e| e.to_string())
}

/// A picture of a fixture after some clicks: `(folder, picture, fixture, what to press)`, named after the demo's
/// state. The labels are the controls' accessible names.
const SCENES: &[(&str, &str, &str, &[&str])] = &[
    // Demo 37 and 38: a group's menu, and a new group's name field.
    ("mods", "mods-group-menu", "groups", &["Group options"]),
    ("mods", "mods-new-group", "groups", &["New group"]),
    // Demo 48: the Remove confirmation.
    ("mods", "mods-remove-confirm", "selected", &["Remove…"]),
    // Demo 33: the engine's built-in mods, opened.
    ("mods", "mods-builtin", "groups", &["Built into the engine"]),
];

/// Draws every scene of [`SCENES`].
fn scenes(out: &Path) -> Result<(), String> {
    for (folder, picture, fixture, presses) in SCENES {
        let found = pages::fixtures()
            .into_iter()
            .find(|f| f.page.view().slug() == *folder && f.name == *fixture)
            .ok_or_else(|| format!("no fixture {folder}/{fixture}"))?;
        let mut h = harness(App::fixture(found, jobs()));
        let _ = h.try_run();
        for label in *presses {
            // A control the page does not have here is reported and the picture is still drawn.
            if let Some(node) = h.query_all_by_label_contains(label).next() {
                node.click();
            } else {
                eprintln!("{picture}: no control named {label}");
            }
            let _ = h.try_run();
        }
        save(&mut h, &out.join(folder), picture)?;
    }
    Ok(())
}
