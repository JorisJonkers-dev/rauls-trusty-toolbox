// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPicture.vue` and `art.ts`: a location picture (16:9). The drawn scene for a kind of place, shaped by
//! the profile's look, its trees and the LOD quality; the caption under it. No game art.
//!
//! The wheel over the picture reports a zoom step at the pointer, as far as the wheel turned; a drag on a zoomed
//! picture reports a pan. The page keeps the zoom and the pan ([`View`] does what the demo's page does: 1 to 8 times,
//! never past an edge) and passes them back; a zoom step glides to its place, a drag follows the pointer at once.
//!
//! Added: [`Picture::texture`] and [`Picture::paint`], so the app can show a real picture in the same frame where the
//! demo draws its scene.

use super::context::{self, Place};
use super::empty::{draw_slot, kept_size};
use super::state;
use super::tokens;
use eframe::egui::{self, Color32, Pos2, Stroke, pos2, vec2};

crate::texts!(TEXTS {
    VAULT_SIGN = "VAULT";
});

/// The width of the grid a scene is drawn on.
pub const SCENE_W: f32 = 320.0;
/// The height of the grid a scene is drawn on.
pub const SCENE_H: f32 = 180.0;
/// The gap between the head, the picture and the caption.
pub const GAP: f32 = 6.0;
/// The gap between the words and the action in an empty frame.
pub const BLANK_GAP: f32 = 10.0;
/// The text size of the head line in rem.
pub const HEAD_REM: f32 = 0.88;
/// The closest a picture zooms.
pub const ZOOM_MAX: f32 = 8.0;
/// How much a pixel of wheel zooms (the exponent of the step).
pub const WHEEL_STEP: f32 = 0.0012;
/// The most pixels of wheel one step counts.
pub const WHEEL_MAX: f32 = 200.0;
/// The pixels a line and a page of wheel count as.
pub const WHEEL_UNITS: (f32, f32) = (16.0, 400.0);
/// The factor a press of the plus or minus key zooms by.
pub const KEY_ZOOM: f32 = 1.25;
/// How far an arrow key moves a zoomed picture, in fractions of the frame.
pub const KEY_PAN: f32 = 0.1;
/// How long a zoom step takes to glide to its place, in seconds.
pub const GLIDE: f32 = 0.18;
/// How many segments draw a curve of a scene.
const CURVE: usize = 12;
/// How many corners draw a circle or an ellipse of a scene.
const ROUND: usize = 28;

/// The LOD quality a picture is drawn for (`q`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quality {
    /// One far ridge, and haze over the distance.
    Performance,
    /// Two far ridges.
    Balanced,
    /// Three far ridges.
    High,
}

impl Quality {
    /// How many far ridges (and how dense the far view) the quality gives.
    pub fn far(self) -> usize {
        match self {
            Quality::Performance => 1,
            Quality::Balanced => 2,
            Quality::High => 3,
        }
    }
}

/// The kind of landmark of a scene (`kind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SceneKind {
    /// Houses and a water tower.
    Town,
    /// Towers.
    City,
    /// Broken walls.
    Ruins,
    /// The broken blocks of the Capital Wasteland.
    Ruinsdc,
    /// A roller coaster.
    Coaster,
    /// The dinosaur.
    Dino,
    /// Tents and a watch tower.
    Base,
    /// A quarry.
    Quarry,
    /// The dam.
    Dam,
    /// A lake.
    Water,
    /// Red rocks.
    Rocks,
    /// A lodge under snow.
    Lodge,
    /// A mountain with a mast.
    Mountain,
    /// Solar panels and a tower.
    Solar,
    /// A vault door.
    Vault,
    /// Fields and a house.
    Farm,
    /// A dome.
    Dome,
    /// A ship.
    Ship,
    /// One high tower.
    Tower,
    /// A fortress.
    Fortress,
    /// An obelisk.
    Monument,
    /// A memorial hall.
    Memorial,
    /// A bridge.
    Bridge,
}

impl SceneKind {
    /// Every kind with its key in the demo's `art.ts`.
    pub const ALL: [(&'static str, SceneKind); 23] = [
        ("town", SceneKind::Town),
        ("city", SceneKind::City),
        ("ruins", SceneKind::Ruins),
        ("ruinsdc", SceneKind::Ruinsdc),
        ("coaster", SceneKind::Coaster),
        ("dino", SceneKind::Dino),
        ("base", SceneKind::Base),
        ("quarry", SceneKind::Quarry),
        ("dam", SceneKind::Dam),
        ("water", SceneKind::Water),
        ("rocks", SceneKind::Rocks),
        ("lodge", SceneKind::Lodge),
        ("mountain", SceneKind::Mountain),
        ("solar", SceneKind::Solar),
        ("vault", SceneKind::Vault),
        ("farm", SceneKind::Farm),
        ("dome", SceneKind::Dome),
        ("ship", SceneKind::Ship),
        ("tower", SceneKind::Tower),
        ("fortress", SceneKind::Fortress),
        ("monument", SceneKind::Monument),
        ("memorial", SceneKind::Memorial),
        ("bridge", SceneKind::Bridge),
    ];

    /// The key of the kind in the demo.
    pub fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, kind)| *kind == self)
            .map_or("town", |(key, _)| key)
    }

    /// The kind the demo calls `key`; a town for a key it does not know.
    pub fn from_key(key: &str) -> SceneKind {
        Self::ALL
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(SceneKind::Town, |(_, kind)| *kind)
    }
}

/// What a scene shows (`SceneOpts` in `art.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    /// The kind of landmark.
    pub kind: SceneKind,
    /// The Capital Wasteland look (Tale of Two Wastelands).
    pub dc: bool,
    /// Lush trees in place of dry brush.
    pub trees: bool,
    /// The richer look: a deeper sky, clouds, lit windows.
    pub look: bool,
    /// The LOD quality.
    pub q: Option<Quality>,
    /// What tells two pictures of one kind apart.
    pub seed: Option<String>,
    /// What assistive technology calls the picture.
    pub label: String,
}

/// One shape of a scene, on the 320 by 180 grid.
#[derive(Debug, Clone, PartialEq)]
pub enum Prim {
    /// The sky: the whole grid, from one colour at the top to another at the bottom.
    Sky(Color32, Color32),
    /// A filled outline.
    Fill(Vec<Pos2>, Color32),
    /// A line of a width; with a dash and a gap when it is dashed.
    Line(Vec<Pos2>, Color32, f32, Option<(f32, f32)>),
    /// Words centred on a point, of a size.
    Text(Pos2, &'static str, f32, Color32),
}

/// `#RRGGBB` as a colour.
const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// `colour` at `opacity` (an SVG `opacity`).
fn at_opacity(colour: Color32, opacity: f32) -> Color32 {
    tokens::alpha(colour, opacity * 100.0)
}

/// The demo's `hash`: the seed of a scene from its kind and its seed text.
pub fn hash(text: &str) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for ch in text.chars() {
        let mut units = [0_u16; 2];
        let unit = ch.encode_utf16(&mut units)[0];
        h = (h ^ u32::from(unit)).wrapping_mul(16_777_619);
    }
    h % 2_147_483_646 + 1
}

/// The demo's `rnd`: the same numbers for the same seed, each from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rnd(u64);

impl Rnd {
    /// A generator that starts at `seed`.
    pub fn new(seed: u32) -> Self {
        Self(u64::from(seed))
    }

    /// The next number.
    pub fn number(&mut self) -> f32 {
        self.0 = (self.0 * 16_807) % 2_147_483_647;
        ((self.0 - 1) as f64 / 2_147_483_646.0) as f32
    }
}

/// The numbers of an SVG path, and the letters between them.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Command(char),
    Number(f32),
}

fn tokens_of(d: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut number = String::new();
    let flush = |number: &mut String, out: &mut Vec<Token>| {
        if let Ok(value) = number.parse::<f32>() {
            out.push(Token::Number(value));
        }
        number.clear();
    };
    for ch in d.chars() {
        if ch.is_ascii_digit() || ch == '.' {
            number.push(ch);
        } else {
            flush(&mut number, &mut out);
            if ch == '-' {
                number.push(ch);
            } else if ch.is_ascii_alphabetic() {
                out.push(Token::Command(ch));
            }
        }
    }
    flush(&mut number, &mut out);
    out
}

/// Adds the curve from the last point of `out` through the control points `c1` and `c2` to `end`.
fn curve(out: &mut Vec<Pos2>, c1: Pos2, c2: Pos2, end: Pos2) {
    let Some(start) = out.last().copied() else {
        return;
    };
    for step in 1..=CURVE {
        let t = step as f32 / CURVE as f32;
        let u = 1.0 - t;
        let point = start.to_vec2() * (u * u * u)
            + c1.to_vec2() * (3.0 * u * u * t)
            + c2.to_vec2() * (3.0 * u * t * t)
            + end.to_vec2() * (t * t * t);
        out.push(point.to_pos2());
    }
}

