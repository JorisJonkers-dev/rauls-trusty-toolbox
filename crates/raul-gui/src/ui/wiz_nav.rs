// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiWizNav.vue`: the Setup wizard's Back and Next: right under the step, at the step's width, not in a
//! bar at the bottom of the window. `back` sits on the left, the default slot (Next, its main button 42 px tall) on
//! the right, with `extra` before it. Without `back` everything starts at the left.
//!
//! The three slots are centred on one line. egui lays a row out once, so the size of each slot is remembered from
//! the frame before: the first frame of a nav is not shown, and the buttons inside one slot are aligned at their
//! tops (put buttons of different heights in different slots).

use super::context::{self, Place};
use super::state;
use super::tokens;
use eframe::egui;

crate::texts!(TEXTS {
    LABEL = "Setup actions";
});

/// The gap between the buttons.
pub const GAP: f32 = 10.0;
/// The space over the nav under a Setup step.
pub const SETUP_TOP: f32 = 28.0;

/// A slot of the nav.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The sizes of the three slots when they were last drawn.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Sizes {
    back: egui::Vec2,
    extra: egui::Vec2,
    rest: egui::Vec2,
}

impl Sizes {
    fn height(self) -> f32 {
        self.back.y.max(self.extra.y).max(self.rest.y)
    }
}

/// Setup's Back and Next (`UiWizNav`).
#[derive(Default)]
#[must_use]
pub struct WizNav<'a> {
    back: Option<Slot<'a>>,
    extra: Option<Slot<'a>>,
}

impl<'a> WizNav<'a> {
    /// A nav with only its default slot.
    pub fn new() -> Self {
        Self::default()
    }

    /// `#back`: what sits at the left; the rest moves to the right edge.
    pub fn back(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.back = Some(Box::new(slot));
        self
    }

    /// `#extra`: what sits before the default slot.
    pub fn extra(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.extra = Some(Box::new(slot));
        self
    }

    /// The space over the nav where it sits.
    fn top(place: Option<Place>) -> f32 {
        match place {
            Some(Place::Setup) => SETUP_TOP,
            Some(Place::Dialog) => 0.0,
            _ => tokens::PAD,
        }
    }

    /// Draws the nav with its default slot (Next) and returns the response of the row.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let top = Self::top(context::place(ui));
        if top > 0.0 {
            ui.add_space(top);
        }
        let key = ui.next_auto_id().with("ui-wiz-nav");
        let known = state::get::<Sizes>(ui.ctx(), key);
        let scope = ui.scope(|ui| {
            if known.is_none() {
                // Nothing is known of the slots yet: this frame only measures them.
                ui.set_invisible();
            }
            context::in_place(ui, Place::Wiznav, |ui| self.draw(ui, known, Box::new(slot)))
        });
        if known != Some(scope.inner) {
            state::set(ui.ctx(), key, scope.inner);
            ui.ctx().request_repaint();
        }
        let enabled = ui.is_enabled();
        scope
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Navigation, enabled, LABEL));
        scope.response
    }

    /// Draws the row and returns the sizes of its slots.
    fn draw(self, ui: &mut egui::Ui, known: Option<Sizes>, rest: Slot<'_>) -> Sizes {
        let sizes = known.unwrap_or_default();
        let height = known.map_or(tokens::BTN_H, Sizes::height);
        let (_, row) = ui.allocate_space(egui::vec2(ui.available_width(), height));
        let mut drawn = Sizes::default();
        let mut left = row.left();
        if let Some(back) = self.back {
            drawn.back = group(ui, row, left, sizes.back, back);
            // The spacer after Back takes the room that is left: the rest ends at the right edge.
            let between = if sizes.extra.x > 0.0 && sizes.rest.x > 0.0 {
                GAP
            } else {
                0.0
            };
            let rest_width = sizes.extra.x + between + sizes.rest.x;
            left = (row.right() - rest_width).max(left + sizes.back.x + 2.0 * GAP);
        }
        if let Some(extra) = self.extra {
            drawn.extra = group(ui, row, left, sizes.extra, extra);
            if sizes.extra.x > 0.0 {
                left += sizes.extra.x + GAP;
            }
        }
        drawn.rest = group(ui, row, left, sizes.rest, rest);
        drawn
    }
}

/// Draws one slot from `left` on, centred on the line of `row` by the height it had (`size`), and returns the size
/// it has now.
fn group(
    ui: &mut egui::Ui,
    row: egui::Rect,
    left: f32,
    size: egui::Vec2,
    add: Slot<'_>,
) -> egui::Vec2 {
    let at = egui::pos2(left, row.top() + ((row.height() - size.y) / 2.0).max(0.0));
    let room = egui::Rect::from_min_max(at, egui::pos2(row.right().max(left), at.y + size.y));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::left_to_right(egui::Align::Min)),
    );
    child.spacing_mut().item_spacing.x = GAP;
    add(&mut child);
    child.min_rect().size()
}

