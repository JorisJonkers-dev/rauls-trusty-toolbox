// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiOption.vue`: one option of an installer, a radio (pick one) or a checkbox (pick any), a picture
//! of it, its name, why it is chosen and where the choice comes from. A locked option cannot be changed. The
//! picture is drawn from `hue`, so each option has its own colour until the mod's real pictures are shown.
//!
//! `clicked()` of the response is the demo's `pick`; as in the demo a locked option reports it too, and the page
//! leaves its choice as it is. The component is named after the demo's, so the standard `Option` is `Maybe` here.

use super::icon::Icon;
use super::tag::Tag;
use super::tokens;
use super::types::{IconName, Tone};
use eframe::egui::{self, Color32, Stroke};
use std::option::Option as Maybe;
use std::sync::Arc;

/// `kind`: how many of the options of a group can be picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Pick one: a radio.
    One,
    /// Pick any: a checkbox.
    Many,
}

/// The least height of an option.
pub const MIN_H: f32 = 44.0;
/// The width of the mark's column.
pub const MARK_COL: f32 = 22.0;
/// The side of the mark.
pub const MARK: f32 = 18.0;
/// The width of the border of an empty mark.
pub const MARK_BORDER: f32 = 2.0;
/// The size of the check in the mark and of the lock after the name.
pub const SMALL_ICON: f32 = 12.0;
/// The size of the picture.
pub const THUMB: egui::Vec2 = egui::vec2(36.0, 28.0);
/// The least and the most width of the name's column.
pub const NAME_W: (f32, f32) = (120.0, 200.0);
/// The width of the tag's column.
pub const TAG_COL: f32 = 120.0;
/// The opacity of a locked option.
pub const LOCK_OPACITY: f32 = 0.8;
/// How many straight pieces draw one corner of the picture.
const CORNER_STEPS: usize = 4;

/// One option of an installer (`UiOption`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Option {
    kind: Kind,
    on: bool,
    name: String,
    hue: f32,
    why: Maybe<String>,
    tag: Maybe<String>,
    lock: bool,
}

/// CSS `hsl(hue, saturation%, lightness%)` as a colour.
#[allow(clippy::many_single_char_names)]
fn hsl(hue: f32, saturation: f32, lightness: f32) -> Color32 {
    let (s, l) = (saturation / 100.0, lightness / 100.0);
    let chroma = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let sixth = hue.rem_euclid(360.0) / 60.0;
    let second = chroma * (1.0 - (sixth % 2.0 - 1.0).abs());
    let (r, g, b) = match sixth as u8 {
        0 => (chroma, second, 0.0),
        1 => (second, chroma, 0.0),
        2 => (0.0, chroma, second),
        3 => (0.0, second, chroma),
        4 => (second, 0.0, chroma),
        _ => (chroma, 0.0, second),
    };
    let base = l - chroma / 2.0;
    let byte = |v: f32| ((v + base) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(byte(r), byte(g), byte(b))
}

/// The two colours of the picture of `hue`: `linear-gradient(135deg, hsl(hue,40%,35%), hsl(hue+60,45%,22%))`.
fn thumb_colours(hue: f32) -> (Color32, Color32) {
    (hsl(hue, 40.0, 35.0), hsl(hue + 60.0, 45.0, 22.0))
}

/// The picture: a rounded rectangle filled with the gradient from its top left to its bottom right.
fn thumb(rect: egui::Rect, radius: f32, from: Color32, to: Color32, opacity: f32) -> egui::Mesh {
    let run = (rect.width() + rect.height()) * std::f32::consts::FRAC_1_SQRT_2;
    let colour = |p: egui::Pos2| {
        let along = (p - rect.center()).dot(egui::Vec2::splat(std::f32::consts::FRAC_1_SQRT_2));
        let t = (along / run + 0.5).clamp(0.0, 1.0);
        from.lerp_to_gamma(to, t).gamma_multiply(opacity)
    };
    let inner = rect.shrink(radius);
    // The corners in the order of the outline, each with the angle its arc starts at.
    let corners = [
        (inner.right_top(), -std::f32::consts::FRAC_PI_2),
        (inner.right_bottom(), 0.0),
        (inner.left_bottom(), std::f32::consts::FRAC_PI_2),
        (inner.left_top(), std::f32::consts::PI),
    ];
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.center(), colour(rect.center()));
    for (centre, start) in corners {
        for step in 0..=CORNER_STEPS {
            let angle = start + std::f32::consts::FRAC_PI_2 * step as f32 / CORNER_STEPS as f32;
            let p = centre + radius * egui::vec2(angle.cos(), angle.sin());
            mesh.colored_vertex(p, colour(p));
        }
    }
    let outline = (4 * (CORNER_STEPS + 1)) as u32;
    for i in 0..outline {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % outline);
    }
    mesh
}

