// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiRouteMaps.vue`: the routes a benchmark walks, one small map per place. The route seen from above,
//! north up, the start hollow and the end filled, the stops numbered, and the place with the length of the route under
//! it. A place with no route says why.

use super::tokens;
use eframe::egui::{self, Pos2, Stroke, pos2, vec2};

crate::texts!(TEXTS {
    UNITS = "units";
    ROUTE_OF = "route of";
    POINTS = "points";
});

/// The width of the grid a map is drawn on.
pub const W: f32 = 168.0;
/// The height of the grid a map is drawn on.
pub const H: f32 = 96.0;
/// The room a route keeps to the edges of its map.
pub const PAD: f32 = 10.0;
/// The least width of a map's card.
pub const MIN_W: f32 = 220.0;
/// The side padding of a card.
pub const CARD_PAD_X: f32 = 10.0;
/// The room over the caption.
pub const CAPTION_TOP: f32 = 6.0;
/// The text size of the caption and of the reason, in rem.
pub const TEXT_REM: f32 = 0.86;
/// The radius of the start and the end, and of a stop.
pub const DOTS: (f32, f32) = (5.0, 2.6);
/// The text size of a number on the grid.
pub const NUMBER: f32 = 6.0;
/// The width of the route.
pub const ROUTE: f32 = 2.5;

/// The route of one place (`RouteMap`).
#[derive(Debug, Clone, PartialEq)]
pub struct RouteMap {
    /// The place.
    pub name: String,
    /// The points of the route, x and y in game units; `None` when no route was found.
    pub points: Option<Vec<(f32, f32)>>,
    /// Why no route was found.
    pub why: Option<String>,
}

impl RouteMap {
    /// The route of the place `name` through `points`.
    pub fn new(name: impl Into<String>, points: Vec<(f32, f32)>) -> Self {
        Self {
            name: name.into(),
            points: Some(points),
            why: None,
        }
    }

    /// A place without a route, and why.
    pub fn none(name: impl Into<String>, why: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            points: None,
            why: Some(why.into()),
        }
    }

    /// The points on the grid of the map (north up, the route in the middle), and the length of the route in game
    /// units. Nothing for a place without a route.
    fn placed(&self) -> Option<(Vec<Pos2>, u64)> {
        let points = self.points.as_ref().filter(|p| !p.is_empty())?;
        let fold = |pick: fn(&(f32, f32)) -> f32| {
            points
                .iter()
                .map(pick)
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                })
        };
        let (x0, x1) = fold(|p| p.0);
        let (y0, y1) = fold(|p| p.1);
        let span = |lo: f32, hi: f32| if hi - lo == 0.0 { 1.0 } else { hi - lo };
        let (width, height) = (span(x0, x1), span(y0, y1));
        let scale = ((W - 2.0 * PAD) / width).min((H - 2.0 * PAD) / height);
        let (left, bottom) = ((W - width * scale) / 2.0, (H - height * scale) / 2.0);
        let at = points
            .iter()
            .map(|(x, y)| pos2(left + (x - x0) * scale, H - bottom - (y - y0) * scale))
            .collect();
        let length: f64 = points
            .windows(2)
            .map(|pair| f64::from(pair[1].0 - pair[0].0).hypot(f64::from(pair[1].1 - pair[0].1)))
            .sum();
        Some((at, length.round() as u64))
    }

    /// The caption: the place, and the length of its route when it has one.
    fn title(&self) -> String {
        match self.placed() {
            Some((_, length)) => format!("{} \u{b7} {} {UNITS}", self.name, grouped(length)),
            None => self.name.clone(),
        }
    }

    /// What assistive technology calls the map.
    fn aria(&self) -> String {
        match &self.points {
            Some(points) if !points.is_empty() => {
                format!("{}: {ROUTE_OF} {} {POINTS}", self.name, points.len())
            }
            _ => format!("{}: {}", self.name, self.why.as_deref().unwrap_or("")),
        }
    }
}

