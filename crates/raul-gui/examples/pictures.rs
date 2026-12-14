// SPDX-License-Identifier: GPL-3.0-only
//! Draws every page fixture, and the overlays of the shell, as PNG files in a folder, for a person to look at:
//! `cargo run --example pictures -- <folder>`. Nothing compares them and CI does not run this; what the pages do is
//! tested by the tests.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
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

/// The jobs of a window whose data folder is `data`: nothing here reaches the person's own data folder.
fn jobs(data: &Path) -> Jobs {
    Jobs::new(Arc::new(Quiet))
        .with_data_folder(data.to_path_buf())
        .scripted(&[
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

/// One synthetic picture of a place: a sky over the ground, shaded by `shade`. No game art.
fn picture(folder: &Path, place: &str, shade: u8) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let (width, height) = (320_u32, 180_u32);
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for _ in 0..width {
            let ground = y > height * 2 / 3;
            let (red, green, blue) = if ground {
                (150_u8.saturating_add(shade / 4), 120, 80)
            } else {
                (
                    90_u8.saturating_add(shade / 2),
                    110,
                    150_u8.saturating_add(shade / 3),
                )
            };
            rgb.extend_from_slice(&[red, green, blue]);
        }
    }
    let png = raul_cli::scene::write_picture(width, height, &rgb)?;
    std::fs::write(folder.join(format!("{place}.png")), png).map_err(|e| e.to_string())
}

/// The data folder the Side by side states read: two sets of the profile, a version apart, and a set of one place.
fn write_sets(data: &Path) -> Result<(), String> {
    let set = |stamp: &str, variant: &str| {
        data.join("scene")
            .join("Default")
            .join(stamp)
            .join(variant)
            .join("pictures")
    };
    for place in ["goodsprings", "novac", "freeside"] {
        picture(&set("2024-11-27T100000Z", "profile"), place, 40)?;
    }
    for place in ["goodsprings", "novac", "freeside", "primm"] {
        picture(&set("2024-11-28T100000Z", "profile"), place, 120)?;
    }
    picture(
        &set("2024-11-29T100000Z", "without-lod"),
        "goodsprings",
        200,
    )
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
    let data = out.join("data");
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
        let mut h = harness(App::fixture(fixture, jobs(&data)), display);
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
        let mut h = harness(App::new(jobs(&data)), None);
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
    side_by_side_pictures(&out)?;
    brand_mark_pictures(&out)?;
    Ok(())
}

/// The Versions page at 1280 by 720 points, as the demo's pictures are drawn: the changed Profile and its dialogs
/// (Revert, Delete, Create new version). The pictures are compared by eye with `docs/design/screenshots`.
fn version_pictures(out: &Path) -> Result<(), String> {
    let data = out.join("data");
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
                App::fixture(fixture, jobs(&data))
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

/// The Side by side page with pictures on disk: the two pictures side by side, the version menu open, and a zoom.
fn side_by_side_pictures(out: &Path) -> Result<(), String> {
    let data = out.join("data");
    write_sets(&data)?;
    for name in [
        "side-by-side",
        "side-by-side-version-menu",
        "side-by-side-zoom",
    ] {
        let mut h = harness(App::new(jobs(&data)), None);
        h.run();
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10));
        h.get_all_by_label(msg::PAGE_SIDE_BY_SIDE)
            .next()
            .ok_or("no Side by side entry")?
            .click();
        h.run_steps(4);
        // The pictures are decoded on threads: step until both show.
        for _ in 0..200 {
            h.run_steps(2);
            let loading = h.query_all_by_label_contains("loading").next().is_some();
            if !loading {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        match name {
            "side-by-side-version-menu" => {
                h.query_all_by_role(egui::accesskit::Role::Button)
                    .rfind(|n| {
                        n.accesskit_node()
                            .label()
                            .is_some_and(|l| l.starts_with(|c: char| c.is_ascii_digit()))
                    })
                    .ok_or("no version button")?
                    .click();
                h.run_steps(4);
            }
            "side-by-side-zoom" => {
                let at = h
                    .query_all_by_role(egui::accesskit::Role::Image)
                    .rfind(|n| n.rect().left() >= raul_gui::shell::frame::SIDEBAR_W)
                    .ok_or("no picture")?
                    .rect()
                    .center();
                h.hover_at(at);
                h.run_steps(2);
                h.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Page,
                    delta: egui::vec2(0.0, 1.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                });
                h.run_steps(8);
            }
            _ => {}
        }
        h.run_steps(4);
        save(&mut h, &out.join("side-by-side"), name)?;
    }
    Ok(())
}
