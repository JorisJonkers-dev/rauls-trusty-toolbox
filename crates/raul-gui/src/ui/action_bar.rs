// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiActionBar.vue`: the floating action bar. One component for every bar along the bottom: a page's
//! actions and the unsaved-changes bar (`note`). `lead` sits on the left (Back), the default slot on the right; a
//! note sits on the left with its icon. It is the `bar` place.
//!
//! The bar floats at the bottom right of the `Ui` it is shown in and takes no room there: show it last, in the
//! `Ui` of the page, so it lies over the page. It is as wide as its content; the demo's limit of the page's
//! width less 40 px, with a note that is cut short, is not ported.
//!
//! Not ported: `version` (it only adds the class the demo's legacy script finds the changes bar by).

use super::context::{self, Place};
use super::icon::Icon;
use super::tokens;
use super::toolbar::{self, Slot};
use super::types::IconName;
use eframe::egui::{self, Stroke};

/// How far the bar stands off the right edge of the page.
pub const RIGHT: f32 = 20.0;
/// How far the bar stands off the bottom of the page.
pub const BOTTOM: f32 = 2.0;
/// How far the bar stands off the bottom when another bar sits there (`above`).
pub const ABOVE: f32 = 56.0;
/// The least height of the bar.
pub const MIN_H: f32 = 48.0;
/// The text size of the note.
pub const NOTE_FONT: f32 = tokens::rem(0.9);
/// The side of the note's icon.
pub const NOTE_ICON: f32 = 16.0;

/// The floating action bar (`UiActionBar`).
#[must_use]
pub struct ActionBar<'a> {
    label: String,
    note: Option<String>,
    note_icon: Option<IconName>,
    above: Option<bool>,
    lead: Option<Slot<'a>>,
}