/// `n` with a comma between its thousands (`toLocaleString('en')`).
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// How many maps sit in a row of `width`: as many as are 220 px wide at least.
fn columns(width: f32) -> usize {
    (((width + tokens::GAP_M) / (MIN_W + tokens::GAP_M)).floor() as usize).max(1)
}

/// The route maps of a benchmark (`UiRouteMaps`).
#[derive(Debug, Clone)]
#[must_use]
pub struct RouteMaps<'a> {
    routes: &'a [RouteMap],
    label: String,
}

impl<'a> RouteMaps<'a> {
    /// The maps of `routes`, which assistive technology calls `label`.
    pub fn new(routes: &'a [RouteMap], label: impl Into<String>) -> Self {
        Self {
            routes,
            label: label.into(),
        }
    }

    /// Draws the maps and returns the response of the whole list.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let width = ui.available_width();
        let count = columns(width);
        let card_width = (width - tokens::GAP_M * (count - 1) as f32) / count as f32;
        let view = vec2(
            card_width - 2.0 * CARD_PAD_X,
            (card_width - 2.0 * CARD_PAD_X) * H / W,
        );
        let font = tokens::regular(ui, tokens::rem(TEXT_REM));
        let caption_height = ui
            .painter()
            .layout_no_wrap(String::from("M"), font.clone(), c.muted)
            .size()
            .y;
        let card_height = 2.0 * tokens::GAP_M + view.y + CAPTION_TOP + caption_height;
        let rows = self.routes.len().div_ceil(count);
        let height = rows as f32 * card_height + tokens::GAP_M * rows.saturating_sub(1) as f32;
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::List)
            .accessibility_label(self.label.clone());
        let list = ui.scope_builder(builder, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(vec2(width, height), egui::Sense::hover());
            for (n, route) in self.routes.iter().enumerate() {
                let (row, col) = (n / count, n % count);
                let card = egui::Rect::from_min_size(
                    rect.min
                        + vec2(
                            col as f32 * (card_width + tokens::GAP_M),
                            row as f32 * (card_height + tokens::GAP_M),
                        ),
                    vec2(card_width, card_height),
                );
                if !ui.is_rect_visible(card) {
                    continue;
                }
                let id = response.id.with(n);
                ui.interact(card, id, egui::Sense::hover())
                    .widget_info(|| egui::WidgetInfo::new(egui::Role::ListItem));
                ui.painter().rect_filled(card, tokens::R_CARD, c.raise2);
                let frame =
                    egui::Rect::from_min_size(card.min + vec2(CARD_PAD_X, tokens::GAP_M), view);
                let aria = route.aria();
                ui.interact(frame, id.with("map"), egui::Sense::hover())
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &aria));
                if let Some((points, _)) = route.placed() {
                    paint_map(ui, frame, &points, &c);
                } else {
                    ui.painter().rect_filled(frame, tokens::R_ROW, c.bg);
                    let mut job = egui::text::LayoutJob::simple(
                        route.why.clone().unwrap_or_default(),
                        font.clone(),
                        c.muted,
                        frame.width(),
                    );
                    job.halign = egui::Align::Center;
                    let why = ui.painter().layout_job(job);
                    ui.painter().galley(
                        pos2(frame.center().x, frame.center().y - why.size().y / 2.0),
                        why,
                        c.muted,
                    );
                }
                let title = route.title();
                let mut job =
                    egui::text::LayoutJob::simple(title.clone(), font.clone(), c.muted, view.x);
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                let caption = ui.painter().layout_job(job);
                let caption_rect = egui::Rect::from_min_size(
                    pos2(frame.left(), frame.bottom() + CAPTION_TOP),
                    caption.size(),
                );
                ui.interact(caption_rect, id.with("caption"), egui::Sense::hover())
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &title));
                ui.painter().galley(caption_rect.min, caption, c.muted);
            }
            response
        });
        // The node of the list gets its place on the screen.
        list.response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::List, true, &self.label));
        list.inner
    }
}

