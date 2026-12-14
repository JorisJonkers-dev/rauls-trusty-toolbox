// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiField.vue`: the text field. The label sits inside, where a placeholder would be while empty, and
//! moves small to the top once focused or filled. One line of hint or error under it; an icon on the left; `trail`
//! holds trailing buttons. The model holds the text; Enter is reported as `enter`; `reveal` adds the eye that shows
//! a password.
//!
//! A number field has no stepper here: it keeps what a number is written with and drops the rest; `min` and `step`
//! reach the accessibility tree only. The trailing slot is as wide as it was drawn the frame before.

use super::button::{Button, Kind};
use super::context::{self, Place};
use super::icon::Icon;
use super::state;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

/// The height of the field.
pub const HEIGHT: f32 = 52.0;
/// The height of a compact field.
pub const HEIGHT_COMPACT: f32 = 36.0;
/// The width of a compact field.
pub const WIDTH_COMPACT: f32 = 280.0;
/// The width of a narrow field.
pub const WIDTH_NARROW: f32 = 120.0;
/// The room above and under the text of the input, under the raised label.
pub const INPUT_PAD: (f32, f32) = (20.0, 4.0);
/// The top of the raised label.
pub const LABEL_TOP: f32 = 9.0;
/// The size of the label at rest and raised, in rem.
pub const LABEL_REM: (f32, f32) = (0.95, 0.72);
/// The size of the text, and of mono text, in rem.
pub const INPUT_REM: (f32, f32) = (0.95, 0.88);
/// The size of the hint in rem.
pub const HINT_REM: f32 = 0.8;
/// The opacity of a disabled field.
pub const DISABLED: f32 = 0.55;
/// The time the label takes to move, in seconds.
const LABEL_TIME: f32 = 0.14;
/// The room the trailing slot is laid out in: its own width is known once it is drawn.
const SLOT_ROOM: f32 = 4096.0;
/// The gap between the things of the trailing slot.
const TRAIL_GAP: f32 = 2.0;

crate::texts!(TEXTS {
    REVEAL = "Show or hide the key";
});

/// `type`: what the field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Type {
    /// Text. The default.
    #[default]
    Text,
    /// A password: dots until it is revealed.
    Password,
    /// A number.
    Number,
}

/// A slot of the field.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The text field (`UiField`).
#[must_use]
pub struct Field<'a> {
    id: egui::Id,
    value: &'a mut String,
    label: String,
    kind: Type,
    hint: Option<String>,
    error: Option<String>,
    icon: Option<IconName>,
    dis: bool,
    ro: bool,
    mono: bool,
    reveal: bool,
    compact: bool,
    narrow: bool,
    unit: Option<String>,
    min: Option<f64>,
    step: Option<f64>,
    max: Option<usize>,
    lead: Option<Slot<'a>>,
    trail: Option<Slot<'a>>,
}

/// What a field reports (`FieldOutput`): the response of its input and the demo's events.
#[derive(Debug)]
pub struct FieldOutput {
    /// The response of the input: `changed()` when the text moved.
    pub response: egui::Response,
    /// `enter`: Enter was pressed in the field.
    pub enter: bool,
    /// `blur`: the field lost the focus.
    pub blur: bool,
}

/// Whether `ch` can be part of a number as a person writes it.
fn in_number(ch: char) -> bool {
    ch.is_ascii_digit() || matches!(ch, '.' | ',' | '-' | '+' | 'e' | 'E')
}

/// The top of the label in the body and its size in rem, `raised` of the way up (0 at rest, 1 raised).
fn label_at(body: egui::Rect, raised: f32, row: f32) -> (f32, f32) {
    let rest = body.center().y - row / 2.0;
    let top = egui::lerp(rest..=body.top() + LABEL_TOP, raised);
    (top, egui::lerp(LABEL_REM.0..=LABEL_REM.1, raised))
}

impl<'a> Field<'a> {
    /// A field with the id `id` over `value`, named `label`.
    pub fn new(id: egui::Id, value: &'a mut String, label: impl Into<String>) -> Self {
        Self {
            id,
            value,
            label: label.into(),
            kind: Type::Text,
            hint: None,
            error: None,
            icon: None,
            dis: false,
            ro: false,
            mono: false,
            reveal: false,
            compact: false,
            narrow: false,
            unit: None,
            min: None,
            step: None,
            max: None,
            lead: None,
            trail: None,
        }
    }

