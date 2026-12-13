// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiHit.vue`: a text with the first part that matches a search marked (a plugin name under the search
//! "fall"). Without a search, or without a match, the text as it is.
//!
//! The demo's text takes the font and the colour of what it stands in; egui has no inherited font or colour, so the
//! caller passes them with [`Hit::font`] and [`Hit::color`], and the body font and the text colour of the `Ui` are
//! used otherwise. The text stays on one line and is cut off with an ellipsis where the room ends.

use super::tokens;
use eframe::egui::{self, Color32};

/// The three parts of `text` around the first match of `q`, whatever the case: before, the match, after
/// (`parts` in the demo). `None` without a search or without a match.
pub fn parts<'a>(text: &'a str, q: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let needle: Vec<char> = q.chars().flat_map(char::to_lowercase).collect();
    if needle.is_empty() {
        return None;
    }
    text.char_indices().find_map(|(start, _)| {
        let end = start + match_end(&text[start..], &needle)?;
        Some((&text[..start], &text[start..end], &text[end..]))
    })
}

/// Where the match of `needle` (in lower case) at the start of `rest` ends, if `rest` starts with it.
fn match_end(rest: &str, needle: &[char]) -> Option<usize> {
    let mut want = needle.iter().copied();
    let mut next = want.next();
    for (at, ch) in rest.char_indices() {
        if next.is_none() {
            return Some(at);
        }
        for low in ch.to_lowercase() {
            if next != Some(low) {
                return None;
            }
            next = want.next();
        }
    }
    next.is_none().then_some(rest.len())
}

/// A text with a search match marked (`UiHit`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Hit {
    text: String,
    q: Option<String>,
    font: Option<egui::FontId>,
    color: Option<Color32>,
}