/// The outlines of an SVG path (`d`), curves as short lines: each with whether it is closed. It reads the commands
/// the demo's drawings use: M, L, H, V, C, S, Q, T and Z, absolute and relative.
pub fn path(d: &str) -> Vec<(Vec<Pos2>, bool)> {
    let tokens = tokens_of(d);
    let mut subpaths: Vec<(Vec<Pos2>, bool)> = Vec::new();
    let mut current = Pos2::ZERO;
    let mut start = Pos2::ZERO;
    // The last control point, for the smooth curves that mirror it.
    let mut control: Option<Pos2> = None;
    let mut command = 'M';
    let mut i = 0;
    let take = |i: &mut usize| -> Option<f32> {
        match tokens.get(*i) {
            Some(Token::Number(value)) => {
                *i += 1;
                Some(*value)
            }
            _ => None,
        }
    };
    while i < tokens.len() {
        if let Token::Command(letter) = tokens[i] {
            command = letter;
            i += 1;
            if matches!(letter, 'Z' | 'z') {
                if let Some(last) = subpaths.last_mut() {
                    last.1 = true;
                }
                current = start;
                control = None;
                continue;
            }
        }
        let relative = command.is_ascii_lowercase();
        let origin = if relative {
            current.to_vec2()
        } else {
            egui::Vec2::ZERO
        };
        let point = |i: &mut usize| -> Option<Pos2> {
            let x = take(i)?;
            let y = take(i)?;
            Some(pos2(x, y) + origin)
        };
        let before = i;
        match command.to_ascii_uppercase() {
            'M' => {
                let Some(to) = point(&mut i) else { break };
                subpaths.push((vec![to], false));
                (current, start, control) = (to, to, None);
                // More pairs after a move are lines.
                command = if relative { 'l' } else { 'L' };
            }
            'L' => {
                let Some(to) = point(&mut i) else { break };
                (current, control) = (to, None);
            }
            'H' => {
                let Some(x) = take(&mut i) else { break };
                current.x = if relative { current.x + x } else { x };
                control = None;
            }
            'V' => {
                let Some(y) = take(&mut i) else { break };
                current.y = if relative { current.y + y } else { y };
                control = None;
            }
            'C' | 'S' | 'Q' | 'T' => {
                let shape = command.to_ascii_uppercase();
                let mirrored = current + (current - control.unwrap_or(current));
                let first = if matches!(shape, 'C' | 'Q') {
                    let Some(c1) = point(&mut i) else { break };
                    c1
                } else {
                    mirrored
                };
                let second = if matches!(shape, 'C' | 'S') {
                    let Some(c2) = point(&mut i) else { break };
                    Some(c2)
                } else {
                    None
                };
                let Some(end) = point(&mut i) else { break };
                if subpaths.is_empty() {
                    subpaths.push((vec![current], false));
                }
                let (c1, c2, kept) = match second {
                    Some(c2) => (first, c2, c2),
                    // A curve with one control point is the same curve with two, each two thirds of the way to it.
                    None => (
                        current + (first - current) * (2.0 / 3.0),
                        end + (first - end) * (2.0 / 3.0),
                        first,
                    ),
                };
                if subpaths.last().is_some_and(|last| last.1) {
                    subpaths.push((vec![current], false));
                }
                if let Some(last) = subpaths.last_mut() {
                    curve(&mut last.0, c1, c2, end);
                }
                (current, control) = (end, Some(kept));
                continue;
            }
            _ => break,
        }
        if i == before {
            break;
        }
        if !matches!(command, 'M' | 'm') || subpaths.is_empty() {
            match subpaths.last_mut() {
                // A line after a closed outline starts a new one where that one began.
                Some(last) if !last.1 => {
                    if last.0.last() != Some(&current) {
                        last.0.push(current);
                    }
                }
                _ => subpaths.push((vec![start, current], false)),
            }
        }
    }
    subpaths
}

/// The triangles that fill the outline `points`, which need not be convex: the indices of their corners.
#[allow(clippy::many_single_char_names)]
pub fn triangulate(points: &[Pos2]) -> Vec<[usize; 3]> {
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
    let count = points.len();
    if count < 3 {
        return Vec::new();
    }
    let area: f32 = (0..count)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % count]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let mut ring: Vec<usize> = if area >= 0.0 {
        (0..count).collect()
    } else {
        (0..count).rev().collect()
    };
    let mut triangles = Vec::with_capacity(count - 2);
    while ring.len() > 3 {
        let len = ring.len();
        let ear = (0..len).find_map(|i| {
            let (ia, ib, ic) = (ring[(i + len - 1) % len], ring[i], ring[(i + 1) % len]);
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            let turn = cross(a, b, c);
            if turn.abs() <= 1e-6 {
                // A corner on a straight line adds nothing.
                return Some((i, None));
            }
            let holds_another = || {
                ring.iter().any(|&j| {
                    let p = points[j];
                    j != ia
                        && j != ib
                        && j != ic
                        && p != a
                        && p != b
                        && p != c
                        // A corner on the edge of the ear counts: cutting there would cover what is outside.
                        && cross(a, b, p) >= 0.0
                        && cross(b, c, p) >= 0.0
                        && cross(c, a, p) >= 0.0
                })
            };
            (turn > 0.0 && !holds_another()).then_some((i, Some([ia, ib, ic])))
        });
        let Some((i, triangle)) = ear else { break };
        triangles.extend(triangle);
        ring.remove(i);
    }
    // What is left is a triangle, or an outline too odd to cut: a fan from its first corner.
    for pair in ring[1..].windows(2) {
        triangles.push([ring[0], pair[0], pair[1]]);
    }
    triangles
}

/// Whether the outline `points` is convex.
fn is_convex(points: &[Pos2]) -> bool {
    let count = points.len();
    let mut sign = 0.0_f32;
    for i in 0..count {
        let (a, b, c) = (points[i], points[(i + 1) % count], points[(i + 2) % count]);
        let turn = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
        if turn.abs() > 1e-6 {
            if sign != 0.0 && turn.signum() != sign {
                return false;
            }
            sign = turn.signum();
        }
    }
    true
}

/// The shapes of a scene as they are collected.
#[derive(Debug, Default)]
struct Draw {
    prims: Vec<Prim>,
}

impl Draw {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        let points = vec![
            pos2(x, y),
            pos2(x + w, y),
            pos2(x + w, y + h),
            pos2(x, y + h),
        ];
        self.prims.push(Prim::Fill(points, colour));
    }

    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, colour: Color32) {
        self.prims.push(Prim::Fill(round(cx, cy, rx, ry), colour));
    }

    fn fill(&mut self, d: &str, colour: Color32) {
        for (points, _) in path(d) {
            self.prims.push(Prim::Fill(points, colour));
        }
    }

    fn stroke(&mut self, d: &str, colour: Color32, width: f32) {
        self.dashed(d, colour, width, None);
    }

    fn dashed(&mut self, d: &str, colour: Color32, width: f32, dash: Option<(f32, f32)>) {
        for (mut points, closed) in path(d) {
            if closed && let Some(first) = points.first().copied() {
                points.push(first);
            }
            self.prims.push(Prim::Line(points, colour, width, dash));
        }
    }

    /// A house: a wall and a roof.
    fn house(&mut self, x: f32, w: f32, h: f32) {
        self.rect(x, 126.0 - h, w, h, BROWN);
        let roof = vec![
            pos2(x - 4.0, 128.0 - h),
            pos2(x + w / 2.0, 114.0 - h),
            pos2(x + w + 4.0, 128.0 - h),
        ];
        self.prims.push(Prim::Fill(roof, BROWN));
    }

    /// A tower of a city, with a lit window in the richer look.
    fn tower(&mut self, x: f32, w: f32, h: f32, rich: bool) {
        self.rect(x, 126.0 - h, w, h, DUSK);
        if rich {
            self.rect(x + 4.0, 132.0 - h, 4.0, 4.0, LIT);
        }
    }
}

/// The outline of an ellipse.
fn round(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..ROUND)
        .map(|step| {
            let angle = step as f32 / ROUND as f32 * std::f32::consts::TAU;
            pos2(cx + rx * angle.cos(), cy + ry * angle.sin())
        })
        .collect()
}

const BROWN: Color32 = hex(0x5A_46_36);
const DUSK: Color32 = hex(0x3D_35_50);
const STEEL: Color32 = hex(0x8C_87_7C);
const LIT: Color32 = hex(0xFF_D2_7A);
const UNLIT: Color32 = hex(0x6E_6A_62);
const WATER: Color32 = hex(0x3E_6F_8E);

