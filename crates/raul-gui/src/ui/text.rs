// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiText.vue`: text in the muted colour, the one component for it. The words come from `text` or
//! the slot.

use super::tokens;
use eframe::egui;

/// `spacing`: the room the text takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Spacing {
    /// A word or a line inside something else, no room of its own. The default.
    #[default]
    Inline,
    /// A quiet line between the parts of a page: a little room at its sides.
    Note,
    /// A sentence in a dialog or a card, with room under it.
    Block,
    /// The same with less room, for a line that introduces a list.
    Tight,
}

/// `tag`: the element the demo draws the text as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tag {
    /// In the line of what is around it.
    Span,
    /// A paragraph: a line of its own.
    P,
    /// A block: a line of its own.
    Div,
}

/// The room under a block.
pub const BLOCK_BELOW: f32 = 12.0;
/// The room under a tight line.
pub const TIGHT_BELOW: f32 = 6.0;

/// Muted text (`UiText`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Text {
    text: String,
    spacing: Spacing,
    tag: Option<Tag>,
}

impl Text {
    /// Muted text without words yet: give it `text` or draw it with a slot.
    pub fn new() -> Self {
        Self::default()
    }

    /// `text`: the words.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    /// `spacing`: the room the text takes.
    pub fn spacing(mut self, spacing: Spacing) -> Self {
        self.spacing = spacing;
        self
    }

    /// `tag`: the element; without one, inline text is a span and every other spacing a paragraph.
    pub fn tag(mut self, tag: Tag) -> Self {
        self.tag = Some(tag);
        self
    }

    /// The element the text is drawn as.
    fn element(&self) -> Tag {
        self.tag.unwrap_or(match self.spacing {
            Spacing::Inline => Tag::Span,
            _ => Tag::P,
        })
    }

    /// The room at each side and under the text.
    fn margins(&self) -> (f32, f32) {
        match self.spacing {
            Spacing::Inline => (0.0, 0.0),
            Spacing::Note => (tokens::GAP_S, 0.0),
            Spacing::Block => (0.0, BLOCK_BELOW),
            Spacing::Tight => (0.0, TIGHT_BELOW),
        }
    }

    /// Draws the words of `text` and returns the response of the text.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let words = self.text.clone();
        self.show_with(ui, |ui| {
            let font = tokens::regular(ui, tokens::FS);
            ui.label(egui::RichText::new(words).font(font))
        })
        .inner
    }

    /// Draws the slot in the muted colour, with the room of the spacing around it.
    pub fn show_with<R>(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let muted = tokens::colors(ui).muted;
        let (side, below) = self.margins();
        let draw = |ui: &mut egui::Ui| {
            ui.visuals_mut().override_text_color = Some(muted);
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(side);
            let inner = slot(ui);
            ui.add_space(side);
            inner
        };
        match self.element() {
            Tag::Span => ui.scope(draw),
            Tag::P | Tag::Div => {
                let out = ui.horizontal_wrapped(draw);
                ui.add_space(below);
                out
            }
        }
    }
}

crate::texts!(DEMO {
    DEMO_INLINE = "Inline muted text";
    DEMO_NOTE = "A note between the parts of a page";
    DEMO_BLOCK = "A sentence in a dialog, with room under it.";
    DEMO_TIGHT = "A line that introduces a list:";
    DEMO_SLOT = "Words from the slot";
    DEMO_AFTER = "What follows";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        Text::new().text(DEMO_INLINE).show(ui);
    });
    Text::new().text(DEMO_NOTE).spacing(Spacing::Note).show(ui);
    Text::new()
        .text(DEMO_BLOCK)
        .spacing(Spacing::Block)
        .show(ui);
    Text::new()
        .text(DEMO_TIGHT)
        .spacing(Spacing::Tight)
        .show(ui);
    Text::new().tag(Tag::Div).show_with(ui, |ui| {
        ui.label(DEMO_SLOT);
    });
    ui.label(DEMO_AFTER);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;

    #[test]
    fn inline_text_is_a_span_and_every_other_spacing_a_paragraph() {
        assert_eq!(Text::new().element(), Tag::Span);
        assert_eq!(Text::new().spacing(Spacing::Note).element(), Tag::P);
        assert_eq!(Text::new().spacing(Spacing::Block).element(), Tag::P);
        assert_eq!(Text::new().tag(Tag::P).element(), Tag::P);
        let div = Text::new().spacing(Spacing::Tight).tag(Tag::Div);
        assert_eq!(div.element(), Tag::Div);
        assert_eq!(Text::new().margins(), (0.0, 0.0));
        assert_eq!(
            Text::new().spacing(Spacing::Note).margins(),
            (tokens::GAP_S, 0.0)
        );
        assert_eq!(
            Text::new().spacing(Spacing::Block).margins(),
            (0.0, BLOCK_BELOW)
        );
        assert_eq!(div.margins(), (0.0, TIGHT_BELOW));
    }

    #[test]
    fn the_words_and_the_slot_are_muted_and_what_follows_is_not() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Text::new().text("Quiet").show(ui);
            Text::new().spacing(Spacing::Block).show_with(ui, |ui| {
                ui.label("Slot");
            });
            ui.label("Loud");
        });
        assert_eq!(testing::text_colour(&h, "Quiet"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "Slot"), Some(c.muted));
        let loud = testing::text_colour(&h, "Loud");
        assert!(loud.is_some() && loud != Some(c.muted));
        assert!(testing::node(&h, egui::Role::Label, "Quiet").rect().width() > 0.0);
    }

    #[test]
    fn the_spacing_is_the_room_at_the_sides_and_under_the_text() {
        let top = |spacing: Spacing| {
            let h = testing::harness(|ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                Text::new()
                    .text("First")
                    .spacing(spacing)
                    .tag(Tag::P)
                    .show(ui);
                ui.label("Second");
            });
            let first = testing::node(&h, egui::Role::Label, "First").rect();
            let second = testing::node(&h, egui::Role::Label, "Second").rect();
            (first.left() - second.left(), second.top() - first.bottom())
        };
        let (inline_x, inline_y) = top(Spacing::Inline);
        let (note_x, note_y) = top(Spacing::Note);
        testing::assert_close(note_x, inline_x + tokens::GAP_S);
        testing::assert_close(note_y, inline_y);
        testing::assert_close(top(Spacing::Block).1, inline_y + BLOCK_BELOW);
        testing::assert_close(top(Spacing::Tight).1, inline_y + TIGHT_BELOW);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
