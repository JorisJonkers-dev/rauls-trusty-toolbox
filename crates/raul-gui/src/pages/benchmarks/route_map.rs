// SPDX-License-Identifier: GPL-3.0-only
//! The routes the last benchmark walked: one small map a place, drawn from above with the painter (north up, the start a
//! ring, the end a dot), from the points the engine planned with the game's own pathing (issue 1006). A place the
//! pathing found no route for says so in its tile. Each map is named for a screen reader: the place and its points.

use super::{ROUTE_LABEL, ROUTE_NAME, ROUTE_NO_PATH, ROUTE_NO_PATH_NAME, ROUTES_WALKED};
use crate::theme::Tokens;
use crate::widgets;
use eframe::egui::{self, RichText};
use raul_cli::scene::BenchRoute;
use raul_ui_service::benchmark::place_name;

/// The map's width against its height, as the demo draws it (168 by 96).
pub const MAP_ASPECT: f32 = 168.0 / 96.0;
/// The narrowest a tile gets: below it the tiles wrap to another line.
pub const MIN_TILE: f32 = 120.0;
/// The space between tiles.
const GAP: f32 = 8.0;
/// The space between a map's edge and its route.
const MAP_PAD: f32 = 10.0;
/// The line of the label under a map.
const LABEL_HEIGHT: f32 = 22.0;

/// `points` (east, north in game units) fitted into `rect` with their own proportions kept, centred, north up.
#[allow(clippy::cast_possible_truncation)]
pub fn project(points: &[[f64; 2]], rect: egui::Rect) -> Vec<egui::Pos2> {
    let Some(first) = points.first() else {
        return Vec::new();
    };
    let (mut x0, mut y0, mut x1, mut y1) = (first[0], first[1], first[0], first[1]);
    for p in points {
        x0 = x0.min(p[0]);
        y0 = y0.min(p[1]);
        x1 = x1.max(p[0]);
        y1 = y1.max(p[1]);
    }
    let (w, h) = ((x1 - x0).max(1.0), (y1 - y0).max(1.0));
    let k = (f64::from(rect.width()) / w).min(f64::from(rect.height()) / h);
    let ox = (f64::from(rect.width()) - (x1 - x0) * k) / 2.0;
    let oy = (f64::from(rect.height()) - (y1 - y0) * k) / 2.0;
    points
        .iter()
        .map(|p| {
            egui::pos2(
                rect.left() + (ox + (p[0] - x0) * k) as f32,
                rect.bottom() - (oy + (p[1] - y0) * k) as f32,
            )
        })
        .collect()
}

/// The length of the route in game units.
pub fn length(points: &[[f64; 2]]) -> f64 {
    points
        .windows(2)
        .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
        .sum()
}

/// `2859.4` as `2,859`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn thousands(units: f64) -> String {
    let digits = (units.max(0.0).round() as u64).to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The heading and one map a place, in a row that wraps when the card is narrow.
pub fn maps(ui: &mut egui::Ui, t: &Tokens, routes: &[BenchRoute]) {
    if routes.is_empty() {
        return;
    }
    ui.label(RichText::new(ROUTES_WALKED).color(t.muted.color()));
    ui.add_space(crate::layout::SECTION_HEADER_GAP);
    #[allow(clippy::cast_precision_loss)]
    let n = routes.len() as f32;
    // Whole points, so rounding never pushes the last tile to a line of its own.
    let width = ((ui.available_width() - GAP * (n - 1.0)) / n)
        .floor()
        .max(MIN_TILE);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(GAP, GAP);
        for route in routes {
            tile(ui, t, width, route);
        }
    });
}

/// The colour a route's map is drawn on: the page's own background, which every theme keeps apart from the tile.
pub fn plot_background(t: &Tokens) -> egui::Color32 {
    t.bg.color()
}

/// The stroke of the route's line: the accent, 2.5 points wide, which stands out from [`plot_background`] by at least
/// 3:1 in every theme.
pub fn route_stroke(t: &Tokens) -> egui::Stroke {
    egui::Stroke::new(2.5, t.accent.color())
}

