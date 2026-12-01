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
        "game-show",
        "game-set",
    ])
}

fn harness(app: App, display: Option<raul_gui::theme::Display>) -> Harness<'static, App> {
    Harness::builder()
        .with_size([1280.0, 720.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            if let Some(display) = display {
                raul_gui::theme::apply(&cc.egui_ctx, display);
            }
            app
        })
}

fn save(h: &mut Harness<'_, App>, folder: &Path, name: &str) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    h.render()?
        .save(folder.join(format!("{name}.png")))
        .map_err(|e| format!("{name}: {e}"))
}

/// The section heading of the Nexus key card in Settings.
const NEXUS_SECTION: &str = "Nexus Mods";

/// Scrolls the page until the section named `label` is in view at the top, so a state below the fold is drawn.
fn scroll_to(h: &mut Harness<'_, App>, label: &str) -> Result<(), String> {
    h.hover_at(egui::pos2(640.0, 450.0));
    for _ in 0..30 {
        h.run_steps(2);
        let top = h
            .get_all_by_label(label)
            .next()
            .ok_or_else(|| format!("no section {label}"))?
            .rect()
            .top();
        if top <= 170.0 {
            break;
        }
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 170.0 - top),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Wheel,
        });
    }
    h.run_steps(8);
    Ok(())
}

fn main() -> Result<(), String> {
    let out: PathBuf = std::env::args_os()
        .nth(1)
        .ok_or("usage: pictures <folder>")?
        .into();
    for fixture in pages::fixtures()
        .into_iter()
        .chain(pages::dialog_fixtures())
    {
        let slug = fixture.page.view().slug();
        let name = format!("{slug}-{}", fixture.name);
        let nexus = fixture.name.starts_with("nexus-");
        // The high contrast picture is the Settings page with the switch on, as the demo shows it.
        let display = (fixture.name == "high-contrast").then(|| raul_gui::theme::Display {
            high_contrast: true,
            ..raul_gui::theme::Display::default()
        });
        let mut h = harness(App::fixture(fixture, jobs()), display);
        // A page with a moving progress bar never settles; take the frame after the allowed steps.
        let _ = h.try_run();
        if nexus {
            scroll_to(&mut h, NEXUS_SECTION)?;
        }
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
        let mut h = harness(App::new(jobs()), None);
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
    version_pictures(&out)?;
    brand_mark_pictures(&out)?;
    Ok(())
}

/// The Versions page at 1280 by 720 points, as the demo's pictures are drawn: the changed Profile and its dialogs
/// (Revert, Delete, Create new version). The pictures are compared by eye with `docs/design/screenshots`.
fn version_pictures(out: &Path) -> Result<(), String> {
    let changed = || {
        pages::fixtures()
            .into_iter()
            .find(|f| f.name == "changed" && f.page.view().slug() == "profile-versions")
            .ok_or("the Versions page has a changed fixture")
    };
    // Each state: the labels to press in turn, then the picture.
    for (name, presses) in [
        ("versions-changed-720", &[][..]),
        ("versions-changes-720", &["View changes"][..]),
        ("versions-revert-720", &["Revert…"][..]),
        ("versions-delete-720", &["Delete version…"][..]),
        (
            "versions-create-720",
            &["View changes", "Create new version…"][..],
        ),
    ] {
        let mut fixture = changed()?;
        fixture.shell.instance = Some("/synthetic/instance".to_owned());
        let mut h = Harness::builder()
            .with_size([1280.0, 720.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                App::fixture(fixture, jobs())
            });
        h.run();
        for label in presses {
            h.get_by_label(label).click();
            h.run_steps(4);
        }
        if name == "versions-create-720" {
            h.get_by_role(egui::accesskit::Role::TextInput)
                .type_text("Without flora");
            h.run_steps(4);
        }
        save(&mut h, &out.join("profile-versions"), name)?;
    }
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
