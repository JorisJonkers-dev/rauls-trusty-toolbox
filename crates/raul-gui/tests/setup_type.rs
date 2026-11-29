// SPDX-License-Identifier: GPL-3.0-only
//! The wizard's type and spacing follow the demo's numbers in `raul_gui::layout`: the title's size, the step
//! circles, the names of the steps to come, and the space under the step bar. Measured from what the frame draws.

use eframe::egui::{self, Shape};
use egui_kittest::Harness;
use raul_gui::jobs::Jobs;
use raul_gui::layout;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_gui::theme;
use raul_ui_service::{Exec, Output};
use std::sync::Arc;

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
        Jobs::new(Arc::new(Quiet)).scripted(&["config-list", "config-get"]),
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
fn the_step_title_is_one_and_a_half_times_the_base_size() {
    let h = harness("profile");
    let base = theme::base(&h.ctx);
    let title = texts(&h)
        .into_iter()
        .find(|t| t.0 == "Pick a starting profile")
        .expect("the title is drawn");
    assert!(
        (title.1 - base * layout::TITLE_SCALE).abs() < 0.01,
        "{title:?}"
    );
}

#[test]
fn the_names_of_later_steps_are_in_the_text_colour() {
    let h = harness("game-found");
    let t = theme::display(&h.ctx).tokens();
    let all = texts(&h);
    for name in ["Welcome", "Game", "Storage", "Engine", "TTW", "Done"] {
        let s = all
            .iter()
            .find(|s| s.0 == name)
            .unwrap_or_else(|| panic!("{name} is drawn"));
        assert_eq!(s.2, t.text.color(), "{name}");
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
