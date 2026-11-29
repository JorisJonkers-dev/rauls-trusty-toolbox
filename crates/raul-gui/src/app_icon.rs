// SPDX-License-Identifier: GPL-3.0-only
//! The launcher icon: the demo's `app` icon (a gear and a wrench, `docs/design/demo/src/icons.js`) in the brand's
//! amber on a rounded `raise2` tile. One source makes every size and format: the path data of [`Icon::App`], the
//! same that the top bar draws, is rasterised here without any library, so the window's icon at run time, the
//! packaged PNG, ICO and ICNS files under `packaging/icons/` (made by `examples/make_app_icons.rs`) and the SVG
//! beside them all show the same shapes. A test regenerates the sizes and compares them with the committed files.

#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::similar_names,
    clippy::many_single_char_names,
    clippy::too_many_lines
)]

use crate::icons::{self, Icon};
use crate::theme;
use eframe::egui::Pos2;

/// The sizes the packaged PNG files come in: the freedesktop sizes the Linux packages install, and what the ICO
/// and ICNS containers hold.
pub const SIZES: [u32; 7] = [16, 32, 48, 64, 128, 256, 512];

/// The window's icon: large enough for every taskbar and switcher, which scale it down themselves.
pub const WINDOW_SIZE: u32 = 256;

/// The tile's margin and corner radius, as shares of the side.
const MARGIN: f32 = 0.04;
const RADIUS: f32 = 0.2;
/// The side of the glyph's 24 unit grid, as a share of the side.
const GLYPH: f32 = 0.72;

fn shade(v: u8) -> f32 {
    f32::from(v)
}

