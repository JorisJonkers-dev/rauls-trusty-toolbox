// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiStatTiles.vue`: the stat tiles, four in a row. Each has a label, a value, a tone and an icon; the
//! icon (optional) sits before the label in the tone's colour, and without an icon the tone colours the value.

use super::icon::Icon;
use super::tokens::{self, Colors};
use super::types::{IconName, StatTile, Tone};
use eframe::egui::{self, Color32, Stroke};

/// How many tiles sit in a row.
pub const COLUMNS: usize = 4;
/// The padding over and under the content of a tile.
pub const PAD_Y: f32 = 10.0;
/// The size of the icon before a label.
pub const ICON: f32 = 14.0;
/// The room between the icon and the label.
pub const ICON_GAP: f32 = 6.0;
/// The text size of a label in rem.
pub const LABEL_REM: f32 = 0.86;
/// The text size of a value in rem.
pub const VALUE_REM: f32 = 1.45;
/// The room over and under a value.
pub const VALUE_MARGIN: f32 = 2.0;
/// The line height of the app (`line-height` in `base.css`).
const LINE_HEIGHT: f32 = 1.35;

/// The stat tiles (`UiStatTiles`).
#[derive(Debug, Clone)]
#[must_use]
pub struct StatTiles<'a> {
    tiles: &'a [StatTile],
}

/// A tile with `label` and `value`, for the demo and the tests.
fn tile(label: &str, value: &str, tone: Option<Tone>, icon: Option<IconName>) -> StatTile {
    StatTile {
        label: label.to_owned(),
        value: value.to_owned(),
        tone,
        icon,
    }
}

/// The colours of a tile's icon and of its value: the tone colours the icon when there is one, the value otherwise.
fn paint(tile: &StatTile, c: &Colors) -> (Color32, Color32) {
    let tone = tile.tone.map(|tone| tone.color(c));
    if tile.icon.is_some() {
        (tone.unwrap_or(c.muted), c.text)
    } else {
        (c.muted, tone.unwrap_or(c.text))
    }
}

impl<'a> StatTiles<'a> {
    /// The tiles, in rows of four.
    pub fn new(tiles: &'a [StatTile]) -> Self {
        Self { tiles }
    }

