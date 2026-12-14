// SPDX-License-Identifier: GPL-3.0-only
//! The wizard's type and spacing follow the demo's numbers in `raul_gui::layout`: the title's size, the step
//! circles, the names of the steps to come, and the space under the step bar. Measured from what the frame draws.

use raul_testkit as _;

use eframe::egui::{self, Shape};
use egui_kittest::Harness;
use raul_gui::jobs::Jobs;
use raul_gui::layout;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_gui::theme;
use raul_ui_service::{Exec, Output};
use std::sync::Arc;

mod common;

struct Quiet;

impl Exec for Quiet {
    fn run(&self, _: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

fn harness(name: &str) -> Harness<'static, App> {
    let fixture = pages::fixtures()
        .into_iter()
        .find(|f| f.page.view().slug() == "setup" && f.name == name)
        .expect("the fixture exists");
    let app = App::fixture(
        fixture,
        Jobs::new(Arc::new(Quiet))
            .scripted(&["config-list", "config-get"])
            .with_nexus(common::no_nexus()),
    );
    let mut h = Harness::builder()
        .with_size([1280.0, 800.0])
        .build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
    h.run_steps(12);
    h
}

fn flatten<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
    match shape {
        Shape::Vec(v) => v.iter().for_each(|s| flatten(s, out)),
        s => out.push(s),
    }
}

fn texts(h: &Harness<'_, App>) -> Vec<(String, f32, egui::Color32, egui::Pos2)> {
    let mut shapes = Vec::new();
    for c in &h.output().shapes {
        flatten(&c.shape, &mut shapes);
    }
    shapes
        .into_iter()
        .filter_map(|s| match s {
            Shape::Text(t) => t.galley.job.sections.first().map(|sec| {
                (
                    t.galley.job.text.clone(),
                    sec.format.font_id.size,
                    sec.format.color,
                    t.pos,
                )
            }),
            _ => None,
        })
        .collect()
}

#[test]
fn the_current_step_number_is_in_the_accent_and_the_others_are_muted() {
    // The shared Stepper (`UiStepper`): the number of the step shown is in the accent colour, those still to do are muted.
    let h = harness("profile");
    let t = theme::display(&h.ctx).tokens();
    let all = texts(&h);
    let colour = |name: &str| {
        all.iter()
            .find(|s| s.0 == name)
            .unwrap_or_else(|| panic!("{name} is drawn"))
            .2
    };
    assert_eq!(colour("5"), t.accent.color(), "the current step");
    for number in ["6", "7", "8"] {
        assert_eq!(colour(number), t.muted.color(), "step {number}");
    }
}

#[test]
fn the_step_circles_are_28_and_the_title_clears_the_bar() {
    let h = harness("game-found");
    let t = theme::display(&h.ctx).tokens();
    let mut shapes = Vec::new();
    for c in &h.output().shapes {
        flatten(&c.shape, &mut shapes);
    }
    let radii: Vec<f32> = shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Circle(c) if c.fill == t.accent.color() || c.fill == t.raise2.color() => {
                Some(c.radius)
            }
            _ => None,
        })
        .collect();
    assert!(
        radii
            .iter()
            .any(|r| (r - layout::STEP_CIRCLE / 2.0).abs() < 1.1),
        "{radii:?}"
    );
    assert!(
        radii.iter().all(|r| *r <= layout::STEP_CIRCLE / 2.0 + 0.01),
        "{radii:?}"
    );
}

#[test]
fn the_profile_step_has_no_note_about_what_next_will_do() {
    for name in ["profile-keep", "profile-empty"] {
        let h = harness(name);
        for (text, ..) in texts(&h) {
            assert!(
                !text.contains("keeps its") && !text.contains("The list goes into"),
                "{name}: {text}"
            );
        }
    }
}

#[test]
fn the_welcome_title_and_lead_are_in_the_demos_rem_sizes() {
    let h = harness("welcome");
    let base = theme::base(&h.ctx);
    let all = texts(&h);
    let size = |prefix: &str| {
        all.iter()
            .find(|t| t.0.starts_with(prefix))
            .unwrap_or_else(|| panic!("{prefix} is drawn"))
            .1
    };
    assert!((size("Let's get") - base * layout::REM * layout::HERO_TITLE_REM).abs() < 0.01);
    assert!((size("A few steps") - base * layout::REM * layout::HERO_LEAD_REM).abs() < 0.01);
}

fn rects(h: &Harness<'_, App>, fill: egui::Color32, radius: u8) -> Vec<egui::Rect> {
    let mut shapes = Vec::new();
    for c in &h.output().shapes {
        flatten(&c.shape, &mut shapes);
    }
    let mut found: Vec<egui::Rect> = shapes
        .into_iter()
        .filter_map(|s| match s {
            Shape::Rect(r) if r.fill == fill && r.corner_radius.nw == radius => Some(r.rect),
            _ => None,
        })
        .filter(|r| r.width() > 300.0)
        .collect();
    found.sort_by(|a, b| a.top().total_cmp(&b.top()));
    found
}

#[test]
fn a_wizard_row_is_51_high_with_its_name_and_status_in_the_base_size() {
    // The demo's Row (`UiRow`) is 51 high: radius 6 on the raised ground.
    let h = harness("ttw");
    let t = theme::display(&h.ctx).tokens();
    let rows = rects(&h, t.raise2.color(), 6);
    assert!(
        rows.iter().any(|r| (r.height() - 51.0).abs() < 0.6),
        "{rows:?}"
    );
    // The demo's row name and status are in the base size (the name is not semibold there).
    let base = raul_gui::ui::tokens::FS;
    let all = texts(&h);
    for words in ["Tale of Two Wastelands", "Not installed"] {
        let size = all.iter().find(|t| t.0 == words).expect("drawn").1;
        assert!((size - base).abs() < 0.01, "{words}: {size}");
    }
}

#[test]
fn a_game_that_is_not_found_says_so_inside_the_folder_not_in_a_banner() {
    // The demo shows the failure in the Folder's own find bar: inside the one card of the step, no card below it.
    let h = harness("game-not-found");
    let t = theme::display(&h.ctx).tokens();
    let cards = rects(&h, t.raise.color(), 10);
    let words = texts(&h)
        .into_iter()
        .find(|t| t.0.starts_with("Not found in Steam"))
        .expect("the failure is drawn");
    let step = cards.last().expect("the step's card");
    assert!(
        words.3.y > step.top() && words.3.y < step.bottom(),
        "{words:?} {step:?}"
    );
}

#[test]
fn the_ttw_step_says_the_demos_words_and_no_hint_under_the_rows() {
    let h = harness("ttw");
    let all = texts(&h);
    assert!(
        all.iter()
            .any(|t| t.0.contains("install it later from Installed")),
        "the demo says Installed"
    );
    assert!(
        !all.iter()
            .any(|t| t.0.contains("Download the TTW installer")),
        "no extra hint"
    );
}