/// The landmark of a kind of place (`landmark` in `art.ts`).
fn landmark(draw: &mut Draw, kind: SceneKind, rich: bool) {
    let lit = |colour: Color32| if rich { colour } else { UNLIT };
    match kind {
        SceneKind::Town => {
            draw.house(60.0, 34.0, 22.0);
            draw.house(118.0, 26.0, 16.0);
            draw.house(170.0, 22.0, 14.0);
            draw.rect(226.0, 74.0, 4.0, 50.0, BROWN);
            draw.rect(242.0, 74.0, 4.0, 50.0, BROWN);
            draw.ellipse(236.0, 72.0, 16.0, 10.0, BROWN);
        }
        SceneKind::City => {
            for i in 0..6 {
                let (x, h) = (70.0 + i as f32 * 32.0, 66.0 - (i % 3) as f32 * 14.0);
                draw.tower(x, 22.0, h, rich);
            }
            draw.fill("M150 48 l6 -14 l6 14Z", DUSK);
        }
        SceneKind::Ruins => {
            for i in 0..4 {
                let (x, odd) = (60 + i * 52, i % 2);
                let outline = format!(
                    "M{x} 126 v-{} l12 -6 l6 10 l10 -4 v{}Z",
                    30 + odd * 18,
                    36 + odd * 14
                );
                draw.fill(&outline, DUSK);
            }
        }
        SceneKind::Ruinsdc => {
            for i in 0..5 {
                let (x, step) = (40 + i * 52, i % 3);
                let outline = format!(
                    "M{x} 126 v-{} h10 l6 -8 l8 12 h8 v{}Z",
                    26 + step * 14,
                    22 + step * 14
                );
                draw.fill(&outline, hex(0x4A_4A_44));
            }
        }
        SceneKind::Coaster => {
            draw.house(70.0, 50.0, 26.0);
            draw.stroke("M140 126 C160 60 200 60 214 96 S260 70 290 126", STEEL, 3.0);
        }
        SceneKind::Dino => {
            draw.house(60.0, 40.0, 14.0);
            draw.fill(
                "M180 126 v-20 h-10 l10 -30 c10 -8 26 -6 30 6 l-8 4 v40",
                hex(0x4E_7A_4A),
            );
        }
        SceneKind::Base => {
            draw.dashed("M30 124 H290", STEEL, 2.0, Some((2.0, 4.0)));
            for i in 0..3 {
                let outline = format!("M{} 124 l20 -18 l20 18Z", 70 + i * 60);
                draw.fill(&outline, hex(0x6A_64_50));
            }
            draw.rect(250.0, 84.0, 6.0, 40.0, STEEL);
            draw.rect(243.0, 80.0, 20.0, 8.0, STEEL);
        }
        SceneKind::Quarry => {
            draw.fill(
                "M20 126 L70 96 L130 104 L170 92 L240 110 L300 126Z",
                hex(0x8E_7E_66),
            );
            draw.fill("M80 126 L110 108 L150 126Z", hex(0x6E_60_4C));
        }
        SceneKind::Dam => {
            draw.fill(
                "M40 100 Q160 140 280 100 L280 132 Q160 160 40 132Z",
                hex(0xC8_BB_A6),
            );
            draw.fill("M40 132 Q160 160 280 132 V180 H40Z", WATER);
            draw.rect(120.0, 84.0, 10.0, 26.0, hex(0x9A_8E_7C));
            draw.rect(190.0, 84.0, 10.0, 26.0, hex(0x9A_8E_7C));
        }
        SceneKind::Water => {
            draw.fill("M0 132 Q80 124 160 132 T320 130 V180 H0Z", WATER);
            draw.stroke(
                "M40 140 h30 M150 150 h40 M230 142 h28",
                at_opacity(hex(0x9C_C3_D8), 0.6),
                1.5,
            );
            draw.house(250.0, 20.0, 12.0);
        }
        SceneKind::Rocks => {
            draw.fill(
                "M30 130 L60 84 L92 92 L118 130Z M180 130 L214 70 L250 80 L282 130Z",
                hex(0xA4_55_3E),
            );
            draw.fill("M60 84 L92 92 L88 104 L64 98Z", hex(0xC0_70_5A));
        }
        SceneKind::Lodge => {
            draw.fill(
                "M60 74 L120 100 L240 100 L300 74",
                at_opacity(hex(0xE8_EE_F2), 0.5),
            );
            draw.house(130.0, 70.0, 30.0);
            draw.rect(148.0, 104.0, 10.0, 10.0, lit(LIT));
        }
        SceneKind::Mountain => {
            draw.fill("M60 126 L160 46 L260 126Z", hex(0x5E_58_68));
            draw.stroke("M160 46 v-22 M152 30 h16", STEEL, 2.0);
            draw.ellipse(160.0, 22.0, 3.0, 3.0, lit(hex(0xFF_7A_7A)));
        }
        SceneKind::Solar => {
            // The panels lean: the demo skews them by 20 degrees.
            let lean = (-20.0_f32).to_radians().tan();
            for i in 0..7 {
                let (x, y) = (30.0 + i as f32 * 36.0, 118.0);
                let corner = |x: f32, y: f32| pos2(x + y * lean, y);
                let panel = vec![
                    corner(x, y),
                    corner(x + 26.0, y),
                    corner(x + 26.0, y + 6.0),
                    corner(x, y + 6.0),
                ];
                draw.prims.push(Prim::Fill(panel, hex(0x7E_A6_C0)));
            }
            draw.rect(230.0, 60.0, 12.0, 64.0, STEEL);
            draw.ellipse(236.0, 58.0, 8.0, 8.0, lit(hex(0xFF_E6_A0)));
        }
        SceneKind::Vault => {
            draw.fill("M80 126 Q160 70 240 126Z", hex(0x7A_6E_5C));
            draw.ellipse(160.0, 112.0, 14.0, 14.0, hex(0x9A_9A_90));
            let mut rim = round(160.0, 112.0, 14.0, 14.0);
            rim.push(rim[0]);
            draw.prims.push(Prim::Line(rim, UNLIT, 3.0, None));
            draw.prims
                .push(Prim::Text(pos2(160.0, 113.0), VAULT_SIGN, 9.0, DUSK));
        }
        SceneKind::Farm => {
            for i in 0..5 {
                let outline = format!("M20 {} H300", 130 + i * 6);
                draw.stroke(&outline, hex(0x5F_7A_44), 2.0);
            }
            draw.house(220.0, 36.0, 20.0);
        }
        SceneKind::Dome => {
            draw.fill("M90 128 Q160 52 230 128Z", UNLIT);
            draw.stroke("M110 128 Q160 78 210 128", STEEL, 3.0);
            draw.rect(150.0, 66.0, 20.0, 8.0, STEEL);
        }
        SceneKind::Ship => {
            draw.fill("M30 134 L60 104 H250 L290 134Z", hex(0x5A_5A_58));
            draw.rect(120.0, 76.0, 16.0, 28.0, hex(0x5A_5A_58));
            draw.fill("M0 136 H320 V180 H0Z", hex(0x3E_5A_58));
        }
        SceneKind::Tower => {
            draw.rect(140.0, 36.0, 40.0, 90.0, UNLIT);
            draw.rect(134.0, 30.0, 52.0, 8.0, UNLIT);
            if rich {
                for i in 0..4 {
                    let y = 48.0 + i as f32 * 18.0;
                    draw.rect(148.0, y, 6.0, 6.0, LIT);
                    draw.rect(166.0, y, 6.0, 6.0, LIT);
                }
            }
        }
        SceneKind::Fortress => {
            draw.fill("M70 126 V92 L90 82 H230 L250 92 V126Z", hex(0x5E_5E_5A));
            draw.fill("M150 82 L160 60 L170 82Z", hex(0x5E_5E_5A));
        }
        SceneKind::Monument => {
            draw.fill(
                "M152 126 L156 30 L160 22 L164 30 L168 126Z",
                hex(0xC8_C2_B4),
            );
            draw.rect(100.0, 124.0, 120.0, 4.0, STEEL);
        }
        SceneKind::Memorial => {
            draw.fill("M90 126 V100 H230 V126Z", hex(0xC8_C2_B4));
            draw.fill("M100 100 Q160 50 220 100Z", hex(0xB8_B2_A4));
            for i in 0..5 {
                draw.rect(104.0 + i as f32 * 26.0, 100.0, 4.0, 26.0, hex(0x9A_94_8A));
            }
        }
        SceneKind::Bridge => {
            draw.stroke("M0 104 H320", UNLIT, 8.0);
            for i in 0..4 {
                draw.rect(40.0 + i as f32 * 80.0, 104.0, 8.0, 40.0, UNLIT);
            }
            draw.house(150.0, 24.0, 12.0);
        }
    }
}

impl Scene {
    /// A scene of `kind` that assistive technology calls `label`.
    pub fn new(kind: SceneKind, label: impl Into<String>) -> Self {
        Self {
            kind,
            dc: false,
            trees: false,
            look: false,
            q: None,
            seed: None,
            label: label.into(),
        }
    }

    /// The Capital Wasteland look or not.
    #[must_use]
    pub fn dc(mut self, dc: bool) -> Self {
        self.dc = dc;
        self
    }

    /// Lush trees or dry brush.
    #[must_use]
    pub fn trees(mut self, trees: bool) -> Self {
        self.trees = trees;
        self
    }

    /// The richer look or not.
    #[must_use]
    pub fn look(mut self, look: bool) -> Self {
        self.look = look;
        self
    }

    /// The LOD quality.
    #[must_use]
    pub fn q(mut self, q: impl Into<Option<Quality>>) -> Self {
        self.q = q.into();
        self
    }

    /// What tells two pictures of one kind apart.
    #[must_use]
    pub fn seed(mut self, seed: impl Into<String>) -> Self {
        self.seed = Some(seed.into());
        self
    }

