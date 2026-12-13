// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiWindow.vue`: the desktop window: its title bar (icon, title, minimise, maximise, close), then
//! the app inside (the default slot). `inline` draws it in the page flow, at the width of its box (the gallery).
//!
//! The demo centres the window on the desk and scales it to fit (`--ws`); egui cannot scale a part of a frame,
//! so a window that does not fit is as large as the room it gets. The marks of the three buttons are drawn as
//! strokes, not as characters, so no font has to carry them.

use super::icon::Icon;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

crate::texts!(TEXTS {
    TITLE = "Raul's Toolbox";
    CLOSE = "Close";
});

/// The width of the window on the desk.
pub const WIDTH: f32 = 1280.0;
/// The height of the window on the desk.
pub const HEIGHT: f32 = 720.0;
/// The height of the title bar.
pub const BAR_H: f32 = 34.0;
/// The room right of the last button of the title bar.
pub const BAR_PR: f32 = 4.0;
/// The width of a button of the title bar.
pub const BUTTON_W: f32 = 40.0;
/// The height of a button of the title bar.
pub const BUTTON_H: f32 = 28.0;
/// The text size of the title.
pub const TITLE_FONT: f32 = tokens::rem(0.84);
/// The side of the app's icon in the title bar.
pub const ICON: f32 = 14.0;
/// The side of the mark of a button of the title bar.
const MARK: f32 = 9.0;
/// The width of the strokes of a mark.
const MARK_STROKE: f32 = 1.2;

/// The mark of a button of the title bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mark {
    Minimise,
    Maximise,
    Close,
}

/// What a window reports back (`UiWindow`).
#[derive(Debug, Clone)]
pub struct WindowOutput {
    /// The response of the whole window.
    pub response: egui::Response,
    /// `@close`: the close button was pressed.
    pub close: bool,
}

/// The desktop window (`UiWindow`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Window {
    title: String,
    inline: bool,
}

impl Default for Window {
    fn default() -> Self {
        Self {
            title: TITLE.to_owned(),
            inline: false,
        }
    }
}

/// Where a part `size` long lies centred between `min` and `max`; at `min` when the room has no end.
fn centred(min: f32, max: f32, size: f32) -> f32 {
    if max.is_finite() {
        min + (max - min - size) / 2.0
    } else {
        min
    }
}

impl Window {
    /// The window of the Toolbox, centred on the desk.
    pub fn new() -> Self {
        Self::default()
    }

    /// `title`: the title in the title bar.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// `inline`: in the page flow, at the width of its box and as high as its content.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// The room the window takes: its box in the page flow (the height follows the content), or the middle of
    /// the desk.
    fn room(&self, ui: &egui::Ui) -> egui::Rect {
        if self.inline {
            let avail = ui.available_rect_before_wrap();
            return egui::Rect::from_min_size(avail.min, egui::vec2(avail.width(), 0.0));
        }
        let desk = ui.max_rect();
        let size = egui::vec2(WIDTH.min(desk.width()), HEIGHT.min(desk.height()));
        let min = egui::pos2(
            centred(desk.left(), desk.right(), size.x),
            centred(desk.top(), desk.bottom(), size.y),
        );
        egui::Rect::from_min_size(min, size)
    }

