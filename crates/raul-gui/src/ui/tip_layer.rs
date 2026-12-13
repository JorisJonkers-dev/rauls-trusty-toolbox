// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTipLayer.vue`: THE tooltip, one floating box for every element with a tip, shown once per app.
//! A short delay when the pointer enters, none on keyboard focus or when a tip already shows; hidden on leave,
//! scroll, Escape and press. Kept inside the window at the edges; under the target when there is no room over it
//! (or when the target asks). It never takes the pointer.
//!
//! The demo finds its targets by `data-tip` in the document; egui has no document to search, so a target offers
//! itself with [`offer`] in every frame the pointer is over it or the keyboard focus is in it (`UiTip` does), and
//! the layer shows the last offer.

use super::state;
use super::tokens;
use eframe::egui::{self, Stroke};

/// How long the pointer rests on a target before its tip shows, in seconds.
pub const DELAY: f64 = 0.25;
/// The greatest width of the box.
pub const MAX_W: f32 = 420.0;
/// The padding of the box: sides, then top and bottom.
pub const PAD: egui::Vec2 = egui::vec2(10.0, 6.0);
/// The width of the border of the box.
pub const BORDER: f32 = 1.0;
/// How far the box stays off its target and off the edges of the window.
pub const GAP: f32 = 8.0;
/// The text size of the tip in rem.
pub const FONT_REM: f32 = 0.82;

/// An element with a tip (`[data-tip]`), as it offers itself to the layer.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    /// What tells this target from the others.
    pub id: egui::Id,
    /// Where it is on the screen.
    pub rect: egui::Rect,
    /// The tip (`data-tip`).
    pub tip: String,
    /// The tip goes under the target (`data-tipy="b"`).
    pub below: bool,
}

/// The last offer a target made, and the pass it was made in.
#[derive(Debug, Clone)]
struct Offer {
    target: Target,
    focus: bool,
    pass: u64,
}

/// What the layer remembers between frames.
#[derive(Debug, Clone, Default)]
struct State {
    offer: Option<Offer>,
    /// The target the layer is waiting on or showing the tip of.
    cur: Option<egui::Id>,
    /// When the pointer or the focus entered it.
    since: f64,
    /// How long to wait from then.
    delay: f64,
    /// The tip shows.
    shown: bool,
    /// A press, a scroll or Escape hid the tip of this target: it stays hidden until the target is left.
    quiet: Option<egui::Id>,
    /// The last thing pressed was a pointer button, not a key: the focus it gave is not shown (`:focus-visible`).
    pointer_last: bool,
}

impl State {
    /// One frame of the layer: `offered` is the target under the pointer or with the focus, `dismiss` a press, a
    /// scroll or Escape. Returns whether the tip shows now.
    fn step(&mut self, offered: Option<(egui::Id, bool)>, now: f64, dismiss: bool) -> bool {
        let Some((id, focus)) = offered else {
            self.cur = None;
            self.shown = false;
            self.quiet = None;
            return false;
        };
        if self.quiet.is_some_and(|quiet| quiet != id) {
            self.quiet = None;
        }
        if dismiss {
            self.quiet = Some(id);
        }
        if self.quiet.is_some() {
            self.cur = None;
            self.shown = false;
            return false;
        }
        if self.cur != Some(id) {
            // From one tip to the next there is no wait, and none for the keyboard.
            self.delay = if focus || self.shown { 0.0 } else { DELAY };
            self.cur = Some(id);
            self.since = now;
        }
        self.shown = now - self.since >= self.delay;
        self.shown
    }
}

/// The id the layer keeps its state under.
fn key() -> egui::Id {
    egui::Id::unique("raul-ui-tip-layer")
}

