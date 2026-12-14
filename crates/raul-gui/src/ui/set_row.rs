// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSetRow.vue`: one setting, its label on the left (with a muted status, e.g. Needs engine support),
//! its control on the right. `state` is the word before a switch (On, Off). The control goes in the default slot;
//! `before` holds a button before it. `help` is a muted line under the label, `err` a problem with the value under
//! that. `for_id`: the label belongs to that field, and a click on it focuses it.
//!
//! Added: [`SetRow::last`], because egui has no `:last-child` for the row without a line under it. The control is
//! placed a frame after it is first drawn, once its width is known. The line of `err` is drawn at the size of a
//! status, not at the demo's 0.85 rem.

use super::state;
use super::status::{self, Kind as StatusKind, Status};
use super::tokens;
use eframe::egui::{self, Stroke};

/// The least height of a row.
pub const MIN_H: f32 = 48.0;
/// The padding at the sides of a row.
pub const PAD_X: f32 = 16.0;
/// The padding above and below.
pub const PAD_Y: f32 = 6.0;
/// The least width of the control's side.
pub const CONTROL_MIN_W: f32 = 240.0;
/// The size of a label in the code font in rem.
pub const MONO_REM: f32 = 0.88;
/// The size of the help line in rem.
pub const HELP_REM: f32 = 0.85;
/// The size of the state word in rem.
pub const STATE_REM: f32 = 0.86;
/// The least width of the state word.
pub const STATE_MIN_W: f32 = 24.0;
/// How much of the text colour lies over a row under the pointer, in percent.
pub const HOVER_TINT: f32 = 3.0;

/// A slot of the row.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// One setting (`UiSetRow`).
#[must_use]
pub struct SetRow<'a> {
    label: String,
    need: Option<String>,
    state: Option<String>,
    title: Option<String>,
    help: Option<String>,
    err: Option<String>,
    for_id: Option<egui::Id>,
    mono: bool,
    dim: bool,
    hl: bool,
    last: bool,
    before: Option<Slot<'a>>,
}

