// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiLodHero.vue`: the LOD picture. Near objects at full detail on the left, the far view on the right,
//! coloured by the LOD state (it matches your mods, it is not built, it is building, it is out of date) and denser
//! with a higher quality. The card holds the picture on the left. On the right, from top to bottom: `head` with the
//! `chip` slot beside it, `sub`, `facts` in two columns, the default slot (a running job's bar) and the `actions`
//! slot (the buttons, in one row under a line).

use super::empty::{draw_slot, kept_size};
use super::picture::{Quality, path};
use super::tokens::{self, Colors};
use eframe::egui::{self, Color32, Pos2, Stroke, pos2, vec2};

crate::texts!(TEXTS {
    ART = "Near objects at full detail on the left, the LOD on the right";
    NEAR = "Near \u{b7} full detail";
    LOD_OK = "LOD \u{b7} matches your mods";
    LOD_NEVER = "LOD \u{b7} not built";
    LOD_BUILDING = "LOD \u{b7} building";
    LOD_STALE = "LOD \u{b7} out of date";
    NO_LOD = "No LOD yet";
});

/// The width of the grid the picture is drawn on.
pub const ART_W: f32 = 560.0;
/// The height of the grid the picture is drawn on.
pub const ART_H: f32 = 140.0;
/// The gap between the picture and the side, and between the two columns of facts.
pub const GAP: f32 = 16.0;
/// The share of the width the picture takes against the side's one.
pub const ART_SHARE: f32 = 1.3;
/// The text size of the head.
pub const HEAD: f32 = 15.0;
/// The text size of the label of a fact, and of the words in the picture.
pub const SMALL: f32 = 12.0;

/// `st`: the state of the LOD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LodState {
    /// It matches your mods.
    Ok,
    /// It was never built.
    Never,
    /// It is being built.
    Building,
    /// It is out of date.
    Stale,
}

impl LodState {
    /// The colour of the far view.
    pub fn color(self, c: &Colors) -> Color32 {
        match self {
            LodState::Ok => c.accent,
            LodState::Never => c.ctl,
            LodState::Building => c.info,
            LodState::Stale => c.warn,
        }
    }

    /// The words over the far view.
    pub fn title(self) -> &'static str {
        match self {
            LodState::Ok => LOD_OK,
            LodState::Never => LOD_NEVER,
            LodState::Building => LOD_BUILDING,
            LodState::Stale => LOD_STALE,
        }
    }
}

type Slot<'a> = Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>;

/// The LOD picture and what is known of the build (`UiLodHero`).
#[must_use]
pub struct LodHero<'a> {
    st: LodState,
    q: Quality,
    head: Option<String>,
    sub: Option<String>,
    facts: Vec<(String, String)>,
    chip: Slot<'a>,
    actions: Slot<'a>,
}

/// The far trees: more of them with a higher quality.
fn trees(q: Quality) -> Vec<String> {
    let count = q.far() * 3;
    (0..count)
        .map(|i| {
            let x = 306.0 + i as f32 * (210.0 / count as f32);
            let step = i % 3;
            format!(
                "M{x} 118 v-{} M{} {} l3 -4 l3 4",
                6 + step * 2,
                x - 3.0,
                113 - step
            )
        })
        .collect()
}