/// Draws one route into `map`: faint grid lines, the line through every point in order, a ring numbered 1 at the start,
/// a dot numbered n at the end and a small numbered point at each of the points between. Returns the points of the line
/// as drawn.
pub fn draw_route(
    painter: &egui::Painter,
    t: &Tokens,
    map: egui::Rect,
    points: &[[f64; 2]],
) -> Vec<egui::Pos2> {
    let grid = egui::Stroke::new(1.0, t.line.color().gamma_multiply(0.35));
    for g in 1..4_u8 {
        let x = map.left() + map.width() * f32::from(g) / 4.0;
        painter.line_segment(
            [egui::pos2(x, map.top()), egui::pos2(x, map.bottom())],
            grid,
        );
    }
    for g in 1..3_u8 {
        let y = map.top() + map.height() * f32::from(g) / 3.0;
        painter.line_segment(
            [egui::pos2(map.left(), y), egui::pos2(map.right(), y)],
            grid,
        );
    }
    let line = project(points, map.shrink(MAP_PAD));
    painter.add(egui::Shape::line(line.clone(), route_stroke(t)));
    let font = egui::FontId::proportional(9.0);
    let last = line.len().saturating_sub(1);
    for (i, at) in line.iter().enumerate() {
        let number = (i + 1).to_string();
        if i == 0 {
            painter.circle(
                *at,
                5.0,
                t.raise2.color(),
                egui::Stroke::new(2.0, t.accent.color()),
            );
            painter.text(
                *at,
                egui::Align2::CENTER_CENTER,
                number,
                font.clone(),
                t.text.color(),
            );
        } else if i == last {
            painter.circle_filled(*at, 5.0, t.accent.color());
            painter.text(
                *at,
                egui::Align2::CENTER_CENTER,
                number,
                font.clone(),
                t.on_accent.color(),
            );
        } else {
            painter.circle_filled(*at, 2.6, t.accent.color());
            painter.text(
                *at - egui::vec2(0.0, 8.0),
                egui::Align2::CENTER_CENTER,
                number,
                font.clone(),
                t.muted.color(),
            );
        }
    }
    line
}

