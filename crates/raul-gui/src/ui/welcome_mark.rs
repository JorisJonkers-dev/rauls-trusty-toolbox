// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiWelcomeMark.vue`: the welcome mark: the app icon on a hill, in a round plate. Goes in the mark
//! slot of the hero.

use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Stroke};

crate::texts!(TEXTS {
    NAME = "Raul's Toolbox";
});

/// The side of the mark.
pub const SIZE: f32 = 180.0;
/// The side of the grid the mark is drawn on (the demo's `viewBox`).
const GRID: f32 = 200.0;
/// The radius of the plate, in grid units.
const PLATE: f32 = 92.0;
/// The stroke of the hill, in grid units.
const HILL: f32 = 3.0;
/// The stroke of the mountains, in grid units.
const RIDGE: f32 = 2.4;
/// How visible the mountains are, in percent.
const RIDGE_OPACITY: f32 = 60.0;
/// Where the app icon starts and how large its 24 unit grid is drawn, in grid units.
const ICON_AT: (f32, f32, f32) = (46.0, 40.0, 4.4 * 24.0);
/// The stroke of the app icon, in units of its own grid.
const ICON_STROKE: f32 = 1.5;
/// The mountains, in grid units.
const RIDGE_POINTS: [(f32, f32); 7] = [
    (30.0, 120.0),
    (58.0, 90.0),
    (80.0, 104.0),
    (106.0, 74.0),
    (134.0, 100.0),
    (156.0, 86.0),
    (172.0, 104.0),
];
/// The hill: two curves, each from a point over a control point to a point, in grid units.
const HILL_CURVES: [[(f32, f32); 3]; 2] = [
    [(20.0, 132.0), (60.0, 112.0), (100.0, 126.0)],
    [(100.0, 126.0), (140.0, 140.0), (180.0, 120.0)],
];

/// The welcome mark (`UiWelcomeMark`).
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct WelcomeMark;

impl WelcomeMark {
    /// The mark.
    pub fn new() -> Self {
        Self
    }

    /// Draws the mark and returns the response of its square.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) =
            ui.allocate_exact_size(egui::Vec2::splat(SIZE), egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, NAME));
        if ui.is_rect_visible(rect) {
            paint(ui, rect);
        }
        response
    }
}

fn paint(ui: &egui::Ui, rect: egui::Rect) {
    let c = tokens::colors(ui);
    let scale = rect.width() / GRID;
    let at = |(x, y): (f32, f32)| rect.min + egui::vec2(x, y) * scale;
    let painter = ui.painter();
    painter.circle_filled(rect.center(), PLATE * scale, c.raise2);
    let hill = Stroke::new(HILL * scale, c.line);
    for [from, over, to] in HILL_CURVES {
        painter.add(egui::epaint::QuadraticBezierShape::from_points_stroke(
            [at(from), at(over), at(to)],
            false,
            egui::Color32::TRANSPARENT,
            hill,
        ));
    }
    // The ends of the hill are round, and so is where its two curves meet.
    for end in [HILL_CURVES[0][0], HILL_CURVES[0][2], HILL_CURVES[1][2]] {
        painter.circle_filled(at(end), hill.width / 2.0, hill.color);
    }
    // The mountains lie on the plate, so their opacity is a mix with it: joins drawn twice do not get darker.
    let ridge = Stroke::new(RIDGE * scale, tokens::mix(c.muted, RIDGE_OPACITY, c.raise2));
    let points: Vec<egui::Pos2> = RIDGE_POINTS.iter().map(|p| at(*p)).collect();
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], ridge);
    }
    for point in &points {
        painter.circle_filled(*point, ridge.width / 2.0, ridge.color);
    }
    let (x, y, side) = ICON_AT;
    let icon = egui::Rect::from_min_size(at((x, y)), egui::Vec2::splat(side * scale));
    crate::icons::paint_styled(
        painter,
        icon,
        IconName::App,
        c.brand,
        0.0,
        Some(ICON_STROKE),
    );
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    WelcomeMark::new().show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::NodeT;

    /// Every circle painted in the last frame: `(centre, radius, fill)`.
    fn circles(h: &egui_kittest::Harness<'_>) -> Vec<(egui::Pos2, f32, egui::Color32)> {
        fn walk(shape: &egui::Shape, out: &mut Vec<(egui::Pos2, f32, egui::Color32)>) {
            match shape {
                egui::Shape::Circle(c) => out.push((c.center, c.radius, c.fill)),
                egui::Shape::Vec(all) => all.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut all = Vec::new();
        for clipped in &h.output().shapes {
            walk(&clipped.shape, &mut all);
        }
        all
    }

    #[test]
    fn the_mark_is_a_named_picture_of_its_size() {
        let h = testing::harness(|ui| {
            WelcomeMark::new().show(ui);
        });
        let node = testing::node(&h, egui::Role::Image, "Raul's Toolbox");
        assert!(!node.accesskit_node().is_disabled());
        testing::assert_close(node.rect().width(), SIZE);
        testing::assert_close(node.rect().height(), SIZE);
    }

    #[test]
    fn the_plate_fills_the_square_but_for_its_rim() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            WelcomeMark::new().show(ui);
        });
        let square = testing::node(&h, egui::Role::Image, NAME).rect();
        let circles = circles(&h);
        let (centre, radius, _) = circles
            .iter()
            .find(|(_, _, fill)| *fill == c.raise2)
            .expect("the plate");
        testing::assert_close(*radius, PLATE * SIZE / GRID);
        testing::assert_close(centre.x, square.center().x);
        testing::assert_close(centre.y, square.center().y);
        let ridge = tokens::mix(c.muted, RIDGE_OPACITY, c.raise2);
        let joins = circles.iter().filter(|(_, _, fill)| *fill == ridge).count();
        assert_eq!(joins, RIDGE_POINTS.len(), "a round join at every point");
        assert!(circles.iter().any(|(_, _, fill)| *fill == c.line));
    }

    #[test]
    fn everything_lies_on_the_plate_and_the_demo_draws() {
        let on_plate = |(x, y): (f32, f32)| (x - 100.0).hypot(y - 100.0) < PLATE;
        assert!(RIDGE_POINTS.iter().all(|p| on_plate(*p)));
        assert!(HILL_CURVES.iter().flatten().all(|p| on_plate(*p)));
        let (x, y, side) = ICON_AT;
        assert!(on_plate((x + side / 2.0, y + side / 2.0)));
        // The second curve of the hill goes on smoothly from the first (the demo's `T`).
        let [_, over, joint] = HILL_CURVES[0];
        let mirrored = (2.0 * joint.0 - over.0, 2.0 * joint.1 - over.1);
        assert_eq!(HILL_CURVES[1][1], mirrored);
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
