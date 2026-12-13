// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiBigPicture.vue`: the big picture of an install option. The drawing across the whole width, its
//! caption and "Full size" under it. A click asks to show it full size (`UiZoom`). The same drawing as `UiPicture`.
//!
//! Added: [`BigPicture::texture`] and [`BigPicture::paint`], as on the picture.

use super::icon::Icon;
use super::picture::{Art, Quality, Scene, SceneKind};
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Stroke, pos2, vec2};

crate::texts!(TEXTS {
    OPEN = "Open the picture full size";
    FULL_SIZE = "Full size";
});

/// The height of the drawing.
pub const ART_H: f32 = 290.0;
/// The text size of the caption in rem.
pub const CAPTION_REM: f32 = 0.9;
/// The text size of "Full size" in rem.
pub const FULL_SIZE_REM: f32 = 0.82;
/// The size of the icon before "Full size".
pub const ICON: f32 = 14.0;
/// The width of the focus ring.
pub const FOCUS: f32 = 2.0;
/// The line height of the app (`line-height` in `base.css`).
const LINE_HEIGHT: f32 = 1.35;

/// The big picture of an install option (`UiBigPicture`).
#[must_use]
pub struct BigPicture<'a> {
    scene: Scene,
    art: Art<'a>,
}

impl<'a> BigPicture<'a> {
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

    /// Paints the drawing with `paint` in place of the drawn scene.
    pub fn paint(mut self, paint: impl FnOnce(&egui::Painter, egui::Rect) + 'a) -> Self {
        self.art = Art::Paint(Box::new(paint));
        self
    }

    /// Draws the picture and returns its response: `clicked()` is the demo's `@zoom`.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let width = ui.available_width();
        let caption_font = tokens::regular(ui, tokens::rem(CAPTION_REM));
        let small_font = tokens::regular(ui, tokens::rem(FULL_SIZE_REM));
        let full_size = ui
            .painter()
            .layout_no_wrap(FULL_SIZE.to_owned(), small_font, c.muted);
        let end = ICON + tokens::GAP_S + full_size.size().x;
        let room = (width - 2.0 * tokens::GAP_L - end - tokens::GAP_M).max(0.0);
        let mut job = egui::text::LayoutJob::simple(
            self.scene.label.clone(),
            caption_font.clone(),
            c.text,
            room,
        );
        job.wrap.max_rows = 1;
        job.wrap.break_anywhere = true;
        let caption = ui.painter().layout_job(job);
        let line = caption.size().y.max(LINE_HEIGHT * caption_font.size);
        let height = ART_H + line + 2.0 * tokens::GAP_M;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
        let name = format!("{}. {OPEN}", self.scene.label);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
        if ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, tokens::R_CARD, c.raise2);
            let frame = egui::Rect::from_min_size(rect.min, vec2(width, ART_H));
            let painter = ui.painter().with_clip_rect(frame);
            self.art.draw(&self.scene, &painter, frame, frame);
            let mid = rect.bottom() - tokens::GAP_M - line / 2.0;
            ui.painter().galley(
                pos2(rect.left() + tokens::GAP_L, mid - caption.size().y / 2.0),
                caption,
                c.text,
            );
            let left = rect.right() - tokens::GAP_L - end;
            let square =
                egui::Rect::from_min_size(pos2(left, mid - ICON / 2.0), egui::Vec2::splat(ICON));
            Icon::new(IconName::Ext).color(c.muted).paint(ui, square);
            ui.painter().galley(
                pos2(left + ICON + tokens::GAP_S, mid - full_size.size().y / 2.0),
                full_size,
                c.muted,
            );
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::R_CARD,
                    Stroke::new(FOCUS, c.accent),
                    egui::StrokeKind::Outside,
                );
            }
        }
        response.on_hover_cursor(egui::CursorIcon::ZoomIn)
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Real lens view";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    BigPicture::new(SceneKind::Town, DEMO_LABEL)
        .look(true)
        .trees(true)
        .q(Quality::Balanced)
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    const NAME: &str = "Goodsprings. Open the picture full size";

    #[test]
    fn the_picture_is_a_button_across_the_width_with_its_caption_under_the_drawing() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            BigPicture::new(SceneKind::Town, "Goodsprings")
                .dc(true)
                .seed("b")
                .show(ui);
        });
        let button = testing::node(&h, egui::Role::Button, NAME).rect();
        assert!(button.width() > testing::SIZE[0] - 40.0);
        assert!(button.height() > ART_H + 2.0 * tokens::GAP_M);
        assert!(button.height() < ART_H + 2.0 * tokens::GAP_M + 30.0);
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .expect("the card");
        assert_eq!(card.corner_radius, egui::CornerRadius::from(tokens::R_CARD));
        assert_eq!(testing::text_colour(&h, "Goodsprings"), Some(c.text));
        assert_eq!(testing::text_colour(&h, FULL_SIZE), Some(c.muted));
        // The drawing is cut to its 290 px.
        assert!(
            h.output()
                .shapes
                .iter()
                .filter(|s| (s.clip_rect.height() - ART_H).abs() < 0.1)
                .count()
                > 10
        );
    }

    #[test]
    fn a_click_asks_for_the_full_size_and_focus_draws_the_accent_ring() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness_state(0_u32, |ui, zooms| {
            let scene = Scene::new(SceneKind::Dam, "Goodsprings").look(true);
            if BigPicture::of(scene)
                .trees(true)
                .q(Quality::High)
                .show(ui)
                .clicked()
            {
                *zooms += 1;
            }
        });
        testing::node(&h, egui::Role::Button, NAME).click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
        testing::node(&h, egui::Role::Button, NAME).focus();
        h.run_steps(2);
        assert!(
            testing::rects(&h).iter().any(
                |r| r.stroke.color == c.accent && (r.stroke.width - FOCUS).abs() < f32::EPSILON
            )
        );
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(*h.state(), 2);
    }

    #[test]
    fn the_app_can_show_a_real_picture_or_paint_the_drawing_itself() {
        let mut h = testing::harness_state(Vec::<egui::Rect>::new(), |ui, painted| {
            BigPicture::new(SceneKind::Town, "Painted")
                .paint(|painter, rect| {
                    painted.push(rect);
                    painter.rect_filled(rect, 0.0, egui::Color32::RED);
                })
                .show(ui);
        });
        h.run_steps(2);
        let last = *h.state().last().expect("the drawing was painted");
        testing::assert_close(last.height(), ART_H);
        assert!(testing::painted(&h, egui::Color32::RED));
        // A second picture would reach under the edge of the test window, which cuts it: it gets its own.
        let mut h = testing::harness(|ui| {
            BigPicture::new(SceneKind::Town, "Real")
                .texture(egui::TextureId::default(), vec2(640.0, 360.0))
                .show(ui);
        });
        h.run_steps(2);
        assert!(
            h.output().shapes.iter().any(|s| matches!(
                &s.shape,
                egui::Shape::Mesh(mesh) if mesh.vertices.len() == 4
                    && (s.clip_rect.height() - ART_H).abs() < 0.1
            )),
            "the picture is drawn in its frame"
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        let name = format!("{DEMO_LABEL}. {OPEN}");
        assert!(
            h.query_by_role_and_label(egui::Role::Button, &name)
                .is_some()
        );
    }
}
