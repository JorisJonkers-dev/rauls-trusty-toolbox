// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiHero.vue`: Setup's welcome card. The mark (the `mark` slot) over the title, the lead and a muted
//! line, then its one big button (the `action` slot), all centred. In a Setup step the title and the lead are the
//! step's own size.

use super::context::{self, Area};
use super::empty::{draw_slot, kept_size};
use super::tokens;
use eframe::egui::{self, Color32};

/// The padding of the card at the top and the sides.
pub const PAD: f32 = 28.0;
/// The padding of the card at the bottom.
pub const PAD_BOTTOM: f32 = 44.0;
/// The gap between the mark, the words and the action.
pub const GAP: f32 = 28.0;
/// The extra room over the action.
pub const ACTION_TOP: f32 = 6.0;
/// The text size of the title in a Setup step, in rem.
pub const SETUP_TITLE_REM: f32 = 1.9;
/// The text size of the lead in a Setup step, in rem.
pub const SETUP_LEAD_REM: f32 = 1.05;
/// The widest the lead gets in a Setup step.
pub const SETUP_LEAD_MAX: f32 = 520.0;
/// The room under the lead in a Setup step.
pub const SETUP_LEAD_BOTTOM: f32 = 10.0;
/// The text size of the title outside Setup, in em of the text (a browser's `h1`).
pub const TITLE_EM: f32 = 2.0;
/// The room over and under the title outside Setup, in em of the title (a browser's `h1`).
pub const TITLE_MARGIN_EM: f32 = 0.67;
/// The line height of the app (`line-height` in `base.css`).
const LINE_HEIGHT: f32 = 1.35;

/// Setup's welcome card (`UiHero`).
#[must_use]
pub struct Hero<'a> {
    title: String,
    lead: String,
    note: Option<String>,
    mark: Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>,
    action: Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>,
}

/// The sizes of the words: what the place makes of them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Words {
    title: f32,
    title_top: f32,
    title_bottom: f32,
    lead: f32,
    lead_max: f32,
    lead_bottom: f32,
    lead_colour: Color32,
}