/// Paints the route through `points` (on the grid of the map) in `frame`.
fn paint_map(ui: &egui::Ui, frame: egui::Rect, points: &[Pos2], c: &tokens::Colors) {
    let scale = frame.width() / W;
    let at = |p: Pos2| frame.min + p.to_vec2() * scale;
    let painter = ui.painter().with_clip_rect(frame);
    painter.rect_filled(frame, tokens::R_ROW, c.raise2);
    painter.rect_stroke(
        frame,
        tokens::R_ROW,
        Stroke::new(1.0, c.line),
        egui::StrokeKind::Inside,
    );
    let grid = Stroke::new(0.6 * scale, c.line);
    for step in 1..4 {
        let x = step as f32 * W / 4.0;
        painter.line_segment([at(pos2(x, 0.0)), at(pos2(x, H))], grid);
    }
    for step in 1..3 {
        let y = step as f32 * H / 3.0;
        painter.line_segment([at(pos2(0.0, y)), at(pos2(W, y))], grid);
    }
    let placed: Vec<Pos2> = points.iter().copied().map(at).collect();
    painter.line(placed.clone(), Stroke::new(ROUTE * scale, c.accent));
    let font = tokens::semibold(ui, NUMBER * scale);
    let number = |centre: Pos2, n: usize, colour| {
        painter.text(centre, egui::Align2::CENTER_CENTER, n, font.clone(), colour);
    };
    let (Some(first), Some(last)) = (placed.first().copied(), placed.last().copied()) else {
        return;
    };
    let stops = placed.len().saturating_sub(2);
    for (n, stop) in placed.iter().skip(1).take(stops).enumerate() {
        painter.circle_filled(*stop, DOTS.1 * scale, c.accent);
        number(*stop - vec2(0.0, 7.0 * scale), n + 2, c.text);
    }
    // The start is hollow, the end filled.
    painter.circle(
        first,
        DOTS.0 * scale,
        c.bg,
        Stroke::new(2.0 * scale, c.accent),
    );
    number(first, 1, c.accent);
    painter.circle_filled(last, DOTS.0 * scale, c.accent);
    number(last, placed.len(), c.on_accent);
}

crate::texts!(DEMO {
    DEMO_LABEL = "Routes walked";
    DEMO_GOODSPRINGS = "Goodsprings";
    DEMO_FREESIDE = "Freeside";
    DEMO_BIG_MT = "Big MT";
    DEMO_NO_PATH = "No path, skipped";
});

