// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSetupLayout.vue`: the layout of a Setup screen: the stepper (`stepper`) under the top bar, then the
//! step (default slot) and its Back and Next (`nav`, for a step whose own buttons are not part of its body) right
//! under the stepper. The welcome screen has no stepper and starts at the same line. Everything in it sits in the
//! Setup place ([`Place::Setup`]): rows apart by space, not lines, and Back and Next a little lower.
//!
//! The screen scrolls only when the step is taller than the window: no room is kept for a bottom bar, and Back and
//! Next follow the step. A new `page_key` starts the screen at its top and fades the step in.
//!
//! The parts of the layout follow each other without egui's item spacing; inside each slot the spacing of the
//! caller is back in force.

use super::context::{self, Place};
use super::state;
use super::tokens;
use eframe::egui;

/// The padding over the screen.
pub const PAD_TOP: f32 = 22.0;
/// The padding left and right of the screen.
pub const PAD_X: f32 = 32.0;
/// The widest the screen gets; it is centred in a wider window.
pub const MAX_WIDTH: f32 = 720.0;
/// The space between the stepper and the step.
pub const CARD_TOP: f32 = 8.0;
/// How far under its place the step starts to fade in.
pub const ENTER_BY: f32 = 6.0;

/// A slot of the layout.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// What the layout remembers between frames: the page it shows and when that page came.
#[derive(Debug, Clone, PartialEq)]
struct Memory {
    page: Option<String>,
    since: f64,
}

/// The layout of a Setup screen (`UiSetupLayout`).
#[derive(Default)]
#[must_use]
pub struct SetupLayout<'a> {
    welcome: bool,
    page_key: Option<String>,
    stepper: Option<Slot<'a>>,
    nav: Option<Slot<'a>>,
}

impl<'a> SetupLayout<'a> {
    /// The layout of a step.
    pub fn new() -> Self {
        Self::default()
    }

    /// `welcome`: the welcome screen: the step starts where the stepper of the other steps is.
    pub fn welcome(mut self, welcome: bool) -> Self {
        self.welcome = welcome;
        self
    }

    /// `pageKey`: names the step; a new key starts the screen at its top.
    pub fn page_key(mut self, page_key: impl Into<String>) -> Self {
        self.page_key = Some(page_key.into());
        self
    }

    /// `#stepper`: the stepper over the step.
    pub fn stepper(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.stepper = Some(Box::new(slot));
        self
    }

    /// `#nav`: Back and Next under the step, for a step whose own buttons are not part of its body.
    pub fn nav(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.nav = Some(Box::new(slot));
        self
    }

    /// Draws the screen with the step in its default slot and returns the response of the whole screen.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let key = ui.scope_id().with("ui-setup-layout");
        let now = ui.input(|i| i.time);
        let known = state::get::<Memory>(ui.ctx(), key);
        let turned = known.as_ref().is_none_or(|m| m.page != self.page_key);
        let since = match known {
            Some(memory) if !turned => memory.since,
            _ => {
                let memory = Memory {
                    page: self.page_key.clone(),
                    since: now,
                };
                state::set(ui.ctx(), key, memory);
                now
            }
        };
        let enter = entering(now - since, tokens::motion(ui).page_in);
        if enter.0 < 1.0 {
            ui.ctx().request_repaint();
        }
        // Inside a scrolling parent there is no height to fill: the screen is as tall as the step then.
        let fills = !ui.stack().contained_in(egui::UiKind::ScrollArea);
        let mut area = egui::ScrollArea::vertical()
            .id_salt("ui-setup-layout")
            .auto_shrink([false, !fills]);
        if turned {
            area = area.vertical_scroll_offset(0.0);
        }
        ui.scope(|ui| {
            area.show(ui, |ui| self.screen(ui, enter, Box::new(slot)));
        })
        .response
    }

    /// The padded, centred column with the stepper, the step and its nav.
    fn screen(self, ui: &mut egui::Ui, enter: (f32, f32), step: Slot<'_>) {
        let spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        ui.add_space(PAD_TOP);
        let room = ui.available_rect_before_wrap();
        let width = (room.width() - 2.0 * PAD_X).clamp(0.0, MAX_WIDTH);
        let left = room.left() + (room.width() - width) / 2.0;
        let column = egui::Rect::from_min_max(
            egui::pos2(left, room.top()),
            egui::pos2(left + width, room.bottom()),
        );
        let builder = egui::UiBuilder::new()
            .max_rect(column)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let welcome = self.welcome;
        let (stepper, nav) = (self.stepper, self.nav);
        ui.scope_builder(builder, |ui| {
            context::in_place(ui, Place::Setup, |ui| {
                ui.set_min_width(width);
                if let Some(stepper) = stepper {
                    part(ui, spacing, stepper);
                }
                if !welcome {
                    ui.add_space(CARD_TOP);
                }
                // The step fades in from a little lower; only what is painted moves.
                let (opacity, lower) = enter;
                let shift = egui::emath::TSTransform::from_translation(egui::vec2(0.0, lower));
                ui.with_visual_transform(shift, |ui| {
                    ui.multiply_opacity(opacity);
                    ui.spacing_mut().item_spacing = spacing;
                    step(ui);
                });
                if let Some(nav) = nav {
                    part(ui, spacing, nav);
                }
            });
        });
        ui.allocate_space(egui::vec2(ui.available_width(), tokens::PAD_CARD));
    }
}

