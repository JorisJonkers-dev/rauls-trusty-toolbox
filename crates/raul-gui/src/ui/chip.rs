// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiChip.vue`: the count chip, "X of Y verb" in its fixed slot (green when all, orange with `warn`,
//! red with `err`), or a plain number; with `label`, a quiet line of free text (142 GB free).

use super::tokens::{self, Colors};
use eframe::egui::{self, Color32};

/// The height of a count.
pub const HEIGHT: f32 = 20.0;
/// The least width of a count.
pub const MIN_WIDTH: f32 = 22.0;
/// The side padding of a count.
pub const PAD_X: f32 = 8.0;
/// The text size of a count in rem.
pub const FONT_REM: f32 = 0.76;

/// What a chip shows.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Content {
    /// `label`: free text without a look of its own.
    Label(String),
    /// `n`: a plain number.
    Number(String),
    /// `x`, `of` and `verb`: "X of Y verb".
    Of(u64, u64, String),
}

/// The colour of a count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Plain,
    Ok,
    Warn,
    Err,
}

/// The count chip (`UiChip`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Chip {
    content: Content,
    warn: bool,
    err: bool,
    title: Option<String>,
}

impl Chip {
    fn with(content: Content) -> Self {
        Self {
            content,
            warn: false,
            err: false,
            title: None,
        }
    }

    /// `label`: a quiet line of free text.
    pub fn label(label: impl Into<String>) -> Self {
        Self::with(Content::Label(label.into()))
    }

    /// `n`: a plain number.
    pub fn n(n: impl ToString) -> Self {
        Self::with(Content::Number(n.to_string()))
    }

    /// `x`, `of` and `verb`: "X of Y verb", green once `x` reaches `of`.
    pub fn of(x: u64, of: u64, verb: impl Into<String>) -> Self {
        Self::with(Content::Of(x, of, verb.into()))
    }

    /// `warn`: the count in orange.
    pub fn warn(mut self, warn: bool) -> Self {
        self.warn = warn;
        self
    }

    /// `err`: the count in red.
    pub fn err(mut self, err: bool) -> Self {
        self.err = err;
        self
    }

    /// `title`: the tooltip.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// The words of the chip.
    fn text(&self) -> String {
        match &self.content {
            Content::Label(text) | Content::Number(text) => text.clone(),
            Content::Of(x, of, verb) => format!("{x} of {of} {verb}").trim_end().to_owned(),
        }
    }

    /// The colour of the count: only "X of Y" has one; an error wins over a warning, a warning over done.
    fn look(&self) -> Look {
        match &self.content {
            Content::Of(..) if self.err => Look::Err,
            Content::Of(..) if self.warn => Look::Warn,
            Content::Of(x, of, _) if *of > 0 && x >= of => Look::Ok,
            _ => Look::Plain,
        }
    }

    /// The fill and the text colour of a count.
    fn paint(&self, c: &Colors) -> (Color32, Color32) {
        match self.look() {
            Look::Plain => (tokens::alpha(c.text, 8.0), c.muted),
            Look::Ok => (tokens::alpha(c.ok, 16.0), c.ok),
            Look::Warn => (tokens::alpha(c.warn, 16.0), c.warn),
            Look::Err => (tokens::alpha(c.err, 16.0), c.err),
        }
    }