/// The routes of the gallery demo: a map per place, and one with no route.
fn demo_routes() -> Vec<RouteMap> {
    vec![
        RouteMap::new(
            DEMO_GOODSPRINGS,
            vec![
                (-67857.0, 2332.0),
                (-68120.0, 2560.0),
                (-68470.0, 2900.0),
                (-68833.0, 3145.0),
                (-69380.0, 3260.0),
                (-70390.0, 3462.0),
            ],
        ),
        RouteMap::new(
            DEMO_FREESIDE,
            vec![
                (2845.0, 425.0),
                (2410.0, 450.0),
                (1980.0, 470.0),
                (1592.0, 485.0),
                (1020.0, 780.0),
                (-461.0, 1553.0),
            ],
        ),
        RouteMap::none(DEMO_BIG_MT, DEMO_NO_PATH),
    ]
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    RouteMaps::new(&demo_routes(), DEMO_LABEL).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_route_is_fitted_into_its_map_north_up() {
        // The width fills the map, less the room at the edges, and the route sits in the middle of the height.
        let route = RouteMap::new("Place", vec![(0.0, 0.0), (100.0, 0.0), (100.0, 50.0)]);
        let (at, length) = route.placed().expect("a route");
        assert_eq!(length, 150);
        let scale = (W - 2.0 * PAD) / 100.0;
        let bottom = (H - 50.0 * scale) / 2.0;
        testing::assert_close(at[0].x, PAD);
        testing::assert_close(at[0].y, H - bottom);
        testing::assert_close(at[1].x, W - PAD);
        // North is up: the larger y is nearer the top.
        testing::assert_close(at[2].y, bottom);
        // A route along one line still has a place, and one point is in the middle.
        let flat = RouteMap::new("Flat", vec![(5.0, 7.0), (25.0, 7.0)]);
        let (at, length) = flat.placed().expect("a route");
        assert_eq!(length, 20);
        testing::assert_close(at[0].x, PAD);
        testing::assert_close(at[1].x, W - PAD);
        let one = RouteMap::new("One", vec![(5.0, 7.0)])
            .placed()
            .expect("a point");
        assert_eq!(one.1, 0);
        assert!(RouteMap::none("None", "No path").placed().is_none());
        assert!(RouteMap::new("Empty", Vec::new()).placed().is_none());
    }

    #[test]
    fn the_caption_and_the_name_of_a_map_say_what_it_shows() {
        let routes = demo_routes();
        assert_eq!(routes[0].title(), "Goodsprings \u{b7} 2,863 units");
        assert_eq!(routes[0].aria(), "Goodsprings: route of 6 points");
        assert_eq!(routes[2].title(), "Big MT");
        assert_eq!(routes[2].aria(), "Big MT: No path, skipped");
        assert_eq!(grouped(0), "0");
        assert_eq!(grouped(999), "999");
        assert_eq!(grouped(1000), "1,000");
        assert_eq!(grouped(1_234_567), "1,234,567");
        assert_eq!(RouteMap::new("Empty", Vec::new()).aria(), "Empty: ");
    }

    #[test]
    fn as_many_maps_as_fit_share_a_row() {
        assert_eq!(columns(100.0), 1);
        assert_eq!(columns(220.0), 1);
        assert_eq!(columns(447.0), 1);
        assert_eq!(columns(448.0), 2);
        assert_eq!(columns(800.0), 3);
    }

    #[test]
    fn the_maps_are_a_list_of_cards_each_with_its_map_and_its_caption() {
        let c = tokens::Colors::of(theme::Display::default());
        let routes = demo_routes();
        let h = testing::harness(|ui| {
            ui.set_width(700.0);
            RouteMaps::new(&routes, "Routes walked").show(ui);
        });
        let list = testing::node(&h, egui::Role::List, "Routes walked").rect();
        let cards: Vec<egui::Rect> = h
            .query_all_by_role(egui::Role::ListItem)
            .map(|n| n.rect())
            .collect();
        assert_eq!(cards.len(), 3);
        let width = (700.0 - 2.0 * tokens::GAP_M) / 3.0;
        for card in &cards {
            testing::assert_close(card.width(), width);
            testing::assert_close(card.top(), list.top());
        }
        testing::assert_close(cards[1].left(), cards[0].right() + tokens::GAP_M);
        let map = testing::node(&h, egui::Role::Image, "Freeside: route of 6 points").rect();
        testing::assert_close(map.left(), cards[1].left() + CARD_PAD_X);
        testing::assert_close(map.top(), cards[1].top() + tokens::GAP_M);
        testing::assert_close(map.height(), map.width() * H / W);
        let none = testing::node(&h, egui::Role::Image, "Big MT: No path, skipped").rect();
        assert!(cards[2].contains_rect(none));
        assert_eq!(testing::text_colour(&h, "No path, skipped"), Some(c.muted));
        assert!(testing::painted(&h, c.bg), "the map without a route");
        let caption = h.get_by_label_contains("Freeside \u{b7}").rect();
        testing::assert_close(caption.top(), map.bottom() + CAPTION_TOP);
        // The numbers of the start, the stops and the end.
        assert_eq!(testing::text_colour(&h, "1"), Some(c.accent));
        assert_eq!(testing::text_colour(&h, "3"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "6"), Some(c.on_accent));
    }

    #[test]
    fn narrow_room_puts_the_maps_under_each_other() {
        let routes = demo_routes();
        let h = testing::harness(|ui| {
            ui.set_width(300.0);
            RouteMaps::new(&routes[..2], "Routes").show(ui);
        });
        let cards: Vec<egui::Rect> = h
            .query_all_by_role(egui::Role::ListItem)
            .map(|n| n.rect())
            .collect();
        testing::assert_close(cards[0].width(), 300.0);
        testing::assert_close(cards[1].top(), cards[0].bottom() + tokens::GAP_M);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::List, DEMO_LABEL)
                .is_some()
        );
    }
}
