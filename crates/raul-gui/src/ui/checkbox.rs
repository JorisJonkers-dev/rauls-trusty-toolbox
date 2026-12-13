// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiCheckbox.vue`: the one checkbox. Its model is on, off or mixed; a click on mixed ticks it. The
//! model is the switch's: a `bool`, or a [`Checked`] where it can be mixed.

use super::icon::Icon;
use super::state;
use super::switch::Checked;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

/// The side of the box.
pub const SIZE: f32 = 22.0;
/// The width of its border.
pub const BORDER: f32 = 1.5;
/// The side of the tick.
pub const TICK: f32 = 15.0;
/// The width and height of the dash of a mixed box.
pub const DASH: egui::Vec2 = egui::vec2(10.0, 2.0);

/// The `v-model` of the checkbox.
#[derive(Debug)]
enum Model<'a> {
    Bool(&'a mut bool),
    Tri(&'a mut Checked),
}

/// The one checkbox (`UiCheckbox`).
#[derive(Debug)]
#[must_use]
pub struct Checkbox<'a> {
    model: Model<'a>,
    label: String,
    dis: bool,
}

impl<'a> Checkbox<'a> {
    /// A checkbox over the page's `on` (the `v-model`), named `label` for assistive technology.
    pub fn new(on: &'a mut bool, label: impl Into<String>) -> Self {
        Self {
            model: Model::Bool(on),
            label: label.into(),
            dis: false,
        }
    }

    /// A checkbox over a model that can be mixed, named `label`.
    pub fn tri(checked: &'a mut Checked, label: impl Into<String>) -> Self {
        Self {
            model: Model::Tri(checked),
            label: label.into(),
            dis: false,
        }
    }

    /// `dis`: disabled.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// Draws the checkbox and returns its response: `changed()` is the `v-model` update.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let enabled = ui.is_enabled() && !self.dis;
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(egui::Vec2::splat(SIZE), sense);
        let mut on = match &self.model {
            Model::Bool(on) => Checked::from(**on),
            Model::Tri(checked) => **checked,
        };
        if response.clicked() {
            on = on.clicked();
            match self.model {
                Model::Bool(model) => *model = on == Checked::On,
                Model::Tri(model) => *model = on,
            }
            response.mark_changed();
        }
        let label = self.label;
        response.widget_info(|| match on {
            // A checkbox that says neither on nor off is reported as mixed.
            Checked::Mixed => egui::WidgetInfo::labeled(egui::Role::CheckBox, enabled, &label),
            _ => {
                egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on == Checked::On, &label)
            }
        });
        if ui.is_rect_visible(rect) {
            // A disabled button is the whole control at half opacity; a disabled `Ui` fades its painter itself.
            let opacity = if enabled || !ui.is_enabled() {
                1.0
            } else {
                tokens::DISABLED
            };
            let dim = |colour: Color32| tokens::faded(colour, opacity);
            let (fill, border) = if on == Checked::Off {
                (Color32::TRANSPARENT, c.ctl)
            } else {
                (c.accent, c.accent)
            };
            ui.painter().rect(
                rect,
                tokens::R_CHECK,
                dim(fill),
                Stroke::new(BORDER, dim(border)),
                egui::StrokeKind::Inside,
            );
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::R_CHECK,
                    Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
            match on {
                Checked::Off => {}
                Checked::On => Icon::new(IconName::Check)
                    .size(TICK)
                    .color(c.on_accent)
                    .opacity(opacity)
                    .paint(
                        ui,
                        egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(TICK)),
                    ),
                Checked::Mixed => {
                    ui.painter().rect_filled(
                        egui::Rect::from_center_size(rect.center(), DASH),
                        tokens::R_DASH,
                        dim(c.on_accent),
                    );
                }
            }
        }
        if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response.on_hover_cursor(egui::CursorIcon::NotAllowed)
        }
    }
}