    /// Draws the chip and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let text = self.text();
        let plain = matches!(self.content, Content::Label(_));
        let (fill, colour) = if plain {
            (Color32::TRANSPARENT, ui.visuals().text_color())
        } else {
            self.paint(&c)
        };
        let font = if plain {
            tokens::regular(ui, tokens::FS)
        } else {
            tokens::semibold(ui, tokens::rem(FONT_REM))
        };
        let galley = ui.painter().layout_no_wrap(text.clone(), font, colour);
        let size = if plain {
            galley.size()
        } else {
            egui::vec2((galley.size().x + 2.0 * PAD_X).max(MIN_WIDTH), HEIGHT)
        };
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &text));
        if ui.is_rect_visible(rect) {
            if !plain {
                ui.painter().rect_filled(rect, tokens::R_ROW, fill);
            }
            let at = rect.center() - galley.size() / 2.0;
            ui.painter().galley(at, galley, colour);
        }
        match self.title {
            Some(title) => response.on_hover_text(title),
            None => response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_FREE = "142 GB free";
    DEMO_DOWNLOADED = "downloaded";
    DEMO_ENABLED = "enabled";
    DEMO_INSTALLED = "installed";
    DEMO_MANUAL = "manual";
    DEMO_TITLE = "Two mods need a download by hand";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        Chip::label(DEMO_FREE).show(ui);
        Chip::n(12).show(ui);
        Chip::of(12, 30, DEMO_DOWNLOADED).show(ui);
        Chip::of(8, 12, DEMO_ENABLED).warn(true).show(ui);
        Chip::of(3, 12, DEMO_INSTALLED).err(true).show(ui);
        Chip::of(12, 12, DEMO_INSTALLED).show(ui);
        Chip::of(2, 5, DEMO_MANUAL)
            .warn(true)
            .title(DEMO_TITLE)
            .show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;

    #[test]
    fn the_words_are_the_label_the_number_or_x_of_y_verb() {
        assert_eq!(Chip::label("142 GB free").text(), "142 GB free");
        assert_eq!(Chip::n(12).text(), "12");
        assert_eq!(Chip::n("4k").text(), "4k");
        assert_eq!(Chip::of(12, 30, "downloaded").text(), "12 of 30 downloaded");
        assert_eq!(Chip::of(1, 2, "").text(), "1 of 2");
    }

    #[test]
    fn a_count_is_green_when_all_orange_with_warn_and_red_with_err() {
        let c = Colors::of(theme::Display::default());
        assert_eq!(Chip::of(3, 12, "x").look(), Look::Plain);
        assert_eq!(Chip::of(12, 12, "x").look(), Look::Ok);
        assert_eq!(Chip::of(13, 12, "x").look(), Look::Ok);
        assert_eq!(Chip::of(0, 0, "x").look(), Look::Plain);
        assert_eq!(Chip::of(12, 12, "x").warn(true).look(), Look::Warn);
        assert_eq!(Chip::of(1, 2, "x").warn(true).err(true).look(), Look::Err);
        assert_eq!(Chip::n(3).err(true).look(), Look::Plain);
        assert_eq!(Chip::n(3).paint(&c), (tokens::alpha(c.text, 8.0), c.muted));
        assert_eq!(
            Chip::of(2, 2, "x").paint(&c),
            (tokens::alpha(c.ok, 16.0), c.ok)
        );
        assert_eq!(
            Chip::of(1, 2, "x").warn(true).paint(&c),
            (tokens::alpha(c.warn, 16.0), c.warn)
        );
        assert_eq!(
            Chip::of(1, 2, "x").err(true).paint(&c),
            (tokens::alpha(c.err, 16.0), c.err)
        );
    }

    #[test]
    fn a_count_has_its_height_and_least_width_and_a_label_is_plain_text() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Chip::n(1).show(ui);
                Chip::of(12, 12, "installed").title("All in").show(ui);
                Chip::label("142 GB free").show(ui);
            });
        });
        let one = testing::node(&h, egui::Role::Label, "1").rect();
        testing::assert_close(one.width(), MIN_WIDTH);
        testing::assert_close(one.height(), HEIGHT);
        let all = testing::node(&h, egui::Role::Label, "12 of 12 installed").rect();
        assert!(all.width() > MIN_WIDTH + 2.0 * PAD_X);
        assert_eq!(testing::text_colour(&h, "12 of 12 installed"), Some(c.ok));
        assert!(testing::painted(&h, tokens::alpha(c.ok, 16.0)));
        let free = testing::node(&h, egui::Role::Label, "142 GB free").rect();
        assert!(free.height() < HEIGHT);
        assert_eq!(testing::text_colour(&h, "142 GB free"), Some(c.text));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