    /// Draws the window around the default slot (the app) and reports a press on its close button.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> WindowOutput {
        let c = tokens::colors(ui);
        let room = self.room(ui);
        let shadow = ui.painter().add(egui::Shape::Noop);
        let fill = ui.painter().add(egui::Shape::Noop);
        let bottom = if self.inline {
            ui.available_rect_before_wrap().bottom()
        } else {
            room.bottom()
        };
        let max_rect = egui::Rect::from_min_max(room.min, egui::pos2(room.right(), bottom));
        let builder = egui::UiBuilder::new()
            .max_rect(max_rect)
            .layout(egui::Layout::top_down(egui::Align::Min));
        let mut close = false;
        let response = ui
            .scope_builder(builder, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.set_min_width(room.width());
                if !self.inline {
                    ui.set_min_height(room.height());
                }
                // `overflow: hidden`: nothing of the app shows outside the window.
                let clip = ui.clip_rect();
                let sides = egui::Rect::from_x_y_ranges(max_rect.x_range(), clip.y_range());
                ui.set_clip_rect(clip.intersect(sides).intersect(max_rect));
                close = self.bar(ui, &c);
                slot(ui);
            })
            .response;
        let rect = response.rect;
        ui.painter()
            .set(shadow, tokens::shadow_win().as_shape(rect, tokens::R_WIN));
        ui.painter().set(
            fill,
            egui::epaint::RectShape::filled(rect, tokens::R_WIN, c.bg),
        );
        WindowOutput { response, close }
    }

    /// Draws the title bar and returns whether the close button was pressed.
    fn bar(&self, ui: &mut egui::Ui, c: &Colors) -> bool {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), BAR_H),
            egui::Sense::hover(),
        );
        let corner = tokens::R_WIN as u8;
        let top = CornerRadius {
            nw: corner,
            ne: corner,
            sw: 0,
            se: 0,
        };
        ui.painter().rect_filled(rect, top, c.win_bar);
        let mid = rect.center().y;
        let icon_at = egui::pos2(rect.left() + tokens::GAP_L, mid - ICON / 2.0);
        Icon::new(IconName::App).size(ICON).color(c.brand).paint(
            ui,
            egui::Rect::from_min_size(icon_at, egui::Vec2::splat(ICON)),
        );
        let galley = ui.painter().layout_no_wrap(
            self.title.clone(),
            tokens::semibold(ui, TITLE_FONT),
            c.muted,
        );
        let title_at = egui::pos2(
            icon_at.x + ICON + tokens::GAP_M,
            mid - galley.size().y / 2.0,
        );
        let title = ui.interact(
            egui::Rect::from_min_size(title_at, galley.size()),
            ui.unique_id().with("title"),
            egui::Sense::hover(),
        );
        title.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &self.title));
        ui.painter().galley(title_at, galley, c.muted);
        // The three buttons, from the right edge: close, maximise, minimise.
        let button = |nth: f32| {
            let left = rect.right() - BAR_PR - BUTTON_W - nth * (BUTTON_W + tokens::GAP_M);
            egui::Rect::from_min_size(
                egui::pos2(left, mid - BUTTON_H / 2.0),
                egui::vec2(BUTTON_W, BUTTON_H),
            )
        };
        // Minimise and maximise are there for the look only: they are hidden from assistive technology.
        for (place, mark) in [(button(2.0), Mark::Minimise), (button(1.0), Mark::Maximise)] {
            let hovered = ui.rect_contains_pointer(place);
            if hovered {
                ui.painter().rect_filled(place, tokens::R_WBTN, c.raise2);
            }
            let colour = if hovered { c.text } else { c.muted };
            paint_mark(ui.painter(), place.center(), mark, colour);
        }
        let place = button(0.0);
        let response = ui.interact(place, ui.unique_id().with("close"), egui::Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, CLOSE));
        let hovered = response.hovered();
        if hovered {
            ui.painter().rect_filled(place, tokens::R_WBTN, c.win_close);
        }
        let colour = if hovered { c.on_danger } else { c.muted };
        paint_mark(ui.painter(), place.center(), Mark::Close, colour);
        if response.has_focus() {
            ui.painter().rect_stroke(
                place.expand(tokens::FOCUS_OFFSET),
                tokens::R_WBTN,
                Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                egui::StrokeKind::Outside,
            );
        }
        response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    }
}