/// A target offers its tip: call it in every frame the pointer is over the target, or (`focus`) the keyboard focus
/// is in it. The pointer wins over the focus; a focus that a pointer press gave is not shown.
pub fn offer(ctx: &egui::Context, target: Target, focus: bool) {
    let mut s = state::get::<State>(ctx, key()).unwrap_or_default();
    let pass = ctx.cumulative_pass_nr();
    if focus {
        let pointer_has_it = s.offer.as_ref().is_some_and(|o| !o.focus && o.pass == pass);
        if s.pointer_last || pointer_has_it {
            return;
        }
    }
    s.offer = Some(Offer {
        target,
        focus,
        pass,
    });
    state::set(ctx, key(), s);
}

/// Where the box of `size` goes for a target at `target` in a window `screen`: centred over the target, inside the
/// window, and under the target when there is no room over it or when `below` is set.
fn place(target: egui::Rect, size: egui::Vec2, screen: egui::Rect, below: bool) -> egui::Pos2 {
    let most = (screen.right() - size.x - GAP).max(screen.left() + GAP);
    let left = (target.center().x - size.x / 2.0).clamp(screen.left() + GAP, most);
    let over = target.top() - size.y - GAP;
    let top = if below || over < screen.top() + GAP {
        target.bottom() + GAP
    } else {
        over
    };
    egui::pos2(left, top)
}

/// The tooltip layer (`UiTipLayer`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct TipLayer;

impl TipLayer {
    /// The layer. Show it once per frame, for the whole app.
    pub fn new() -> Self {
        Self
    }

    /// Draws the tip of the target that offered one, when it is time, and returns the response of its box; `None`
    /// while no tip shows.
    pub fn show(self, ui: &mut egui::Ui) -> Option<egui::Response> {
        let ctx = ui.ctx().clone();
        let mut s = state::get::<State>(&ctx, key()).unwrap_or_default();
        let (now, pressed, typed, dismiss) = ctx.input(|i| {
            let pressed = i.pointer.any_pressed();
            let typed = i
                .events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }));
            let scrolled = i.smooth_scroll_delta != egui::Vec2::ZERO;
            let dismiss = pressed || scrolled || i.key_pressed(egui::Key::Escape);
            (i.time, pressed, typed, dismiss)
        });
        if pressed {
            s.pointer_last = true;
        } else if typed {
            s.pointer_last = false;
        }
        // An offer of this pass or of the one before: the layer may be drawn before or after its targets.
        let offer = s
            .offer
            .take()
            .filter(|o| o.pass + 1 >= ctx.cumulative_pass_nr());
        let offered = offer.as_ref().map(|o| (o.target.id, o.focus));
        let show = s.step(offered, now, dismiss);
        if s.cur.is_some() && !show {
            // Waiting out the delay.
            ctx.request_repaint();
        }
        state::set(&ctx, key(), s);
        let target = offer.filter(|_| show)?.target;
        if target.tip.is_empty() {
            return None;
        }

        let c = tokens::colors(ui);
        let frame = PAD + egui::Vec2::splat(BORDER);
        let galley = ui.painter().layout(
            target.tip.clone(),
            tokens::regular(ui, tokens::rem(FONT_REM)),
            c.text,
            MAX_W - 2.0 * frame.x,
        );
        let size = galley.size() + 2.0 * frame;
        let at = place(target.rect, size, ctx.content_rect(), target.below);
        let tip = target.tip;
        let area = egui::Area::new(key())
            .kind(egui::UiKind::Tooltip)
            .order(egui::Order::Tooltip)
            .fixed_pos(at)
            .constrain(false)
            .interactable(false)
            .fade_in(false)
            .show(&ctx, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(PAD.x as i8, PAD.y as i8))
                    .stroke(Stroke::new(BORDER, c.line))
                    .corner_radius(tokens::BTN_R)
                    .fill(c.raise2)
                    .shadow(tokens::shadow_tip())
                    .show(ui, |ui| {
                        let (rect, words) =
                            ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                        words.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Label, true, &tip)
                        });
                        ui.painter().galley(rect.min, galley, c.text);
                    });
            });
        Some(area.response)
    }
}

