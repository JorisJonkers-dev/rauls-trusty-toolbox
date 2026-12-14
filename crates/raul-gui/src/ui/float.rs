// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiFloat.vue`: a small panel that floats over the window, bottom right, without a scrim: a title
//! with a close button, a body (the default slot) and a row of buttons (the `actions` slot). It does not hold the
//! focus; the page under it stays in use.

use super::button::{Button, Kind};
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Stroke};

crate::texts!(TEXTS {
    CLOSE = "Close";
});

/// The width of the panel.
pub const WIDTH: f32 = 340.0;
/// The greatest height of the panel: what is over it scrolls.
pub const MAX_H: f32 = 640.0;
/// How far the panel stands off the bottom of the window.
pub const BOTTOM: f32 = 44.0;

/// What a floating panel reports (`UiFloat`'s events).
#[derive(Debug)]
pub struct FloatOutput {
    /// The response of the panel.
    pub response: egui::Response,
    /// `close`: the close button was pressed.
    pub close: bool,
}

/// A slot of the panel.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// A floating panel (`UiFloat`).
#[must_use]
pub struct Float<'a> {
    title: String,
    close_title: String,
    actions: Option<Slot<'a>>,
}

impl<'a> Float<'a> {
    /// A panel titled `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            close_title: CLOSE.to_owned(),
            actions: None,
        }
    }

    /// `closeTitle`: what the close button is called (Close by default).
    pub fn close_title(mut self, close_title: impl Into<String>) -> Self {
        self.close_title = close_title.into();
        self
    }

    /// `#actions`: the row of buttons under the body, against the right edge.
    pub fn actions(mut self, actions: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Draws the panel over the window with the body `slot`, and returns what it reports.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> FloatOutput {
        let c = tokens::colors(ui);
        let id = egui::Id::unique("raul-ui-float").with(&self.title);
        let pad = egui::vec2(tokens::PAD_CARD, tokens::GAP_L);
        let spacing = ui.spacing().item_spacing;
        let stroke = if c.high_contrast {
            Stroke::new(1.0, c.line)
        } else {
            Stroke::NONE
        };
        let Self {
            title,
            close_title,
            actions,
        } = self;
        let area = egui::Area::new(id)
            .order(egui::Order::Foreground)
            .anchor(
                egui::Align2::RIGHT_BOTTOM,
                egui::vec2(-tokens::GAP_L, -BOTTOM),
            )
            .role(egui::Role::Dialog)
            .accessible_name(title.clone())
            .fade_in(false)
            .show(ui.ctx(), |ui| {
                // The panel is as high as its body up to the greatest height, whatever it was the frame before.
                ui.set_max_height(MAX_H);
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(pad.x as i8, pad.y as i8))
                    .corner_radius(tokens::R_HERO)
                    .fill(c.raise2)
                    .stroke(stroke)
                    .shadow(tokens::shadow_float(&c))
                    .show(ui, |ui| {
                        let inner = WIDTH - 2.0 * pad.x - 2.0 * stroke.width;
                        egui::ScrollArea::vertical()
                            .max_height(MAX_H - 2.0 * pad.y - 2.0 * stroke.width)
                            .show(ui, |ui| {
                                ui.set_width(inner);
                                ui.spacing_mut().item_spacing.y = 0.0;
                                let close = head(ui, &title, &close_title);
                                ui.add_space(tokens::GAP_M);
                                ui.scope(|ui| {
                                    ui.spacing_mut().item_spacing = spacing;
                                    slot(ui);
                                });
                                if let Some(actions) = actions {
                                    ui.add_space(tokens::GAP_M);
                                    foot(ui, id.with("actions"), actions);
                                }
                                close
                            })
                            .inner
                    })
                    .inner
            });
        FloatOutput {
            response: area.response,
            close: area.inner,
        }
    }
}

/// The title and the close button; returns whether the button was pressed.
fn head(ui: &mut egui::Ui, title: &str, close_title: &str) -> bool {
    let c = tokens::colors(ui);
    ui.horizontal(|ui| {
        let words = egui::RichText::new(title)
            .font(tokens::semibold(ui, tokens::FS))
            .color(c.text);
        ui.add(egui::Label::new(words).selectable(false));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::X)
                .title(close_title)
                .show(ui)
                .clicked()
        })
        .inner
    })
    .inner
}

/// The row of buttons, in the order they are written, against the right edge. How wide they are is known once
/// they are drawn, so the row is laid out with the width of the frame before.
fn foot(ui: &mut egui::Ui, key: egui::Id, actions: Slot<'_>) {
    let width = state::get::<f32>(ui.ctx(), key).unwrap_or(0.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = tokens::GAP_M;
        ui.add_space((ui.available_width() - width).max(0.0));
        let start = ui.cursor().left();
        actions(ui);
        let drawn = ui.min_rect().right() - start;
        if (drawn - width).abs() > 0.5 {
            state::set(ui.ctx(), key, drawn);
            ui.ctx().request_repaint();
        }
    });
}

