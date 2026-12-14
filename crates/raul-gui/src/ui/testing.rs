// SPDX-License-Identifier: GPL-3.0-only
//! What the component tests share: a headless harness with the app's fonts and theme, and ways to read what a
//! component painted. Tests assert behaviour and the accessibility tree, never pixels.

use crate::theme;
use eframe::egui;
use egui_kittest::kittest::Queryable;
use egui_kittest::{Harness, HarnessBuilder, Node};

/// The size of the test window.
pub const SIZE: [f32; 2] = [800.0, 600.0];

fn builder<S>(display: theme::Display) -> HarnessBuilder<S> {
    HarnessBuilder::<S>::default()
        .with_size(SIZE)
        .with_context_setup(move |ctx| crate::set_up_with(ctx, display))
}

/// A harness that draws `add` in the default display. Animated components never settle, so step it with
/// `run_steps`, not `run`.
pub fn harness<'a>(add: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
    harness_in(theme::Display::default(), add)
}

/// [`harness`] in `display` (high contrast, larger text, reduced motion).
pub fn harness_in<'a>(display: theme::Display, add: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
    let mut h = builder::<()>(display).build_ui(add);
    h.run_steps(2);
    h
}

/// A harness that draws `add` over `state`, which the test reads back with `h.state()`: the page's `v-model`
/// values and the events a component reported.
pub fn harness_state<'a, S>(
    state: S,
    add: impl FnMut(&mut egui::Ui, &mut S) + 'a,
) -> Harness<'a, S> {
    let mut h = builder::<S>(theme::Display::default()).build_ui_state(add, state);
    h.run_steps(2);
    h
}

/// Draws `add` for one frame and returns what it returned: for code that only reads the `Ui`.
pub fn probe<T>(mut add: impl FnMut(&mut egui::Ui) -> T) -> T {
    let mut out = None;
    let h = harness(|ui| out = Some(add(ui)));
    drop(h);
    out.expect("the harness drew a frame")
}

/// Every rectangle painted in the last frame, in paint order: a component's fills, borders and sizes.
pub fn rects<S>(h: &Harness<'_, S>) -> Vec<egui::epaint::RectShape> {
    fn walk(shape: &egui::Shape, out: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Rect(r) => out.push(r.clone()),
            egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut all);
    }
    all
}

/// Whether the last frame painted a rectangle filled with `fill`.
pub fn painted<S>(h: &Harness<'_, S>, fill: egui::Color32) -> bool {
    rects(h).iter().any(|r| r.fill == fill)
}

/// The colours of the text painted in the last frame, with the text: `(text, colour)`.
pub fn texts<S>(h: &Harness<'_, S>) -> Vec<(String, egui::Color32)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Color32)>) {
        match shape {
            egui::Shape::Text(t) => {
                let colour = t
                    .galley
                    .job
                    .sections
                    .first()
                    .map_or(t.fallback_color, |s| s.format.color);
                let colour = if colour == egui::Color32::PLACEHOLDER {
                    t.fallback_color
                } else {
                    colour
                };
                let colour = t.override_text_color.unwrap_or(colour);
                out.push((t.galley.text().to_owned(), colour));
            }
            egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut all);
    }
    all
}

/// The colour `text` was painted in during the last frame.
pub fn text_colour<S>(h: &Harness<'_, S>, text: &str) -> Option<egui::Color32> {
    texts(h)
        .into_iter()
        .find(|(painted, _)| painted == text)
        .map(|(_, colour)| colour)
}

/// The font `text` was painted in during the last frame: the weight a component chose is its family.
pub fn text_font<S>(h: &Harness<'_, S>, text: &str) -> Option<egui::FontId> {
    fn walk(shape: &egui::Shape, text: &str) -> Option<egui::FontId> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => t
                .galley
                .job
                .sections
                .first()
                .map(|s| s.format.font_id.clone()),
            egui::Shape::Vec(all) => all.iter().find_map(|s| walk(s, text)),
            _ => None,
        }
    }
    h.output()
        .shapes
        .iter()
        .find_map(|clipped| walk(&clipped.shape, text))
}

/// Where `text` was painted in the last frame: the rectangle of its galley.
pub fn text_rect<S>(h: &Harness<'_, S>, text: &str) -> Option<egui::Rect> {
    fn walk(shape: &egui::Shape, text: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => {
                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
            }
            egui::Shape::Vec(all) => all.iter().find_map(|s| walk(s, text)),
            _ => None,
        }
    }
    h.output()
        .shapes
        .iter()
        .find_map(|clipped| walk(&clipped.shape, text))
}

/// The family of the font face `name` of `crate::theme` (`theme::BOLD`).
pub fn face(name: &str) -> egui::FontFamily {
    egui::FontFamily::Name(name.into())
}

/// The node with `role` and `label` in the accessibility tree; panics when there is none or more than one.
pub fn node<'a, S>(h: &'a Harness<'_, S>, role: egui::Role, label: &'a str) -> Node<'a> {
    h.get_by_role_and_label(role, label)
}

/// Asserts that two sizes are the same to a tenth of a point: layout sums are rounded to egui's grid.
#[track_caller]
pub fn assert_close(a: f32, b: f32) {
    assert!((a - b).abs() < 0.1, "{a} is not {b}");
}