impl<'a> Hero<'a> {
    /// The card with its `title` and its `lead`.
    pub fn new(title: impl Into<String>, lead: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            lead: lead.into(),
            note: None,
            mark: None,
            action: None,
        }
    }

    /// `note`: a muted line under the lead.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The `mark` slot: the mark over the title.
    pub fn mark(mut self, mark: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.mark = Some(Box::new(mark));
        self
    }

    /// The `action` slot: the one big button under the words.
    pub fn action(mut self, action: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    fn words(&self, c: &tokens::Colors, in_setup: bool) -> Words {
        if in_setup {
            Words {
                title: tokens::rem(SETUP_TITLE_REM),
                title_top: 0.0,
                title_bottom: tokens::GAP_M,
                lead: tokens::rem(SETUP_LEAD_REM),
                lead_max: SETUP_LEAD_MAX,
                lead_bottom: SETUP_LEAD_BOTTOM,
                lead_colour: c.muted,
            }
        } else {
            let title = TITLE_EM * tokens::FS;
            // A browser's heading and paragraph: the larger of the two margins that meet stands between them.
            Words {
                title,
                title_top: TITLE_MARGIN_EM * title,
                title_bottom: (TITLE_MARGIN_EM * title).max(tokens::FS),
                lead: tokens::FS,
                lead_max: f32::INFINITY,
                lead_bottom: if self.note.is_some() { tokens::FS } else { 0.0 },
                lead_colour: c.text,
            }
        }
    }

    /// Draws the card and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let in_setup = context::area(ui) == Some(Area::Setup);
        let words = self.words(&c, in_setup);
        let width = ui.available_width();
        let inner = (width - 2.0 * PAD).max(0.0);
        let id = ui.next_auto_id();
        let (mark_key, action_key) = (id.with("mark"), id.with("action"));
        let mark_height = self.mark.as_ref().map(|_| kept_size(ui.ctx(), mark_key).y);
        let action_height = self
            .action
            .as_ref()
            .map(|_| kept_size(ui.ctx(), action_key).y);
        let centred = |text: &str, font: egui::FontId, colour: Color32, room: f32| {
            let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, colour, room);
            job.halign = egui::Align::Center;
            ui.painter().layout_job(job)
        };
        let title_font = tokens::semibold(ui, words.title);
        let lead_font = tokens::regular(ui, words.lead);
        let note_font = tokens::regular(ui, tokens::FS);
        let title = centred(&self.title, title_font.clone(), c.text, inner);
        let lead = centred(
            &self.lead,
            lead_font.clone(),
            words.lead_colour,
            inner.min(words.lead_max),
        );
        let note = self
            .note
            .as_ref()
            .map(|note| centred(note, note_font.clone(), c.muted, inner));
        let title_height = title.size().y.max(LINE_HEIGHT * title_font.size);
        let lead_height = lead.size().y.max(LINE_HEIGHT * lead_font.size);
        let note_height = note
            .as_ref()
            .map_or(0.0, |n| n.size().y.max(LINE_HEIGHT * note_font.size));
        let block = words.title_top
            + title_height
            + words.title_bottom
            + lead_height
            + words.lead_bottom
            + note_height;
        let height = PAD
            + mark_height.map_or(0.0, |h| h + GAP)
            + block
            + action_height.map_or(0.0, |h| GAP + ACTION_TOP + h)
            + PAD_BOTTOM;
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        if !ui.is_rect_visible(rect) {
            return response;
        }
        ui.painter().rect_filled(rect, tokens::R_HERO, c.raise);
        let centre = rect.center().x;
        let room = |top: f32, height: f32| {
            egui::Rect::from_min_size(
                egui::pos2(rect.left() + PAD, top),
                egui::vec2(inner, height),
            )
        };
        let slot_layout = egui::Layout::top_down(egui::Align::Center);
        let mut y = rect.top() + PAD;
        if let (Some(mark), Some(height)) = (self.mark, mark_height) {
            draw_slot(ui, mark_key, room(y, height), slot_layout, mark);
            y += height + GAP;
        }
        y += words.title_top;
        let lines = [
            (
                title,
                title_height,
                c.text,
                egui::Role::Heading,
                &self.title,
            ),
            (
                lead,
                lead_height,
                words.lead_colour,
                egui::Role::Label,
                &self.lead,
            ),
        ];
        let gaps = [words.title_bottom, words.lead_bottom];
        for (n, ((galley, line, colour, role, text), gap)) in
            lines.into_iter().zip(gaps).enumerate()
        {
            let top = y + (line - galley.size().y) / 2.0;
            let text_rect = egui::Rect::from_min_size(
                egui::pos2(centre - galley.size().x / 2.0, top),
                galley.size(),
            );
            let line_response = ui.interact(text_rect, id.with(("line", n)), egui::Sense::hover());
            line_response.widget_info(|| egui::WidgetInfo::labeled(role, true, text));
            if role == egui::Role::Heading {
                ui.ctx()
                    .accesskit_node_builder(line_response.id, |node| node.set_level(1));
            }
            ui.painter().galley(egui::pos2(centre, top), galley, colour);
            y += line + gap;
        }
        if let (Some(note), Some(text)) = (note, &self.note) {
            let top = y + (note_height - note.size().y) / 2.0;
            let text_rect = egui::Rect::from_min_size(
                egui::pos2(centre - note.size().x / 2.0, top),
                note.size(),
            );
            ui.interact(text_rect, id.with("note"), egui::Sense::hover())
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
            ui.painter().galley(egui::pos2(centre, top), note, c.muted);
            y += note_height;
        }
        if let (Some(action), Some(height)) = (self.action, action_height) {
            y += GAP + ACTION_TOP;
            draw_slot(ui, action_key, room(y, height), slot_layout, action);
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "Let\u{2019}s get New Vegas ready.";
    DEMO_LEAD = "A few steps: find the game, install the engine, pick a starting setup.";
    DEMO_NOTE = "About 5 minutes.";
    DEMO_START = "Start";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    use super::context::Place;
    use super::icon::Icon;
    use super::types::IconName;
    let start = |ui: &mut egui::Ui| {
        Button::new()
            .kind(Kind::Primary)
            .lg(true)
            .label(DEMO_START)
            .show(ui);
    };
    Hero::new(DEMO_TITLE, DEMO_LEAD)
        .note(DEMO_NOTE)
        .action(start)
        .show(ui);
    ui.add_space(tokens::GAP);
    context::in_place(ui, Place::Setup, |ui| {
        Hero::new(DEMO_TITLE, DEMO_LEAD)
            .note(DEMO_NOTE)
            .mark(|ui| {
                Icon::new(IconName::App).size(64.0).show(ui);
            })
            .action(start)
            .show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::context::Place;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> tokens::Colors {
        tokens::Colors::of(theme::Display::default())
    }

    #[test]
    fn the_words_are_the_steps_own_size_in_setup_and_a_browsers_outside() {
        let c = colours();
        let hero = Hero::new("Title", "Lead");
        let setup = hero.words(&c, true);
        assert_eq!(setup.title, tokens::rem(SETUP_TITLE_REM));
        assert_eq!((setup.title_top, setup.title_bottom), (0.0, tokens::GAP_M));
        assert_eq!(setup.lead, tokens::rem(SETUP_LEAD_REM));
        assert_eq!(
            (setup.lead_max, setup.lead_bottom, setup.lead_colour),
            (SETUP_LEAD_MAX, SETUP_LEAD_BOTTOM, c.muted)
        );
        let plain = hero.words(&c, false);
        assert_eq!(plain.title, 2.0 * tokens::FS);
        assert_eq!(plain.title_top, plain.title_bottom);
        assert_eq!((plain.lead, plain.lead_colour), (tokens::FS, c.text));
        // The lead's lower margin stands between it and the note; without a note there is nothing to hold apart.
        assert_eq!(plain.lead_bottom, 0.0);
        assert_eq!(
            Hero::new("Title", "Lead")
                .note("Note")
                .words(&c, false)
                .lead_bottom,
            tokens::FS
        );
    }

    #[test]
    fn the_card_names_its_title_a_heading_and_centres_its_words() {
        let c = colours();
        let h = testing::harness_state(egui::Rect::NOTHING, |ui, card| {
            *card = Hero::new("Get ready", "A few steps.")
                .note("About 5 minutes.")
                .show(ui)
                .rect;
        });
        let card = *h.state();
        let fill = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise)
            .expect("the card");
        assert_eq!(fill.corner_radius, egui::CornerRadius::from(tokens::R_HERO));
        let title = testing::node(&h, egui::Role::Heading, "Get ready");
        assert_eq!(title.accesskit_node().data().level(), Some(1));
        let lead = testing::node(&h, egui::Role::Label, "A few steps.").rect();
        let note = testing::node(&h, egui::Role::Label, "About 5 minutes.").rect();
        for rect in [title.rect(), lead, note] {
            testing::assert_close(rect.center().x, card.center().x);
        }
        assert!(title.rect().top() >= card.top() + PAD);
        assert!(title.rect().bottom() <= lead.top() && lead.bottom() <= note.top());
        assert!(note.bottom() <= card.bottom() - PAD_BOTTOM + 0.1);
        assert_eq!(testing::text_colour(&h, "A few steps."), Some(c.text));
        assert_eq!(testing::text_colour(&h, "About 5 minutes."), Some(c.muted));
    }

    #[test]
    fn in_a_setup_step_the_lead_is_muted_and_the_title_larger() {
        let c = colours();
        let h = testing::harness(|ui| {
            Hero::new("Plain", "Lead outside").show(ui);
            context::in_place(ui, Place::Setup, |ui| {
                Hero::new("Step", "Lead inside").show(ui);
            });
        });
        assert_eq!(testing::text_colour(&h, "Lead outside"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Lead inside"), Some(c.muted));
        let plain = testing::node(&h, egui::Role::Heading, "Plain").rect();
        let step = testing::node(&h, egui::Role::Heading, "Step").rect();
        assert!(step.height() > plain.height(), "{step:?} {plain:?}");
    }

    #[test]
    fn the_mark_sits_over_the_words_and_the_action_under_them() {
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            Hero::new("Get ready", "A few steps.")
                .mark(|ui| {
                    ui.label("Mark");
                })
                .action(|ui| {
                    if Button::new().label("Start").show(ui).clicked() {
                        *clicks += 1;
                    }
                })
                .show(ui);
        });
        h.run_steps(3);
        let mark = h.get_by_label("Mark").rect();
        let title = testing::node(&h, egui::Role::Heading, "Get ready").rect();
        let lead = testing::node(&h, egui::Role::Label, "A few steps.").rect();
        let start = testing::node(&h, egui::Role::Button, "Start");
        assert!(
            mark.bottom() + GAP <= title.top() + 0.1,
            "{mark:?} {title:?}"
        );
        assert!(lead.bottom() + GAP + ACTION_TOP <= start.rect().top() + 0.1);
        testing::assert_close(mark.center().x, title.center().x);
        testing::assert_close(start.rect().center().x, title.center().x);
        start.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert_eq!(
            h.query_all_by_role_and_label(egui::Role::Button, DEMO_START)
                .count(),
            2
        );
    }
}