    /// `type`: text, a password or a number.
    pub fn kind(mut self, kind: Type) -> Self {
        self.kind = kind;
        self
    }

    /// `hint`: the line under the field.
    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// `error`: what is wrong, in place of the hint; an empty error is none.
    pub fn error(mut self, error: impl Into<String>) -> Self {
        let error = error.into();
        self.error = (!error.is_empty()).then_some(error);
        self
    }

    /// `icon`: the icon on the left.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `dis`: the field cannot be used.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// `ro`: the text can be read and selected, not changed.
    pub fn ro(mut self, ro: bool) -> Self {
        self.ro = ro;
        self
    }

    /// `mono`: the text in the monospace face.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// `reveal`: the eye that shows a password.
    pub fn reveal(mut self, reveal: bool) -> Self {
        self.reveal = reveal;
        self
    }

    /// `compact`: 36 px high, in a row; the label shows as the placeholder.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// `narrow`: a compact short field for a number, 120 px wide.
    pub fn narrow(mut self, narrow: bool) -> Self {
        self.narrow = narrow;
        self
    }

    /// `unit`: a muted word after the text.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// `min`: the least value of a number field.
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// `k`: the id a page can ask to focus; it replaces the id of the input.
    pub fn k(mut self, k: egui::Id) -> Self {
        self.id = k;
        self
    }