/// The lines of the picture on its grid: each with its colour, its width and whether it is dashed.
fn lines(st: LodState, q: Quality, c: &Colors) -> Vec<(Vec<Pos2>, Color32, f32, bool)> {
    let mut out = Vec::new();
    let mut add = |d: &str, colour: Color32, width: f32, dashed: bool| {
        for (mut points, closed) in path(d) {
            if closed && let Some(first) = points.first().copied() {
                points.push(first);
            }
            out.push((points, colour, width, dashed));
        }
    };
    for near in [
        "M40 86v18M40 104l-7 14M40 104l7 14M40 92l12-4M40 92l-9 6M54 86l10-3",
        "M86 118V80M78 92c0-8 16-8 16 0M78 92v-8M94 92v-8",
        "M124 118V90L156 66 188 90V118M142 118v-18h14v18M166 92h12v10h-12z",
    ] {
        add(near, c.text, 2.0, false);
    }
    add("M276 32V128", tokens::alpha(c.text, 70.0), 1.0, true);
    let far = st.color(c);
    if st == LodState::Never {
        add("M300 118 L540 118", far, 2.0, true);
    } else {
        for d in [
            "M300 118 L330 84 L372 84 L396 118",
            "M412 118 v-26 h12 v-10 h10 v36 M440 118 v-22 h12 v22",
            "M462 118 q18 -22 36 0 q16 -16 30 0",
        ] {
            add(d, far, 2.0, false);
        }
        for tree in trees(q) {
            add(&tree, tokens::alpha(far, 80.0), 2.0, false);
        }
    }
    add("M14 120H546", c.line, 2.0, false);
    out
}

impl<'a> LodHero<'a> {
    /// The picture of a LOD in state `st`, built at quality `q`.
    pub fn new(st: LodState, q: Quality) -> Self {
        Self {
            st,
            q,
            head: None,
            sub: None,
            facts: Vec::new(),
            chip: None,
            actions: None,
        }
    }

    /// `head`: the bold line beside the picture.
    pub fn head(mut self, head: impl Into<String>) -> Self {
        self.head = Some(head.into());
        self
    }

    /// `sub`: a line of explanation, only when the chip does not say it all.
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// `facts`: what is known of the build, as label and value pairs in two columns.
    pub fn facts(mut self, facts: Vec<(String, String)>) -> Self {
        self.facts = facts;
        self
    }

    /// The `chip` slot: the state as a chip, beside the head.
    pub fn chip(mut self, chip: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.chip = Some(Box::new(chip));
        self
    }

    /// The `actions` slot: the buttons, in one row under a line.
    pub fn actions(mut self, actions: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Draws the card and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.draw(ui, None)
    }