impl<'a> SetRow<'a> {
    /// The setting named `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            need: None,
            state: None,
            title: None,
            help: None,
            err: None,
            for_id: None,
            mono: false,
            dim: false,
            hl: false,
            last: false,
            before: None,
        }
    }

    /// `need`: a muted status after the label (Needs engine support).
    pub fn need(mut self, need: impl Into<String>) -> Self {
        self.need = Some(need.into());
        self
    }

    /// `state`: the word before a switch (On, Off).
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    /// `title`: the tooltip of the label.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `help`: what the setting does, a muted line under the label.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// `err`: a problem with the value, under the help.
    pub fn err(mut self, err: impl Into<String>) -> Self {
        self.err = Some(err.into());
        self
    }

    /// `forId`: the label belongs to the field with this id: a click on it focuses the field.
    pub fn for_id(mut self, for_id: egui::Id) -> Self {
        self.for_id = Some(for_id);
        self
    }

    /// `mono`: the label is a name in the code font.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// `dim`: the setting cannot be changed: its label is muted.
    pub fn dim(mut self, dim: bool) -> Self {
        self.dim = dim;
        self
    }

    /// `hl`: the row is picked out.
    pub fn hl(mut self, hl: bool) -> Self {
        self.hl = hl;
        self
    }

    /// The row is the last of its section (CSS `:last-child`): no line under it.
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    /// The slot `before`: a button before the control.
    pub fn before(mut self, before: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.before = Some(Box::new(before));
        self
    }

    /// Draws the row without a control and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.draw(ui, None)
    }

    /// [`SetRow::show`] with the default slot: the control of the setting.
    pub fn show_with(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) + 'a,
    ) -> egui::Response {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(self, ui: &mut egui::Ui, slot: Option<Slot<'_>>) -> egui::Response {
        let c = tokens::colors(ui);
        let filled = |text: Option<String>| text.filter(|t| !t.is_empty());
        let (need, word, help, err) = (
            filled(self.need),
            filled(self.state),
            filled(self.help),
            filled(self.err),
        );
        let id = ui.next_auto_id();
        let control_key = id.with("control");
        let known = state::get::<f32>(ui.ctx(), control_key);
        let control_w = known.unwrap_or(0.0);
        let width = ui.available_width();
        let left_w = (width - 2.0 * PAD_X - control_w.max(CONTROL_MIN_W) - tokens::GAP_L).max(0.0);
        let status_font = tokens::semibold(ui, tokens::FS);
        // The room a status takes: its icon, the gap and its words, after the gap of an inline status.
        let status_size = |ui: &egui::Ui, text: &str| {
            let words = ui
                .painter()
                .layout_no_wrap(text.to_owned(), status_font.clone(), c.muted);
            egui::vec2(
                status::INLINE_GAP + status::SIZE + tokens::BTN_IG + words.size().x,
                words.size().y.max(status::SIZE),
            )
        };
        let need_size = need.as_ref().map(|n| status_size(ui, n));
        let err_size = err.as_ref().map(|e| status_size(ui, e));
        let label_colour = if self.dim { c.muted } else { c.text };
        let label_font = if self.mono {
            tokens::mono(ui, tokens::rem(MONO_REM))
        } else {
            tokens::regular(ui, tokens::FS)
        };
        let label = ui.painter().layout(
            self.label.clone(),
            label_font,
            label_colour,
            (left_w - need_size.map_or(0.0, |s| s.x)).max(0.0),
        );
        let described = help.clone();
        let help = help.map(|h| {
            ui.painter().layout(
                h,
                tokens::regular(ui, tokens::rem(HELP_REM)),
                c.muted,
                left_w,
            )
        });
        let line_h = label.size().y.max(need_size.map_or(0.0, |s| s.y));
        let block_h =
            line_h + help.as_ref().map_or(0.0, |h| h.size().y) + err_size.map_or(0.0, |s| s.y);
        let height = (block_h + 2.0 * PAD_Y).max(MIN_H);
        let (_, rect) = ui.allocate_space(egui::vec2(width, height));
        let response = ui.interact(rect, id, egui::Sense::hover());
        if ui.is_rect_visible(rect) {
            if self.hl {
                ui.painter().rect_filled(rect, tokens::R_ROW, c.sel);
            } else if ui.rect_contains_pointer(rect) {
                ui.painter()
                    .rect_filled(rect, 0.0, tokens::alpha(c.text, HOVER_TINT));
            }
            if !self.last {
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(1.0, c.line),
                );
            }
        }
        let left = rect.left() + PAD_X;
        let top = rect.center().y - block_h / 2.0;
        let label_rect = egui::Rect::from_min_size(
            egui::pos2(left, top + (line_h - label.size().y) / 2.0),
            label.size(),
        );
        let sense = if self.for_id.is_some() {
            egui::Sense::CLICK
        } else {
            egui::Sense::hover()
        };
        let label_response = ui.interact(label_rect, id.with("label"), sense);
        label_response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.label));
        // Screen readers read the help line with the label: it is the row's description.
        if let Some(help) = described {
            ui.ctx()
                .accesskit_node_builder(label_response.id, |node| node.set_description(help));
        }
        if let Some(field) = self.for_id {
            // A click takes focus from every widget it did not hit, also from one focused in the same frame: the
            // field is focused a frame after the click on its label.
            let pending = id.with("focus");
            if state::get::<bool>(ui.ctx(), pending).unwrap_or(false) {
                state::set(ui.ctx(), pending, false);
                ui.ctx().memory_mut(|m| m.request_focus(field));
            } else if label_response.clicked() {
                state::set(ui.ctx(), pending, true);
                ui.ctx().request_repaint();
            }
        }
        if ui.is_rect_visible(rect) {
            ui.painter().galley(label_rect.min, label, label_colour);
        }
        if let Some(title) = self.title {
            let _ = label_response.on_hover_text(title);
        }
        let mut under = top + line_h;
        if let (Some(need), Some(size)) = (need, need_size) {
            let room = egui::Rect::from_min_size(
                egui::pos2(label_rect.right(), top),
                egui::vec2(size.x, line_h),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            Status::new()
                .kind(StatusKind::Off)
                .label(need)
                .inline(true)
                .show(&mut child);
        }
        if let Some(help) = help {
            let h = help.size().y;
            if ui.is_rect_visible(rect) {
                ui.painter().galley(egui::pos2(left, under), help, c.muted);
            }
            under += h;
        }
        if let (Some(err), Some(size)) = (err, err_size) {
            // The demo's inline status starts its line here, so the gap before it is taken back.
            let room =
                egui::Rect::from_min_size(egui::pos2(left - status::INLINE_GAP, under), size);
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            Status::new()
                .kind(StatusKind::Err)
                .label(err)
                .inline(true)
                .show(&mut child);
        }
        // The control's side: the button before, the state word, the control; kept at the end of the row.
        let right = rect.right() - PAD_X;
        let room = egui::Rect::from_min_max(
            egui::pos2(right - control_w, rect.top()),
            egui::pos2(right, rect.bottom()),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        if known.is_none() {
            child.set_invisible();
        }
        child.spacing_mut().item_spacing.x = tokens::GAP_M;
        if let Some(before) = self.before {
            before(&mut child);
        }
        if let Some(word) = word {
            let words = child.painter().layout_no_wrap(
                word.clone(),
                tokens::regular(&child, tokens::rem(STATE_REM)),
                c.muted,
            );
            let wide = words.size().x.max(STATE_MIN_W);
            let (place, shown) = child.allocate_exact_size(
                egui::vec2(wide + tokens::GAP_M, words.size().y),
                egui::Sense::hover(),
            );
            shown.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &word));
            let at = egui::pos2(place.left() + wide - words.size().x, place.top());
            child.painter().galley(at, words, c.muted);
        }
        if let Some(slot) = slot {
            slot(&mut child);
        }
        let drawn = child.min_rect().width();
        if known.is_none_or(|known| (drawn - known).abs() > 0.5) {
            state::set(ui.ctx(), control_key, drawn);
            ui.ctx().request_repaint();
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_VSYNC = "V-sync";
    DEMO_ON = "On";
    DEMO_OUTPUT = "Output device";
    DEMO_NEED = "Needs engine support";
    DEMO_TONE = "Play a short tone";
    DEMO_DEFAULT = "System default";
    DEMO_FOV = "Field of view";
    DEMO_FOV_HELP = "How much of the world you see at once.";
    DEMO_FOV_ERR = "Between 60 and 110.";
    DEMO_KEY = "bUseThreadedAI";
    DEMO_PICKED = "The setting the search sent you to";
    DEMO_CHANGE = "Change";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    use super::types::IconName;
    ui.spacing_mut().item_spacing.y = 0.0;
    SetRow::new(DEMO_VSYNC).state(DEMO_ON).show_with(ui, |ui| {
        Button::new().label(DEMO_CHANGE).sm(true).show(ui);
    });
    SetRow::new(DEMO_OUTPUT)
        .need(DEMO_NEED)
        .before(|ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Audio)
                .title(DEMO_TONE)
                .show(ui);
        })
        .show_with(ui, |ui| {
            Button::new().label(DEMO_DEFAULT).show(ui);
        });
    SetRow::new(DEMO_FOV)
        .help(DEMO_FOV_HELP)
        .err(DEMO_FOV_ERR)
        .show(ui);
    SetRow::new(DEMO_KEY).mono(true).dim(true).show(ui);
    SetRow::new(DEMO_PICKED).hl(true).last(true).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn colours() -> tokens::Colors {
        tokens::Colors::of(theme::Display::default())
    }

    /// Whether the last frame painted a line segment in `colour`.
    fn lines<S>(h: &egui_kittest::Harness<'_, S>, colour: egui::Color32) -> usize {
        fn walk(shape: &egui::Shape, colour: egui::Color32) -> usize {
            match shape {
                egui::Shape::LineSegment { stroke, .. } => usize::from(stroke.color == colour),
                egui::Shape::Vec(all) => all.iter().map(|s| walk(s, colour)).sum(),
                _ => 0,
            }
        }
        h.output()
            .shapes
            .iter()
            .map(|clipped| walk(&clipped.shape, colour))
            .sum()
    }

    #[test]
    fn the_label_stands_at_the_left_and_the_control_at_the_right() {
        let c = colours();
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let row = SetRow::new("Resolution").show_with(ui, |ui| {
                if Button::new().label("Change").show(ui).clicked() {
                    *clicks += 1;
                }
            });
            assert!((row.rect.height() - MIN_H).abs() < 0.1);
            assert!((row.rect.width() - ui.available_width()).abs() < 0.1);
        });
        h.run_steps(2);
        let label = testing::node(&h, egui::Role::Label, "Resolution").rect();
        let control = testing::node(&h, egui::Role::Button, "Change").rect();
        let room = testing::probe(|ui| ui.max_rect());
        testing::assert_close(label.left() - room.left(), PAD_X);
        testing::assert_close(room.right() - control.right(), PAD_X);
        testing::assert_close(label.center().y, control.center().y);
        assert_eq!(testing::text_colour(&h, "Resolution"), Some(c.text));
        assert_eq!(lines(&h, c.line), 1, "the line under the row");
        testing::node(&h, egui::Role::Button, "Change").click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_button_before_the_state_word_and_the_control_keep_their_order() {
        let c = colours();
        let mut h = testing::harness(|ui| {
            SetRow::new("V-sync")
                .state("On")
                .before(|ui| {
                    Button::new().label("Test").show(ui);
                })
                .show_with(ui, |ui| {
                    Button::new().label("Change").show(ui);
                });
        });
        h.run_steps(2);
        let before = testing::node(&h, egui::Role::Button, "Test").rect();
        let word = testing::node(&h, egui::Role::Label, "On").rect();
        let control = testing::node(&h, egui::Role::Button, "Change").rect();
        testing::assert_close(word.left() - before.right(), tokens::GAP_M);
        testing::assert_close(control.left() - word.right(), tokens::GAP_M);
        testing::assert_close(word.width(), STATE_MIN_W + tokens::GAP_M);
        assert_eq!(testing::text_colour(&h, "On"), Some(c.muted));
    }

    #[test]
    fn need_help_and_err_stand_with_the_label_and_make_the_row_higher() {
        let c = colours();
        let h = testing::harness(|ui| {
            let row = SetRow::new("Field of view")
                .need("Needs engine support")
                .help("How much you see.")
                .err("Between 60 and 110.")
                .show(ui);
            assert!(row.rect.height() > MIN_H);
        });
        let label = testing::node(&h, egui::Role::Label, "Field of view").rect();
        let need = h.get_by_label("Needs engine support").rect();
        assert!(need.left() >= label.right() - 0.5, "{need:?} {label:?}");
        assert!((need.center().y - label.center().y).abs() < 2.0);
        let err = h.get_by_label("Between 60 and 110.").rect();
        assert!(err.top() > label.bottom());
        assert_eq!(testing::text_colour(&h, "How much you see."), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "Between 60 and 110."), Some(c.err));
    }

    #[test]
    fn the_help_line_is_the_description_of_the_row_for_a_screen_reader() {
        use egui_kittest::kittest::NodeT;
        let h = testing::harness(|ui| {
            SetRow::new("Field of view")
                .help("How much you see.")
                .show(ui);
            SetRow::new("V-sync").show(ui);
        });
        let with = testing::node(&h, egui::Role::Label, "Field of view");
        assert_eq!(
            with.accesskit_node().description().as_deref(),
            Some("How much you see.")
        );
        let without = testing::node(&h, egui::Role::Label, "V-sync");
        assert_eq!(without.accesskit_node().description(), None);
    }

    #[test]
    fn a_dim_name_in_the_code_font_a_picked_row_and_the_last_row() {
        let c = colours();
        let h = testing::harness(|ui| {
            SetRow::new("bUseThreadedAI").mono(true).dim(true).show(ui);
            SetRow::new("Picked").hl(true).last(true).show(ui);
        });
        assert_eq!(testing::text_colour(&h, "bUseThreadedAI"), Some(c.muted));
        let picked = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.sel)
            .expect("the picked row");
        assert_eq!(
            picked.corner_radius,
            egui::CornerRadius::from(tokens::R_ROW)
        );
        testing::assert_close(picked.rect.height(), MIN_H);
        assert_eq!(
            lines(&h, c.line),
            1,
            "only the first row has a line under it"
        );
    }

    #[test]
    fn a_row_under_the_pointer_is_lit_and_its_title_is_the_labels() {
        let c = colours();
        let mut h = testing::harness(|ui| {
            SetRow::new("Quest markers")
                .title("Shown on the compass")
                .show(ui);
        });
        assert!(!testing::painted(&h, tokens::alpha(c.text, HOVER_TINT)));
        testing::node(&h, egui::Role::Label, "Quest markers").hover();
        h.run_steps(2);
        assert!(testing::painted(&h, tokens::alpha(c.text, HOVER_TINT)));
    }

    #[test]
    fn a_click_on_the_label_focuses_its_field() {
        let field = egui::Id::unique("the-field");
        let mut h = testing::harness(move |ui| {
            SetRow::new("Name").for_id(field).show_with(ui, |ui| {
                Button::new().label("Field").k(field).show(ui);
            });
        });
        h.run_steps(2);
        assert!(!testing::node(&h, egui::Role::Button, "Field").is_focused());
        testing::node(&h, egui::Role::Label, "Name").click();
        h.run_steps(3);
        assert!(testing::node(&h, egui::Role::Button, "Field").is_focused());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(h.query_by_label(DEMO_NEED).is_some());
    }
}