    /// The shapes of the scene on the 320 by 180 grid, in paint order (`scene` in `art.ts`).
    pub fn prims(&self) -> Vec<Prim> {
        let seed = format!("{}{}", self.kind.key(), self.seed.as_deref().unwrap_or(""));
        let mut r = Rnd::new(hash(&seed));
        let (lush, rich) = (self.trees, self.look);
        let sky = match (self.dc, rich) {
            (true, true) => (hex(0x3E_5A_4E), hex(0xB7_B9_8A)),
            (true, false) => (hex(0x56_68_5E), hex(0xA9_A8_8A)),
            (false, true) => (hex(0x2E_4A_78), hex(0xE7_9A_5B)),
            (false, false) => (hex(0x4A_6A_8E), hex(0xC9_B4_8E)),
        };
        let mut draw = Draw::default();
        draw.prims.push(Prim::Sky(sky.0, sky.1));
        // The sun.
        let (cx, cy) = (230.0 + r.number() * 50.0, 36.0 + r.number() * 16.0);
        let (radius, colour) = if rich {
            (13.0, hex(0xFF_D9_A0))
        } else {
            (10.0, hex(0xF3_E6_C4))
        };
        draw.ellipse(cx, cy, radius, radius, at_opacity(colour, 0.95));
        if rich {
            for _ in 0..4 {
                let (cx, cy) = (40.0 + r.number() * 240.0, 22.0 + r.number() * 30.0);
                let rx = 18.0 + r.number() * 22.0;
                draw.ellipse(cx, cy, rx, 4.0, at_opacity(Color32::WHITE, 0.18));
            }
        }
        // The far ridges: more of them with a higher quality.
        let ridges = [hex(0x7A_6C_8E), hex(0x8E_7A_78), hex(0x9C_84_68)];
        for (layer, colour) in ridges
            .into_iter()
            .enumerate()
            .take(self.q.map_or(1, Quality::far))
        {
            let depth = layer as f32;
            let y0 = 96.0 + depth * 6.0;
            let mut points = vec![pos2(0.0, y0)];
            for step in 0..=16 {
                let y = y0 - 8.0 - r.number() * (22.0 - depth * 5.0);
                points.push(pos2(step as f32 * 20.0, y));
            }
            points.push(pos2(SCENE_W, SCENE_H));
            points.push(pos2(0.0, SCENE_H));
            draw.prims
                .push(Prim::Fill(points, at_opacity(colour, 0.55 + depth * 0.15)));
        }
        let ground = match (self.dc, rich) {
            (true, _) => hex(0x7E_7A_62),
            (false, true) => hex(0xB9_8A_5A),
            (false, false) => hex(0xA8_90_70),
        };
        draw.fill("M0 128 Q80 118 160 126 T320 122 V180 H0Z", ground);
        landmark(&mut draw, self.kind, rich);
        for _ in 0..if lush { 9 } else { 3 } {
            let (x, y) = (12.0 + r.number() * 296.0, 132.0 + r.number() * 30.0);
            let h = 10.0 + r.number() * 12.0;
            if lush {
                let trunk = vec![pos2(x, y), pos2(x, y - h)];
                draw.prims
                    .push(Prim::Line(trunk, hex(0x4E_3B_2A), 2.0, None));
                let (rx, ry) = (6.0 + r.number() * 4.0, 5.0 + r.number() * 3.0);
                draw.ellipse(x, y - h, rx, ry, hex(0x5F_7A_44));
            } else {
                for (dx, dy) in [(-4.0, -8.0), (3.0, -10.0), (6.0, -6.0)] {
                    let twig = vec![pos2(x, y), pos2(x + dx, y + dy)];
                    draw.prims
                        .push(Prim::Line(twig, hex(0x6E_6A_44), 1.6, None));
                }
            }
        }
        if self.q == Some(Quality::Performance) {
            // Haze over the distance.
            draw.rect(0.0, 0.0, SCENE_W, 110.0, at_opacity(hex(0xC9_B4_8E), 0.18));
        }
        draw.prims
    }

    /// Paints the scene over `rect`: the whole of `rect` is covered and the scene keeps its shape, so what does not
    /// fit is cut off at the edges of the painter's clip rectangle.
    pub fn paint(&self, painter: &egui::Painter, rect: egui::Rect) {
        let scale = (rect.width() / SCENE_W).max(rect.height() / SCENE_H);
        let origin = rect.center() - vec2(SCENE_W, SCENE_H) * (scale / 2.0);
        let at = |p: Pos2| origin + p.to_vec2() * scale;
        for prim in self.prims() {
            match prim {
                Prim::Sky(top, bottom) => {
                    let mut mesh = egui::Mesh::default();
                    let grid = egui::Rect::from_min_size(Pos2::ZERO, vec2(SCENE_W, SCENE_H));
                    mesh.colored_vertex(at(grid.left_top()), top);
                    mesh.colored_vertex(at(grid.right_top()), top);
                    mesh.colored_vertex(at(grid.right_bottom()), bottom);
                    mesh.colored_vertex(at(grid.left_bottom()), bottom);
                    mesh.add_triangle(0, 1, 2);
                    mesh.add_triangle(0, 2, 3);
                    painter.add(egui::Shape::mesh(mesh));
                }
                Prim::Fill(points, colour) => {
                    let placed: Vec<Pos2> = points.iter().map(|p| at(*p)).collect();
                    if is_convex(&placed) {
                        painter.add(egui::Shape::convex_polygon(placed, colour, Stroke::NONE));
                    } else {
                        let mut mesh = egui::Mesh::default();
                        for point in &placed {
                            mesh.colored_vertex(*point, colour);
                        }
                        for [a, b, c] in triangulate(&placed) {
                            mesh.add_triangle(a as u32, b as u32, c as u32);
                        }
                        painter.add(egui::Shape::mesh(mesh));
                    }
                }
                Prim::Line(points, colour, width, dash) => {
                    let placed: Vec<Pos2> = points.iter().map(|p| at(*p)).collect();
                    let stroke = Stroke::new(width * scale, colour);
                    match dash {
                        Some((length, gap)) => painter.extend(egui::Shape::dashed_line(
                            &placed,
                            stroke,
                            length * scale,
                            gap * scale,
                        )),
                        None => {
                            painter.line(placed, stroke);
                        }
                    }
                }
                Prim::Text(centre, text, size, colour) => {
                    painter.text(
                        at(centre),
                        egui::Align2::CENTER_CENTER,
                        text,
                        egui::FontId::proportional(size * scale),
                        colour,
                    );
                }
            }
        }
    }
}

/// The zoom and the pan of a picture as a page keeps them (what `PicsPage.vue` does with the picture's events):
/// 1 to 8 times, never past an edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// How many times larger the picture is drawn: 1 to [`ZOOM_MAX`].
    pub zoom: f32,
    /// Where the top left corner of the picture is, in fractions of the frame: 0 to `-(zoom - 1)`.
    pub pan: egui::Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: egui::Vec2::ZERO,
        }
    }
}

impl View {
    /// Keeps the picture over the whole frame.
    fn clamp_pan(&mut self) {
        let limit = 1.0 - self.zoom;
        self.pan = self.pan.clamp(egui::Vec2::splat(limit), egui::Vec2::ZERO);
    }

    /// Zooms `by` at the point (`x`, `y`) of the frame (fractions, 0 to 1): that point stays where it is.
    pub fn zoom_by(&mut self, by: f32, x: f32, y: f32) {
        let zoom = (self.zoom * by).clamp(1.0, ZOOM_MAX);
        let step = zoom / self.zoom;
        let at = vec2(x, y);
        self.pan = at - (at - self.pan) * step;
        self.zoom = zoom;
        self.clamp_pan();
    }

    /// Moves the picture by fractions of the frame.
    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.pan += vec2(dx, dy);
        self.clamp_pan();
    }

    /// Takes what a picture reported this frame.
    pub fn apply(&mut self, out: &PictureOutput) {
        if let Some(Wheel { by, x, y }) = out.zoom {
            self.zoom_by(by, x, y);
        }
        if let Some(delta) = out.pan {
            self.pan_by(delta.x, delta.y);
        }
        if out.reset {
            *self = Self::default();
        }
    }
}

/// `@zoom`: the wheel turned over the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wheel {
    /// The factor to zoom by.
    pub by: f32,
    /// Where in the frame the pointer is, from the left: 0 to 1.
    pub x: f32,
    /// Where in the frame the pointer is, from the top: 0 to 1.
    pub y: f32,
}

/// What a [`Picture`] reports.
#[derive(Debug, Clone)]
pub struct PictureOutput {
    /// The response of the frame.
    pub response: egui::Response,
    /// `@zoom`: the wheel turned over the picture.
    pub zoom: Option<Wheel>,
    /// `@pan`: the zoomed picture was dragged, by these fractions of the frame.
    pub pan: Option<egui::Vec2>,
    /// The zoomed picture was double-clicked, or the zero key pressed on it: show it whole again.
    pub reset: bool,
}

/// What the keys did to a picture that has the focus: the zoom (at the middle of the frame), the pan and the reset.
fn keys(input: &mut egui::InputState) -> (Option<Wheel>, Option<egui::Vec2>, bool) {
    use egui::{Key, Modifiers};
    let mut press = |key: Key| {
        input.consume_key(Modifiers::NONE, key) || input.consume_key(Modifiers::SHIFT, key)
    };
    let mut by = 1.0;
    if press(Key::Plus) | press(Key::Equals) {
        by *= KEY_ZOOM;
    }
    if press(Key::Minus) {
        by /= KEY_ZOOM;
    }
    let mut pan = egui::Vec2::ZERO;
    // The arrows move the view over the picture: the picture goes the other way.
    if press(Key::ArrowLeft) {
        pan.x += KEY_PAN;
    }
    if press(Key::ArrowRight) {
        pan.x -= KEY_PAN;
    }
    if press(Key::ArrowUp) {
        pan.y += KEY_PAN;
    }
    if press(Key::ArrowDown) {
        pan.y -= KEY_PAN;
    }
    let reset = press(Key::Num0);
    (
        ((by - 1.0).abs() > f32::EPSILON).then_some(Wheel { by, x: 0.5, y: 0.5 }),
        (pan != egui::Vec2::ZERO).then_some(pan),
        reset,
    )
}

/// The factor one turn of the wheel zooms by: `delta` is how far the content would scroll down, in `unit`. A notch
/// is a small step, a touchpad glides.
pub fn wheel_factor(unit: egui::MouseWheelUnit, delta: f32) -> f32 {
    let pixels = delta
        * match unit {
            egui::MouseWheelUnit::Point => 1.0,
            egui::MouseWheelUnit::Line => WHEEL_UNITS.0,
            egui::MouseWheelUnit::Page => WHEEL_UNITS.1,
        };
    (pixels.clamp(-WHEEL_MAX, WHEEL_MAX) * WHEEL_STEP).exp()
}

/// A zoom step on its way: from where it was to where it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Glide {
    from: View,
    to: View,
    start: f64,
}

impl Glide {
    /// Where the picture is at `now`, `duration` seconds after the step began: fast at first, slower at the end.
    fn at(&self, now: f64, duration: f32) -> View {
        let t = if duration > 0.0 {
            (((now - self.start) / f64::from(duration)) as f32).clamp(0.0, 1.0)
        } else {
            1.0
        };
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        View {
            zoom: egui::lerp(self.from.zoom..=self.to.zoom, eased),
            pan: self.from.pan + (self.to.pan - self.from.pan) * eased,
        }
    }