/// Draws one slot with the spacing of the caller.
fn part(ui: &mut egui::Ui, spacing: egui::Vec2, add: Slot<'_>) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = spacing;
        add(ui);
    });
}

/// A duration this short is no animation at all: reduced motion.
const NO_TIME: f32 = 0.001;

/// How visible the step is and how far under its place, `age` seconds after it came: it fades in and rises over
/// `duration` seconds, fast at first.
fn entering(age: f64, duration: f32) -> (f32, f32) {
    if duration <= NO_TIME || age >= f64::from(duration) {
        return (1.0, 0.0);
    }
    let phase = (age / f64::from(duration)).clamp(0.0, 1.0) as f32;
    let eased = 1.0 - (1.0 - phase) * (1.0 - phase);
    (eased, ENTER_BY * (1.0 - eased))
}

crate::texts!(DEMO {
    DEMO_GAME = "Game";
    DEMO_STORAGE = "Storage";
    DEMO_ENGINE = "Engine";
    DEMO_PROFILE = "Profile";
    DEMO_STEP = "The step: where the storage folder is, and how much room it has.";
});

/// The key of the gallery's step.
const DEMO_KEY: &str = "gallery";

/// The height of the screen in the gallery.
const DEMO_HEIGHT: f32 = 260.0;

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::step_nav::StepNav;
    use super::stepper::Stepper;
    let size = egui::vec2(ui.available_width(), DEMO_HEIGHT);
    ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
        SetupLayout::new()
            .page_key(DEMO_KEY)
            .stepper(|ui| {
                Stepper::new([DEMO_GAME, DEMO_STORAGE, DEMO_ENGINE, DEMO_PROFILE], 1).show(ui);
            })
            .nav(|ui| {
                StepNav::new(true).show(ui);
            })
            .show(ui, |ui| {
                ui.label(DEMO_STEP);
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::context::Area;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    /// What the test page keeps: its key, how tall the step is, and where the screen was drawn.
    struct Page {
        key: &'static str,
        tall: f32,
        welcome: bool,
        screen: egui::Rect,
    }

    fn page(tall: f32) -> Page {
        Page {
            key: "game",
            tall,
            welcome: false,
            screen: egui::Rect::NOTHING,
        }
    }

    fn draw(ui: &mut egui::Ui, page: &mut Page) {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        let tall = page.tall;
        page.screen = SetupLayout::new()
            .welcome(page.welcome)
            .page_key(page.key)
            .stepper(|ui| {
                ui.label("Stepper");
            })
            .nav(|ui| {
                ui.label("Nav");
            })
            .show(ui, |ui| {
                ui.label("Step");
                ui.allocate_space(egui::vec2(10.0, tall));
                ui.label("End");
            })
            .rect;
    }

    fn wheel(h: &mut egui_kittest::Harness<'_, Page>, by: f32) {
        h.hover_at(h.state().screen.center());
        h.run_steps(1);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, by),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(12);
    }

    #[test]
    fn the_parts_follow_each_other_in_a_padded_centred_column() {
        let mut h = testing::harness_state(page(40.0), draw);
        h.run_steps(2);
        let screen = h.state().screen;
        let stepper = h.get_by_label("Stepper").rect();
        let step = h.get_by_label("Step").rect();
        let end = h.get_by_label("End").rect();
        let nav = h.get_by_label("Nav").rect();
        testing::assert_close(stepper.top() - screen.top(), PAD_TOP);
        testing::assert_close(step.top() - stepper.bottom(), CARD_TOP);
        testing::assert_close(nav.top(), end.bottom());
        let width = (screen.width() - 2.0 * PAD_X).min(MAX_WIDTH);
        assert!(width > 300.0, "{width}");
        testing::assert_close(
            stepper.left() - screen.left(),
            (screen.width() - width) / 2.0,
        );
        testing::assert_close(step.left(), stepper.left());
        testing::assert_close(nav.left(), stepper.left());
        h.state_mut().welcome = true;
        h.run_steps(2);
        let stepper = h.get_by_label("Stepper").rect();
        let step = h.get_by_label("Step").rect();
        testing::assert_close(step.top(), stepper.bottom());
    }

    #[test]
    fn the_column_is_no_wider_than_its_limit() {
        let seen = testing::probe(|ui| {
            let mut seen = (0.0, 0.0);
            let size = egui::vec2(ui.available_width(), 200.0);
            ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
                SetupLayout::new().show(ui, |ui| seen.0 = ui.available_width());
            });
            let narrow = egui::vec2(300.0, 200.0);
            ui.push_id("narrow", |ui| {
                ui.allocate_ui_with_layout(
                    narrow,
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        SetupLayout::new().show(ui, |ui| seen.1 = ui.available_width());
                    },
                );
            });
            seen
        });
        testing::assert_close(seen.0, MAX_WIDTH);
        testing::assert_close(seen.1, 300.0 - 2.0 * PAD_X);
    }

    #[test]
    fn a_step_that_fits_does_not_scroll() {
        let mut h = testing::harness_state(page(40.0), draw);
        h.run_steps(2);
        let screen = h.state().screen;
        let before = h.get_by_label("Step").rect();
        let nav = h.get_by_label("Nav").rect();
        assert!(
            nav.bottom() + tokens::PAD_CARD <= screen.bottom(),
            "the step and its nav fit"
        );
        assert!(screen.height() > 400.0, "the screen fills the window");
        wheel(&mut h, -300.0);
        testing::assert_close(h.get_by_label("Step").rect().top(), before.top());
        wheel(&mut h, 300.0);
        testing::assert_close(h.get_by_label("Step").rect().top(), before.top());
    }

    #[test]
    fn a_step_taller_than_the_window_scrolls_and_a_new_page_starts_at_the_top() {
        let mut h = testing::harness_state(page(2000.0), draw);
        h.run_steps(2);
        let before = h.get_by_label("Step").rect();
        wheel(&mut h, -300.0);
        let after = h.get_by_label("Step").rect();
        assert!(after.top() < before.top() - 50.0, "{after:?} {before:?}");
        h.state_mut().key = "storage";
        h.run_steps(3);
        testing::assert_close(h.get_by_label("Step").rect().top(), before.top());
    }

    #[test]
    fn everything_in_it_sits_in_the_setup_place_with_the_callers_spacing() {
        let seen = testing::probe(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(3.0, 5.0);
            let mut seen = Vec::new();
            let mut stepper = None;
            let mut nav = None;
            SetupLayout::new()
                .stepper(|ui| stepper = Some((context::place(ui), ui.spacing().item_spacing.y)))
                .nav(|ui| nav = Some((context::place(ui), ui.spacing().item_spacing.y)))
                .show(ui, |ui| {
                    seen.push((context::place(ui), ui.spacing().item_spacing.y));
                    context::in_place(ui, Place::Panel, |ui| {
                        assert_eq!(context::area(ui), Some(Area::Setup));
                    });
                });
            seen.extend(stepper);
            seen.extend(nav);
            seen
        });
        assert_eq!(seen, vec![(Some(Place::Setup), 5.0); 3]);
    }

    #[test]
    fn the_step_fades_in_from_a_little_lower() {
        assert_eq!(entering(0.0, 0.22), (0.0, ENTER_BY));
        assert_eq!(entering(0.22, 0.22), (1.0, 0.0));
        assert_eq!(entering(5.0, 0.22), (1.0, 0.0));
        assert_eq!(entering(0.0, 0.0), (1.0, 0.0));
        assert_eq!(entering(0.0, 0.000_01), (1.0, 0.0), "reduced motion");
        let (opacity, lower) = entering(0.11, 0.22);
        assert!((opacity - 0.75).abs() < 1e-3, "fast at first: {opacity}");
        assert!((lower - ENTER_BY * 0.25).abs() < 1e-2, "{lower}");
        // A new page is not there in its first frame and is afterwards.
        let mut h = testing::harness_state(page(40.0), draw);
        h.run_steps(2);
        assert!(testing::text_colour(&h, "Step").is_some());
        assert!(testing::text_colour(&h, "Stepper").is_some());
        h.state_mut().key = "storage";
        h.step();
        assert!(testing::text_colour(&h, "Step").is_none());
        assert!(
            testing::text_colour(&h, "Stepper").is_some(),
            "only the step fades"
        );
        h.run_steps(2);
        assert!(testing::text_colour(&h, "Step").is_some());
    }

    #[test]
    fn reduced_motion_shows_a_new_page_at_once() {
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut key = "game";
        let mut frames = 0;
        let mut h = testing::harness_in(reduced, |ui| {
            frames += 1;
            if frames > 4 {
                key = "storage";
            }
            SetupLayout::new().page_key(key).show(ui, |ui| {
                ui.label("Step");
            });
        });
        for _ in 0..6 {
            h.step();
            assert!(testing::text_colour(&h, "Step").is_some());
        }
    }

    #[test]
    fn inside_a_scrolling_parent_it_is_as_tall_as_the_step_and_the_demo_draws() {
        let mut h = testing::harness(|ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                SetupLayout::new().show(ui, |ui| {
                    ui.label("Step");
                });
                ui.label("Under");
            });
        });
        h.run_steps(2);
        let step = h.get_by_label("Step").rect();
        let under = h.get_by_label("Under").rect();
        assert!(under.top() >= step.bottom() + tokens::PAD_CARD);
        assert!(under.top() < step.bottom() + 100.0, "{under:?} {step:?}");
        let mut h = testing::harness(demo);
        h.run_steps(3);
        h.get_by_label(DEMO_STEP);
    }
}
