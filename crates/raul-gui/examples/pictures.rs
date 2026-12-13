// SPDX-License-Identifier: GPL-3.0-only
//! Which picture shows which state of the design demo (docs/design/screenshots), for the pictures of Settings, System,
//! LOD and Load order:
//!
//! * 31 far details: `lod/lod-far-details`
//! * 75 system update failed: `versions/versions-update-failed`
//! * 83 settings storage and profile: `settings/settings-full`
//! * 84 settings high contrast: `settings/settings-high-contrast`
//! * 89 far building, reduced motion: `lod/lod-generating-reduced-motion`
//! * 105 Nexus, no key: `settings/settings-nexus-no-keyring` (no keyring) and `settings/settings-empty`
//! * 106 premium: `settings-nexus-premium`; 107 free: `settings-nexus-free`; 108 refused and 109 offline:
//!   `settings-nexus-refused` (the service does not tell the two apart); 110 private file:
//!   `settings-nexus-private-file`; 111 environment: `settings-nexus-environment`; 112 remove confirm: not a page
//!   state: `settings/settings-nexus-remove-confirm` clicks Remove…
//!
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
    harness_tall(app, 800.0)
}

/// The window is 1280 wide; Settings is drawn taller so its sections below the fold show too.
fn harness_tall(app: App, height: f32) -> Harness<'static, App> {
    Harness::builder()
        .with_size([1280.0, height])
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

#[allow(clippy::too_many_lines)]
fn main() -> Result<(), String> {
    let out: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: pictures <folder>")?
        .into();
    for fixture in pages::fixtures() {
        let slug = fixture.page.view().slug();
        let name = format!("{slug}-{}", fixture.name);
        let height = if slug == "settings" { 1700.0 } else { 800.0 };
        let mut h = harness_tall(App::fixture(fixture, jobs()), height);
        // A page with a moving progress bar never settles; take the frame after the allowed steps.
        let _ = h.try_run();
        save(&mut h, &out.join(slug), &name)?;
    }
    // Pictures of a page in a display setting: the fixture drawn with high contrast, and with reduced motion.
    for (slug, fixture_name, name, height, display) in [
        (
            "settings",
            "full",
            "settings-high-contrast",
            1700.0,
            "high-contrast",
        ),
        (
            "lod",
            "generating",
            "lod-generating-reduced-motion",
            800.0,
            "reduce-motion",
        ),
        (
            "settings",
            "nexus-premium",
            "settings-nexus-remove-confirm",
            1700.0,
            "remove-key",
        ),
    ] {
        let fixture = pages::fixtures()
            .into_iter()
            .find(|f| f.page.view().slug() == slug && f.name == fixture_name)
            .ok_or(format!("no fixture {slug}/{fixture_name}"))?;
        let mut h = harness_tall(App::fixture(fixture, jobs()), height);
        let mut shown = raul_gui::theme::display(&h.ctx);
        match display {
            "high-contrast" => shown.high_contrast = true,
            "reduce-motion" => shown.reduce_motion = true,
            _ => {}
        }
        raul_gui::theme::apply(&h.ctx, shown);
        if display == "remove-key" {
            h.run_steps(4);
            h.get_by_label("Remove…").click();
            h.run_steps(4);
        }
        let _ = h.try_run();
        save(&mut h, &out.join(slug), name)?;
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