    /// The glide towards `target`: a new target starts where the picture is now, and a held picture is there at once.
    fn towards(
        previous: Option<Glide>,
        target: View,
        now: f64,
        duration: f32,
        held: bool,
    ) -> Glide {
        match previous {
            Some(glide) if !held && duration > 0.0 => {
                if glide.to == target {
                    glide
                } else {
                    Glide {
                        from: glide.at(now, duration),
                        to: target,
                        start: now,
                    }
                }
            }
            _ => Glide {
                from: target,
                to: target,
                start: now,
            },
        }
    }
}

/// What a picture shows in its frame.
pub(crate) enum Art<'a> {
    /// The drawn scene.
    Scene,
    /// A picture of this size, which covers the frame.
    Texture(egui::TextureId, egui::Vec2),
    /// Whatever the caller paints.
    Paint(Box<dyn FnOnce(&egui::Painter, egui::Rect) + 'a>),
}

impl Art<'_> {
    /// Paints the art over `placed` with `painter`, which is cut to `frame`.
    pub(crate) fn draw(
        self,
        scene: &Scene,
        painter: &egui::Painter,
        frame: egui::Rect,
        placed: egui::Rect,
    ) {
        match self {
            Art::Scene => scene.paint(painter, placed),
            Art::Texture(texture, size) => {
                let part = cover(size, frame.size());
                painter.image(texture, placed, part, Color32::WHITE);
            }
            Art::Paint(paint) => paint(painter, placed),
        }
    }
}

/// A location picture (`UiPicture`).
#[must_use]
pub struct Picture<'a> {
    scene: Scene,
    caption: Option<String>,
    blank: bool,
    view: View,
    head: Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>,
    art: Art<'a>,
}

impl<'a> Picture<'a> {
    /// The picture of a `kind` of place, which assistive technology calls `label`.
    pub fn new(kind: SceneKind, label: impl Into<String>) -> Self {
        Self::of(Scene::new(kind, label))
    }

    /// The picture of `scene`.
    pub fn of(scene: Scene) -> Self {
        Self {
            scene,
            caption: None,
            blank: false,
            view: View::default(),
            head: None,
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

    /// `caption`: the muted line under the picture.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// `blank`: no drawing; the default slot sits in the empty frame (no picture taken yet).
    pub fn blank(mut self, blank: bool) -> Self {
        self.blank = blank;
        self
    }

    /// `zoom`: the drawing scaled from its top left corner.
    pub fn zoom(mut self, zoom: f32) -> Self {
        self.view.zoom = zoom;
        self
    }

    /// `pan`: the drawing moved, in fractions of the frame (0 to `-(zoom - 1)`).
    pub fn pan(mut self, pan: egui::Vec2) -> Self {
        self.view.pan = pan;
        self
    }

    /// `zoom` and `pan` as a page keeps them.
    pub fn view(mut self, view: View) -> Self {
        self.view = view;
        self
    }

    /// The `head` slot: the line above the picture (which one it is and what it shows).
    pub fn head(mut self, head: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.head = Some(Box::new(head));
        self
    }

    /// Shows a real picture of `size` in place of the drawn scene: it covers the frame and keeps its shape.
    pub fn texture(self, texture: impl Into<egui::TextureId>, size: egui::Vec2) -> Self {
        self.art(Art::Texture(texture.into(), size))
    }

    /// Paints the frame with `paint` in place of the drawn scene: it gets a painter that is cut to the frame, and
    /// the rectangle the zoomed and moved picture covers.
    pub fn paint(self, paint: impl FnOnce(&egui::Painter, egui::Rect) + 'a) -> Self {
        self.art(Art::Paint(Box::new(paint)))
    }

    /// What the frame shows, for the components that draw the same picture.
    pub(crate) fn art(mut self, art: Art<'a>) -> Self {
        self.art = art;
        self
    }

    /// Draws the picture and returns what the wheel and a drag did.
    pub fn show(self, ui: &mut egui::Ui) -> PictureOutput {
        self.draw(ui, None)
    }

    /// [`Picture::show`] with the default slot: what sits in the empty frame of a blank picture.
    pub fn show_with(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> PictureOutput {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(
        self,
        ui: &mut egui::Ui,
        slot: Option<Box<dyn FnOnce(&mut egui::Ui) + '_>>,
    ) -> PictureOutput {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = GAP;
            let c = tokens::colors(ui);
            let width = ui.available_width();
            if let Some(head) = self.head {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                    let font = tokens::regular(ui, tokens::rem(HEAD_REM));
                    ui.style_mut().override_font_id = Some(font);
                    head(ui);
                });
            }
            let zoomed = !self.blank && self.view.zoom > 1.0;
            // A picture takes the focus; a zoomed one the double-click and the drag as well.
            let sense = if zoomed {
                egui::Sense::click_and_drag()
            } else if self.blank {
                egui::Sense::hover()
            } else {
                // The focus for the keys, but no click: a picture in a card or a button leaves that to its parent.
                egui::Sense::focusable_noninteractive()
            };
            let (frame, response) = ui.allocate_exact_size(vec2(width, width * 9.0 / 16.0), sense);
            let mut out = PictureOutput {
                response,
                zoom: None,
                pan: None,
                reset: false,
            };
            let label = self.scene.label.clone();
            out.response
                .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &label));
            if self.blank {
                ui.painter().rect_filled(frame, tokens::R_ROW, c.sunk);
                if let Some(slot) = slot {
                    let key = out.response.id.with("blank");
                    let inner = frame.shrink(tokens::GAP_M);
                    let height = kept_size(ui.ctx(), key).y.min(inner.height());
                    let room =
                        egui::Rect::from_center_size(inner.center(), vec2(inner.width(), height));
                    let layout = egui::Layout::top_down(egui::Align::Center);
                    draw_slot(ui, key, room, layout, |ui| {
                        ui.spacing_mut().item_spacing.y = BLANK_GAP;
                        ui.visuals_mut().override_text_color = Some(c.muted);
                        context::in_place(ui, Place::Empty, slot);
                    });
                }
            } else {
                let held = out.response.dragged();
                if zoomed {
                    out.response = out.response.on_hover_cursor(egui::CursorIcon::Grab);
                    out.reset = out.response.double_clicked();
                    if held {
                        let delta = out.response.drag_delta();
                        if delta != egui::Vec2::ZERO {
                            out.pan = Some(delta / frame.size());
                        }
                    }
                }
                if out.response.has_focus() {
                    let (by, pan, reset) = ui.input_mut(keys);
                    if let Some(by) = by {
                        out.zoom = Some(by);
                    }
                    if zoomed {
                        out.pan = out.pan.or(pan);
                        out.reset |= reset;
                    }
                }
                if let Some(pointer) = out.response.hover_pos() {
                    let turned: Vec<f32> = ui.input(|i| {
                        i.events
                            .iter()
                            .filter_map(|event| match event {
                                egui::Event::MouseWheel { unit, delta, .. } if delta.y != 0.0 => {
                                    Some(wheel_factor(*unit, delta.y))
                                }
                                _ => None,
                            })
                            .collect()
                    });
                    if !turned.is_empty() {
                        let at = (pointer - frame.min) / frame.size();
                        out.zoom = Some(Wheel {
                            by: turned.iter().product(),
                            x: at.x,
                            y: at.y,
                        });
                    }
                    // The wheel belongs to the picture: the page under it stays where it is.
                    ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
                }
                let duration = if tokens::motion(ui).spin_pulses {
                    0.0
                } else {
                    GLIDE
                };
                let now = ui.input(|i| i.time);
                let key = out.response.id.with("glide");
                let glide = Glide::towards(
                    state::get::<Glide>(ui.ctx(), key),
                    self.view,
                    now,
                    duration,
                    held,
                );
                state::set(ui.ctx(), key, glide);
                let shown = glide.at(now, duration);
                if shown != glide.to {
                    ui.ctx().request_repaint();
                }
                if ui.is_rect_visible(frame) {
                    let placed = egui::Rect::from_min_size(
                        frame.min + shown.pan * frame.size(),
                        frame.size() * shown.zoom,
                    );
                    let painter = ui.painter().with_clip_rect(frame);
                    self.art.draw(&self.scene, &painter, frame, placed);
                }
            }
            if let Some(caption) = &self.caption {
                let galley = ui.painter().layout(
                    caption.clone(),
                    tokens::regular(ui, tokens::FS),
                    c.muted,
                    width,
                );
                let (rect, caption_response) =
                    ui.allocate_exact_size(vec2(width, galley.size().y), egui::Sense::hover());
                caption_response
                    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, caption));
                ui.painter().galley(rect.min, galley, c.muted);
            }
            out
        })
        .inner
    }
}

/// The part of a picture of `size` that covers a frame of `frame` and keeps its shape, as texture coordinates.
fn cover(size: egui::Vec2, frame: egui::Vec2) -> egui::Rect {
    let whole = egui::Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    if size.x <= 0.0 || size.y <= 0.0 || frame.x <= 0.0 || frame.y <= 0.0 {
        return whole;
    }
    let (picture, wanted) = (size.x / size.y, frame.x / frame.y);
    let part = if picture > wanted {
        // Wider than the frame: the sides are cut off.
        vec2(wanted / picture, 1.0)
    } else {
        vec2(1.0, picture / wanted)
    };
    egui::Rect::from_center_size(whole.center(), part)
}