    /// [`LodHero::show`] with the default slot: what sits under the facts (a running job's bar).
    pub fn show_with(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(self, ui: &mut egui::Ui, slot: Slot<'_>) -> egui::Response {
        let c = tokens::colors(ui);
        let width = ui.available_width();
        let inner = (width - 2.0 * tokens::PAD_CARD - GAP).max(0.0);
        let side_width = inner / (ART_SHARE + 1.0);
        let art_width = inner - side_width;
        let scale = art_width / ART_W;
        let art_height = ART_H * scale;
        let id = ui.next_auto_id();
        let side_key = id.with("side");
        let side_height = kept_size(ui.ctx(), side_key).y;
        let height = art_height.max(side_height) + 2.0 * tokens::PAD_CARD;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
        ui.painter().rect_filled(rect, tokens::R_ROW, c.raise);
        if c.high_contrast {
            ui.painter().rect_stroke(
                rect,
                tokens::R_ROW,
                Stroke::new(1.0, c.line),
                egui::StrokeKind::Inside,
            );
        }
        let art = egui::Rect::from_min_size(
            pos2(
                rect.left() + tokens::PAD_CARD,
                rect.center().y - art_height / 2.0,
            ),
            vec2(art_width, art_height),
        );
        ui.interact(art, id.with("art"), egui::Sense::hover())
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, ART));
        self.paint_art(ui, art, scale, &c);
        let room = egui::Rect::from_min_size(
            pos2(art.right() + GAP, rect.center().y - side_height / 2.0),
            vec2(side_width, side_height),
        );
        let layout = egui::Layout::top_down(egui::Align::Min);
        draw_slot(ui, side_key, room, layout, |ui| {
            self.draw_side(ui, side_width, slot, &c);
        });
        response
    }

    fn paint_art(&self, ui: &egui::Ui, art: egui::Rect, scale: f32, c: &Colors) {
        let at = |p: Pos2| art.min + p.to_vec2() * scale;
        let painter = ui.painter();
        let size = SMALL * scale;
        painter.text(
            at(pos2(22.0, 25.0)),
            egui::Align2::LEFT_BOTTOM,
            NEAR,
            tokens::regular(ui, size),
            c.muted,
        );
        painter.text(
            at(pos2(300.0, 25.0)),
            egui::Align2::LEFT_BOTTOM,
            self.st.title(),
            tokens::semibold(ui, size),
            c.text,
        );
        painter.circle_stroke(
            at(pos2(40.0, 80.0)),
            6.0 * scale,
            Stroke::new(2.0 * scale, c.text),
        );
        for (points, colour, line_width, dashed) in lines(self.st, self.q, c) {
            let placed: Vec<Pos2> = points.into_iter().map(at).collect();
            let stroke = Stroke::new(line_width * scale, colour);
            if dashed {
                painter.extend(egui::Shape::dashed_line(
                    &placed,
                    stroke,
                    4.0 * scale,
                    5.0 * scale,
                ));
            } else {
                painter.line(placed, stroke);
            }
        }
        if self.st == LodState::Never {
            painter.text(
                at(pos2(420.0, 99.0)),
                egui::Align2::CENTER_BOTTOM,
                NO_LOD,
                tokens::regular(ui, size),
                c.muted,
            );
        }
    }

    fn draw_side(self, ui: &mut egui::Ui, width: f32, slot: Slot<'_>, c: &Colors) {
        ui.set_width(width);
        ui.spacing_mut().item_spacing = vec2(tokens::GAP_M, tokens::GAP_M);
        if self.head.is_some() || self.chip.is_some() {
            ui.horizontal(|ui| {
                if let Some(head) = &self.head {
                    let text = egui::RichText::new(head)
                        .font(tokens::semibold(ui, HEAD))
                        .color(c.text);
                    ui.add(egui::Label::new(text).truncate());
                }
                if let Some(chip) = self.chip {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), chip);
                }
            });
        }
        if let Some(sub) = &self.sub {
            let text = egui::RichText::new(sub)
                .font(tokens::regular(ui, tokens::FS))
                .color(c.muted);
            ui.add(egui::Label::new(text).wrap());
        }
        let column = ((width - GAP) / 2.0).max(0.0);
        for pair in self.facts.chunks(2) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for (key, value) in pair {
                    ui.allocate_ui_with_layout(
                        vec2(column, 0.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(column);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let key = egui::RichText::new(key)
                                .font(tokens::regular(ui, SMALL))
                                .color(c.muted);
                            ui.add(egui::Label::new(key).truncate());
                            let value = egui::RichText::new(value)
                                .font(tokens::semibold(ui, tokens::FS))
                                .color(c.text);
                            ui.add(egui::Label::new(value).truncate());
                        },
                    );
                }
            });
        }
        if let Some(slot) = slot {
            slot(ui);
        }
        if let Some(actions) = self.actions {
            let (line, _) = ui.allocate_exact_size(vec2(width, 1.0), egui::Sense::hover());
            ui.painter()
                .hline(line.x_range(), line.center().y, Stroke::new(1.0, c.line));
            ui.horizontal_wrapped(actions);
        }
    }
}

