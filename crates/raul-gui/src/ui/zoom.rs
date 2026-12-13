// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiZoom.vue`: a picture shown full size over the dialog behind it, with its caption. A click anywhere,
//! or Escape, closes it. The same picture as `UiPicture`; zoom here means the whole window, not the pan of Side by
//! side.
//!
//! Added: [`Zoom::texture`] and [`Zoom::paint`], as on the picture.

use super::picture::{Art, Picture, Quality, Scene, SceneKind};
use super::tokens;
use eframe::egui::{self, vec2};

crate::texts!(TEXTS {
    CLOSE = "Close the full size picture";
});

/// The widest the card gets.
pub const MAX_W: f32 = 1100.0;
/// The room the card leaves to the edges of the window, both sides together.
pub const ROOM: f32 = 48.0;
/// How much of the sunk colour the veil behind the card is, in percent.
pub const SCRIM: f32 = 82.0;
/// The line height of the app (`line-height` in `base.css`).
const LINE_HEIGHT: f32 = 1.35;

/// What a [`Zoom`] reports.
#[derive(Debug, Clone)]
pub struct ZoomOutput {
    /// The response of the card that holds the picture.
    pub response: egui::Response,
    /// `@close`: a click anywhere, or Escape.
    pub close: bool,
}

/// A picture shown full size (`UiZoom`).
#[must_use]
pub struct Zoom<'a> {
    scene: Scene,
    art: Art<'a>,
}

/// The width of the card in a window of `screen`: as wide as the demo says, and never so high that it leaves the
/// window.
fn card_width(screen: egui::Vec2, caption: f32) -> f32 {
    let wanted = MAX_W.min(screen.x - ROOM);
    let fixed = 2.0 * tokens::GAP_L + super::picture::GAP + caption;
    let fits = (screen.y - ROOM - fixed) * 16.0 / 9.0 + 2.0 * tokens::GAP_L;
    wanted.min(fits).max(0.0)
}

impl<'a> Zoom<'a> {
    /// The picture of a `kind` of place, which is called `label` and has it as its caption.
    pub fn new(kind: SceneKind, label: impl Into<String>) -> Self {
        Self::of(Scene::new(kind, label))
    }

    /// The picture of `scene`.
    pub fn of(scene: Scene) -> Self {
        Self {
            scene,
            art: Art::Scene,
        }
    }

    /// `dc`: the Capital Wasteland look.
    pub fn dc(mut self, dc: bool) -> Self {
        self.scene.dc = dc;
        self
    }

    /// `trees`: lush trees in place of dry brush.
    pub fn trees(mut self, trees: bool) -> Self {
        self.scene.trees = trees;
        self
    }

    /// `look`: the richer look.
    pub fn look(mut self, look: bool) -> Self {
        self.scene.look = look;
        self
    }

    /// `q`: the LOD quality.
    pub fn q(mut self, q: impl Into<Option<Quality>>) -> Self {
        self.scene.q = q.into();
        self
    }

    /// `seed`: what tells two pictures of one kind apart.
    pub fn seed(mut self, seed: impl Into<String>) -> Self {
        self.scene.seed = Some(seed.into());
        self
    }

    /// Shows a real picture of `size` in place of the drawn scene.
    pub fn texture(mut self, texture: impl Into<egui::TextureId>, size: egui::Vec2) -> Self {
        self.art = Art::Texture(texture.into(), size);
        self
    }

    /// Paints the frame with `paint` in place of the drawn scene.
    pub fn paint(mut self, paint: impl FnOnce(&egui::Painter, egui::Rect) + 'a) -> Self {
        self.art = Art::Paint(Box::new(paint));
        self
    }

