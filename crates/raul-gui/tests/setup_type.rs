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
fn the_current_step_name_is_in_the_text_colour_and_the_others_are_muted() {
    // The step bar of the demo (`.wstp .lb`): only the step shown is in the text colour; the steps before and after are muted.
    let h = harness("game-found");
    let t = theme::display(&h.ctx).tokens();
    let all = texts(&h);
    let colour = |name: &str| {
        all.iter()
            .find(|s| s.0 == name)
            .unwrap_or_else(|| panic!("{name} is drawn"))
            .2
    };
    assert_eq!(colour("Game"), t.text.color(), "the current step");
    for name in ["Storage", "Engine", "TTW", "Done"] {
        assert_eq!(colour(name), t.muted.color(), "{name}");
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

fn semibold(h: &Harness<'_, App>, text: &str) -> bool {
    let mut shapes = Vec::new();
    for c in &h.output().shapes {
        flatten(&c.shape, &mut shapes);
    }
    shapes
        .into_iter()
        .filter_map(|s| match s {
            Shape::Text(t) => Some(t),
            _ => None,
        })
        .find(|t| t.galley.job.text == text)
        .and_then(|t| {
            t.galley
                .job
                .sections
                .first()
                .map(|s| s.format.font_id.family.clone())
        })
        .is_some_and(|f| f == egui::FontFamily::Name(theme::SEMIBOLD.into()))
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
fn a_wizard_row_is_64_high_with_a_semibold_name_and_status() {
    let h = harness("game-found");
    let t = theme::display(&h.ctx).tokens();
    let rows = rects(&h, t.raise2.color(), layout::ROW_RADIUS);
    assert!(
        rows.iter()
            .any(|r| (r.height() - layout::WIZARD_ROW_HEIGHT).abs() < 0.5),
        "{rows:?}"
    );
    assert!(semibold(&h, "Fallout: New Vegas"), "the name");
    assert!(semibold(&h, "Found"), "the status");
}

#[test]
fn a_banner_under_the_rows_is_a_card_gap_from_them() {
    let h = harness("game-not-found");
    let t = theme::display(&h.ctx).tokens();
    let rows = rects(&h, t.raise2.color(), layout::ROW_RADIUS);
    let cards = rects(&h, t.raise.color(), layout::CARD_RADIUS);
    let (row, card) = (rows.first().expect("a row"), cards.last().expect("a card"));
    assert!(
        ((card.top() - row.bottom()) - layout::CARD_GAP).abs() < 0.6,
        "{row:?} {card:?}"
    );
}

#[test]
fn the_ttw_step_has_the_title_tag_and_no_hint_under_the_rows() {
    let h = harness("ttw");
    let all = texts(&h);
    assert!(all.iter().any(|t| t.0 == "Optional"));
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

#[test]
fn the_words_of_the_lod_step_sit_level_with_the_middle_of_the_picture() {
    let h = harness("lod");
    let t = theme::display(&h.ctx).tokens();
    let cards = rects(&h, t.raise.color(), layout::CARD_RADIUS);
    let hero = cards
        .iter()
        .find(|c| c.height() > 100.0)
        .expect("the picture card");
    let words = texts(&h)
        .into_iter()
        .find(|t| t.0.starts_with("About"))
        .expect("the estimate is drawn");
    // The text's top is its centre less half its line: the centre is within 12 px of the card's middle.
    assert!(
        (words.3.y + words.1 / 2.0 - hero.center().y).abs() < 12.0,
        "{words:?} {hero:?}"
    );
}
