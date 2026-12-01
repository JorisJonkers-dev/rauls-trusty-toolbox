// SPDX-License-Identifier: GPL-3.0-only
//! The shared pieces the page workers use: a header sub line in parts with their own tones, the TTW flow's own
//! header icon, a failed step in the step bar, and the search bar block.

use raul_testkit as _;

use eframe::egui::{self, Shape};
use egui_kittest::Harness;
use raul_gui::blocks;
use raul_gui::layout;
use raul_gui::stepper;
use raul_gui::theme;
use raul_gui::widgets::{self, SubPart, Tone};
use raul_ui_model::pages::PageId;

fn harness(add: impl FnMut(&mut egui::Ui) + 'static) -> Harness<'static, ()> {
    let mut add = add;
    let mut h = Harness::builder()
        .with_size([900.0, 300.0])
        .build_ui(move |ui| {
            if raul_gui::is_set_up(ui.ctx()) {
                add(ui);
            } else {
                raul_gui::set_up(ui.ctx());
            }
        });
    h.run_steps(4);
    h
}

fn flat<'a>(s: &'a Shape, out: &mut Vec<&'a Shape>) {
    match s {
        Shape::Vec(v) => v.iter().for_each(|x| flat(x, out)),
        x => out.push(x),
    }
}

fn shapes(h: &Harness<'_, ()>) -> Vec<Shape> {
    let mut out = Vec::new();
    for c in &h.output().shapes {
        let mut v = Vec::new();
        flat(&c.shape, &mut v);
        out.extend(v.into_iter().cloned());
    }
    out
}

fn texts(h: &Harness<'_, ()>) -> Vec<(String, egui::Color32)> {
    shapes(h)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Text(t) => t
                .galley
                .job
                .sections
                .first()
                .map(|sec| (t.galley.job.text.clone(), sec.format.color)),
            _ => None,
        })
        .collect()
}

fn header<'a>(
    parts: &'a [SubPart<'a>],
    icon: Option<raul_gui::icons::Icon>,
) -> widgets::PageHeader<'a> {
    widgets::PageHeader {
        page: PageId::Mods,
        icon,
        parts,
        title: "Load order",
        sub: "plain sub",
        status: None,
        pill: None,
        profile: None,
    }
}

#[test]
fn a_header_sub_line_in_parts_draws_each_in_its_own_tone_and_plain_text_still_works() {
    let t = theme::DARK;
    let parts = [
        SubPart {
            text: "3 out of order",
            tone: Some(Tone::Warn),
        },
        SubPart {
            text: "12 plugins",
            tone: None,
        },
    ];
    let h = harness(move |ui| {
        widgets::page_header(ui, &header(&parts, None));
    });
    let all = texts(&h);
    let colour = |s: &str| all.iter().find(|x| x.0 == s).map(|x| x.1);
    assert_eq!(colour("3 out of order"), Some(t.warn.color()));
    assert_eq!(colour("12 plugins"), Some(t.muted.color()));
    assert!(colour("plain sub").is_none());

    let h = harness(move |ui| {
        widgets::page_header(ui, &header(&[], None));
    });
    assert_eq!(
        texts(&h).iter().find(|x| x.0 == "plain sub").map(|x| x.1),
        Some(t.muted.color())
    );
}

#[test]
fn the_header_tile_draws_the_icon_given_instead_of_the_pages() {
    let strokes = |icon| {
        let h = harness(move |ui| {
            widgets::page_header(ui, &header(&[], icon));
        });
        shapes(&h)
            .into_iter()
            .filter(|s| matches!(s, Shape::Path(_) | Shape::Circle(_)))
            .count()
    };
    let own = strokes(None);
    let ttw = strokes(Some(raul_gui::icons::Icon::Ttw));
    assert_ne!(own, ttw, "the TTW icon is two rings, not the Mods cube");
}

#[test]
fn a_failed_step_is_a_red_disc_with_a_dark_number() {
    let t = theme::DARK;
    let h = harness(move |ui| {
        stepper::stepper_failed(
            ui,
            &t,
            &["Fallout 3", "TTW file"],
            &["Not found", "Waiting"],
            &[0],
            0,
            false,
        );
    });
    let discs: Vec<_> = shapes(&h)
        .into_iter()
        .filter_map(|s| match s {
            Shape::Circle(c) => Some(c),
            _ => None,
        })
        .collect();
    assert!(discs.iter().any(|c| c.fill == t.err.color()), "a red disc");
    let numbers = texts(&h);
    assert!(
        numbers
            .iter()
            .any(|(s, c)| s == "1" && *c == egui::Color32::from_rgb(0x1a, 0x0b, 0x0b)),
        "{numbers:?}"
    );
}

#[test]
fn the_search_bar_is_a_pill_of_the_layout_constants_with_the_card_gap_below() {
    let t = theme::DARK;
    let mut query = String::new();
    let mut after = 0.0;
    let after_ptr = std::rc::Rc::new(std::cell::Cell::new(0.0_f32));
    let seen = after_ptr.clone();
    let h = harness(move |ui| {
        let top = ui.cursor().top();
        blocks::search_bar(ui, &t, &mut query, "Search mods", 240.0, |ui| {
            ui.label("filters");
        });
        seen.set(ui.cursor().top() - top);
    });
    after += after_ptr.get();
    let pill = shapes(&h)
        .into_iter()
        .find_map(|s| match s {
            Shape::Rect(r) if r.fill == t.raise.color() => Some(r),
            _ => None,
        })
        .expect("the pill is drawn");
    assert!((pill.rect.height() - layout::SEARCH_HEIGHT).abs() < 0.5);
    assert!(
        (pill.rect.width() - 240.0).abs() < 0.5,
        "{}",
        pill.rect.width()
    );
    assert!(
        (after - (layout::SEARCH_HEIGHT + layout::CARD_GAP)).abs() < 0.5,
        "{after}"
    );
}

#[test]
fn the_tab_strip_is_the_segmented_pill_with_the_card_gap_below() {
    let seen = std::rc::Rc::new(std::cell::Cell::new(0.0_f32));
    let out = seen.clone();
    let h = harness(move |ui| {
        let top = ui.cursor().top();
        let labels = vec!["Mod list".to_owned(), "Versions".to_owned()];
        assert_eq!(blocks::tab_strip(ui, &labels, 0), None);
        out.set(ui.cursor().top() - top);
    });
    let t = theme::DARK;
    let pill = shapes(&h)
        .into_iter()
        .find_map(|s| match s {
            Shape::Rect(r) if r.fill == t.raise2.color() => Some(r),
            _ => None,
        })
        .expect("the strip is drawn");
    assert!((pill.rect.height() - layout::SEARCH_HEIGHT).abs() < 0.5);
    assert!((seen.get() - (layout::SEARCH_HEIGHT + layout::CARD_GAP)).abs() < 0.5);
}

#[test]
fn the_page_title_is_the_demos_1_55_rem() {
    let h = harness(move |ui| {
        widgets::page_header(ui, &header(&[], None));
    });
    let base = theme::base(&h.ctx);
    let size = shapes(&h)
        .into_iter()
        .find_map(|s| match s {
            Shape::Text(t) if t.galley.job.text == "Load order" => {
                t.galley.job.sections.first().map(|s| s.format.font_id.size)
            }
            _ => None,
        })
        .expect("the title is drawn");
    assert!(
        (size - base * layout::REM * layout::PAGE_TITLE_REM).abs() < 0.01,
        "{size}"
    );
}