impl<'a> ActionBar<'a> {
    /// A bar that assistive technology calls `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            note: None,
            note_icon: None,
            above: None,
            lead: None,
        }
    }

    /// `note`: a quiet line at the left of the bar (unsaved changes).
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// `noteIcon`: the icon before the note; the pencil when none is given.
    pub fn note_icon(mut self, note_icon: IconName) -> Self {
        self.note_icon = Some(note_icon);
        self
    }

    /// `above`: another bar sits at the bottom, so this one rides above it; `false` puts it at the edge.
    pub fn above(mut self, above: bool) -> Self {
        self.above = Some(above);
        self
    }

    /// `#lead`: what sits at the left of the bar (Back).
    pub fn lead(mut self, lead: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.lead = Some(Box::new(lead));
        self
    }

    /// How far the bar stands off the bottom of the page.
    fn bottom(&self) -> f32 {
        if self.above == Some(true) {
            ABOVE
        } else {
            BOTTOM
        }
    }

    /// Draws the bar with the default slot (the actions) at its right and returns the response of the bar.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let page = ui.max_rect();
        let bottom = page.bottom() - self.bottom() - tokens::GAP_M;
        let line = egui::Rect::from_min_max(
            egui::pos2(page.left(), bottom - (MIN_H - 2.0 * tokens::GAP_M)),
            egui::pos2(page.right() - RIGHT - tokens::GAP_L, bottom),
        );
        let note = self.note.filter(|note| !note.is_empty());
        let note_icon = self.note_icon.unwrap_or(IconName::Edit);
        let lead = self.lead;
        let label = self.label;
        context::in_place(ui, Place::Bar, |ui| {
            let id = ui.unique_id().with("abar");
            let known = toolbar::end_size(ui.ctx(), id).is_some();
            let shadow = ui.painter().add(egui::Shape::Noop);
            let fill = ui.painter().add(egui::Shape::Noop);
            let builder = egui::UiBuilder::new()
                .id_salt("abar")
                .sense(egui::Sense::click())
                .accessibility_role(egui::Role::Toolbar)
                .accessibility_label(label.clone());
            let name = label;
            let (response, ()) = toolbar::end_aligned(ui, id, line, builder, |ui| {
                ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                if let Some(note) = note {
                    Icon::new(note_icon).size(NOTE_ICON).color(c.muted).show(ui);
                    let galley = ui.painter().layout_no_wrap(
                        note.clone(),
                        tokens::regular(ui, NOTE_FONT),
                        c.muted,
                    );
                    let (rect, text) = ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                    text.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &note));
                    ui.painter().galley(rect.min, galley, c.muted);
                    ui.add_space(tokens::GAP_S);
                }
                if let Some(lead) = lead {
                    lead(ui);
                    // The demo's spacer between the lead and the actions: an empty part with a gap on each side.
                    ui.add_space(tokens::GAP_M);
                }
                slot(ui);
            });
            // A `Ui` has no bounds in the accessibility tree until its response reports them.
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Toolbar, true, &name));
            if known {
                let frame = egui::Rect::from_x_y_ranges(response.rect.x_range(), line.y_range())
                    .expand2(egui::vec2(tokens::GAP_L, tokens::GAP_M));
                ui.painter()
                    .set(shadow, tokens::shadow_bar().as_shape(frame, tokens::R_TILE));
                let border = if c.high_contrast {
                    Stroke::new(1.0, c.line)
                } else {
                    Stroke::NONE
                };
                ui.painter().set(
                    fill,
                    egui::epaint::RectShape::new(
                        frame,
                        tokens::R_TILE,
                        c.raise2,
                        border,
                        egui::StrokeKind::Inside,
                    ),
                );
            }
            response
        })
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Page actions";
    DEMO_CHANGES = "Unsaved changes";
    DEMO_NOTE = "3 changes not saved yet";
    DEMO_SAVE = "Save";
    DEMO_BACK = "Back";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    // The bar floats at the bottom right of its page: each one gets a page of its own here.
    let stage = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), MIN_H + tokens::PAD),
            egui::Sense::hover(),
        );
        let mut page = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        add(&mut page);
    };
    stage(ui, &mut |ui| {
        ActionBar::new(DEMO_LABEL).show(ui, |ui| {
            Button::new().verb(Verb::Cancel).kind(Kind::Ghost).show(ui);
            Button::new()
                .verb(Verb::Install)
                .kind(Kind::Primary)
                .show(ui);
        });
    });
    stage(ui, &mut |ui| {
        ActionBar::new(DEMO_CHANGES).note(DEMO_NOTE).show(ui, |ui| {
            Button::new().verb(Verb::Undo).show(ui);
            Button::new().label(DEMO_SAVE).kind(Kind::Primary).show(ui);
        });
    });
    stage(ui, &mut |ui| {
        ActionBar::new(DEMO_BACK)
            .note_icon(IconName::Info)
            .lead(|ui| {
                Button::new().label(DEMO_BACK).kind(Kind::Ghost).show(ui);
            })
            .show(ui, |ui| {
                Button::new().verb(Verb::Run).kind(Kind::Primary).show(ui);
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[derive(Default)]
    struct Seen {
        page: Option<egui::Rect>,
        place: Option<Place>,
        clicks: u32,
        above: Option<bool>,
        note: bool,
        lead: bool,
    }

    fn harness<'a>(seen: Seen, display: Option<theme::Display>) -> egui_kittest::Harness<'a, Seen> {
        let draw = |ui: &mut egui::Ui, seen: &mut Seen| {
            seen.page = Some(ui.max_rect());
            let (place, clicks) = (&mut seen.place, &mut seen.clicks);
            let mut bar = ActionBar::new("Page actions");
            if let Some(above) = seen.above {
                bar = bar.above(above);
            }
            if seen.note {
                bar = bar.note("2 changes");
            }
            if seen.lead {
                bar = bar.lead(|ui| {
                    Button::new().label("Back").show(ui);
                });
            }
            bar.show(ui, |ui| {
                *place = context::place(ui);
                if Button::new().label("Save").show(ui).clicked() {
                    *clicks += 1;
                }
            });
        };
        let mut h = match display {
            Some(display) => egui_kittest::HarnessBuilder::<Seen>::default()
                .with_size(testing::SIZE)
                .with_context_setup(move |ctx| crate::set_up_with(ctx, display))
                .build_ui_state(draw, seen),
            None => testing::harness_state(seen, draw),
        };
        h.run_steps(3);
        h
    }

    /// The painted body of the bar: the rounded rectangle in the bar's fill.
    fn body(h: &egui_kittest::Harness<'_, Seen>, c: &tokens::Colors) -> egui::epaint::RectShape {
        testing::rects(h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise2 && r.corner_radius == egui::CornerRadius::from(tokens::R_TILE)
            })
            .expect("the bar is painted")
    }

    #[test]
    fn the_bar_floats_at_the_bottom_right_of_the_page_as_wide_as_its_content() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = harness(Seen::default(), None);
        let page = h.state().page.expect("drawn");
        let bar = body(&h, &c);
        testing::assert_close(page.right() - bar.rect.right(), RIGHT);
        testing::assert_close(page.bottom() - bar.rect.bottom(), BOTTOM);
        testing::assert_close(bar.rect.height(), MIN_H);
        assert_eq!(bar.stroke, Stroke::NONE);
        let save = testing::node(&h, egui::Role::Button, "Save").rect();
        assert!((bar.rect.width() - (save.width() + 2.0 * tokens::GAP_L)).abs() <= 1.0);
        assert!((save.center().y - bar.rect.center().y).abs() <= 1.0);
        assert_eq!(h.state().place, Some(Place::Bar));
    }

    #[test]
    fn above_lifts_the_bar_over_another_one_and_false_keeps_it_at_the_edge() {
        let c = tokens::Colors::of(theme::Display::default());
        for (above, off) in [(Some(true), ABOVE), (Some(false), BOTTOM), (None, BOTTOM)] {
            let seen = Seen {
                above,
                ..Seen::default()
            };
            let h = harness(seen, None);
            let page = h.state().page.expect("drawn");
            testing::assert_close(page.bottom() - body(&h, &c).rect.bottom(), off);
        }
    }

    #[test]
    fn the_bar_is_a_named_toolbar_and_a_click_in_it_reaches_the_page() {
        let mut h = harness(Seen::default(), None);
        testing::node(&h, egui::Role::Toolbar, "Page actions");
        testing::node(&h, egui::Role::Button, "Save").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn the_note_and_the_lead_sit_left_of_the_actions() {
        let c = tokens::Colors::of(theme::Display::default());
        let seen = Seen {
            note: true,
            lead: true,
            ..Seen::default()
        };
        let h = harness(seen, None);
        let note = testing::node(&h, egui::Role::Label, "2 changes").rect();
        let back = testing::node(&h, egui::Role::Button, "Back").rect();
        let save = testing::node(&h, egui::Role::Button, "Save").rect();
        let bar = body(&h, &c).rect;
        assert_eq!(testing::text_colour(&h, "2 changes"), Some(c.muted));
        testing::assert_close(
            note.left() - bar.left(),
            tokens::GAP_L + NOTE_ICON + tokens::GAP_M,
        );
        testing::assert_close(back.left() - note.right(), tokens::GAP_S + tokens::GAP_M);
        testing::assert_close(save.left() - back.right(), 2.0 * tokens::GAP_M);
        testing::assert_close(bar.right() - save.right(), tokens::GAP_L);
        let plain = harness(Seen::default(), None);
        assert!(plain.query_by_label("2 changes").is_none());
    }

    #[test]
    fn high_contrast_adds_a_border() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let c = tokens::Colors::of(hc);
        let h = harness(Seen::default(), Some(hc));
        let bar = body(&h, &c);
        assert_eq!(bar.stroke, Stroke::new(1.0, c.line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