    /// Draws the tiles and returns the response of the whole grid.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let width = ui.available_width();
        let column = ((width - tokens::GAP * (COLUMNS - 1) as f32) / COLUMNS as f32).max(0.0);
        let inner = (column - 2.0 * tokens::GAP_L).max(0.0);
        let label_font = tokens::regular(ui, tokens::rem(LABEL_REM));
        let value_font = tokens::semibold(ui, tokens::rem(VALUE_REM));
        let centred = |text: &str, font: egui::FontId, colour: Color32, room: f32| {
            let mut job = egui::text::LayoutJob::simple(text.to_owned(), font, colour, room);
            job.halign = egui::Align::Center;
            ui.painter().layout_job(job)
        };
        let laid: Vec<_> = self
            .tiles
            .iter()
            .map(|tile| {
                let (icon_colour, value_colour) = paint(tile, &c);
                let lead = tile.icon.map_or(0.0, |_| ICON + ICON_GAP);
                let label = centred(&tile.label, label_font.clone(), c.muted, inner - lead);
                let value = centred(&tile.value, value_font.clone(), value_colour, inner);
                let label_height = label.size().y.max(LINE_HEIGHT * label_font.size);
                let value_height = value.size().y.max(LINE_HEIGHT * value_font.size);
                let height = 2.0 * PAD_Y + label_height + 2.0 * VALUE_MARGIN + value_height;
                (
                    label,
                    value,
                    label_height,
                    value_height,
                    height,
                    icon_colour,
                    value_colour,
                )
            })
            .collect();
        // Every tile of a row is as high as the highest of them.
        let rows: Vec<f32> = laid
            .chunks(COLUMNS)
            .map(|row| row.iter().map(|t| t.4).fold(0.0, f32::max))
            .collect();
        let height = rows.iter().sum::<f32>() + tokens::GAP * rows.len().saturating_sub(1) as f32;
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let mut top = rect.top();
        for (row, (tiles, row_height)) in self.tiles.chunks(COLUMNS).zip(&rows).enumerate() {
            for (col, tile) in tiles.iter().enumerate() {
                let (label, value, label_height, value_height, _, icon_colour, value_colour) =
                    &laid[row * COLUMNS + col];
                let left = rect.left() + col as f32 * (column + tokens::GAP);
                let body = egui::Rect::from_min_size(
                    egui::pos2(left, top),
                    egui::vec2(column, *row_height),
                );
                ui.painter().rect_filled(body, tokens::R_TILE, c.raise2);
                if c.high_contrast {
                    ui.painter().rect_stroke(
                        body,
                        tokens::R_TILE,
                        Stroke::new(1.0, c.line),
                        egui::StrokeKind::Inside,
                    );
                }
                let content = label_height + 2.0 * VALUE_MARGIN + value_height;
                let y = body.center().y - content / 2.0;
                let lead = tile.icon.map_or(0.0, |_| ICON + ICON_GAP);
                let label_width = label.size().x;
                let label_left = body.center().x - f32::midpoint(lead, label_width);
                let label_mid = y + label_height / 2.0;
                if let Some(name) = tile.icon {
                    let square = egui::Rect::from_min_size(
                        egui::pos2(label_left, label_mid - ICON / 2.0),
                        egui::Vec2::splat(ICON),
                    );
                    Icon::new(name).color(*icon_colour).paint(ui, square);
                }
                let label_rect = egui::Rect::from_center_size(
                    egui::pos2(label_left + lead + label_width / 2.0, label_mid),
                    label.size(),
                );
                let value_mid = y + label_height + VALUE_MARGIN + value_height / 2.0;
                let value_rect = egui::Rect::from_center_size(
                    egui::pos2(body.center().x, value_mid),
                    value.size(),
                );
                for (n, (text_rect, text)) in [(label_rect, &tile.label), (value_rect, &tile.value)]
                    .into_iter()
                    .enumerate()
                {
                    ui.interact(
                        text_rect,
                        response.id.with((row, col, n)),
                        egui::Sense::hover(),
                    )
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
                }
                ui.painter().galley(
                    egui::pos2(label_rect.center().x, label_rect.top()),
                    label.clone(),
                    c.muted,
                );
                ui.painter().galley(
                    egui::pos2(value_rect.center().x, value_rect.top()),
                    value.clone(),
                    *value_colour,
                );
            }
            top += row_height + tokens::GAP;
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_AVERAGE = "Average";
    DEMO_AVERAGE_VALUE = "74 fps";
    DEMO_LOW = "1 % low";
    DEMO_LOW_VALUE = "47 fps";
    DEMO_TO_DOWNLOAD = "To download";
    DEMO_TO_DOWNLOAD_VALUE = "287";
    DEMO_FAILED = "Failed";
    DEMO_FAILED_VALUE = "2";
    DEMO_LOADED = "Locations loaded";
    DEMO_LOADED_VALUE = "29 / 29";
    DEMO_HITCHES = "Hitches";
    DEMO_HITCHES_VALUE = "2";
    DEMO_CRASHES = "Crashes";
    DEMO_CRASHES_VALUE = "0";
    DEMO_LOAD = "Average load";
    DEMO_LOAD_VALUE = "2.2 s";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let plain = [
        tile(DEMO_AVERAGE, DEMO_AVERAGE_VALUE, Some(Tone::Ok), None),
        tile(DEMO_LOW, DEMO_LOW_VALUE, None, None),
        tile(
            DEMO_TO_DOWNLOAD,
            DEMO_TO_DOWNLOAD_VALUE,
            Some(Tone::Warn),
            None,
        ),
        tile(DEMO_FAILED, DEMO_FAILED_VALUE, Some(Tone::Err), None),
    ];
    let with_icons = [
        tile(
            DEMO_LOADED,
            DEMO_LOADED_VALUE,
            Some(Tone::Ok),
            Some(IconName::Ok),
        ),
        tile(
            DEMO_HITCHES,
            DEMO_HITCHES_VALUE,
            Some(Tone::Warn),
            Some(IconName::Warn),
        ),
        tile(
            DEMO_CRASHES,
            DEMO_CRASHES_VALUE,
            Some(Tone::Ok),
            Some(IconName::Err),
        ),
        tile(
            DEMO_LOAD,
            DEMO_LOAD_VALUE,
            Some(Tone::Muted),
            Some(IconName::Clock),
        ),
    ];
    StatTiles::new(&plain).show(ui);
    ui.add_space(tokens::GAP);
    StatTiles::new(&with_icons).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn the_tone_colours_the_icon_or_else_the_value() {
        let c = colours();
        assert_eq!(paint(&tile("a", "1", None, None), &c), (c.muted, c.text));
        assert_eq!(
            paint(&tile("a", "1", Some(Tone::Ok), None), &c),
            (c.muted, c.ok)
        );
        assert_eq!(
            paint(&tile("a", "1", Some(Tone::Warn), None), &c),
            (c.muted, c.warn)
        );
        assert_eq!(
            paint(&tile("a", "1", Some(Tone::Err), None), &c),
            (c.muted, c.err)
        );
        assert_eq!(
            paint(&tile("a", "1", Some(Tone::Muted), None), &c),
            (c.muted, c.muted)
        );
        assert_eq!(
            paint(&tile("a", "1", Some(Tone::Err), Some(IconName::Err)), &c),
            (c.err, c.text)
        );
        assert_eq!(
            paint(&tile("a", "1", None, Some(IconName::Clock)), &c),
            (c.muted, c.text)
        );
    }

    #[test]
    fn four_tiles_share_the_row_and_a_fifth_starts_the_next() {
        let c = colours();
        let tiles: Vec<StatTile> = (1..=5)
            .map(|n| tile(&format!("Tile {n}"), &format!("{n}0"), None, None))
            .collect();
        let h = testing::harness_state(egui::Rect::NOTHING, |ui, grid| {
            *grid = StatTiles::new(&tiles).show(ui).rect;
        });
        let grid = *h.state();
        let bodies: Vec<egui::Rect> = testing::rects(&h)
            .iter()
            .filter(|r| r.fill == c.raise2)
            .map(|r| r.rect)
            .collect();
        assert_eq!(bodies.len(), 5);
        let column = (grid.width() - 3.0 * tokens::GAP) / 4.0;
        for body in &bodies {
            testing::assert_close(body.width(), column);
            testing::assert_close(body.height(), bodies[0].height());
        }
        testing::assert_close(bodies[1].left(), bodies[0].right() + tokens::GAP);
        testing::assert_close(bodies[3].right(), grid.right());
        testing::assert_close(bodies[4].left(), grid.left());
        testing::assert_close(bodies[4].top(), bodies[0].bottom() + tokens::GAP);
        testing::assert_close(grid.height(), 2.0 * bodies[0].height() + tokens::GAP);
        assert!(bodies[0].height() >= 2.0 * PAD_Y + 2.0 * VALUE_MARGIN);
        // The label and the value are text a screen reader finds.
        let label = testing::node(&h, egui::Role::Label, "Tile 2").rect();
        let value = testing::node(&h, egui::Role::Label, "20").rect();
        assert!(bodies[1].contains_rect(label) && bodies[1].contains_rect(value));
        assert!(label.bottom() <= value.top() + 0.1);
        testing::assert_close(label.center().x, bodies[1].center().x);
        testing::assert_close(value.center().x, bodies[1].center().x);
        assert_eq!(testing::text_colour(&h, "Tile 2"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "20"), Some(c.text));
    }

    #[test]
    fn an_icon_sits_before_the_label_and_the_value_keeps_the_text_colour() {
        let c = colours();
        let tiles = [
            tile("Hitches", "2", Some(Tone::Warn), Some(IconName::Warn)),
            tile("Failed", "3", Some(Tone::Err), None),
        ];
        let h = testing::harness(|ui| {
            StatTiles::new(&tiles).show(ui);
        });
        assert_eq!(testing::text_colour(&h, "2"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "3"), Some(c.err));
        let bodies: Vec<egui::Rect> = testing::rects(&h)
            .iter()
            .filter(|r| r.fill == c.raise2)
            .map(|r| r.rect)
            .collect();
        // The label moves right by half the icon and its gap, so the two are centred together.
        let label = testing::node(&h, egui::Role::Label, "Hitches").rect();
        testing::assert_close(
            label.center().x,
            bodies[0].center().x + f32::midpoint(ICON, ICON_GAP),
        );
    }

    #[test]
    fn high_contrast_adds_a_border_and_no_tiles_take_no_room() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let tiles = [tile("Average", "74 fps", Some(Tone::Ok), None)];
        let h = testing::harness_in(hc, |ui| {
            StatTiles::new(&tiles).show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == line && (r.stroke.width - 1.0).abs() < f32::EPSILON)
        );
        let height = testing::probe(|ui| StatTiles::new(&[]).show(ui).rect.height());
        testing::assert_close(height, 0.0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Label, DEMO_AVERAGE)
                .is_some()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Label, DEMO_LOAD_VALUE)
                .is_some()
        );
    }
}