crate::texts!(DEMO {
    DEMO_MATCHES = "LOD matches your mods";
    DEMO_MATCHES_SUB = "Built 2 days ago, high quality.";
    DEMO_STALE = "LOD is out of date";
    DEMO_STALE_SUB = "3 mods changed.";
    DEMO_BUILDING = "Building distant land";
    DEMO_NEVER = "No LOD yet";
    DEMO_NEVER_SUB = "Far views show the plain game.";
    DEMO_BUILD = "Build LOD";
    DEMO_BUILT = "Built";
    DEMO_BUILT_VALUE = "2 days ago";
    DEMO_SIZE = "Size";
    DEMO_SIZE_VALUE = "3.1 GB";
    DEMO_QUALITY = "Quality";
    DEMO_QUALITY_VALUE = "High";
    DEMO_UP_TO_DATE = "Up to date";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    use super::status::{self, Status};
    use super::types::IconName;
    ui.spacing_mut().item_spacing.y = tokens::GAP;
    let fact = |key: &str, value: &str| (key.to_owned(), value.to_owned());
    LodHero::new(LodState::Ok, Quality::High)
        .head(DEMO_MATCHES)
        .sub(DEMO_MATCHES_SUB)
        .facts(vec![
            fact(DEMO_BUILT, DEMO_BUILT_VALUE),
            fact(DEMO_SIZE, DEMO_SIZE_VALUE),
            fact(DEMO_QUALITY, DEMO_QUALITY_VALUE),
        ])
        .chip(|ui| {
            Status::new()
                .kind(status::Kind::Ok)
                .label(DEMO_UP_TO_DATE)
                .show(ui);
        })
        .show(ui);
    LodHero::new(LodState::Stale, Quality::Balanced)
        .head(DEMO_STALE)
        .sub(DEMO_STALE_SUB)
        .actions(|ui| {
            Button::new().verb(Verb::Rebuild).show(ui);
        })
        .show(ui);
    LodHero::new(LodState::Building, Quality::Performance)
        .head(DEMO_BUILDING)
        .show(ui);
    LodHero::new(LodState::Never, Quality::Balanced)
        .head(DEMO_NEVER)
        .sub(DEMO_NEVER_SUB)
        .actions(|ui| {
            Button::new()
                .verb(Verb::Run)
                .icon(IconName::Lod)
                .label(DEMO_BUILD)
                .kind(Kind::Primary)
                .show(ui);
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn each_state_has_its_colour_and_its_words() {
        let c = colours();
        assert_eq!(LodState::Ok.color(&c), c.accent);
        assert_eq!(LodState::Never.color(&c), c.ctl);
        assert_eq!(LodState::Building.color(&c), c.info);
        assert_eq!(LodState::Stale.color(&c), c.warn);
        assert_eq!(LodState::Ok.title(), LOD_OK);
        assert_eq!(LodState::Never.title(), LOD_NEVER);
        assert_eq!(LodState::Building.title(), LOD_BUILDING);
        assert_eq!(LodState::Stale.title(), LOD_STALE);
    }

    #[test]
    fn the_far_view_is_denser_with_a_higher_quality_and_a_dashed_line_when_never_built() {
        let c = colours();
        assert_eq!(trees(Quality::Performance).len(), 3);
        assert_eq!(trees(Quality::Balanced).len(), 6);
        assert_eq!(trees(Quality::High).len(), 9);
        let count = |st, q| lines(st, q, &c).len();
        // A tree is a trunk and a crown: two lines.
        assert_eq!(
            count(LodState::Ok, Quality::High) - count(LodState::Ok, Quality::Performance),
            12
        );
        let never = lines(LodState::Never, Quality::High, &c);
        assert_eq!(
            never.iter().filter(|l| l.3).count(),
            2,
            "the divider and the far line"
        );
        assert!(never.iter().any(|l| l.1 == c.ctl && l.3));
        assert!(count(LodState::Never, Quality::High) < count(LodState::Ok, Quality::Performance));
        let stale = lines(LodState::Stale, Quality::Balanced, &c);
        assert!(stale.iter().any(|l| l.1 == c.warn));
        assert_eq!(stale.iter().filter(|l| l.3).count(), 1);
        assert_eq!(stale.last().map(|l| l.1), Some(c.line));
        // Everything stays on the grid.
        let grid = egui::Rect::from_min_size(Pos2::ZERO, vec2(ART_W, ART_H));
        assert!(stale.iter().all(|l| l.0.iter().all(|p| grid.contains(*p))));
    }

    #[test]
    fn the_card_holds_the_picture_on_the_left_and_the_words_on_the_right() {
        let c = colours();
        let mut h = testing::harness_state(egui::Rect::NOTHING, |ui, card| {
            *card = LodHero::new(LodState::Ok, Quality::High)
                .head("Distant land")
                .sub("Built 2 days ago.")
                .facts(vec![
                    ("Built".to_owned(), "2 days ago".to_owned()),
                    ("Size".to_owned(), "3.1 GB".to_owned()),
                    ("Quality".to_owned(), "High".to_owned()),
                ])
                .chip(|ui| {
                    ui.label("Chip");
                })
                .show(ui)
                .rect;
        });
        h.run_steps(3);
        let card = *h.state();
        let art = testing::node(&h, egui::Role::Image, ART).rect();
        testing::assert_close(art.left(), card.left() + tokens::PAD_CARD);
        testing::assert_close(art.height(), art.width() * ART_H / ART_W);
        testing::assert_close(art.center().y, card.center().y);
        let inner = card.width() - 2.0 * tokens::PAD_CARD - GAP;
        testing::assert_close(art.width(), inner * ART_SHARE / (ART_SHARE + 1.0));
        let head = h.get_by_label("Distant land").rect();
        testing::assert_close(head.left(), art.right() + GAP);
        let chip = h.get_by_label("Chip").rect();
        testing::assert_close(chip.right(), card.right() - tokens::PAD_CARD);
        let sub = h.get_by_label("Built 2 days ago.").rect();
        assert!(sub.top() >= head.bottom());
        // The facts: two in a row, the third under the first.
        let built = h.get_by_label("Built").rect();
        let size = h.get_by_label("Size").rect();
        let quality = h.get_by_label("Quality").rect();
        testing::assert_close(built.top(), size.top());
        testing::assert_close(built.left(), head.left());
        testing::assert_close(
            size.left(),
            built.left() + f32::midpoint(inner / (ART_SHARE + 1.0), GAP),
        );
        testing::assert_close(quality.left(), built.left());
        assert!(quality.top() > built.bottom());
        assert!(h.get_by_label("3.1 GB").rect().top() >= size.bottom() - 0.1);
        assert!(card.contains_rect(quality));
        assert!(testing::painted(&h, c.raise));
        assert!(testing::text_colour(&h, LOD_OK).is_some());
        assert!(testing::text_colour(&h, NEAR).is_some());
        assert!(testing::text_colour(&h, NO_LOD).is_none());
    }

    #[test]
    fn the_slot_and_the_actions_sit_under_the_words_and_reach_the_page() {
        let c = colours();
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            LodHero::new(LodState::Never, Quality::Balanced)
                .actions(|ui| {
                    if Button::new().label("Build").show(ui).clicked() {
                        *clicks += 1;
                    }
                })
                .show_with(ui, |ui| {
                    ui.label("Job bar");
                });
        });
        h.run_steps(3);
        let bar = h.get_by_label("Job bar").rect();
        let build = testing::node(&h, egui::Role::Button, "Build");
        // The line over the buttons, a gap above and below it.
        assert!(build.rect().top() >= bar.bottom() + 2.0 * tokens::GAP_M + 0.9);
        assert!(testing::rects(&h).is_empty() || testing::painted(&h, c.raise));
        assert!(
            testing::texts(&h).iter().any(|(text, _)| text == NO_LOD),
            "the far view says there is none"
        );
        assert_eq!(testing::text_colour(&h, LOD_NEVER), Some(c.text));
        build.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn high_contrast_adds_a_border() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            LodHero::new(LodState::Building, Quality::Performance)
                .head("Building")
                .show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == line && (r.stroke.width - 1.0).abs() < f32::EPSILON)
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert_eq!(
            h.query_all_by_role_and_label(egui::Role::Image, ART)
                .count(),
            4
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DEMO_BUILD)
                .is_some()
        );
    }
}