impl Hit {
    /// The text, with nothing marked until there is a search.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            q: None,
            font: None,
            color: None,
        }
    }

    /// `q`: the search; its first match in the text is marked.
    pub fn q(mut self, q: impl Into<String>) -> Self {
        self.q = Some(q.into());
        self
    }

    /// The font of the text the hit stands in (the demo's inherited font).
    pub fn font(mut self, font: egui::FontId) -> Self {
        self.font = Some(font);
        self
    }

    /// The colour of the text the hit stands in (the demo's inherited colour).
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// Draws the text and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let colour = self.color.unwrap_or_else(|| ui.visuals().text_color());
        let font = self
            .font
            .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()));
        let mut job = egui::text::LayoutJob::single_section(
            self.text.clone(),
            egui::TextFormat::simple(font.clone(), colour),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(ui.available_width());
        let galley = ui.painter().layout_job(job);
        let (rect, response) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
        let enabled = ui.is_enabled();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, enabled, &self.text));
        if ui.is_rect_visible(rect) {
            let found = self.q.as_deref().and_then(|q| parts(&self.text, q));
            if let Some((before, hit, _)) = found {
                let width = |text: String| {
                    ui.painter()
                        .layout_no_wrap(text, font.clone(), colour)
                        .size()
                        .x
                };
                let from = width(before.to_owned()).min(rect.width());
                let to = width(format!("{before}{hit}")).min(rect.width());
                if to > from {
                    let mark = egui::Rect::from_min_max(
                        egui::pos2(rect.left() + from, rect.top()),
                        egui::pos2(rect.left() + to, rect.bottom()),
                    );
                    ui.painter().rect_filled(mark, tokens::R_MARK, c.mark);
                }
            }
            ui.painter().galley(rect.min, galley, colour);
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_SKIES = "Nevada Skies.esp";
    DEMO_WFO = "WFO.esp";
    DEMO_SEARCH = "ski";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    for file in [DEMO_SKIES, DEMO_WFO] {
        Hit::new(file).q(DEMO_SEARCH).show(ui);
    }
    Hit::new(DEMO_SKIES).show(ui);
    let mono = tokens::mono(ui, tokens::FS);
    let muted = tokens::colors(ui).muted;
    Hit::new(DEMO_WFO)
        .q(DEMO_WFO)
        .font(mono)
        .color(muted)
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn marks<S>(h: &egui_kittest::Harness<'_, S>) -> Vec<egui::Rect> {
        let c = Colors::of(theme::Display::default());
        testing::rects(h)
            .into_iter()
            .filter(|r| {
                r.fill == c.mark && r.corner_radius == egui::CornerRadius::from(tokens::R_MARK)
            })
            .map(|r| r.rect)
            .collect()
    }

    #[test]
    fn the_first_match_is_found_whatever_the_case() {
        assert_eq!(parts("Nevada Skies.esp", "sky"), None);
        assert_eq!(
            parts("Nevada Skies.esp", "SKI"),
            Some(("Nevada ", "Ski", "es.esp"))
        );
        assert_eq!(
            parts("FalloutNV.esm", "fall"),
            Some(("", "Fall", "outNV.esm"))
        );
        assert_eq!(parts("banana", "an"), Some(("b", "an", "ana")), "the first");
        assert_eq!(parts("WFO.esp", ".esp"), Some(("WFO", ".esp", "")));
        assert_eq!(parts("WFO.esp", ""), None);
        assert_eq!(parts("", "a"), None);
        assert_eq!(parts("WFO.esp", "WFO.espx"), None);
        assert_eq!(
            parts("Caf\u{c9} Ol\u{e9}", "\u{e9} o"),
            Some(("Caf", "\u{c9} O", "l\u{e9}")),
            "letters of more than one byte"
        );
    }

    #[test]
    fn the_match_is_marked_inside_the_text() {
        let h = testing::harness(|ui| {
            Hit::new("Nevada Skies.esp").q("ski").show(ui);
        });
        let text = testing::node(&h, egui::Role::Label, "Nevada Skies.esp");
        assert!(!text.accesskit_node().is_disabled());
        let text = text.rect();
        let marks = marks(&h);
        assert_eq!(marks.len(), 1);
        let mark = marks[0];
        assert!(
            mark.left() > text.left() + 10.0,
            "after the words before it"
        );
        assert!(
            mark.right() < text.right() - 10.0,
            "before the words after it"
        );
        assert!(mark.width() > 5.0);
        testing::assert_close(mark.top(), text.top());
        testing::assert_close(mark.bottom(), text.bottom());
    }

    #[test]
    fn without_a_search_or_a_match_the_text_is_as_it_is() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Hit::new("WFO.esp").show(ui);
            Hit::new("Nevada Skies.esp").q("fall").show(ui);
            Hit::new("Plain").q("").show(ui);
        });
        assert!(marks(&h).is_empty());
        for text in ["WFO.esp", "Nevada Skies.esp", "Plain"] {
            testing::node(&h, egui::Role::Label, text);
            assert_eq!(testing::text_colour(&h, text), Some(c.text));
        }
    }

    #[test]
    fn the_font_and_the_colour_are_the_callers() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Hit::new("Body").q("b").show(ui);
            let large = tokens::mono(ui, 26.0);
            Hit::new("Large").q("l").font(large).color(c.muted).show(ui);
        });
        assert_eq!(testing::text_colour(&h, "Large"), Some(c.muted));
        let body = testing::node(&h, egui::Role::Label, "Body").rect();
        let large = testing::node(&h, egui::Role::Label, "Large").rect();
        assert!(large.height() > 1.5 * body.height());
        let marks = marks(&h);
        assert_eq!(marks.len(), 2);
        testing::assert_close(marks[0].left(), body.left());
        testing::assert_close(marks[1].left(), large.left());
    }

    #[test]
    fn a_long_text_is_cut_off_where_the_room_ends_and_the_demo_draws() {
        let long = "A very long plugin name that goes on and on.esp".repeat(4);
        let h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(120.0, 40.0), |ui| {
                Hit::new(long.clone()).q("on.esp").show(ui);
            });
        });
        let text = testing::node(&h, egui::Role::Label, &long).rect();
        assert!(text.width() <= 120.5, "{text:?}");
        assert!(marks(&h).is_empty(), "the match is past the end");
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert_eq!(marks(&h).len(), 2);
        assert_eq!(h.query_all_by_label(DEMO_SKIES).count(), 2);
    }
}