/// One place's tile: the map, or the reason it has none, and the place's name under it.
fn tile(ui: &mut egui::Ui, t: &Tokens, width: f32, route: &BenchRoute) {
    let place = place_name(&route.place);
    let map_height = (width - 2.0 * GAP) / MAP_ASPECT;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, map_height + 2.0 * GAP + LABEL_HEIGHT),
        egui::Sense::hover(),
    );
    let walked = route.no_path.is_none() && route.points.len() >= 2;
    let name = if walked {
        ROUTE_NAME
            .replace("{place}", &place)
            .replace("{n}", &route.points.len().to_string())
    } else {
        ROUTE_NO_PATH_NAME.replace("{place}", &place)
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &name));
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, widgets::sizes::ROW_RADIUS, t.raise2.color());
    let map = egui::Rect::from_min_size(
        rect.min + egui::vec2(GAP, GAP),
        egui::vec2(width - 2.0 * GAP, map_height),
    );
    painter.rect_filled(map, widgets::sizes::ROW_RADIUS / 2, plot_background(t));
    painter.rect_stroke(
        map,
        widgets::sizes::ROW_RADIUS / 2,
        egui::Stroke::new(1.0, t.line.color()),
        egui::StrokeKind::Inside,
    );
    let label = if walked {
        draw_route(&painter, t, map, &route.points);
        ROUTE_LABEL
            .replace("{place}", &place)
            .replace("{units}", &thousands(length(&route.points)))
    } else {
        painter.text(
            map.center(),
            egui::Align2::CENTER_CENTER,
            ROUTE_NO_PATH,
            egui::FontId::proportional(13.0),
            t.muted.color(),
        );
        place
    };
    let mut under = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_max(
                egui::pos2(rect.left() + GAP, map.bottom() + GAP / 2.0),
                rect.max,
            ))
            .layout(egui::Layout::top_down(egui::Align::LEFT)),
    );
    under.add(egui::Label::new(RichText::new(label).color(t.muted.color())).truncate());
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// The routes file as the engine writes it beside the summary: synthetic points, one place without a path.
    const ROUTES: &str = r#"{"schema":"nv-rs-scene-routes/1","routes":[
{"place":"goodsprings","world":"WastelandNV","baked":true,"plugin_hash":"h","length":2859.0,"points":[[-67857.0,2332.0,8376.0],[-68833.0,3145.0,8370.0],[-70390.0,3462.0,8360.0]]},
{"place":"hoover-dam","world":"WastelandNV","baked":false,"plugin_hash":"h","length":3339.0,"points":[[74097.0,29318.0,4345.0],[72570.0,29870.0,4345.0],[71115.0,28963.0,4345.0],[71000.0,28900.0,4345.0]]},
{"place":"big-mt","no_path":"the game's pathing found no path"}
]}"#;

    fn routes() -> Vec<BenchRoute> {
        raul_cli::scene::parse_routes(ROUTES).unwrap()
    }

    fn harness(width: f32) -> Harness<'static> {
        let routes = routes();
        let t = crate::theme::DARK;
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 400.0))
            .build_ui(move |ui| {
                crate::set_up(ui.ctx());
                maps(ui, &t, &routes);
            });
        h.run();
        h
    }

    #[test]
    fn each_place_of_a_canned_routes_file_has_a_named_map_or_says_it_had_no_path() {
        let h = harness(900.0);
        h.get_by_label(ROUTES_WALKED);
        h.get_by_label("Goodsprings: route of 3 points");
        h.get_by_label("Hoover Dam: route of 4 points");
        h.get_by_label("Big MT: no path, skipped");
        h.get_by_label("Goodsprings · 2,859 units");
        h.get_by_label("Big MT");
        // The tiles share a row, in the file's order, at the same width and top.
        let rect = |label: &str| h.get_by_label(label).rect();
        let (a, b, c) = (
            rect("Goodsprings: route of 3 points"),
            rect("Hoover Dam: route of 4 points"),
            rect("Big MT: no path, skipped"),
        );
        assert!((a.min.y - b.min.y).abs() < 1.0 && (b.min.y - c.min.y).abs() < 1.0);
        assert!(a.max.x <= b.min.x + 0.5 && b.max.x <= c.min.x + 0.5);
        assert!((a.width() - c.width()).abs() < 1.0);
        // The label sits under its map, inside the tile.
        let label = rect("Goodsprings · 2,859 units");
        assert!(label.min.y > a.center().y && label.max.y <= a.max.y + 1.0);
        assert!(label.min.x >= a.min.x - 0.5);
    }

    #[test]
    fn on_a_narrow_card_the_tiles_keep_their_size_and_wrap() {
        let h = harness(2.0 * MIN_TILE + 20.0);
        let rect = |label: &str| h.get_by_label(label).rect();
        let (a, c) = (
            rect("Goodsprings: route of 3 points"),
            rect("Big MT: no path, skipped"),
        );
        assert!(a.width() >= MIN_TILE - 0.5);
        assert!(c.min.y >= a.max.y, "the third tile is on the next line");
    }

    #[test]
    fn no_routes_draw_nothing() {
        let mut h = Harness::builder()
            .with_size(egui::vec2(400.0, 200.0))
            .build_ui(|ui| maps(ui, &crate::theme::DARK, &[]));
        h.run();
        assert!(h.query_by_label(ROUTES_WALKED).is_none());
    }

    #[test]
    fn a_route_fills_its_map_with_its_own_proportions_north_up() {
        let rect = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(160.0, 80.0));
        // 100 east and 50 north: twice as wide as high, the map's own proportions.
        let p = project(&[[0.0, 0.0], [100.0, 0.0], [100.0, 50.0]], rect);
        assert!((p[0].x - rect.left()).abs() < 0.01 && (p[0].y - rect.bottom()).abs() < 0.01);
        assert!((p[1].x - rect.right()).abs() < 0.01);
        assert!((p[2].y - rect.top()).abs() < 0.01, "north is up");
        // A route due north is narrow and centred.
        let q = project(&[[5.0, 0.0], [5.0, 100.0]], rect);
        assert!((q[0].x - rect.center().x).abs() < 0.01);
        assert!((q[1].y - rect.top()).abs() < 0.01);
        assert_eq!(project(&[], rect), Vec::<egui::Pos2>::new());
        assert!((length(&[[0.0, 0.0], [3.0, 4.0], [3.0, 10.0]]) - 11.0).abs() < 1e-9);
        assert_eq!(thousands(2859.4), "2,859");
        assert_eq!(thousands(999.0), "999");
        assert_eq!(thousands(1_234_567.0), "1,234,567");
    }

    #[test]
    fn the_route_line_stands_out_from_its_map_in_every_theme() {
        for t in [crate::theme::DARK, crate::theme::HIGH_CONTRAST] {
            let ratio = t.accent.contrast(t.bg);
            assert!(ratio >= 3.0, "the line is {ratio:.2}:1 on the plot");
            let stroke = route_stroke(&t);
            assert_eq!(stroke.color, t.accent.color());
            assert_eq!(plot_background(&t), t.bg.color());
            assert!(stroke.width >= 2.0 && stroke.width <= 3.0);
        }
    }

    #[test]
    fn a_route_is_one_connected_line_through_all_its_points_in_order() {
        let ctx = egui::Context::default();
        let t = crate::theme::DARK;
        let points: Vec<[f64; 2]> = routes()[1].points.clone();
        let map = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(168.0, 96.0));
        let mut drawn = Vec::new();
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            drawn = draw_route(ui.painter(), &t, map, &points);
        });
        out.textures_delta.clear();
        assert_eq!(drawn.len(), points.len());
        assert_eq!(drawn, project(&points, map.shrink(MAP_PAD)));
        let lines: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Path(p)
                    if p.stroke.color == egui::epaint::ColorMode::Solid(t.accent.color()) =>
                {
                    Some(p.points.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(lines.len(), 1, "one line a route");
        assert_eq!(lines[0], drawn, "the line connects every point in order");
    }
}