    /// `step`: the step of a number field.
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }

    /// `max`: the most characters.
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }

    /// `#lead`: what stands on the left in place of the icon.
    pub fn lead(mut self, lead: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.lead = Some(Box::new(lead));
        self
    }

    /// `#trail`: the trailing buttons.
    pub fn trail(mut self, trail: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.trail = Some(Box::new(trail));
        self
    }

    /// Whether the field is one line high with the label as its placeholder.
    fn is_compact(&self) -> bool {
        self.compact || self.narrow
    }

    /// The width of the field in `available` room at `place`.
    fn width(&self, place: Option<Place>, available: f32) -> f32 {
        if self.narrow {
            WIDTH_NARROW
        } else if matches!(place, Some(Place::Row | Place::RowOpen)) {
            available
        } else if self.compact {
            WIDTH_COMPACT
        } else {
            available
        }
    }

    /// The colour of the border.
    fn edge(&self, c: &Colors, focused: bool) -> Color32 {
        if self.error.is_some() {
            c.err
        } else if focused {
            c.accent
        } else {
            c.line
        }
    }

    /// Draws the field and returns what it reports.
    pub fn show(self, ui: &mut egui::Ui) -> FieldOutput {
        let place = context::place(ui);
        let in_row = matches!(place, Some(Place::Row | Place::RowOpen));
        let width = self.width(place, ui.available_width());
        ui.vertical(|ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing.y = tokens::GAP_S;
            let note = self.error.clone().or_else(|| self.hint.clone());
            let bad = self.error.is_some();
            let out = self.show_box(ui, width);
            if let Some(note) = note {
                let c = tokens::colors(ui);
                let colour = if bad { c.err } else { c.muted };
                let font = tokens::regular(ui, tokens::rem(HINT_REM));
                let line = ui
                    .horizontal(|ui| {
                        ui.add_space(tokens::PAD_CARD);
                        ui.add(
                            egui::Label::new(egui::RichText::new(note).font(font).color(colour)).wrap(),
                        )
                    })
                    .inner;
                if bad {
                    ui.ctx().accesskit_node_builder(line.id, |node| {
                        node.set_role(egui::accesskit::Role::Alert);
                    });
                }
            }
            if !in_row {
                ui.add_space(tokens::GAP_L - tokens::GAP_S);
            }
            out
        })
        .inner
    }

    /// The box of the field: the border, the lead, the input under its label, and the trail.
    fn show_box(self, ui: &mut egui::Ui, width: f32) -> FieldOutput {
        let c = tokens::colors(ui);
        let id = self.id;
        let compact = self.is_compact();
        let height = if compact { HEIGHT_COMPACT } else { HEIGHT };
        let (_, rect) = ui.allocate_space(egui::vec2(width, height));
        let builder = egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center));
        let mut ui = ui.new_child(builder);
        if self.dis {
            // The whole field at the demo's opacity, and nothing in it can be used.
            ui.visuals_mut().disabled_alpha = DISABLED;
            ui.disable();
        }
        let ui = &mut ui;
        let focused = ui.memory(|m| m.has_focus(id));
        ui.painter().rect_filled(rect, tokens::R_ROW, c.raise2);
        ui.painter().rect_stroke(
            rect,
            tokens::R_ROW,
            Stroke::new(1.0, self.edge(&c, focused)),
            egui::StrokeKind::Inside,
        );
        let inner = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 1.0 + tokens::PAD_CARD, rect.top() + 1.0),
            egui::pos2(rect.right() - 1.0 - tokens::GAP_M, rect.bottom() - 1.0),
        );
        let row = egui::Layout::left_to_right(egui::Align::Center);

        // The lead: the slot, or the icon.
        let mut left = inner.left();
        if self.lead.is_some() || self.icon.is_some() {
            let room = egui::UiBuilder::new().max_rect(inner).layout(row);
            let mut lead = ui.new_child(room);
            lead.visuals_mut().override_text_color = Some(c.muted);
            match (self.lead, self.icon) {
                (Some(slot), _) => slot(&mut lead),
                (None, Some(name)) => {
                    Icon::new(name).color(c.muted).show(&mut lead);
                }
                (None, None) => {}
            }
            left = lead.min_rect().right() + tokens::GAP_M;
        }

        // The trail: the unit, the slot and the eye, as wide as they were the frame before.
        let shown_id = id.with("shown");
        let mut shown = state::get::<bool>(ui.ctx(), shown_id).unwrap_or(false);
        let mut right = inner.right();
        if self.trail.is_some() || self.reveal || self.unit.is_some() {
            let width_id = id.with("trail");
            let before = state::get::<f32>(ui.ctx(), width_id).unwrap_or(0.0);
            let at = egui::Rect::from_min_max(
                egui::pos2(inner.right() - before, inner.top()),
                egui::pos2(inner.right() - before + SLOT_ROOM, inner.bottom()),
            );
            let mut trail = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(row));
            trail.spacing_mut().item_spacing.x = TRAIL_GAP;
            if let Some(unit) = &self.unit {
                let font = tokens::regular(&trail, tokens::FS);
                trail.label(egui::RichText::new(unit).font(font).color(c.muted));
                trail.add_space(tokens::GAP_M - TRAIL_GAP);
            }
            if let Some(slot) = self.trail {
                slot(&mut trail);
            }
            if self.reveal {
                let eye = Button::new()
                    .kind(Kind::Ghost)
                    .sm(true)
                    .icon(IconName::Eye)
                    .title(REVEAL)
                    .pressed(shown);
                if eye.show(&mut trail).clicked() {
                    shown = !shown;
                    state::set(ui.ctx(), shown_id, shown);
                }
            }
            let now = trail.min_rect().width();
            if (now - before).abs() > 0.5 {
                state::set(ui.ctx(), width_id, now);
                ui.ctx()
                    .request_discard("the trail of a field found its width");
            }
            right = inner.right() - now - tokens::GAP_M;
        }

        // The body: the input, under its label unless the field is compact.
        let body = egui::Rect::from_min_max(
            egui::pos2(left, inner.top()),
            egui::pos2(right.max(left), inner.bottom()),
        );
        let still = tokens::motion(ui).spin_pulses;
        let face = if self.mono {
            tokens::mono(ui, tokens::rem(INPUT_REM.1))
        } else {
            tokens::regular(ui, tokens::rem(INPUT_REM.0))
        };
        let room = if compact {
            body
        } else {
            egui::Rect::from_min_max(
                egui::pos2(body.left(), body.top() + INPUT_PAD.0 - 1.0),
                egui::pos2(body.right(), body.bottom() - INPUT_PAD.1 + 1.0),
            )
        };
        let frozen = self.value.clone();
        let mut view = frozen.as_str();
        let mut edit = if self.ro {
            egui::TextEdit::singleline(&mut view)
        } else {
            egui::TextEdit::singleline(self.value)
        };
        edit = edit
            .id(id)
            .font(face)
            .text_color(c.text)
            .password(self.kind == Type::Password && !shown)
            .margin(egui::Margin::ZERO)
            .desired_width(room.width());
        if compact {
            edit = edit.hint_text(self.label.clone());
        }
        if let Some(max) = self.max {
            edit = edit.char_limit(max);
        }
        let mut input = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(row));
        input.visuals_mut().weak_text_color = Some(c.muted);
        let response = input.add(crate::widgets::centred_edit(edit, room.height()));
        if self.kind == Type::Number && !self.ro && response.changed() {
            self.value.retain(in_number);
        }
        let filled = !self.value.is_empty();
        let focused = response.has_focus();

        if !compact {
            let raised = if still {
                1.0
            } else {
                ui.ctx()
                    .animate_bool_with_time(id.with("label"), focused || filled, LABEL_TIME)
            };
            let colour = if self.error.is_some() {
                c.err
            } else if focused {
                c.accent
            } else {
                c.muted
            };
            let (_, rem) = label_at(body, raised, 0.0);
            let font = tokens::regular(ui, tokens::rem(rem));
            let galley = ui
                .painter()
                .layout_no_wrap(self.label.clone(), font, colour);
            let (top, _) = label_at(body, raised, galley.size().y);
            ui.painter()
                .with_clip_rect(body)
                .galley(egui::pos2(body.left(), top), galley, colour);
        }

        let (label, note) = (self.label, self.error.clone().or(self.hint));
        let (invalid, min, step) = (self.error.is_some(), self.min, self.step);
        ui.ctx().accesskit_node_builder(id, |node| {
            node.set_label(label);
            if let Some(note) = note {
                node.set_description(note);
            }
            if invalid {
                node.set_invalid(egui::accesskit::Invalid::True);
            }
            if let Some(min) = min {
                node.set_min_numeric_value(min);
            }
            if let Some(step) = step {
                node.set_numeric_value_step(step);
            }
        });
        // A click on the rim or the label goes to the input, as on the demo's label.
        let pressed = ui.input(|i| i.pointer.primary_clicked());
        if ui.is_enabled() && pressed && ui.rect_contains_pointer(body) && !response.hovered() {
            response.request_focus();
        }
        // egui reports a lost focus for two frames, `blur` is one event: the frame after the field last had it.
        let had_id = id.with("had-focus");
        let had = state::get::<bool>(ui.ctx(), had_id).unwrap_or(false);
        state::set(ui.ctx(), had_id, response.has_focus());
        let blur = had && response.lost_focus();
        let enter = blur && ui.input(|i| i.key_pressed(egui::Key::Enter));
        FieldOutput {
            response,
            enter,
            blur,
        }
    }
}

