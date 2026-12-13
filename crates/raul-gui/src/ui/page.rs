// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPage.vue`: a page: its bar (`bar`), then its body (the default slot). Pages only put components
//! inside. It is the `page` place: the bar stays at the top, rows sit on the page, banners are flat lines.
//!
//! The demo's bar sticks to the top of the scrolling area of the app (`position: sticky`); egui has no sticky
//! position, so the page draws its bar first and scrolls its body under it. A page fades in and rises
//! [`RISE`] px when it is opened.

use super::context::{self, Place};
use super::state;
use super::tokens;
use super::toolbar::Slot;
use eframe::egui;

/// The gap between the parts of the body.
pub const BODY_GAP: f32 = 10.0;
/// How far below its place a page starts when it fades in (`ui-page-in`).
pub const RISE: f32 = 6.0;

/// A duration under this many seconds is reduced motion's: the page is there at once.
const INSTANT: f64 = 0.001;

/// How far the fade-in of a page is after `elapsed` of `duration` seconds, eased out: 0 to 1.
fn progress(elapsed: f64, duration: f64) -> f32 {
    if duration < INSTANT {
        return 1.0;
    }
    let t = (elapsed / duration).clamp(0.0, 1.0) as f32;
    1.0 - (1.0 - t) * (1.0 - t)
}

/// How far the fade-in of the page kept under `key` is. A page that was not drawn in the frame before was opened
/// anew: it starts over.
fn enter(ui: &egui::Ui, key: egui::Id) -> f32 {
    let now = ui.input(|i| i.time);
    let frame = ui.ctx().cumulative_frame_nr();
    let (start, last) = state::get::<(f64, u64)>(ui.ctx(), key).unwrap_or((now, frame));
    let start = if frame.saturating_sub(last) > 1 {
        now
    } else {
        start
    };
    state::set(ui.ctx(), key, (start, frame));
    let done = progress(now - start, f64::from(tokens::motion(ui).page_in));
    if done < 1.0 {
        ui.ctx().request_repaint();
    }
    done
}

/// A page (`UiPage`).
#[must_use]
pub struct Page<'a> {
    id: String,
    bar: Option<Slot<'a>>,
}

impl<'a> Page<'a> {
    /// The page `id`: the key of the page, which tells one page from the next.
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            bar: None,
        }
    }

    /// `#bar`: the page bar, which stays at the top while the body scrolls.
    pub fn bar(mut self, bar: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.bar = Some(Box::new(bar));
        self
    }

    /// Draws the page with the default slot as its body and returns the response of the page.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let key = egui::Id::unique("raul-ui-page").with(&self.id);
        let done = enter(ui, key);
        context::in_place(ui, Place::Page, |ui| {
            let room = ui
                .available_rect_before_wrap()
                .translate(egui::vec2(0.0, RISE * (1.0 - done)));
            let builder = egui::UiBuilder::new()
                .id_salt(key)
                .max_rect(room)
                .layout(egui::Layout::top_down(egui::Align::Min));
            ui.scope_builder(builder, |ui| {
                if done < 1.0 {
                    ui.multiply_opacity(done);
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                if let Some(bar) = self.bar {
                    // A scope of its own: what the bar draws (a status that comes and goes) must not shift the ids
                    // of the body after it, or a row loses the keyboard focus when the bar changes.
                    ui.push_id("bar", bar);
                    ui.add_space(tokens::GAP);
                }
                egui::ScrollArea::vertical()
                    .id_salt("body")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = BODY_GAP;
                        slot(ui);
                    });
            })
            .response
        })
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "Doctor";
    DEMO_FIRST = "The first part of the page";
    DEMO_SECOND = "The second part of the page";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Page::new("demo")
        .bar(|ui| {
            ui.label(DEMO_TITLE);
        })
        .show(ui, |ui| {
            ui.label(DEMO_FIRST);
            ui.label(DEMO_SECOND);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::context::Area;
    use crate::ui::testing;

    #[derive(Default)]
    struct Seen {
        shown: bool,
        place: Option<Place>,
        area: Option<Area>,
        opacity: Vec<f32>,
        clicks: u32,
    }

    fn page(ui: &mut egui::Ui, seen: &mut Seen) {
        let (place, area, opacity, clicks) = (
            &mut seen.place,
            &mut seen.area,
            &mut seen.opacity,
            &mut seen.clicks,
        );
        Page::new("doctor")
            .bar(|ui| {
                Button::new().label("Bar").show(ui);
            })
            .show(ui, |ui| {
                *place = context::place(ui);
                *area = context::area(ui);
                opacity.push(ui.opacity());
                if Button::new().label("First").show(ui).clicked() {
                    *clicks += 1;
                }
                Button::new().label("Second").show(ui);
            });
    }

    #[test]
    fn the_fade_in_eases_out_and_is_instant_without_a_duration() {
        assert_eq!(progress(0.0, 0.22), 0.0);
        assert_eq!(progress(0.22, 0.22), 1.0);
        assert_eq!(progress(9.0, 0.22), 1.0);
        let half = progress(0.11, 0.22);
        assert!(half > 0.5 && half < 1.0, "{half}");
        assert_eq!(progress(0.0, 0.0), 1.0);
        assert_eq!(progress(0.0, 0.000_01), 1.0);
    }

    #[test]
    fn the_bar_stands_over_the_body_and_the_parts_of_the_body_are_a_gap_apart() {
        let mut h = testing::harness_state(Seen::default(), page);
        h.run_steps(3);
        let bar = testing::node(&h, egui::Role::Button, "Bar").rect();
        let first = testing::node(&h, egui::Role::Button, "First").rect();
        let second = testing::node(&h, egui::Role::Button, "Second").rect();
        testing::assert_close(first.top() - bar.bottom(), tokens::GAP);
        testing::assert_close(second.top() - first.bottom(), BODY_GAP);
    }

    #[test]
    fn the_page_is_the_page_place_and_a_click_in_it_reaches_the_caller() {
        let mut h = testing::harness_state(Seen::default(), page);
        h.run_steps(3);
        assert_eq!(h.state().place, Some(Place::Page));
        assert_eq!(h.state().area, Some(Area::Page));
        testing::node(&h, egui::Role::Button, "First").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn a_page_fades_in_when_it_is_opened_and_again_when_it_is_opened_anew() {
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            if seen.shown {
                page(ui, seen);
            }
        });
        h.state_mut().shown = true;
        h.run_steps(4);
        let seen = &h.state().opacity;
        assert_eq!(seen.first().copied(), Some(0.0), "{seen:?}");
        assert_eq!(seen.last().copied(), Some(1.0), "{seen:?}");
        h.state_mut().shown = false;
        h.run_steps(3);
        h.state_mut().opacity.clear();
        h.state_mut().shown = true;
        h.run_steps(4);
        let again = &h.state().opacity;
        assert_eq!(again.first().copied(), Some(0.0), "{again:?}");
        assert_eq!(again.last().copied(), Some(1.0), "{again:?}");
    }

    #[test]
    fn reduced_motion_shows_the_page_at_once() {
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut seen = Vec::new();
        let mut h = testing::harness_in(reduced, |ui| {
            Page::new("still").show(ui, |ui| seen.push(ui.opacity()));
        });
        h.run_steps(2);
        drop(h);
        assert!(seen.iter().all(|opacity| *opacity > 0.99), "{seen:?}");
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