crate::texts!(DEMO {
    DEMO_CAPITAL = "Capital Wasteland";
    DEMO_CAPITAL_CAPTION = "Capital Wasteland, high";
    DEMO_PERFORMANCE = "Performance";
    DEMO_PERFORMANCE_CAPTION = "Performance LOD";
    DEMO_GOODSPRINGS = "Goodsprings";
    DEMO_GOODSPRINGS_CAPTION = "Beautiful \u{b7} Wasteland Flora Overhaul enabled \u{b7} 6 Dec";
    DEMO_NOT_TAKEN = "Goodsprings: not taken yet";
    DEMO_NOT_TAKEN_CAPTION = "Beautiful \u{b7} First version \u{b7} 1 Dec";
    DEMO_NOT_TAKEN_WORDS = "No picture of Goodsprings in Beautiful \u{b7} First version has been taken yet";
    DEMO_TAKE = "Take pictures of this version";
    DEMO_DAM = "Hoover Dam, zoomed";
    DEMO_DAM_CAPTION = "Turn the wheel to zoom, drag to move";
    DEMO_PAINTED = "A picture the app paints";
    DEMO_PAINTED_CAPTION = "Painted by the caller";
    DEMO_A = "A";
    DEMO_B = "B";
    DEMO_CURRENT = "Wasteland Flora Overhaul enabled \u{b7} current";
    DEMO_FIRST = "First version";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::Button;
    use super::types::IconName;
    let columns = 4;
    let gap = tokens::GAP;
    let column = (ui.available_width() - gap * (columns - 1) as f32) / columns as f32;
    let cell = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
        ui.allocate_ui_with_layout(
            vec2(column, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(column);
                add(ui);
            },
        );
    };
    let places = [
        "town", "city", "ruins", "dam", "water", "rocks", "lodge", "mountain", "solar", "vault",
        "dome", "monument",
    ];
    for row in places.chunks(columns) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for key in row {
                cell(ui, &mut |ui| {
                    Picture::new(SceneKind::from_key(key), *key)
                        .look(key.len() % 2 == 0)
                        .trees(key.len() > 4)
                        .q(Quality::Balanced)
                        .caption(*key)
                        .show(ui);
                });
            }
        });
    }
    let id = ui.scope_id().with("picture-demo");
    state::with(ui, id, View::default, |ui, view| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            cell(ui, &mut |ui| {
                Picture::new(SceneKind::Ruinsdc, DEMO_CAPITAL)
                    .dc(true)
                    .look(true)
                    .trees(true)
                    .q(Quality::High)
                    .caption(DEMO_CAPITAL_CAPTION)
                    .show(ui);
            });
            cell(ui, &mut |ui| {
                Picture::new(SceneKind::Town, DEMO_PERFORMANCE)
                    .q(Quality::Performance)
                    .caption(DEMO_PERFORMANCE_CAPTION)
                    .show(ui);
            });
            cell(ui, &mut |ui| {
                let out = Picture::new(SceneKind::Dam, DEMO_DAM)
                    .q(Quality::High)
                    .look(true)
                    .view(*view)
                    .caption(DEMO_DAM_CAPTION)
                    .show(ui);
                view.apply(&out);
            });
            cell(ui, &mut |ui| {
                Picture::new(SceneKind::Town, DEMO_PAINTED)
                    .paint(|painter, rect| {
                        let c = tokens::Colors::of(crate::theme::Display::default());
                        painter.rect_filled(rect, 0.0, c.raise2);
                        painter
                            .line_segment([rect.left_top(), rect.right_bottom()], (2.0, c.accent));
                        painter
                            .line_segment([rect.right_top(), rect.left_bottom()], (2.0, c.accent));
                    })
                    .caption(DEMO_PAINTED_CAPTION)
                    .show(ui);
            });
        });
    });
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        let half = (ui.available_width() - gap) / 2.0;
        ui.allocate_ui_with_layout(
            vec2(half, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(half);
                Picture::new(SceneKind::Town, DEMO_GOODSPRINGS)
                    .look(true)
                    .trees(true)
                    .q(Quality::High)
                    .caption(DEMO_GOODSPRINGS_CAPTION)
                    .head(|ui| {
                        ui.label(DEMO_A);
                        Button::new()
                            .sm(true)
                            .trail(IconName::Chevd)
                            .label(DEMO_CURRENT)
                            .show(ui);
                    })
                    .show(ui);
            },
        );
        ui.allocate_ui_with_layout(
            vec2(half, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(half);
                Picture::new(SceneKind::Town, DEMO_NOT_TAKEN)
                    .q(Quality::Balanced)
                    .blank(true)
                    .caption(DEMO_NOT_TAKEN_CAPTION)
                    .head(|ui| {
                        ui.label(DEMO_B);
                        Button::new()
                            .sm(true)
                            .trail(IconName::Chevd)
                            .label(DEMO_FIRST)
                            .show(ui);
                    })
                    .show_with(ui, |ui| {
                        ui.label(DEMO_NOT_TAKEN_WORDS);
                        Button::new()
                            .sm(true)
                            .icon(IconName::Camera)
                            .label(DEMO_TAKE)
                            .dis(true)
                            .show(ui);
                    });
            },
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn wheel(delta: f32) -> egui::Event {
        egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, delta),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn the_seed_and_its_numbers_are_the_demos() {
        assert_eq!(hash("town"), 864_577_350);
        assert_eq!(hash("dam"), 1_884_239_076);
        assert_eq!(hash("townabc"), 1_187_017_102);
        // Letters beyond the first plane count by their first half, as the demo's do.
        assert_eq!(hash("\u{e9}\u{1f600}"), 258_808_446);
        let mut r = Rnd::new(hash("town"));
        for expected in [0.501_594_4, 0.297_680_1, 0.109_278_01] {
            assert!((r.number() - expected).abs() < 1e-6);
        }
        let mut r = Rnd::new(hash("ruinsdc"));
        assert!((r.number() - 0.784_402).abs() < 1e-6);
    }

    #[test]
    fn every_kind_has_its_key_and_an_unknown_one_is_a_town() {
        assert_eq!(SceneKind::ALL.len(), 23);
        for (key, kind) in SceneKind::ALL {
            assert_eq!(kind.key(), key);
            assert_eq!(SceneKind::from_key(key), kind);
            let prims = Scene::new(kind, key).look(true).prims();
            assert!(prims.len() > 8, "{key}: {}", prims.len());
        }
        assert_eq!(SceneKind::from_key("nowhere"), SceneKind::Town);
        assert_eq!(
            (
                Quality::Performance.far(),
                Quality::Balanced.far(),
                Quality::High.far()
            ),
            (1, 2, 3)
        );
    }

    #[test]
    fn a_path_is_read_as_the_demo_writes_it() {
        let lines = path("M10 20 L30 20 V40 H10Z");
        assert_eq!(lines.len(), 1);
        assert!(lines[0].1, "closed");
        assert_eq!(
            lines[0].0,
            [
                pos2(10.0, 20.0),
                pos2(30.0, 20.0),
                pos2(30.0, 40.0),
                pos2(10.0, 40.0)
            ]
        );
        // Relative steps, numbers that run into each other, and two outlines in one path.
        let twig = path("M40 86v18M40 104l-7 14");
        assert_eq!(twig.len(), 2);
        assert_eq!(twig[0].0, [pos2(40.0, 86.0), pos2(40.0, 104.0)]);
        assert_eq!(twig[1].0, [pos2(40.0, 104.0), pos2(33.0, 118.0)]);
        assert!(!twig[0].1 && !twig[1].1);
        let steps = path("M0 0 h10 v-5 l1.5 -2.5 m4 4 10 0");
        assert_eq!(
            steps[0].0,
            [
                pos2(0.0, 0.0),
                pos2(10.0, 0.0),
                pos2(10.0, -5.0),
                pos2(11.5, -7.5)
            ]
        );
        assert_eq!(steps[1].0, [pos2(15.5, -3.5), pos2(25.5, -3.5)]);
        // A curve ends where it says, and a smooth one goes on from it.
        let curves = path("M140 126 C160 60 200 60 214 96 S260 70 290 126");
        assert_eq!(curves[0].0.len(), 1 + 2 * CURVE);
        assert_eq!(curves[0].0[CURVE], pos2(214.0, 96.0));
        assert_eq!(curves[0].0.last(), Some(&pos2(290.0, 126.0)));
        let hill = path("M0 128 Q80 118 160 126 T320 122 V180 H0Z");
        assert_eq!(hill[0].0.len(), 1 + 2 * CURVE + 2);
        assert_eq!(hill[0].0[2 * CURVE], pos2(320.0, 122.0));
        let relative = path("M78 92c0-8 16-8 16 0 q18 -22 36 0 t10 0 s4 4 8 0");
        assert_eq!(relative[0].0[CURVE], pos2(94.0, 92.0));
        assert_eq!(relative[0].0[2 * CURVE], pos2(130.0, 92.0));
        assert_eq!(relative[0].0[3 * CURVE], pos2(140.0, 92.0));
        assert_eq!(relative[0].0.last(), Some(&pos2(148.0, 92.0)));
        // A line after a closed outline starts a new one, and what cannot be read ends the path.
        let after = path("M0 0 L4 0 L4 4 Z L9 9");
        assert_eq!(after.len(), 2);
        assert_eq!(after[1].0, [pos2(0.0, 0.0), pos2(9.0, 9.0)]);
        assert_eq!(path("M1 2 L3").len(), 1);
        assert_eq!(path("M1 2 A3 3 0 0 0 4 4")[0].0, [pos2(1.0, 2.0)]);
        assert!(path("").is_empty() && path("L").is_empty());
    }

    #[test]
    fn an_outline_that_is_not_convex_is_cut_into_triangles_inside_it() {
        let area = |points: &[Pos2], triangles: &[[usize; 3]]| -> f32 {
            triangles
                .iter()
                .map(|[a, b, c]| {
                    let (a, b, c) = (points[*a], points[*b], points[*c]);
                    ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() / 2.0
                })
                .sum()
        };
        let square = [
            pos2(0.0, 0.0),
            pos2(4.0, 0.0),
            pos2(4.0, 4.0),
            pos2(0.0, 4.0),
        ];
        assert!(is_convex(&square));
        assert_eq!(triangulate(&square).len(), 2);
        testing::assert_close(area(&square, &triangulate(&square)), 16.0);
        // An L: six corners, one of them pointing inwards, 12 units of area. Either way round.
        let mut ell = vec![
            pos2(0.0, 0.0),
            pos2(4.0, 0.0),
            pos2(4.0, 2.0),
            pos2(2.0, 2.0),
            pos2(2.0, 4.0),
            pos2(0.0, 4.0),
        ];
        assert!(!is_convex(&ell));
        assert_eq!(triangulate(&ell).len(), 4);
        testing::assert_close(area(&ell, &triangulate(&ell)), 12.0);
        ell.reverse();
        testing::assert_close(area(&ell, &triangulate(&ell)), 12.0);
        // A corner on a straight line adds nothing, and less than a triangle is nothing.
        let flat = [
            pos2(0.0, 0.0),
            pos2(2.0, 0.0),
            pos2(4.0, 0.0),
            pos2(4.0, 4.0),
            pos2(0.0, 4.0),
        ];
        testing::assert_close(area(&flat, &triangulate(&flat)), 16.0);
        assert!(triangulate(&square[..2]).is_empty());
        // The ridge of a scene, as the demo draws it.
        let scene = Scene::new(SceneKind::Town, "Town").prims();
        let Some(Prim::Fill(ridge, _)) = scene.get(2) else {
            panic!("the ridge is the third shape: {scene:?}");
        };
        assert_eq!(ridge.len(), 20);
        let cut = triangulate(ridge);
        assert!((16..=18).contains(&cut.len()), "{}", cut.len());
        assert!(cut.iter().flatten().all(|corner| *corner < 20));
    }

    #[test]
    fn the_look_the_trees_and_the_quality_shape_the_scene() {
        let count = |scene: &Scene| scene.prims().len();
        let plain = Scene::new(SceneKind::Quarry, "Quarry");
        // Sky, sun, one ridge, the ground, two shapes of the quarry, three bushes of three twigs.
        assert_eq!(count(&plain), 1 + 1 + 1 + 1 + 2 + 9);
        assert_eq!(count(&plain.clone().q(Quality::Balanced)), 16);
        assert_eq!(count(&plain.clone().q(Quality::High)), 17);
        // Performance: one ridge and the haze.
        assert_eq!(count(&plain.clone().q(Quality::Performance)), 16);
        // The richer look adds four clouds; lush trees are nine trunks and nine crowns.
        assert_eq!(count(&plain.clone().look(true)), 19);
        assert_eq!(count(&plain.clone().trees(true)), 6 + 18);
        let sky = |scene: Scene| scene.prims()[0].clone();
        assert_eq!(
            sky(plain.clone()),
            Prim::Sky(hex(0x4A_6A_8E), hex(0xC9_B4_8E))
        );
        assert_eq!(
            sky(plain.clone().look(true)),
            Prim::Sky(hex(0x2E_4A_78), hex(0xE7_9A_5B))
        );
        assert_eq!(
            sky(plain.clone().dc(true)),
            Prim::Sky(hex(0x56_68_5E), hex(0xA9_A8_8A))
        );
        assert_eq!(
            sky(plain.clone().dc(true).look(true)),
            Prim::Sky(hex(0x3E_5A_4E), hex(0xB7_B9_8A))
        );
        // The seed moves the sun; the same seed draws the same scene.
        assert_eq!(plain.prims(), plain.prims());
        assert_ne!(plain.prims()[1], plain.clone().seed("abc").prims()[1]);
        // The sun of a town is where the demo's numbers put it.
        let town = Scene::new(SceneKind::Town, "Town").prims();
        let Prim::Fill(sun, _) = &town[1] else {
            panic!("the sun is the second shape");
        };
        testing::assert_close(sun[0].x, 230.0 + 0.501_594_4 * 50.0 + 10.0);
        testing::assert_close(sun[0].y, 36.0 + 0.297_680_1 * 16.0);
        // A window is lit in the richer look only, and the vault has its sign.
        let lodge = |look: bool| {
            Scene::new(SceneKind::Lodge, "Lodge")
                .look(look)
                .prims()
                .iter()
                .any(|p| matches!(p, Prim::Fill(_, colour) if *colour == LIT))
        };
        assert!(lodge(true) && !lodge(false));
        assert!(
            Scene::new(SceneKind::Vault, "Vault")
                .prims()
                .iter()
                .any(|p| matches!(p, Prim::Text(_, VAULT_SIGN, ..)))
        );
        assert!(
            Scene::new(SceneKind::Base, "Base")
                .prims()
                .iter()
                .any(|p| matches!(p, Prim::Line(_, _, _, Some(_))))
        );
    }

    #[test]
    fn a_page_keeps_the_zoom_between_one_and_eight_and_the_picture_over_the_frame() {
        let mut view = View::default();
        assert_eq!((view.zoom, view.pan), (1.0, egui::Vec2::ZERO));
        view.pan_by(-0.2, 0.3);
        assert_eq!(view.pan, egui::Vec2::ZERO, "nothing to move at 1x");
        // Twice as large at the middle: the middle stays in the middle.
        view.zoom_by(2.0, 0.5, 0.5);
        assert_eq!((view.zoom, view.pan), (2.0, vec2(-0.5, -0.5)));
        view.pan_by(0.25, -0.75);
        assert_eq!(view.pan, vec2(-0.25, -1.0));
        view.pan_by(1.0, 0.0);
        assert_eq!(view.pan, vec2(0.0, -1.0));
        view.zoom_by(100.0, 0.0, 0.0);
        assert_eq!(view.zoom, ZOOM_MAX);
        view.zoom_by(0.001, 1.0, 1.0);
        assert_eq!((view.zoom, view.pan), (1.0, egui::Vec2::ZERO));
    }

    #[test]
    fn the_wheel_zooms_as_far_as_it_turned() {
        use egui::MouseWheelUnit::{Line, Page, Point};
        assert_eq!(wheel_factor(Point, 0.0), 1.0);
        assert!(wheel_factor(Point, 10.0) > 1.0 && wheel_factor(Point, -10.0) < 1.0);
        testing::assert_close(wheel_factor(Point, 10.0) * wheel_factor(Point, -10.0), 1.0);
        testing::assert_close(wheel_factor(Point, 100.0), (100.0 * WHEEL_STEP).exp());
        testing::assert_close(wheel_factor(Line, 3.0), wheel_factor(Point, 48.0));
        // A page, or a long turn, is the largest step.
        testing::assert_close(wheel_factor(Page, 1.0), (WHEEL_MAX * WHEEL_STEP).exp());
        testing::assert_close(wheel_factor(Point, -900.0), (-WHEEL_MAX * WHEEL_STEP).exp());
    }

    #[test]
    fn a_zoom_step_glides_and_a_held_picture_is_there_at_once() {
        let home = View::default();
        let target = View {
            zoom: 3.0,
            pan: vec2(-1.0, -0.5),
        };
        let first = Glide::towards(None, home, 10.0, GLIDE, false);
        assert_eq!(first.at(10.0, GLIDE), home);
        let glide = Glide::towards(Some(first), target, 11.0, GLIDE, false);
        assert_eq!(glide.at(11.0, GLIDE), home);
        let halfway = glide.at(11.0 + f64::from(GLIDE) / 2.0, GLIDE);
        // Fast at first: three quarters of the way after half the time.
        testing::assert_close(halfway.zoom, 2.5);
        testing::assert_close(halfway.pan.x, -0.75);
        assert_eq!(glide.at(12.0, GLIDE), target);
        // The same target keeps the glide; a new one starts where the picture is.
        assert_eq!(
            Glide::towards(Some(glide), target, 11.05, GLIDE, false),
            glide
        );
        let turned = Glide::towards(
            Some(glide),
            home,
            11.0 + f64::from(GLIDE) / 2.0,
            GLIDE,
            false,
        );
        assert_eq!(turned.from, halfway);
        // Held, or with reduced motion, the picture is there at once.
        let held = Glide::towards(Some(first), target, 11.0, GLIDE, true);
        assert_eq!(held.at(11.0, GLIDE), target);
        let instant = Glide::towards(Some(first), target, 11.0, 0.0, false);
        assert_eq!(instant.at(11.0, 0.0), target);
    }

    #[test]
    fn a_real_picture_covers_the_frame_and_keeps_its_shape() {
        let whole = egui::Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
        assert_eq!(cover(vec2(1600.0, 900.0), vec2(320.0, 180.0)), whole);
        let wide = cover(vec2(3200.0, 900.0), vec2(320.0, 180.0));
        testing::assert_close(wide.width(), 0.5);
        testing::assert_close(wide.height(), 1.0);
        testing::assert_close(wide.center().x, 0.5);
        let high = cover(vec2(1600.0, 1800.0), vec2(320.0, 180.0));
        testing::assert_close(high.width(), 1.0);
        testing::assert_close(high.height(), 0.5);
        assert_eq!(cover(egui::Vec2::ZERO, vec2(320.0, 180.0)), whole);
    }

    #[test]
    fn the_picture_is_an_image_of_sixteen_to_nine_with_its_caption_under_it() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            ui.set_width(320.0);
            Picture::new(SceneKind::Town, "Goodsprings")
                .caption("Beautiful, 6 Dec")
                .show(ui);
        });
        let image = testing::node(&h, egui::Role::Image, "Goodsprings").rect();
        testing::assert_close(image.width(), 320.0);
        testing::assert_close(image.height(), 180.0);
        let caption = testing::node(&h, egui::Role::Label, "Beautiful, 6 Dec").rect();
        testing::assert_close(caption.top(), image.bottom() + GAP);
        assert_eq!(testing::text_colour(&h, "Beautiful, 6 Dec"), Some(c.muted));
        // The scene is painted, cut to the frame.
        let clipped: Vec<_> = h
            .output()
            .shapes
            .iter()
            .filter(|s| (s.clip_rect.width() - 320.0).abs() < 0.1)
            .collect();
        assert!(clipped.len() > 10, "{}", clipped.len());
    }

    #[test]
    fn the_wheel_over_the_picture_reports_a_zoom_at_the_pointer() {
        let mut h = testing::harness_state(Vec::<Wheel>::new(), |ui, seen| {
            ui.set_width(320.0);
            let out = Picture::new(SceneKind::Dam, "Dam").show(ui);
            seen.extend(out.zoom);
            assert!(out.pan.is_none(), "a picture at 1x does not move");
        });
        let frame = testing::node(&h, egui::Role::Image, "Dam").rect();
        // Away from the picture the wheel is the page's.
        h.hover_at(frame.right_bottom() + vec2(40.0, 40.0));
        h.run_steps(1);
        h.event(wheel(50.0));
        h.run_steps(2);
        assert!(h.state().is_empty());
        h.hover_at(frame.lerp_inside(vec2(0.25, 0.5)));
        h.run_steps(2);
        h.event(wheel(100.0));
        h.run_steps(2);
        assert_eq!(h.state().len(), 1);
        let step = h.state()[0];
        testing::assert_close(step.by, (100.0 * WHEEL_STEP).exp());
        testing::assert_close(step.x, 0.25);
        testing::assert_close(step.y, 0.5);
    }

    #[test]
    fn a_drag_moves_a_zoomed_picture_and_the_page_keeps_it_over_the_frame() {
        let mut h = testing::harness_state(
            View {
                zoom: 2.0,
                pan: vec2(-0.5, -0.5),
            },
            |ui, view| {
                ui.set_width(320.0);
                let out = Picture::new(SceneKind::Dam, "Dam").view(*view).show(ui);
                view.apply(&out);
            },
        );
        let frame = testing::node(&h, egui::Role::Image, "Dam").rect();
        h.drag_at(frame.center());
        h.run_steps(1);
        h.hover_at(frame.center() + vec2(32.0, -18.0));
        h.run_steps(1);
        h.drop_at(frame.center() + vec2(32.0, -18.0));
        h.run_steps(3);
        let view = *h.state();
        testing::assert_close(view.zoom, 2.0);
        testing::assert_close(view.pan.x, -0.4);
        testing::assert_close(view.pan.y, -0.6);
        // The wheel zooms on from there, and never past eight times.
        h.hover_at(frame.center());
        h.run_steps(2);
        for _ in 0..20 {
            h.event(wheel(200.0));
            h.run_steps(1);
        }
        testing::assert_close(h.state().zoom, ZOOM_MAX);
        assert!(h.state().pan.x <= 0.0 && h.state().pan.x >= 1.0 - ZOOM_MAX);
    }

    #[test]
    fn a_double_click_shows_a_zoomed_picture_whole_again() {
        let mut h = testing::harness_state(
            View {
                zoom: 4.0,
                pan: vec2(-1.0, -2.0),
            },
            |ui, view| {
                ui.set_width(320.0);
                let out = Picture::new(SceneKind::Dam, "Dam").view(*view).show(ui);
                view.apply(&out);
            },
        );
        let at = testing::node(&h, egui::Role::Image, "Dam").rect().center();
        let events = &mut h.input_mut().events;
        events.push(egui::Event::PointerMoved(at));
        let click = |events: &mut Vec<egui::Event>| {
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
        };
        click(events);
        h.run_steps(2);
        assert_eq!(h.state().zoom, 4.0, "one click leaves it");
        let events = &mut h.input_mut().events;
        click(events);
        click(events);
        h.run_steps(2);
        assert_eq!(*h.state(), View::default());
    }

    #[test]
    fn the_keys_zoom_and_move_the_picture_that_has_the_focus() {
        let mut h = testing::harness_state(View::default(), |ui, view| {
            ui.set_width(320.0);
            let out = Picture::new(SceneKind::Dam, "Dam").view(*view).show(ui);
            view.apply(&out);
        });
        h.run_steps(2);
        // Without the focus the keys are not the picture's.
        h.key_press(egui::Key::Plus);
        h.run_steps(2);
        assert_eq!(h.state().zoom, 1.0);
        h.get_by_role_and_label(egui::Role::Image, "Dam").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Plus);
        h.run_steps(2);
        testing::assert_close(h.state().zoom, KEY_ZOOM);
        h.key_press(egui::Key::Minus);
        h.run_steps(2);
        testing::assert_close(h.state().zoom, 1.0);
        h.key_press(egui::Key::Equals);
        h.key_press(egui::Key::Equals);
        h.run_steps(2);
        assert!(h.state().zoom > KEY_ZOOM);
        let zoom = h.state().zoom;
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        let moved = h.state().pan;
        assert!(moved.x < 0.0 && moved.y <= 0.0, "{moved:?}");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        assert!(h.state().pan.y < moved.y);
        h.key_press(egui::Key::ArrowLeft);
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(2);
        testing::assert_close(h.state().zoom, zoom);
        assert!(h.state().pan.x > moved.x);
        h.key_press(egui::Key::Num0);
        h.run_steps(2);
        assert_eq!(*h.state(), View::default());
    }

    #[test]
    fn a_blank_picture_holds_its_slot_in_an_empty_frame() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness_state(Vec::<Option<Place>>::new(), |ui, places| {
            ui.set_width(320.0);
            let out = Picture::new(SceneKind::Town, "Not taken")
                .blank(true)
                .zoom(2.0)
                .head(|ui| {
                    ui.label("B");
                })
                .show_with(ui, |ui| {
                    places.push(context::place(ui));
                    ui.label("No picture yet");
                    Button::new().label("Take pictures").show(ui);
                });
            assert!(out.zoom.is_none() && out.pan.is_none());
        });
        h.run_steps(3);
        assert!(h.state().iter().all(|p| *p == Some(Place::Empty)));
        assert!(
            h.query_by_role_and_label(egui::Role::Image, "Not taken")
                .is_some(),
            "the empty frame is an image too"
        );
        let frame = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.sunk)
            .expect("the empty frame");
        testing::assert_close(frame.rect.height(), 180.0);
        assert_eq!(frame.corner_radius, egui::CornerRadius::from(tokens::R_ROW));
        let words = h.get_by_label("No picture yet").rect();
        let button = testing::node(&h, egui::Role::Button, "Take pictures").rect();
        assert!(frame.rect.contains_rect(words) && frame.rect.contains_rect(button));
        testing::assert_close(words.center().x, frame.rect.center().x);
        testing::assert_close(button.center().x, frame.rect.center().x);
        testing::assert_close(button.top(), words.bottom() + BLANK_GAP);
        testing::assert_close(
            f32::midpoint(words.top(), button.bottom()),
            frame.rect.center().y,
        );
        let head = h.get_by_label("B").rect();
        assert!(head.bottom() <= frame.rect.top());
        // The wheel over an empty frame is the page's.
        h.hover_at(frame.rect.center());
        h.run_steps(1);
        h.event(wheel(100.0));
        h.run_steps(2);
    }

    #[test]
    fn the_app_can_show_a_real_picture_or_paint_the_frame_itself() {
        let mut h = testing::harness_state(Vec::<egui::Rect>::new(), |ui, painted| {
            ui.set_width(320.0);
            Picture::new(SceneKind::Town, "Painted")
                .zoom(2.0)
                .pan(vec2(-0.5, -0.5))
                .paint(|painter, rect| {
                    painted.push(rect);
                    painter.rect_filled(rect, 0.0, Color32::RED);
                })
                .show(ui);
            Picture::new(SceneKind::Town, "Real")
                .texture(egui::TextureId::default(), vec2(640.0, 360.0))
                .show(ui);
        });
        h.run_steps(8);
        let frame = testing::node(&h, egui::Role::Image, "Painted").rect();
        let last = *h.state().last().expect("the frame was painted");
        // Twice the frame, moved half a frame up and left: the middle of the picture fills the frame.
        testing::assert_close(last.width(), 2.0 * frame.width());
        testing::assert_close(last.center().x, frame.center().x);
        testing::assert_close(last.center().y, frame.center().y);
        assert!(testing::painted(&h, Color32::RED));
        let real = testing::node(&h, egui::Role::Image, "Real").rect();
        let image = h.output().shapes.iter().any(|s| {
            matches!(&s.shape, egui::Shape::Mesh(mesh) if mesh.texture_id == egui::TextureId::default()
                && mesh.vertices.len() == 4
                && (s.clip_rect.top() - real.top()).abs() < 0.1)
        });
        assert!(image, "the picture is drawn in its frame");
    }

    #[test]
    fn the_demo_draws_and_its_dam_zooms() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Image, "vault")
                .is_some()
        );
        let dam = testing::node(&h, egui::Role::Image, DEMO_DAM).rect();
        h.hover_at(dam.center());
        h.run_steps(2);
        h.event(wheel(150.0));
        h.run_steps(4);
        h.drag_at(dam.center());
        h.run_steps(1);
        h.hover_at(dam.center() + vec2(10.0, 5.0));
        h.run_steps(1);
        h.drop_at(dam.center() + vec2(10.0, 5.0));
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DEMO_TAKE)
                .is_some()
        );
    }
}