crate::texts!(DEMO {
    DEMO_NAME = "Profile name";
    DEMO_NAME_HINT = "Shown in the profile list";
    DEMO_FOLDER = "Game folder";
    DEMO_FOLDER_ERROR = "This folder does not exist";
    DEMO_KEY = "Access key";
    DEMO_LOCKED = "Locked";
    DEMO_READ_ONLY = "Read only";
    DEMO_COMPACT = "Filter by name";
    DEMO_LIMIT = "Limit";
    DEMO_UNIT = "GB";
    DEMO_CLEAR = "Clear";
    DEMO_NAME_VALUE = "Viva New Vegas";
    DEMO_FOLDER_VALUE = "D:/Games/Nowhere";
    DEMO_KEY_VALUE = "not a real key";
    DEMO_LOCKED_VALUE = "Set by the profile";
    DEMO_LIMIT_VALUE = "40";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("field-demo");
    let init = || {
        [
            DEMO_NAME_VALUE,
            DEMO_FOLDER_VALUE,
            DEMO_KEY_VALUE,
            DEMO_LOCKED_VALUE,
            "",
            DEMO_LIMIT_VALUE,
        ]
        .map(str::to_owned)
    };
    state::with(ui, id, init, |ui, values| {
        let [name, folder, key, locked, filter, limit] = values;
        ui.set_max_width(460.0);
        Field::new(id.with("name"), name, DEMO_NAME)
            .hint(DEMO_NAME_HINT)
            .max(40)
            .show(ui);
        let mut clear = false;
        Field::new(id.with("folder"), folder, DEMO_FOLDER)
            .icon(IconName::Folder)
            .mono(true)
            .error(DEMO_FOLDER_ERROR)
            .trail(|ui| {
                let button = Button::new().kind(Kind::Ghost).sm(true).icon(IconName::X);
                clear = button.title(DEMO_CLEAR).show(ui).clicked();
            })
            .show(ui);
        if clear {
            folder.clear();
        }
        Field::new(id.with("key"), key, DEMO_KEY)
            .kind(Type::Password)
            .reveal(true)
            .lead(|ui| {
                Icon::new(IconName::Key).show(ui);
            })
            .show(ui);
        Field::new(id.with("locked"), locked, DEMO_LOCKED)
            .dis(true)
            .show(ui);
        let mut fixed = DEMO_LOCKED_VALUE.to_owned();
        Field::new(id.with("ro"), &mut fixed, DEMO_READ_ONLY)
            .ro(true)
            .show(ui);
        ui.horizontal(|ui| {
            Field::new(id.with("filter"), filter, DEMO_COMPACT)
                .compact(true)
                .show(ui);
            Field::new(id.with("limit"), limit, DEMO_LIMIT)
                .kind(Type::Number)
                .narrow(true)
                .unit(DEMO_UNIT)
                .min(1.0)
                .step(1.0)
                .show(ui);
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    const TEXT: egui::Role = egui::Role::TextInput;

    fn id() -> egui::Id {
        egui::Id::unique("field")
    }

    fn dark() -> Colors {
        Colors::of(theme::Display::default())
    }

    /// The box of the field: the one rectangle with the field's fill.
    fn boxed<S>(h: &egui_kittest::Harness<'_, S>) -> egui::Rect {
        let fill = dark().raise2;
        testing::rects(h)
            .into_iter()
            .find(|r| r.fill == fill)
            .unwrap()
            .rect
    }

    #[test]
    fn the_width_follows_the_props_and_the_place() {
        let (mut v, mut v2, mut v3) = (String::new(), String::new(), String::new());
        let plain = Field::new(id(), &mut v, "x");
        assert_eq!(plain.width(None, 500.0), 500.0);
        assert!(!plain.is_compact());
        let compact = Field::new(id(), &mut v2, "x").compact(true);
        assert_eq!(compact.width(None, 500.0), WIDTH_COMPACT);
        assert_eq!(compact.width(Some(Place::Row), 500.0), 500.0);
        assert_eq!(compact.width(Some(Place::RowOpen), 90.0), 90.0);
        let narrow = Field::new(id(), &mut v3, "x").narrow(true);
        assert_eq!(narrow.width(Some(Place::Row), 500.0), WIDTH_NARROW);
        assert!(narrow.is_compact());
    }

    #[test]
    fn the_border_shows_the_focus_and_an_error_wins() {
        let c = dark();
        let (mut v, mut v2, mut v3) = (String::new(), String::new(), String::new());
        let plain = Field::new(id(), &mut v, "x");
        assert_eq!(plain.edge(&c, false), c.line);
        assert_eq!(plain.edge(&c, true), c.accent);
        let bad = Field::new(id(), &mut v2, "x").error("Wrong");
        assert_eq!(bad.edge(&c, true), c.err);
        let fine = Field::new(id(), &mut v3, "x").error("");
        assert_eq!(fine.edge(&c, false), c.line, "an empty error is none");
    }

    #[test]
    fn the_label_rests_in_the_middle_and_rises_small_to_the_top() {
        let body = egui::Rect::from_min_max(egui::pos2(0.0, 10.0), egui::pos2(100.0, 60.0));
        assert_eq!(label_at(body, 0.0, 16.0), (27.0, LABEL_REM.0));
        assert_eq!(label_at(body, 1.0, 16.0), (10.0 + LABEL_TOP, LABEL_REM.1));
        let (top, rem) = label_at(body, 0.5, 16.0);
        assert!(top > 19.0 && top < 27.0 && rem > LABEL_REM.1 && rem < LABEL_REM.0);
        assert!("-12.5e3,+".chars().all(in_number));
        assert!(!"a x%".chars().any(in_number));
    }

    #[test]
    fn the_input_sits_in_the_box_as_in_the_demo() {
        // `UiField.vue`: the box is 52 high with 14 (`--ui-pad-card`) of padding at the left, and its input has
        // 20 above and 4 below, so the text is centred in what is left under the label. The demo's left padding is
        // 14, not 8: the demo value is used.
        let mut h = testing::harness_state("Name".to_owned(), |ui, value| {
            ui.set_max_width(400.0);
            Field::new(id(), value, "Profile name").show(ui);
        });
        h.run_steps(3);
        let boxed = boxed(&h);
        let input = h.get_by_role_and_label(TEXT, "Profile name").rect();
        let text = testing::text_rect(&h, "Name").expect("the value is painted");
        testing::assert_close(text.left() - boxed.left(), 1.0 + tokens::PAD_CARD);
        testing::assert_close(input.left() - boxed.left(), 1.0 + tokens::PAD_CARD);
        let room_mid = f32::midpoint(boxed.top() + INPUT_PAD.0, boxed.bottom() - INPUT_PAD.1);
        testing::assert_close(text.center().y, room_mid);
    }

    #[test]
    fn the_field_is_a_text_input_named_by_its_label_that_takes_text() {
        let mut h = testing::harness_state((String::new(), 0_u32), |ui, (value, changes)| {
            ui.set_max_width(400.0);
            let out = Field::new(id(), value, "Profile name")
                .hint("Shown in the list")
                .show(ui);
            if out.response.changed() {
                *changes += 1;
            }
        });
        testing::assert_close(boxed(&h).height(), HEIGHT);
        testing::assert_close(boxed(&h).width(), 400.0);
        let node = h.get_by_role_and_label(TEXT, "Profile name");
        let described = node
            .accesskit_node()
            .data()
            .description()
            .map(str::to_owned);
        assert_eq!(described.as_deref(), Some("Shown in the list"));
        assert!(h.query_by_label("Shown in the list").is_some());
        assert_eq!(h.query_all_by_role(egui::Role::Alert).count(), 0);
        node.focus();
        h.run_steps(2);
        h.get_by_role_and_label(TEXT, "Profile name")
            .type_text("Viva");
        h.run_steps(2);
        assert_eq!(*h.state(), ("Viva".to_owned(), 1));
        assert_eq!(
            testing::text_colour(&h, "Profile name"),
            Some(dark().accent)
        );
    }

    #[test]
    fn enter_and_blur_are_reported() {
        let mut h = testing::harness_state((String::new(), 0_u32, 0_u32), |ui, state| {
            let out = Field::new(id(), &mut state.0, "Name").show(ui);
            state.1 += u32::from(out.enter);
            state.2 += u32::from(out.blur);
        });
        h.get_by_role_and_label(TEXT, "Name").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!((h.state().1, h.state().2), (1, 1));
    }

    #[test]
    fn an_error_is_an_alert_marks_the_input_and_colours_the_border_and_the_label() {
        let c = dark();
        let h = testing::harness_state("x".to_owned(), |ui, value| {
            Field::new(id(), value, "Folder")
                .hint("Where the game is")
                .error("This folder does not exist")
                .show(ui);
        });
        let alert = h.get_by_role(egui::Role::Alert);
        let said = alert
            .accesskit_node()
            .value()
            .or(alert.accesskit_node().label());
        assert_eq!(said.as_deref(), Some("This folder does not exist"));
        assert!(h.query_by_label("Where the game is").is_none());
        let input = h.get_by_role_and_label(TEXT, "Folder");
        assert!(input.accesskit_node().data().invalid().is_some());
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.err));
        assert_eq!(testing::text_colour(&h, "Folder"), Some(c.err));
        assert_eq!(
            testing::text_colour(&h, "This folder does not exist"),
            Some(c.err)
        );
    }

    #[test]
    fn a_password_is_hidden_until_the_eye_shows_it() {
        let mut h = testing::harness_state("secret".to_owned(), |ui, value| {
            Field::new(id(), value, "Access key")
                .kind(Type::Password)
                .reveal(true)
                .show(ui);
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::PasswordInput, "Access key")
                .is_some()
        );
        h.get_by_role_and_label(egui::Role::Button, REVEAL).click();
        h.run_steps(3);
        let shown = h.get_by_role_and_label(TEXT, "Access key");
        assert_eq!(shown.value().as_deref(), Some("secret"));
        h.get_by_role_and_label(egui::Role::Button, REVEAL).click();
        h.run_steps(3);
        assert!(h.query_by_role_and_label(TEXT, "Access key").is_none());
    }

    #[test]
    fn a_disabled_and_a_read_only_field_do_not_take_text() {
        let mut h = testing::harness_state("kept".to_owned(), |ui, value| {
            Field::new(id(), value, "Locked").dis(true).show(ui);
        });
        let node = h.get_by_role_and_label(TEXT, "Locked");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(2);
        h.get_by_role_and_label(TEXT, "Locked").type_text("more");
        h.run_steps(2);
        assert_eq!(h.state(), "kept");

        let mut h = testing::harness_state("kept".to_owned(), |ui, value| {
            Field::new(id(), value, "Fixed").ro(true).show(ui);
        });
        let node = h.get_by_role_and_label(TEXT, "Fixed");
        assert!(node.accesskit_node().data().is_read_only());
        node.focus();
        h.run_steps(2);
        h.get_by_role_and_label(TEXT, "Fixed").type_text("more");
        h.run_steps(2);
        assert_eq!(h.state(), "kept");
    }

    #[test]
    fn a_number_field_keeps_digits_and_max_limits_the_characters() {
        let mut h = testing::harness_state(String::new(), |ui, value| {
            Field::new(id(), value, "Limit")
                .kind(Type::Number)
                .narrow(true)
                .unit("GB")
                .min(1.0)
                .step(0.5)
                .max(4)
                .show(ui);
        });
        h.run_steps(2);
        testing::assert_close(boxed(&h).width(), WIDTH_NARROW);
        testing::assert_close(boxed(&h).height(), HEIGHT_COMPACT);
        assert_eq!(testing::text_colour(&h, "GB"), Some(dark().muted));
        let node = h.get_by_role_and_label(TEXT, "Limit");
        let data = node.accesskit_node();
        assert_eq!(data.min_numeric_value(), Some(1.0));
        assert_eq!(data.numeric_value_step(), Some(0.5));
        let placeholder = data.data().placeholder().map(str::to_owned);
        assert_eq!(placeholder.as_deref(), Some("Limit"));
        node.focus();
        h.run_steps(2);
        h.get_by_role_and_label(TEXT, "Limit").type_text("4a0");
        h.run_steps(2);
        assert_eq!(h.state(), "40");
        h.get_by_role_and_label(TEXT, "Limit").type_text("12345");
        h.run_steps(2);
        assert_eq!(h.state(), "4012");
    }

    #[test]
    fn the_slots_and_the_icon_stand_at_the_two_ends() {
        let mut h = testing::harness_state((String::new(), 0_u32), |ui, (value, clicks)| {
            ui.set_max_width(400.0);
            let mut clicked = false;
            Field::new(id(), value, "Folder")
                .icon(IconName::Folder)
                .compact(true)
                .trail(|ui| {
                    let clear = Button::new().kind(Kind::Ghost).sm(true).icon(IconName::X);
                    clicked = clear.title("Clear").show(ui).clicked();
                })
                .show(ui);
            *clicks += u32::from(clicked);
            let mut other = String::new();
            Field::new(id().with(2), &mut other, "Key")
                .lead(|ui| {
                    ui.label("Lead");
                })
                .show(ui);
        });
        h.run_steps(3);
        let field = boxed(&h);
        testing::assert_close(field.width(), WIDTH_COMPACT);
        let clear = h.get_by_role_and_label(egui::Role::Button, "Clear");
        let input = h.get_by_role_and_label(TEXT, "Folder").rect();
        assert!(clear.rect().right() <= field.right() - tokens::GAP_M + 0.5);
        assert!(clear.rect().left() >= input.right());
        assert!(input.left() > field.left() + tokens::PAD_CARD + 18.0);
        clear.click();
        h.run_steps(3);
        assert_eq!(h.state().1, 1);
        let lead = h.get_by_label("Lead").rect();
        let key = h.get_by_role_and_label(TEXT, "Key").rect();
        assert!(lead.right() < key.left());
    }

    #[test]
    fn the_label_stays_up_without_motion_and_a_row_takes_the_room_without_a_margin() {
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut h = testing::harness_in(reduced, |ui| {
            let mut value = String::new();
            context::in_place(ui, Place::Row, |ui| {
                ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                Field::new(id(), &mut value, "Name").compact(true).show(ui);
                ui.label("Next");
            });
        });
        h.run_steps(3);
        let field = boxed(&h);
        assert!(
            field.width() > WIDTH_COMPACT,
            "it takes the room that is left"
        );
        let next = h.get_by_label("Next").rect();
        testing::assert_close(next.top(), field.bottom());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