crate::texts!(DEMO {
    DEMO_TARGET = "Rest the pointer here";
    DEMO_TIP = "A tooltip, kept inside the window at the edges";
    DEMO_UNDER = "This one goes under";
    DEMO_UNDER_TIP = "A tooltip under its target";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        for (words, tip, below) in [
            (DEMO_TARGET, DEMO_TIP, false),
            (DEMO_UNDER, DEMO_UNDER_TIP, true),
        ] {
            let target = ui.add(egui::Label::new(words).selectable(false));
            if ui.rect_contains_pointer(target.rect) {
                offer(
                    ui.ctx(),
                    Target {
                        id: target.id,
                        rect: target.rect,
                        tip: tip.to_owned(),
                        below,
                    },
                    false,
                );
            }
        }
    });
    TipLayer::new().show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn id(n: u8) -> egui::Id {
        egui::Id::unique(("target", n))
    }

    #[test]
    fn the_pointer_waits_and_the_keyboard_does_not() {
        let mut s = State::default();
        assert!(!s.step(Some((id(1), false)), 10.0, false), "just entered");
        assert!(!s.step(Some((id(1), false)), 10.1, false));
        assert!(s.step(Some((id(1), false)), 10.0 + DELAY, false));
        assert!(s.step(Some((id(1), false)), 11.0, false));
        // From a tip that shows to the next one there is no wait.
        assert!(s.step(Some((id(2), false)), 11.1, false));
        // Left: hidden, and the wait is back.
        assert!(!s.step(None, 11.2, false));
        assert!(!s.step(Some((id(2), false)), 11.3, false));
        assert!(!s.step(None, 11.4, false));
        assert!(
            s.step(Some((id(3), true)), 11.5, false),
            "the keyboard focus"
        );
    }

    #[test]
    fn a_press_hides_the_tip_until_the_target_is_left() {
        let mut s = State::default();
        assert!(s.step(Some((id(1), true)), 1.0, false));
        assert!(!s.step(Some((id(1), true)), 1.1, true), "pressed");
        assert!(!s.step(Some((id(1), true)), 5.0, false), "still on it");
        assert!(!s.step(None, 5.1, false));
        assert!(s.step(Some((id(1), true)), 5.2, false), "entered again");
        assert!(!s.step(Some((id(1), true)), 5.3, true));
        assert!(s.step(Some((id(2), true)), 5.4, false), "another target");
    }

    #[test]
    fn the_box_stays_in_the_window_and_goes_under_without_room_over() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let size = egui::vec2(200.0, 30.0);
        let target =
            |x: f32, y: f32| egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(40.0, 20.0));
        assert_eq!(
            place(target(380.0, 300.0), size, screen, false),
            egui::pos2(300.0, 300.0 - 30.0 - GAP),
            "centred over the target"
        );
        assert_eq!(place(target(0.0, 300.0), size, screen, false).x, GAP);
        assert_eq!(
            place(target(780.0, 300.0), size, screen, false).x,
            800.0 - 200.0 - GAP
        );
        assert_eq!(
            place(target(380.0, 20.0), size, screen, false).y,
            40.0 + GAP,
            "no room over it"
        );
        assert_eq!(
            place(target(380.0, 300.0), size, screen, true).y,
            320.0 + GAP
        );
        let wide = egui::vec2(900.0, 30.0);
        assert_eq!(place(target(380.0, 300.0), wide, screen, false).x, GAP);
    }

    fn target(ui: &mut egui::Ui, words: &str, tip: &str, focus: bool) {
        let rect = ui.label(words).rect;
        let hovered = ui.rect_contains_pointer(rect);
        if hovered || focus {
            offer(
                ui.ctx(),
                Target {
                    id: egui::Id::unique(words),
                    rect,
                    tip: tip.to_owned(),
                    below: false,
                },
                !hovered,
            );
        }
    }

    #[test]
    fn a_tip_shows_under_the_pointer_after_the_delay_and_goes_when_it_leaves() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            ui.add_space(100.0);
            target(ui, "Target", "A hint", false);
            TipLayer::new().show(ui);
        });
        assert_eq!(h.query_all_by_role(egui::Role::Tooltip).count(), 0);
        let rect = h.get_by_label("Target").rect();
        h.hover_at(rect.center());
        h.run_steps(1);
        assert!(h.query_by_label("A hint").is_none(), "the delay");
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::Tooltip).count(), 1);
        let tip = h.get_by_label("A hint").rect();
        // The box stands a gap over the target, to the pixel egui rounds an area to.
        let off = rect.top() - (tip.bottom() + PAD.y + BORDER);
        assert!((off - GAP).abs() <= 1.0, "{off}");
        assert!(tip.left() >= GAP + PAD.x, "inside the window: {tip:?}");
        assert_eq!(testing::text_colour(&h, "A hint"), Some(c.text));
        let boxed = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .expect("the box");
        assert_eq!(boxed.stroke.color, c.line);
        assert_eq!(boxed.corner_radius, egui::CornerRadius::from(tokens::BTN_R));
        h.hover_at(egui::pos2(700.0, 500.0));
        h.run_steps(3);
        assert!(h.query_by_label("A hint").is_none());
    }

    #[test]
    fn a_press_or_escape_hides_the_tip() {
        let mut h = testing::harness(|ui| {
            ui.add_space(100.0);
            target(ui, "Target", "A hint", false);
            TipLayer::new().show(ui);
        });
        let at = h.get_by_label("Target").rect().center();
        h.hover_at(at);
        h.run_steps(4);
        assert!(h.query_by_label("A hint").is_some());
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(h.query_by_label("A hint").is_none());
        h.hover_at(egui::pos2(700.0, 500.0));
        h.run_steps(2);
        h.hover_at(at);
        h.run_steps(4);
        assert!(h.query_by_label("A hint").is_some(), "entered again");
        h.drag_at(at);
        h.run_steps(3);
        assert!(h.query_by_label("A hint").is_none(), "pressed");
    }

    #[test]
    fn the_keyboard_focus_shows_the_tip_at_once_unless_a_press_gave_it() {
        let mut h = testing::harness(|ui| {
            ui.add_space(100.0);
            target(ui, "Target", "A hint", true);
            TipLayer::new().show(ui);
        });
        h.run_steps(2);
        assert!(h.query_by_label("A hint").is_some());
        // A press somewhere: the focus is no longer the keyboard's.
        h.drag_at(egui::pos2(700.0, 500.0));
        h.drop_at(egui::pos2(700.0, 500.0));
        h.run_steps(3);
        assert!(h.query_by_label("A hint").is_none());
        h.key_press(egui::Key::A);
        h.run_steps(3);
        assert!(h.query_by_label("A hint").is_some(), "a key was pressed");
    }

    #[test]
    fn a_long_tip_wraps_at_the_greatest_width_and_an_empty_one_is_not_shown() {
        let long = "word ".repeat(60);
        let mut h = testing::harness(|ui| {
            ui.add_space(100.0);
            target(ui, "Long", &long, true);
            TipLayer::new().show(ui);
        });
        h.run_steps(2);
        let c = tokens::Colors::of(theme::Display::default());
        let boxed = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .expect("the box");
        assert!(boxed.rect.width() <= MAX_W + 0.1, "{:?}", boxed.rect);
        assert!(boxed.rect.width() > MAX_W - 60.0);
        let mut h = testing::harness(|ui| {
            target(ui, "Empty", "", true);
            TipLayer::new().show(ui);
        });
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::Tooltip).count(), 0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        let at = h.get_by_label("This one goes under").rect();
        h.hover_at(at.center());
        h.run_steps(4);
        let tip = h.get_by_label("A tooltip under its target").rect();
        assert!(tip.top() > at.bottom());
    }
}