crate::texts!(DEMO {
    DEMO_BACK = "Back";
    DEMO_SKIP = "Skip";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    use super::next_button::NextButton;
    use super::types::IconName;
    WizNav::new()
        .back(|ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Back)
                .label(DEMO_BACK)
                .show(ui);
        })
        .show(ui, |ui| {
            NextButton::new(true).show(ui);
        });
    WizNav::new()
        .back(|ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Back)
                .label(DEMO_BACK)
                .show(ui);
        })
        .extra(|ui| {
            Button::new().kind(Kind::Ghost).label(DEMO_SKIP).show(ui);
        })
        .show(ui, |ui| {
            NextButton::new(false).show(ui);
        });
    WizNav::new().show(ui, |ui| {
        NextButton::new(true).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::button::{self, Button, Kind};
    use crate::ui::next_button::NextButton;
    use crate::ui::testing;
    use crate::ui::types::IconName;
    use egui_kittest::kittest::Queryable;

    fn back(ui: &mut egui::Ui) -> egui::Response {
        Button::new()
            .kind(Kind::Ghost)
            .icon(IconName::Back)
            .label("Back")
            .show(ui)
    }

    fn skip(ui: &mut egui::Ui) -> egui::Response {
        Button::new().kind(Kind::Ghost).label("Skip").show(ui)
    }

    #[test]
    fn the_space_over_it_follows_the_place() {
        assert_eq!(WizNav::top(None), tokens::PAD);
        assert_eq!(WizNav::top(Some(Place::Panel)), tokens::PAD);
        assert_eq!(WizNav::top(Some(Place::Setup)), SETUP_TOP);
        assert_eq!(WizNav::top(Some(Place::Dialog)), 0.0);
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            ui.label("Over");
            context::in_place(ui, Place::Setup, |ui| {
                WizNav::new().show(ui, |ui| {
                    NextButton::new(true).show(ui);
                });
            });
        });
        h.run_steps(2);
        let over = h.get_by_label("Over").rect();
        let nav = testing::node(&h, egui::Role::Navigation, "Setup actions").rect();
        testing::assert_close(nav.top() - over.bottom(), SETUP_TOP);
    }

    #[test]
    fn back_sits_at_the_left_and_the_rest_at_the_right_on_one_line() {
        let mut h = testing::harness(|ui| {
            WizNav::new()
                .back(|ui| {
                    back(ui);
                })
                .extra(|ui| {
                    skip(ui);
                })
                .show(ui, |ui| {
                    NextButton::new(true).show(ui);
                });
        });
        h.run_steps(3);
        let nav = testing::node(&h, egui::Role::Navigation, "Setup actions").rect();
        let back = testing::node(&h, egui::Role::Button, "Back").rect();
        let skip = testing::node(&h, egui::Role::Button, "Skip").rect();
        let next = testing::node(&h, egui::Role::Button, "Next").rect();
        testing::assert_close(nav.height(), button::NEXT_H);
        testing::assert_close(next.height(), button::NEXT_H);
        testing::assert_close(back.height(), tokens::BTN_H);
        testing::assert_close(back.left(), nav.left());
        testing::assert_close(next.right(), nav.right());
        testing::assert_close(next.left() - skip.right(), GAP);
        testing::assert_close(back.center().y, nav.center().y);
        testing::assert_close(skip.center().y, next.center().y);
        assert!(
            skip.left() - back.right() > 100.0,
            "the room is between them"
        );
    }

    #[test]
    fn without_back_everything_starts_at_the_left() {
        let mut h = testing::harness(|ui| {
            WizNav::new()
                .extra(|ui| {
                    skip(ui);
                })
                .show(ui, |ui| {
                    NextButton::new(true).show(ui);
                });
        });
        h.run_steps(3);
        let nav = testing::node(&h, egui::Role::Navigation, "Setup actions").rect();
        let skip = testing::node(&h, egui::Role::Button, "Skip").rect();
        let next = testing::node(&h, egui::Role::Button, "Next").rect();
        testing::assert_close(skip.left(), nav.left());
        testing::assert_close(next.left() - skip.right(), GAP);
    }

    #[test]
    fn a_press_in_a_slot_reaches_the_page() {
        let mut h = testing::harness_state((0_u32, 0_u32), |ui, (went_back, went_on)| {
            WizNav::new()
                .back(|ui| {
                    if back(ui).clicked() {
                        *went_back += 1;
                    }
                })
                .show(ui, |ui| {
                    if NextButton::new(true).show(ui).next {
                        *went_on += 1;
                    }
                });
        });
        h.run_steps(2);
        testing::node(&h, egui::Role::Button, "Next").click();
        h.run_steps(2);
        assert_eq!(*h.state(), (0, 1));
        testing::node(&h, egui::Role::Button, "Back").click();
        h.run_steps(2);
        assert_eq!(*h.state(), (1, 1));
    }

    #[test]
    fn the_row_follows_what_is_in_it() {
        let mut h = testing::harness_state(true, |ui, large| {
            WizNav::new().show(ui, |ui| {
                if *large {
                    NextButton::new(true).show(ui);
                } else {
                    Button::new().label("Import").show(ui);
                }
            });
        });
        h.run_steps(2);
        let nav = testing::node(&h, egui::Role::Navigation, "Setup actions").rect();
        testing::assert_close(nav.height(), button::NEXT_H);
        *h.state_mut() = false;
        h.run_steps(3);
        let nav = testing::node(&h, egui::Role::Navigation, "Setup actions").rect();
        testing::assert_close(nav.height(), tokens::BTN_H);
        assert!(h.query_by_label("Next").is_none());
    }

    #[test]
    fn the_buttons_of_the_nav_sit_in_its_place_and_the_demo_draws() {
        let seen = testing::probe(|ui| {
            let mut seen = None;
            WizNav::new().show(ui, |ui| seen = context::place(ui));
            seen
        });
        assert_eq!(seen, Some(Place::Wiznav));
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert_eq!(
            h.query_all_by_role(egui::Role::Navigation).count(),
            3,
            "three navs"
        );
    }
}
