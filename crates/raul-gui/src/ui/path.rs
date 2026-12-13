// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPath.vue`: a path cut in the middle, so the start and the folder's own name stay visible; the
//! full path on hover.
//!
//! The demo draws the path in the current text colour; egui has no inherited colour, so the caller passes one with
//! [`Path::color`], and the text colour of the `Ui` is used otherwise.

use super::tokens;
use eframe::egui::{self, Color32};
use std::sync::Arc;

/// The size of the path's text in rem.
pub const FONT_REM: f32 = 0.84;
/// The most characters the end keeps.
pub const TAIL: usize = 26;

/// Cuts `path` in the front, which may be shortened, and the end, which stays: the folder's own name (from the
/// last separator before the final character), or the last [`TAIL`] characters when that name is longer. A path
/// with neither a separator nor that many characters keeps its last character, as the demo's `slice` does.
pub fn cut(path: &str) -> (String, String) {
    let chars: Vec<char> = path.chars().collect();
    let len = chars.len();
    let last = len.saturating_sub(2);
    let sep = (0..len.min(last + 1))
        .rev()
        .find(|&i| matches!(chars[i], '\\' | '/'));
    let at = match (sep, len.checked_sub(TAIL)) {
        (Some(sep), Some(tail)) => sep.max(tail),
        (Some(sep), None) => sep,
        (None, Some(tail)) => tail,
        (None, None) => len.saturating_sub(1),
    };
    (chars[..at].iter().collect(), chars[at..].iter().collect())
}

/// `text` on one line, cut with an ellipsis where it is wider than `width`.
fn elided(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// The height of a path's one line in `ui`: for a component that places a path among its own parts.
pub fn line_height(ui: &egui::Ui) -> f32 {
    ui.painter()
        .layout_no_wrap(
            "/".to_owned(),
            tokens::mono(ui, tokens::rem(FONT_REM)),
            Color32::PLACEHOLDER,
        )
        .size()
        .y
}

/// A path cut in the middle (`UiPath`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Path {
    path: String,
    color: Option<Color32>,
}

impl Path {
    /// The `path` to show.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            color: None,
        }
    }

    /// The colour of the text the path sits in (the demo's inherited colour).
    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }

    /// Draws the path, no wider than the room it gets, and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let colour = self.color.unwrap_or_else(|| ui.visuals().text_color());
        let font = tokens::mono(ui, tokens::rem(FONT_REM));
        let (head, tail) = cut(&self.path);
        let tail = ui.painter().layout_no_wrap(tail, font.clone(), colour);
        let room = (ui.available_width() - tail.size().x).max(0.0);
        let head = elided(ui, &head, font, colour, room);
        let size = egui::vec2(
            head.size().x + tail.size().x,
            head.size().y.max(tail.size().y),
        );
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.path));
        if ui.is_rect_visible(rect) {
            let split = rect.left() + head.size().x;
            ui.painter().galley(rect.min, head, colour);
            ui.painter()
                .galley(egui::pos2(split, rect.top()), tail, colour);
        }
        response.on_hover_text(self.path)
    }
}

crate::texts!(DEMO {
    DEMO_GAME = "D:\\SteamLibrary\\steamapps\\common\\Fallout New Vegas";
    DEMO_LONG = "C:\\Users\\Raul\\AppData\\Local\\Programs\\RaulsToolbox\\storage\\profiles\\Beautiful\\mods\\Frontier Signs";
    DEMO_UNIX = "/home/raul/Games/falloutnv";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let c = tokens::colors(ui);
    Path::new(DEMO_GAME).show(ui);
    ui.scope(|ui| {
        ui.set_max_width(360.0);
        Path::new(DEMO_LONG).color(c.muted).show(ui);
    });
    Path::new(DEMO_UNIX).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn parts(path: &str) -> (String, String) {
        cut(path)
    }

    #[test]
    fn the_cut_keeps_the_folders_own_name_or_the_last_characters() {
        assert_eq!(
            parts("/home/raul/Games/falloutnv"),
            ("/home/raul/Games".to_owned(), "/falloutnv".to_owned())
        );
        let (head, tail) = parts(DEMO_GAME);
        assert_eq!(tail, "\\Fallout New Vegas");
        assert_eq!(format!("{head}{tail}"), DEMO_GAME);
        // A long last name: only its last 26 characters stay.
        let (head, tail) = parts("C:\\Games\\A very long folder name indeed");
        assert_eq!(tail.chars().count(), TAIL);
        assert_eq!(head, "C:\\Games\\A ve");
        // A separator at the very end does not count: the name before it stays.
        assert_eq!(
            parts("D:\\Mods\\"),
            ("D:".to_owned(), "\\Mods\\".to_owned())
        );
    }

    #[test]
    fn the_cut_of_a_bare_name_follows_the_demo() {
        assert_eq!(parts(""), (String::new(), String::new()));
        assert_eq!(parts("a"), (String::new(), "a".to_owned()));
        assert_eq!(parts("abc"), ("ab".to_owned(), "c".to_owned()));
        let long = "a".repeat(30);
        assert_eq!(parts(&long), ("a".repeat(4), "a".repeat(26)));
        assert_eq!(parts("/"), (String::new(), "/".to_owned()));
        assert_eq!(parts("é/ü"), ("é".to_owned(), "/ü".to_owned()));
    }

    #[test]
    fn the_path_is_a_label_with_the_whole_path() {
        let h = testing::harness(|ui| {
            Path::new("/home/raul/Games/falloutnv").show(ui);
        });
        let node = testing::node(&h, egui::Role::Label, "/home/raul/Games/falloutnv");
        assert!(node.rect().width() > 50.0);
        let texts: Vec<String> = testing::texts(&h).into_iter().map(|(t, _)| t).collect();
        assert!(texts.contains(&"/home/raul/Games".to_owned()), "{texts:?}");
        assert!(texts.contains(&"/falloutnv".to_owned()), "{texts:?}");
    }

    #[test]
    fn a_long_front_is_cut_to_the_room_and_the_end_stays() {
        let (narrow, wide) = testing::probe(|ui| {
            let wide = Path::new(DEMO_LONG).show(ui).rect.width();
            let narrow = ui
                .scope(|ui| {
                    ui.set_max_width(260.0);
                    Path::new(DEMO_LONG).show(ui).rect.width()
                })
                .inner;
            (narrow, wide)
        });
        assert!(narrow <= 260.5, "{narrow}");
        assert!(narrow > 100.0, "the end stays: {narrow}");
        assert!(wide > narrow, "{wide} {narrow}");
    }

    #[test]
    fn the_line_height_is_the_height_of_a_drawn_path() {
        let (line, drawn) =
            testing::probe(|ui| (line_height(ui), Path::new("/a/b").show(ui).rect.height()));
        testing::assert_close(line, drawn);
    }

    #[test]
    fn the_colour_is_the_given_one_or_the_text() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Path::new("/a/b").show(ui);
            Path::new("/c/d").color(c.muted).show(ui);
        });
        assert_eq!(testing::text_colour(&h, "/b"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "/d"), Some(c.muted));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_UNIX).is_some());
    }
}