crate::texts!(DEMO {
    DEMO_TITLE = "Test situations";
    DEMO_CLOSE = "Close (Ctrl+Shift+D)";
    DEMO_BODY = "The page under this panel stays in use.";
    DEMO_RESET = "Reset";
    DEMO_APPLY = "Apply";
    DEMO_OPEN = "Show the floating panel";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("float-demo");
    state::with(
        ui,
        id,
        || false,
        |ui, open| {
            if Button::new()
                .label(DEMO_OPEN)
                .pressed(*open)
                .show(ui)
                .clicked()
            {
                *open = !*open;
            }
            if !*open {
                return;
            }
            let out = Float::new(DEMO_TITLE)
                .close_title(DEMO_CLOSE)
                .actions(|ui| {
                    Button::new().label(DEMO_RESET).kind(Kind::Ghost).show(ui);
                    Button::new().label(DEMO_APPLY).kind(Kind::Primary).show(ui);
                })
                .show(ui, |ui| {
                    ui.add(egui::Label::new(DEMO_BODY).selectable(false));
                });
            if out.close {
                *open = false;
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn panel(ui: &mut egui::Ui, closed: &mut u32) {
        let out = Float::new("Situations")
            .actions(|ui| {
                Button::new().label("Reset").kind(Kind::Ghost).show(ui);
                Button::new().label("Apply").show(ui);
            })
            .show(ui, |ui| {
                ui.label("The body");
            });
        if out.close {
            *closed += 1;
        }
    }

    fn boxed<S>(h: &egui_kittest::Harness<'_, S>) -> egui::Rect {
        let c = tokens::Colors::of(theme::Display::default());
        testing::rects(h)
            .into_iter()
            .find(|r| r.fill == c.raise2 && r.rect.width() > 300.0)
            .expect("the panel")
            .rect
    }

    #[test]
    fn the_panel_is_a_named_dialog_with_its_title_body_and_buttons() {
        let mut h = testing::harness_state(0_u32, panel);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Dialog, "Situations")
                .is_some()
        );
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(testing::text_colour(&h, "Situations"), Some(c.text));
        assert!(h.query_by_label("The body").is_some());
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Close")
                .is_some()
        );
    }

    #[test]
    fn the_panel_floats_bottom_right_in_its_width() {
        let mut h = testing::harness_state(0_u32, panel);
        h.run_steps(3);
        let rect = boxed(&h);
        testing::assert_close(rect.width(), WIDTH);
        testing::assert_close(rect.right(), testing::SIZE[0] - tokens::GAP_L);
        // To the pixel egui rounds the corner of an area to.
        let bottom = testing::SIZE[1] - BOTTOM;
        assert!((rect.bottom() - bottom).abs() <= 1.0, "{rect:?}");
        let close = h.get_by_role_and_label(egui::Role::Button, "Close").rect();
        testing::assert_close(close.right(), rect.right() - tokens::PAD_CARD);
        testing::assert_close(close.top(), rect.top() + tokens::GAP_L);
    }

    #[test]
    fn the_buttons_stand_against_the_right_edge_in_the_order_written() {
        let mut h = testing::harness_state(0_u32, panel);
        h.run_steps(4);
        let rect = boxed(&h);
        let reset = h.get_by_role_and_label(egui::Role::Button, "Reset").rect();
        let apply = h.get_by_role_and_label(egui::Role::Button, "Apply").rect();
        testing::assert_close(apply.right(), rect.right() - tokens::PAD_CARD);
        testing::assert_close(apply.left() - reset.right(), tokens::GAP_M);
        let body = h.get_by_label("The body").rect();
        testing::assert_close(reset.top() - body.bottom(), tokens::GAP_M);
        testing::assert_close(rect.bottom() - apply.bottom(), tokens::GAP_L);
    }

    #[test]
    fn the_close_button_reports_close_and_takes_its_title() {
        let mut h = testing::harness_state(0_u32, panel);
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::Button, "Close").click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
        let mut h = testing::harness_state(0_u32, |ui, closed| {
            let out = Float::new("Situations")
                .close_title("Close (Ctrl+Shift+D)")
                .show(ui, |_| {});
            if out.close {
                *closed += 1;
            }
        });
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::Button, "Close (Ctrl+Shift+D)")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn a_long_body_scrolls_inside_the_greatest_height() {
        let mut h = testing::harness(|ui| {
            Float::new("Situations").show(ui, |ui| {
                ui.allocate_space(egui::vec2(100.0, 2000.0));
            });
        });
        h.set_size(egui::vec2(800.0, 900.0));
        h.run_steps(4);
        let rect = boxed(&h);
        assert!(rect.height() <= MAX_H + 0.1, "{rect:?}");
        assert!(rect.height() > MAX_H - 40.0, "{rect:?}");
    }

    #[test]
    fn high_contrast_borders_the_panel() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let mut h = testing::harness_in(hc, |ui| {
            Float::new("Situations").show(ui, |_| {});
        });
        h.run_steps(3);
        let line = tokens::Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_opens_and_closes_the_panel() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::Dialog).count(), 0);
        h.get_by_label("Show the floating panel").click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::Dialog).count(), 1);
        h.get_by_role_and_label(egui::Role::Button, "Close (Ctrl+Shift+D)")
            .click();
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Dialog).count(), 0);
    }
}