crate::texts!(DEMO {
    DEMO_OFF = "Not ticked";
    DEMO_ON = "Ticked";
    DEMO_SOME = "Some";
    DEMO_DISABLED = "Disabled";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("checkbox-demo");
    state::with(
        ui,
        id,
        || (false, true, Checked::Mixed),
        |ui, (off, on, some)| {
            ui.horizontal(|ui| {
                Checkbox::new(off, DEMO_OFF).show(ui);
                Checkbox::new(on, DEMO_ON).show(ui);
                Checkbox::tri(some, DEMO_SOME).show(ui);
                let mut fixed = true;
                Checkbox::new(&mut fixed, DEMO_DISABLED).dis(true).show(ui);
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn toggled<S>(h: &egui_kittest::Harness<'_, S>, label: &str) -> Option<Toggled> {
        testing::node(h, egui::Role::CheckBox, label)
            .accesskit_node()
            .toggled()
    }

    #[test]
    fn a_click_reaches_the_page_and_the_tree_says_the_value() {
        let mut h = testing::harness_state((false, 0_u32), |ui, (on, changes)| {
            if Checkbox::new(on, "Some").show(ui).changed() {
                *changes += 1;
            }
        });
        assert_eq!(toggled(&h, "Some"), Some(Toggled::False));
        h.get_by_role_and_label(egui::Role::CheckBox, "Some")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), (true, 1));
        assert_eq!(toggled(&h, "Some"), Some(Toggled::True));
        h.get_by_role_and_label(egui::Role::CheckBox, "Some")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), (false, 2));
    }

    #[test]
    fn a_mixed_box_says_so_and_a_click_ticks_it() {
        let mut h = testing::harness_state(Checked::Mixed, |ui, on| {
            Checkbox::tri(on, "Some").show(ui);
        });
        assert_eq!(toggled(&h, "Some"), Some(Toggled::Mixed));
        h.get_by_role_and_label(egui::Role::CheckBox, "Some")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), Checked::On);
    }

    #[test]
    fn the_space_bar_ticks_the_focused_box() {
        let mut h = testing::harness_state(false, |ui, on| {
            Checkbox::new(on, "Some").show(ui);
        });
        h.get_by_role_and_label(egui::Role::CheckBox, "Some")
            .focus();
        h.run_steps(2);
        assert!(h.get_by_label("Some").is_focused());
        let c = tokens::Colors::of(theme::Display::default());
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        h.key_press(egui::Key::Space);
        h.run_steps(2);
        assert!(*h.state());
    }

    #[test]
    fn a_disabled_box_does_not_fire() {
        let mut h = testing::harness_state(false, |ui, on| {
            Checkbox::new(on, "Some").dis(true).show(ui);
        });
        let node = h.get_by_role_and_label(egui::Role::CheckBox, "Some");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(2);
        assert!(!*h.state());
    }

    #[test]
    fn the_box_has_its_size_and_the_fill_of_its_value() {
        let c = tokens::Colors::of(theme::Display::default());
        let border = |h: &egui_kittest::Harness<'_>| {
            testing::rects(h)
                .into_iter()
                .find(|r| (r.stroke.width - BORDER).abs() < f32::EPSILON)
                .map(|r| (r.fill, r.stroke.color, r.rect.size()))
        };
        let h = testing::harness(|ui| {
            let mut on = false;
            Checkbox::new(&mut on, "Some").show(ui);
        });
        let size = testing::node(&h, egui::Role::CheckBox, "Some")
            .rect()
            .size();
        testing::assert_close(size.x, SIZE);
        testing::assert_close(size.y, SIZE);
        assert_eq!(
            border(&h),
            Some((Color32::TRANSPARENT, c.ctl, egui::Vec2::splat(SIZE)))
        );
        let h = testing::harness(|ui| {
            let mut on = true;
            Checkbox::new(&mut on, "Some").show(ui);
        });
        assert_eq!(
            border(&h),
            Some((c.accent, c.accent, egui::Vec2::splat(SIZE)))
        );
        assert!(!testing::painted(&h, c.on_accent), "a tick, not a dash");
        let h = testing::harness(|ui| {
            let mut on = Checked::Mixed;
            Checkbox::tri(&mut on, "Some").show(ui);
        });
        assert_eq!(border(&h).map(|b| b.0), Some(c.accent));
        let dash = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.on_accent)
            .expect("the dash");
        testing::assert_close(dash.rect.width(), DASH.x);
        testing::assert_close(dash.rect.height(), DASH.y);
        let h = testing::harness(|ui| {
            let mut on = Checked::Mixed;
            Checkbox::tri(&mut on, "Some").dis(true).show(ui);
        });
        assert_eq!(
            border(&h).map(|b| b.0),
            Some(tokens::faded(c.accent, tokens::DISABLED))
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::CheckBox).count(), 4);
    }
}