/// Paints the mark of a button of the title bar around `centre`.
fn paint_mark(painter: &egui::Painter, centre: egui::Pos2, mark: Mark, colour: Color32) {
    let stroke = Stroke::new(MARK_STROKE, colour);
    let half = MARK / 2.0;
    match mark {
        Mark::Minimise => {
            painter.hline(
                egui::Rangef::new(centre.x - half, centre.x + half),
                centre.y,
                stroke,
            );
        }
        Mark::Maximise => {
            painter.rect_stroke(
                egui::Rect::from_center_size(centre, egui::Vec2::splat(MARK)),
                0.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Mark::Close => {
            let corner = egui::vec2(half, half);
            painter.line_segment([centre - corner, centre + corner], stroke);
            let corner = egui::vec2(half, -half);
            painter.line_segment([centre - corner, centre + corner], stroke);
        }
    }
}

crate::texts!(DEMO {
    DEMO_APP = "The app is drawn in here";
    DEMO_TITLE = "Raul's Toolbox, Setup";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Window::new().inline(true).show(ui, |ui| {
        ui.add_space(tokens::PAD);
        ui.label(DEMO_APP);
        ui.add_space(tokens::PAD);
    });
    ui.add_space(tokens::GAP);
    Window::new().title(DEMO_TITLE).inline(true).show(ui, |ui| {
        ui.add_space(tokens::PAD);
        ui.label(DEMO_APP);
        ui.add_space(tokens::PAD);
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
        room: Option<egui::Rect>,
        window: Option<egui::Rect>,
        closed: u32,
        clicks: u32,
    }

    fn harness(inline: bool, title: Option<&str>) -> egui_kittest::Harness<'_, Seen> {
        testing::harness_state(Seen::default(), move |ui, seen| {
            seen.room = Some(ui.max_rect());
            let clicks = &mut seen.clicks;
            let mut window = Window::new().inline(inline);
            if let Some(title) = title {
                window = window.title(title);
            }
            let out = window.show(ui, |ui| {
                if Button::new().label("Inside").show(ui).clicked() {
                    *clicks += 1;
                }
            });
            seen.window = Some(out.response.rect);
            if out.close {
                seen.closed += 1;
            }
        })
    }

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn a_part_is_centred_in_its_room_and_starts_at_the_top_of_an_endless_one() {
        assert_eq!(centred(10.0, 110.0, 40.0), 40.0);
        assert_eq!(centred(10.0, f32::INFINITY, 40.0), 10.0);
    }

    #[test]
    fn an_inline_window_is_as_wide_as_its_box_and_as_high_as_its_bar_and_content() {
        let c = colours();
        let h = harness(true, None);
        let (room, window) = (
            h.state().room.expect("drawn"),
            h.state().window.expect("drawn"),
        );
        testing::assert_close(window.left(), room.left());
        testing::assert_close(window.top(), room.top());
        testing::assert_close(window.width(), room.width());
        let inside = testing::node(&h, egui::Role::Button, "Inside").rect();
        testing::assert_close(inside.top() - window.top(), BAR_H);
        testing::assert_close(window.height(), BAR_H + inside.height());
        let bar = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.win_bar)
            .expect("the title bar is painted");
        testing::assert_close(bar.rect.height(), BAR_H);
        testing::assert_close(bar.rect.width(), room.width());
        assert_eq!((bar.corner_radius.nw, bar.corner_radius.sw), (12, 0));
        let body = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.bg && r.corner_radius == CornerRadius::from(tokens::R_WIN))
            .expect("the window is painted");
        testing::assert_close(body.rect.height(), window.height());
    }

    #[test]
    fn a_window_on_the_desk_is_centred_and_no_larger_than_the_room() {
        let h = harness(false, None);
        let (room, window) = (
            h.state().room.expect("drawn"),
            h.state().window.expect("drawn"),
        );
        testing::assert_close(window.width(), WIDTH.min(room.width()));
        testing::assert_close(window.height(), HEIGHT.min(room.height()));
        testing::assert_close(window.center().x, room.center().x);
        testing::assert_close(window.center().y, room.center().y);
    }

    #[test]
    fn the_title_is_muted_and_the_default_is_the_name_of_the_app() {
        let c = colours();
        let h = harness(true, None);
        testing::node(&h, egui::Role::Label, TITLE);
        assert_eq!(testing::text_colour(&h, TITLE), Some(c.muted));
        let h = harness(true, Some("Setup"));
        testing::node(&h, egui::Role::Label, "Setup");
        assert!(h.query_by_label(TITLE).is_none());
    }

    #[test]
    fn the_close_button_is_named_sized_and_reports_a_press() {
        let c = colours();
        let mut h = harness(true, None);
        let window = h.state().window.expect("drawn");
        let close = testing::node(&h, egui::Role::Button, CLOSE);
        let rect = close.rect();
        testing::assert_close(rect.width(), BUTTON_W);
        testing::assert_close(rect.height(), BUTTON_H);
        testing::assert_close(window.right() - rect.right(), BAR_PR);
        assert!(!testing::painted(&h, c.win_close));
        close.hover();
        h.run_steps(2);
        assert!(testing::painted(&h, c.win_close), "red under the pointer");
        testing::node(&h, egui::Role::Button, CLOSE).click();
        h.run_steps(2);
        assert_eq!(h.state().closed, 1);
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 2);
    }

    #[test]
    fn a_click_inside_reaches_the_app() {
        let mut h = harness(false, None);
        testing::node(&h, egui::Role::Button, "Inside").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
        assert_eq!(h.state().closed, 0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