    /// Draws the picture over everything else and says whether it was closed.
    pub fn show(self, ui: &mut egui::Ui) -> ZoomOutput {
        let ctx = ui.ctx().clone();
        let screen = ctx.content_rect();
        let id = ui.scope_id().with("zoom");
        // Escape closes the picture only, not the dialog under it: the key is taken here.
        let escape = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let area = egui::Area::new(id)
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .constrain(false)
            .fade_in(false);
        area.show(&ctx, |ui| {
            let c = tokens::colors(ui);
            let scrim = ui.allocate_rect(screen, egui::Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, tokens::alpha(c.sunk, SCRIM));
            let caption = LINE_HEIGHT * tokens::FS * tokens::text_scale(ui.ctx());
            let width = card_width(screen.size(), caption);
            let inner = (width - 2.0 * tokens::GAP_L).max(0.0);
            let height = 2.0 * tokens::GAP_L + inner * 9.0 / 16.0 + super::picture::GAP + caption;
            let card = egui::Rect::from_center_size(screen.center(), vec2(width, height));
            let response = ui
                .interact(card, id.with("card"), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::ZoomOut);
            let name = format!("{}. {CLOSE}", self.scene.label);
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            ui.painter()
                .add(tokens::shadow_float(&c).as_shape(card, tokens::R_CARD));
            ui.painter().rect_filled(card, tokens::R_CARD, c.raise);
            if response.has_focus() {
                ui.painter().rect_stroke(
                    card.expand(tokens::FOCUS_OFFSET),
                    tokens::R_CARD,
                    egui::Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(card.shrink(tokens::GAP_L))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            let label = self.scene.label.clone();
            Picture::of(self.scene)
                .caption(label)
                .art(self.art)
                .show(&mut child);
            ZoomOutput {
                close: escape || scrim.clicked() || response.clicked(),
                response,
            }
        })
        .inner
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Real lens view";
    DEMO_OPEN = "Show the picture full size";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::Button;
    let id = ui.scope_id().with("zoom-demo");
    super::state::with(
        ui,
        id,
        || false,
        |ui, open| {
            if Button::new().label(DEMO_OPEN).show(ui).clicked() {
                *open = true;
            }
            if *open {
                let out = Zoom::new(SceneKind::Town, DEMO_LABEL)
                    .look(true)
                    .trees(true)
                    .q(Quality::High)
                    .show(ui);
                if out.close {
                    *open = false;
                }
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

    const NAME: &str = "Goodsprings. Close the full size picture";

    fn shown(ui: &mut egui::Ui, closes: &mut u32) {
        let out = Zoom::new(SceneKind::Town, "Goodsprings")
            .dc(false)
            .seed("a")
            .show(ui);
        if out.close {
            *closes += 1;
        }
    }

    #[test]
    fn the_card_is_as_wide_as_the_window_allows_and_never_leaves_it() {
        // A wide window: the widest card.
        testing::assert_close(card_width(vec2(3000.0, 2000.0), 18.0), MAX_W);
        // A narrow one: the window less the room at the sides.
        testing::assert_close(card_width(vec2(800.0, 2000.0), 18.0), 800.0 - ROOM);
        // A low one: the picture is as high as the window lets it be.
        let low = card_width(vec2(800.0, 300.0), 18.0);
        let height = 2.0 * tokens::GAP_L + (low - 2.0 * tokens::GAP_L) * 9.0 / 16.0 + 6.0 + 18.0;
        testing::assert_close(height, 300.0 - ROOM);
        testing::assert_close(card_width(vec2(10.0, 10.0), 18.0), 0.0);
    }

    #[test]
    fn the_picture_sits_on_a_card_in_the_middle_over_a_veil() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness_state(0_u32, shown);
        let card = testing::node(&h, egui::Role::Button, NAME).rect();
        let [width, height] = testing::SIZE;
        testing::assert_close(card.center().x, width / 2.0);
        testing::assert_close(card.center().y, height / 2.0);
        assert!(card.width() <= width - ROOM + 0.1 && card.height() <= height - ROOM + 0.1);
        assert!(testing::painted(&h, tokens::alpha(c.sunk, SCRIM)));
        assert!(testing::painted(&h, c.raise));
        let picture = testing::node(&h, egui::Role::Image, "Goodsprings").rect();
        testing::assert_close(picture.left(), card.left() + tokens::GAP_L);
        testing::assert_close(picture.top(), card.top() + tokens::GAP_L);
        testing::assert_close(picture.right(), card.right() - tokens::GAP_L);
        let caption = testing::node(&h, egui::Role::Label, "Goodsprings").rect();
        assert!(card.contains_rect(caption));
        assert_eq!(*h.state(), 0);
    }

    #[test]
    fn a_click_on_the_card_or_beside_it_and_escape_close_it() {
        let mut h = testing::harness_state(0_u32, shown);
        testing::node(&h, egui::Role::Button, NAME).click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
        let beside = egui::pos2(6.0, 6.0);
        h.hover_at(beside);
        h.drag_at(beside);
        h.drop_at(beside);
        h.run_steps(2);
        assert_eq!(*h.state(), 2);
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(*h.state(), 3);
        testing::node(&h, egui::Role::Button, NAME).focus();
        h.run_steps(2);
        let c = tokens::Colors::of(theme::Display::default());
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
    }

    #[test]
    fn the_app_can_show_a_real_picture_or_paint_the_frame_itself() {
        let mut h = testing::harness_state(0_u32, |ui, painted| {
            Zoom::of(Scene::new(SceneKind::Dam, "Dam").look(true))
                .trees(true)
                .q(Quality::High)
                .paint(|painter, rect| {
                    *painted += 1;
                    painter.rect_filled(rect, 0.0, egui::Color32::RED);
                })
                .show(ui);
        });
        h.run_steps(2);
        assert!(*h.state() > 0);
        assert!(testing::painted(&h, egui::Color32::RED));
        let mut h = testing::harness(|ui| {
            Zoom::new(SceneKind::Dam, "Dam")
                .texture(egui::TextureId::default(), vec2(640.0, 360.0))
                .show(ui);
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Image, "Dam")
                .is_some()
        );
    }

    #[test]
    fn the_demo_opens_the_picture_and_a_click_closes_it() {
        let mut h = testing::harness(demo);
        let name = format!("{DEMO_LABEL}. {CLOSE}");
        assert!(
            h.query_by_role_and_label(egui::Role::Button, &name)
                .is_none()
        );
        testing::node(&h, egui::Role::Button, DEMO_OPEN).click();
        h.run_steps(3);
        testing::node(&h, egui::Role::Button, &name).click();
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, &name)
                .is_none()
        );
    }
}