/// `text` on one line, cut with an ellipsis where it is wider than `width`.
fn elided(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// The width of the name's column in a row whose content is `inner` wide: it grows from its least to its most
/// width before the reason gets any room.
fn name_width(inner: f32) -> f32 {
    let fixed = MARK_COL + THUMB.x + TAG_COL + 4.0 * tokens::GAP_L;
    (inner - fixed).clamp(NAME_W.0, NAME_W.1)
}

impl Option {
    /// The option `name` of a group of `kind`, picked or not (`on`), with the picture of `hue`.
    pub fn new(kind: Kind, on: bool, name: impl Into<String>, hue: f32) -> Self {
        Self {
            kind,
            on,
            name: name.into(),
            hue,
            why: None,
            tag: None,
            lock: false,
        }
    }

    /// `why`: why the option is chosen.
    pub fn why(mut self, why: impl Into<String>) -> Self {
        self.why = Some(why.into());
        self
    }

    /// `tag`: who chose it (WSG, Recommended, Required); shown while the option is picked.
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// `lock`: the option cannot be changed.
    pub fn lock(mut self, lock: bool) -> Self {
        self.lock = lock;
        self
    }

    /// Draws the option over the width of the room and returns its response: `clicked()` is the demo's `pick`.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let opacity = if self.lock { LOCK_OPACITY } else { 1.0 };
        let dim = |colour: Color32| tokens::faded(colour, opacity);
        let width = ui.available_width();
        let inner = width - 2.0 * tokens::GAP_M;
        let name_w = name_width(inner);
        let fixed = MARK_COL + THUMB.x + name_w + TAG_COL + 4.0 * tokens::GAP_L;
        let why_w = (inner - fixed).max(0.0);
        let font = tokens::regular(ui, tokens::FS);
        let lock_w = if self.lock { SMALL_ICON } else { 0.0 };
        let name = ui.painter().layout(
            self.name.clone(),
            font.clone(),
            dim(c.text),
            (name_w - lock_w).max(0.0),
        );
        let why = self
            .why
            .as_ref()
            .filter(|why| !why.is_empty())
            .map(|why| elided(ui, why, font, dim(c.muted), why_w));
        let height = name.size().y.max(MIN_H);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
        let role = match self.kind {
            Kind::One => egui::Role::RadioButton,
            Kind::Many => egui::Role::CheckBox,
        };
        response.widget_info(|| egui::WidgetInfo::selected(role, true, self.on, &self.name));
        if let Some(why) = self.why.as_ref().filter(|why| !why.is_empty()) {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(why.clone()));
        }
        if ui.is_rect_visible(rect) {
            if response.hovered() {
                ui.painter().rect_filled(rect, 0.0, c.hover);
            }
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0, dim(c.line)),
            );
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    0.0,
                    Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
            let mid = rect.center().y;
            let mut x = rect.left() + tokens::GAP_M;
            let mark =
                egui::Rect::from_min_size(egui::pos2(x, mid - MARK / 2.0), egui::Vec2::splat(MARK));
            let radius = match self.kind {
                Kind::One => MARK / 2.0,
                Kind::Many => tokens::R_THUMB,
            };
            if self.on {
                ui.painter().rect_filled(mark, radius, dim(c.accent));
                Icon::new(IconName::Check)
                    .color(c.on_accent)
                    .opacity(opacity)
                    .paint(
                        ui,
                        egui::Rect::from_center_size(mark.center(), egui::Vec2::splat(SMALL_ICON)),
                    );
            } else {
                ui.painter().rect_stroke(
                    mark,
                    radius,
                    Stroke::new(MARK_BORDER, dim(c.muted)),
                    egui::StrokeKind::Inside,
                );
            }
            x += MARK_COL + tokens::GAP_L;
            let picture = egui::Rect::from_min_size(egui::pos2(x, mid - THUMB.y / 2.0), THUMB);
            let (from, to) = thumb_colours(self.hue);
            ui.painter().add(egui::Shape::mesh(thumb(
                picture,
                tokens::R_THUMB,
                from,
                to,
                opacity,
            )));
            x += THUMB.x + tokens::GAP_L;
            let after_name = x + name.size().x;
            ui.painter()
                .galley(egui::pos2(x, mid - name.size().y / 2.0), name, dim(c.text));
            if self.lock {
                Icon::new(IconName::Lock)
                    .tone(Tone::Muted)
                    .opacity(opacity)
                    .paint(
                        ui,
                        egui::Rect::from_min_size(
                            egui::pos2(after_name, mid - SMALL_ICON / 2.0),
                            egui::Vec2::splat(SMALL_ICON),
                        ),
                    );
            }
            x += name_w + tokens::GAP_L;
            if let Some(why) = why {
                ui.painter()
                    .galley(egui::pos2(x, mid - why.size().y / 2.0), why, dim(c.muted));
            }
            x += why_w + tokens::GAP_L;
            if let Some(tag) = self.tag.as_ref().filter(|_| self.on) {
                let room = egui::Rect::from_min_max(
                    egui::pos2(x, rect.top()),
                    egui::pos2(x + TAG_COL, rect.bottom()),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(room)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                child.multiply_opacity(opacity);
                Tag::new(tag.clone()).show(&mut child);
            }
        }
        let response = if self.lock {
            response
        } else {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        };
        match self.why.filter(|why| !why.is_empty()) {
            Some(why) => response.on_hover_text(why),
            None => response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_CLASSIC = "Classic";
    DEMO_CLASSIC_WHY = "Matches the stock sights";
    DEMO_WSG = "WSG";
    DEMO_MODERN = "Modern";
    DEMO_CORE = "Core files";
    DEMO_CORE_WHY = "The mod does not work without it";
    DEMO_REQUIRED = "Required";
    DEMO_EXTRA = "Extra sounds";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let key = ui.scope_id().with("option-demo");
    super::state::with(
        ui,
        key,
        || (true, false),
        |ui, (classic, extra)| {
            let first = Option::new(Kind::One, *classic, DEMO_CLASSIC, 40.0)
                .why(DEMO_CLASSIC_WHY)
                .tag(DEMO_WSG)
                .show(ui);
            if first.clicked() {
                *classic = true;
            }
            if Option::new(Kind::One, !*classic, DEMO_MODERN, 200.0)
                .show(ui)
                .clicked()
            {
                *classic = false;
            }
            Option::new(Kind::Many, true, DEMO_CORE, 120.0)
                .why(DEMO_CORE_WHY)
                .tag(DEMO_REQUIRED)
                .lock(true)
                .show(ui);
            if Option::new(Kind::Many, *extra, DEMO_EXTRA, 300.0)
                .show(ui)
                .clicked()
            {
                *extra = !*extra;
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> tokens::Colors {
        tokens::Colors::of(theme::Display::default())
    }

    #[test]
    fn hsl_follows_the_css() {
        assert_eq!(hsl(0.0, 100.0, 50.0), Color32::from_rgb(255, 0, 0));
        assert_eq!(hsl(120.0, 100.0, 50.0), Color32::from_rgb(0, 255, 0));
        assert_eq!(hsl(240.0, 100.0, 50.0), Color32::from_rgb(0, 0, 255));
        assert_eq!(hsl(60.0, 100.0, 50.0), Color32::from_rgb(255, 255, 0));
        assert_eq!(hsl(180.0, 100.0, 50.0), Color32::from_rgb(0, 255, 255));
        assert_eq!(hsl(300.0, 100.0, 50.0), Color32::from_rgb(255, 0, 255));
        assert_eq!(hsl(420.0, 100.0, 50.0), hsl(60.0, 100.0, 50.0));
        assert_eq!(hsl(77.0, 0.0, 100.0), Color32::WHITE);
        assert_eq!(hsl(77.0, 0.0, 0.0), Color32::BLACK);
        // hsl(40, 40%, 35%) is rgb(125, 101, 54).
        assert_eq!(thumb_colours(40.0).0, Color32::from_rgb(125, 101, 54));
        assert_ne!(thumb_colours(40.0), thumb_colours(200.0));
    }

    #[test]
    fn the_picture_is_a_rounded_gradient_from_its_first_colour_to_its_second() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), THUMB);
        let (from, to) = (Color32::from_rgb(200, 0, 0), Color32::from_rgb(0, 0, 200));
        let mesh = thumb(rect, tokens::R_THUMB, from, to, 1.0);
        assert!(mesh.is_valid());
        assert_eq!(mesh.vertices.len(), 1 + 4 * (CORNER_STEPS + 1));
        assert_eq!(mesh.indices.len(), 3 * 4 * (CORNER_STEPS + 1));
        assert!(
            mesh.vertices
                .iter()
                .all(|v| rect.expand(0.01).contains(v.pos))
        );
        let nearest = |to: egui::Pos2| {
            mesh.vertices
                .iter()
                .skip(1)
                .min_by(|a, b| a.pos.distance(to).total_cmp(&b.pos.distance(to)))
                .expect("the outline")
                .color
        };
        assert!(nearest(rect.left_top()).r() > 150, "red at the top left");
        assert!(
            nearest(rect.right_bottom()).b() > 150,
            "blue at the bottom right"
        );
        let faded = thumb(rect, tokens::R_THUMB, from, to, 0.5);
        assert!(faded.vertices[0].color.a() < 255);
    }

    #[test]
    fn the_name_column_grows_to_its_most_before_the_reason_gets_room() {
        let fixed = MARK_COL + THUMB.x + TAG_COL + 4.0 * tokens::GAP_L;
        testing::assert_close(name_width(100.0), NAME_W.0);
        testing::assert_close(name_width(fixed + 150.0), 150.0);
        testing::assert_close(name_width(2000.0), NAME_W.1);
    }

    #[test]
    fn an_option_is_a_radio_or_a_checkbox_and_a_click_or_a_key_picks_it() {
        use egui::accesskit::Toggled;
        let mut h = testing::harness_state(Vec::<&str>::new(), |ui, picked| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if Option::new(Kind::One, true, "Classic", 40.0)
                .why("Matches the stock sights")
                .tag("WSG")
                .show(ui)
                .clicked()
            {
                picked.push("classic");
            }
            if Option::new(Kind::One, false, "Modern", 200.0)
                .tag("Hidden while off")
                .show(ui)
                .clicked()
            {
                picked.push("modern");
            }
            if Option::new(Kind::Many, true, "Core files", 120.0)
                .lock(true)
                .show(ui)
                .clicked()
            {
                picked.push("core");
            }
        });
        let classic = testing::node(&h, egui::Role::RadioButton, "Classic");
        assert_eq!(classic.accesskit_node().toggled(), Some(Toggled::True));
        assert_eq!(
            classic.accesskit_node().description().as_deref(),
            Some("Matches the stock sights")
        );
        testing::assert_close(classic.rect().height(), MIN_H);
        let modern = testing::node(&h, egui::Role::RadioButton, "Modern");
        assert_eq!(modern.accesskit_node().toggled(), Some(Toggled::False));
        testing::assert_close(modern.rect().top(), classic.rect().bottom());
        assert!(h.query_by_label("WSG").is_some());
        assert!(h.query_by_label("Hidden while off").is_none());
        modern.click();
        h.run_steps(2);
        let core = testing::node(&h, egui::Role::CheckBox, "Core files");
        assert_eq!(core.accesskit_node().toggled(), Some(Toggled::True));
        core.click();
        h.run_steps(2);
        testing::node(&h, egui::Role::RadioButton, "Classic").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        h.key_press(egui::Key::Space);
        h.run_steps(2);
        assert_eq!(*h.state(), ["modern", "core", "classic", "classic"]);
        let c = colours();
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
    }

    #[test]
    fn the_mark_the_words_and_the_tag_are_painted_from_the_tokens() {
        let c = colours();
        let mut h = testing::harness(|ui| {
            Option::new(Kind::One, true, "Classic", 40.0)
                .why("Matches the stock sights")
                .tag("WSG")
                .show(ui);
            Option::new(Kind::Many, false, "Extra sounds", 300.0).show(ui);
        });
        let marks: Vec<_> = testing::rects(&h)
            .into_iter()
            .filter(|r| (r.rect.width() - MARK).abs() < 0.1 && (r.rect.height() - MARK).abs() < 0.1)
            .collect();
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0].fill, c.accent);
        assert_eq!(marks[0].corner_radius, egui::CornerRadius::from(MARK / 2.0));
        assert_eq!(marks[1].stroke, Stroke::new(MARK_BORDER, c.muted));
        assert_eq!(
            marks[1].corner_radius,
            egui::CornerRadius::from(tokens::R_THUMB)
        );
        assert_eq!(testing::text_colour(&h, "Classic"), Some(c.text));
        assert_eq!(
            testing::text_colour(&h, "Matches the stock sights"),
            Some(c.muted)
        );
        let row = testing::node(&h, egui::Role::RadioButton, "Classic").rect();
        let tag = h.get_by_label("WSG").rect();
        testing::assert_close(row.right() - tag.left(), tokens::GAP_M + TAG_COL);
        testing::node(&h, egui::Role::CheckBox, "Extra sounds").hover();
        h.run_steps(2);
        assert!(testing::painted(&h, c.hover));
    }

    #[test]
    fn a_locked_option_is_faded_and_shows_the_lock() {
        let c = colours();
        let h = testing::harness(|ui| {
            Option::new(Kind::Many, true, "Core files", 120.0)
                .why("The mod does not work without it")
                .lock(true)
                .show(ui);
        });
        assert_eq!(
            testing::text_colour(&h, "Core files"),
            Some(tokens::faded(c.text, LOCK_OPACITY))
        );
        assert!(testing::painted(&h, tokens::faded(c.accent, LOCK_OPACITY)));
    }

    #[test]
    fn the_demo_draws_and_its_radios_move() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        testing::node(&h, egui::Role::RadioButton, DEMO_MODERN).click();
        h.run_steps(3);
        assert!(h.query_by_label(DEMO_WSG).is_none(), "Classic is off now");
        testing::node(&h, egui::Role::CheckBox, DEMO_EXTRA).click();
        testing::node(&h, egui::Role::RadioButton, DEMO_CLASSIC).click();
        h.run_steps(3);
        assert!(h.query_by_label(DEMO_WSG).is_some());
    }
}