/// The icon as straight (not premultiplied) RGBA, `size` pixels square, rows from the top.
pub fn rgba(size: u32) -> Vec<u8> {
    let side = size as f32;
    let tokens = theme::DARK;
    let tile = [
        shade(tokens.raise2.0),
        shade(tokens.raise2.1),
        shade(tokens.raise2.2),
    ];
    let ink = [
        shade(tokens.brand.0),
        shade(tokens.brand.1),
        shade(tokens.brand.2),
    ];
    let n = (size * size) as usize;
    // Coverage of the tile and of the glyph per pixel, from distances to the shapes.
    let mut tile_cover = vec![0.0_f32; n];
    let (half, radius) = (side * (0.5 - MARGIN), side * RADIUS);
    for y in 0..size {
        for x in 0..size {
            let (px, py) = (x as f32 + 0.5 - side / 2.0, y as f32 + 0.5 - side / 2.0);
            let (qx, qy) = (px.abs() - (half - radius), py.abs() - (half - radius));
            let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
            let distance = outside + qx.max(qy).min(0.0) - radius;
            tile_cover[(y * size + x) as usize] = (0.5 - distance).clamp(0.0, 1.0);
        }
    }
    let mut ink_cover = vec![0.0_f32; n];
    let scale = side * GLYPH / 24.0;
    let origin = side * (1.0 - GLYPH) / 2.0;
    let to_pixels = |p: Pos2| Pos2::new(origin + p.x * scale, origin + p.y * scale);
    for (points, width) in icons::strokes(Icon::App) {
        let reach = width * scale / 2.0;
        let pts: Vec<Pos2> = points.into_iter().map(to_pixels).collect();
        let segments: Vec<(Pos2, Pos2)> = if pts.len() == 1 {
            vec![(pts[0], pts[0])]
        } else {
            pts.windows(2).map(|w| (w[0], w[1])).collect()
        };
        for (a, b) in segments {
            let lo_x = (a.x.min(b.x) - reach - 1.0).floor().max(0.0) as u32;
            let hi_x = ((a.x.max(b.x) + reach + 1.0).ceil() as u32).min(size - 1);
            let lo_y = (a.y.min(b.y) - reach - 1.0).floor().max(0.0) as u32;
            let hi_y = ((a.y.max(b.y) + reach + 1.0).ceil() as u32).min(size - 1);
            for y in lo_y..=hi_y {
                for x in lo_x..=hi_x {
                    let p = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let d = distance_to_segment(p, a, b);
                    let cover = (reach - d + 0.5).clamp(0.0, 1.0);
                    let cell = &mut ink_cover[(y * size + x) as usize];
                    *cell = cell.max(cover);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(n * 4);
    for i in 0..n {
        // The glyph over the tile, both straight colours: the result's alpha is the union of the two coverages.
        let (t, g) = (tile_cover[i], ink_cover[i] * tile_cover[i].max(0.0));
        let alpha = g + t * (1.0 - g);
        for c in 0..3 {
            let value = if alpha > 0.0 {
                (ink[c] * g + tile[c] * t * (1.0 - g)) / alpha
            } else {
                0.0
            };
            out.push(value.round().clamp(0.0, 255.0) as u8);
        }
        out.push((alpha * 255.0).round().clamp(0.0, 255.0) as u8);
    }
    out
}

fn distance_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let length_squared = ab.x * ab.x + ab.y * ab.y;
    let t = if length_squared > 0.0 {
        (((p.x - a.x) * ab.x + (p.y - a.y) * ab.y) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let nearest = Pos2::new(a.x + ab.x * t, a.y + ab.y * t);
    ((p.x - nearest.x).powi(2) + (p.y - nearest.y).powi(2)).sqrt()
}

/// The window's icon data for eframe: the launcher icon at [`WINDOW_SIZE`].
pub fn window_icon() -> eframe::egui::IconData {
    eframe::egui::IconData {
        rgba: rgba(WINDOW_SIZE),
        width: WINDOW_SIZE,
        height: WINDOW_SIZE,
    }
}

/// An ICO file holding `images` (side, PNG bytes): Windows reads PNG images inside an ICO from Vista on, and 256 is
/// written as 0, as the format has it. Every side must be 256 or less.
pub fn ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![0, 0, 1, 0];
    out.extend_from_slice(
        &u16::try_from(images.len())
            .unwrap_or(u16::MAX)
            .to_le_bytes(),
    );
    let mut offset = 6 + 16 * images.len();
    for (side, png) in images {
        let byte = u8::try_from(*side).unwrap_or(0);
        out.extend_from_slice(&[byte, byte, 0, 0, 1, 0, 32, 0]);
        out.extend_from_slice(&u32::try_from(png.len()).unwrap_or(0).to_le_bytes());
        out.extend_from_slice(&u32::try_from(offset).unwrap_or(0).to_le_bytes());
        offset += png.len();
    }
    for (_, png) in images {
        out.extend_from_slice(png);
    }
    out
}

/// The ICNS type code of a PNG image of `side` pixels, or none when macOS has no such type.
pub const fn icns_type(side: u32) -> Option<[u8; 4]> {
    match side {
        16 => Some(*b"icp4"),
        32 => Some(*b"icp5"),
        64 => Some(*b"icp6"),
        128 => Some(*b"ic07"),
        256 => Some(*b"ic08"),
        512 => Some(*b"ic09"),
        _ => None,
    }
}

/// An ICNS file holding `images` (side, PNG bytes) for the sizes macOS has a type for; the others are left out.
pub fn icns(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut body = Vec::new();
    for (side, png) in images {
        if let Some(kind) = icns_type(*side) {
            body.extend_from_slice(&kind);
            body.extend_from_slice(&u32::try_from(png.len() + 8).unwrap_or(0).to_be_bytes());
            body.extend_from_slice(png);
        }
    }
    let mut out = b"icns".to_vec();
    out.extend_from_slice(&u32::try_from(body.len() + 8).unwrap_or(0).to_be_bytes());
    out.extend_from_slice(&body);
    out
}

/// The SVG source of the launcher icon (`packaging/icons/raul.svg`), written from the same path data.
pub fn svg() -> String {
    let t = theme::DARK;
    let hex = |c: theme::Rgb| format!("#{:02X}{:02X}{:02X}", c.0, c.1, c.2);
    let side = 1024.0_f32;
    let margin = side * MARGIN;
    let glyph = side * GLYPH;
    let scale = glyph / 24.0;
    let origin = side * (1.0 - GLYPH) / 2.0;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1024\" height=\"1024\" viewBox=\"0 0 1024 1024\">\n  \
<rect x=\"{margin}\" y=\"{margin}\" width=\"{w}\" height=\"{w}\" rx=\"{r}\" fill=\"{tile}\"/>\n  \
<g transform=\"translate({origin} {origin}) scale({scale})\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{markup}</g>\n</svg>\n",
        w = side - 2.0 * margin,
        r = side * RADIUS,
        tile = hex(t.raise2),
        ink = hex(t.brand),
        markup = icons::markup_of(Icon::App),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_a_tile_with_the_glyph_in_the_brand_colour_and_clear_corners() {
        let side = 128;
        let px = rgba(side);
        assert_eq!(px.len(), (side * side * 4) as usize);
        assert_eq!(px[3], 0, "the corner outside the tile is clear");
        let brand = theme::DARK.brand;
        let inked = px
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] == 255 && p[0] == brand.0 && p[1] == brand.1 && p[2] == brand.2)
            .count();
        assert!(
            inked > 100,
            "the glyph is drawn in the brand's amber: {inked}"
        );
        let raise2 = theme::DARK.raise2;
        let middle = ((side / 2) * side + 6) as usize * 4;
        assert_eq!(
            [px[middle], px[middle + 1], px[middle + 2], px[middle + 3]],
            [raise2.0, raise2.1, raise2.2, 255],
            "the tile inside the margin is raise2"
        );
    }

    #[test]
    fn the_svg_carries_the_path_data_of_the_apps_own_icon() {
        let svg = svg();
        assert!(svg.contains(icons::markup_of(Icon::App)));
        assert!(svg.contains("stroke-width=\"1.6\""));
    }

    #[test]
    fn an_ico_lists_each_image_with_its_size_and_place_and_an_icns_names_its_types() {
        let ico = ico(&[(16, vec![1, 2, 3]), (256, vec![4, 5])]);
        assert_eq!(&ico[..6], &[0, 0, 1, 0, 2, 0]);
        // The first entry: width and height 16, 3 bytes at offset 6 + 32.
        assert_eq!(&ico[6..8], &[16, 16]);
        assert_eq!(u32::from_le_bytes(ico[14..18].try_into().unwrap()), 3);
        assert_eq!(u32::from_le_bytes(ico[18..22].try_into().unwrap()), 38);
        // 256 is written as 0.
        assert_eq!(&ico[22..24], &[0, 0]);
        assert_eq!(&ico[38..], &[1, 2, 3, 4, 5]);

        let icns = icns(&[(16, vec![9; 4]), (24, vec![1]), (512, vec![7; 2])]);
        assert_eq!(&icns[..4], b"icns");
        assert_eq!(
            u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize,
            icns.len()
        );
        assert_eq!(&icns[8..12], b"icp4");
        assert_eq!(u32::from_be_bytes(icns[12..16].try_into().unwrap()), 12);
        // 24 pixels has no type and is left out; 512 follows.
        assert_eq!(&icns[20..24], b"ic09");
        assert_eq!(icns_type(24), None);
        assert_eq!(icns_type(64), Some(*b"icp6"));
    }

    #[test]
    fn the_window_icon_is_the_launcher_icon_at_its_size() {
        let icon = window_icon();
        assert_eq!((icon.width, icon.height), (WINDOW_SIZE, WINDOW_SIZE));
        assert_eq!(icon.rgba.len(), (WINDOW_SIZE * WINDOW_SIZE * 4) as usize);
        assert!(svg().starts_with("<svg"));
    }
}
