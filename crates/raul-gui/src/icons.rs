// SPDX-License-Identifier: GPL-3.0-only
//! The project's own icons: the geometry of `docs/design/demo/src/icons.js` (a 24 point grid, a 1.6 stroke, round
//! caps and joins), parsed from its path data into polylines once and painted with egui's painter. No icon font and
//! no third-party asset (ADR-0014): the shapes are the demo's own.
#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::many_single_char_names,
    clippy::too_many_lines
)]

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// An icon of the demo's set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    /// The demo's `home` icon.
    Home,
    /// The demo's `mods` icon.
    Mods,
    /// The demo's `load` icon.
    Load,
    /// The demo's `lod` icon.
    Lod,
    /// The demo's `versions` icon.
    Versions,
    /// The demo's `doctor` icon.
    Doctor,
    /// The demo's `settings` icon.
    Settings,
    /// The demo's `ttw` icon.
    Ttw,
    /// The demo's `app` icon.
    App,
    /// The demo's `check` icon.
    Check,
    /// The demo's `ok` icon.
    Ok,
    /// The demo's `warn` icon.
    Warn,
    /// The demo's `err` icon.
    Err,
    /// The demo's `info` icon.
    Info,
    /// The demo's `off` icon.
    Off,
    /// The demo's `run` icon.
    Run,
    /// The demo's `search` icon.
    Search,
    /// The demo's `play` icon.
    Play,
    /// The demo's `stop` icon.
    Stop,
    /// The demo's `chev` icon.
    Chev,
    /// The demo's `chevd` icon.
    Chevd,
    /// The demo's `up` icon.
    Up,
    /// The demo's `down` icon.
    Down,
    /// The demo's `dl` icon.
    Dl,
    /// The demo's `folder` icon.
    Folder,
    /// The demo's `copy` icon.
    Copy,
    /// The demo's `term` icon.
    Term,
    /// The demo's `lock` icon.
    Lock,
    /// The demo's `refresh` icon.
    Refresh,
    /// The demo's `plus` icon.
    Plus,
    /// The demo's `x` icon.
    X,
    /// The demo's `undo` icon.
    Undo,
    /// The demo's `bolt` icon.
    Bolt,
    /// The demo's `flag` icon.
    Flag,
    /// The demo's `flask` icon.
    Flask,
    /// The demo's `camera` icon.
    Camera,
    /// The demo's `clock` icon.
    Clock,
    /// The demo's `box` icon.
    Box,
    /// The demo's `sliders` icon.
    Sliders,
    /// The demo's `trash` icon.
    Trash,
    /// The demo's `edit` icon.
    Edit,
    /// The demo's `dup` icon.
    Dup,
    /// The demo's `help` icon.
    Help,
    /// The demo's `star` icon.
    Star,
    /// The demo's `link` icon.
    Link,
    /// The demo's `ext` icon.
    Ext,
    /// The demo's `user` icon.
    User,
    /// The demo's `drive` icon.
    Drive,
    /// The demo's `eye` icon.
    Eye,
    /// The demo's `shield` icon.
    Shield,
    /// The demo's `redo` icon.
    Redo,
    /// The demo's `key` icon.
    Key,
    /// The demo's `pin` icon.
    Pin,
    /// The demo's `more` icon.
    More,
    /// The demo's `folderplus` icon.
    Folderplus,
    /// The demo's `code` icon.
    Code,
    /// The demo's `archive` icon.
    Archive,
    /// The demo's `grip` icon: six dots, the handle a row is dragged by.
    Grip,
    /// The demo's `pad` icon.
    Pad,
    /// The demo's `audio` icon.
    Audio,
    /// The demo's `back` icon.
    Back,
    /// The demo's `chevu` icon.
    Chevu,
    /// The demo's `chip` icon.
    Chip,
    /// The demo's `display` icon.
    Display,
    /// The demo's `game` icon.
    Game,
    /// The demo's `hand` icon.
    Hand,
}

impl Icon {
    /// The icon's markup in the demo's subset of SVG: `path`, `circle` and `rect` elements.
    const fn markup(self) -> &'static str {
        match self {
            Icon::Home => {
                r#"<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="3.6"/><path d="M12 3v5.4M12 15.6V21M3 12h5.4M15.6 12H21M5.6 5.6l3.8 3.8M14.6 14.6l3.8 3.8M18.4 5.6l-3.8 3.8M9.4 14.6l-3.8 3.8"/>"#
            }
            Icon::Mods => {
                r#"<path d="M3.5 8L12 4l8.5 4v8.6L12 20.5l-8.5-3.9z"/><path d="M3.5 8L12 12l8.5-4M12 12v8.5M7.8 6l8.6 4"/>"#
            }
            Icon::Load => {
                r#"<rect x="3" y="3.5" width="18" height="4.6" rx="1.4"/><rect x="3" y="9.7" width="18" height="4.6" rx="1.4"/><rect x="3" y="15.9" width="18" height="4.6" rx="1.4"/><path d="M6.6 5.8h3.2M6.6 12h3.2M6.6 18.2h3.2M15.5 5.8h2.6M15.5 12h2.6M15.5 18.2h2.6"/>"#
            }
            Icon::Lod => {
                r#"<circle cx="16.5" cy="7.5" r="2.8"/><path d="M16.5 2.2v1M21.8 7.5h-1M20.2 3.8l-.7.7M12.8 3.8l.7.7M2.5 20.5h19M2.5 17c2.2-4.4 4.6-4.4 6.8 0 1.8-2.4 3.4-2.6 5.2-.6 1.4 1.2 4 1.2 7-1.2M4.5 12.8h4"/>"#
            }
            Icon::Versions => {
                r#"<path d="M12 10.4V21M8 21h8M9.2 21L12 10.4 14.8 21"/><circle cx="12" cy="8.4" r="1.7"/><path d="M8 5.6a5.2 5.2 0 000 5.6M16 5.6a5.2 5.2 0 010 5.6M5.2 3.4a8.8 8.8 0 000 10M18.8 3.4a8.8 8.8 0 010 10"/>"#
            }
            Icon::Doctor => {
                r#"<path d="M15.2 4.6l4.2 4.2M13.2 6.6l4.2 4.2M10.9 6.9l6.2 6.2-7.7 7.7-6.2-6.2zM6.5 14.3l2.7 2.7M3.2 20.8l3.2-3.2M18.4 2.5l3.1 3.1M9.4 10.9l1.8 1.8"/>"#
            }
            Icon::Settings => {
                r#"<path d="M14.8 3.8a4.6 4.6 0 00-4.2 6.5L3.7 17.2a2 2 0 002.9 2.9l6.9-6.9a4.6 4.6 0 006.5-4.2l-2.9 2.9-2.4-.5-.5-2.4z"/><path d="M5.2 18.6h.01"/>"#
            }
            Icon::Ttw => {
                r#"<circle cx="9" cy="12" r="6.2"/><circle cx="15" cy="12" r="6.2"/><path d="M2.8 12h12.4M9 5.8c-2 2.2-2 10.2 0 12.4"/>"#
            }
            Icon::App => {
                r#"<circle cx="10" cy="14" r="4"/><circle cx="10" cy="14" r="1.4"/><path d="M10 8.2v1.6M10 18.2v1.6M4.2 14h1.6M14.2 14h1.6M5.9 9.9l1.1 1.1M13 17l1.1 1.1M14.1 9.9L13 11M7 17l-1.1 1.1"/><path d="M12.5 11.5L19 5M17.2 3.6a2.6 2.6 0 003.2 3.2l-1.1-.2-1.5-1.5z"/>"#
            }
            Icon::Check => r#"<path d="M5 12.5l4.2 4.2L19 7"/>"#,
            Icon::Ok => r#"<circle cx="12" cy="12" r="9"/><path d="M7.8 12.4l3 3 5.6-6.2"/>"#,
            Icon::Warn => r#"<path d="M12 3.6L2.8 19.6h18.4z"/><path d="M12 10v4.4M12 17h.01"/>"#,
            Icon::Err => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M8.6 8.6l6.8 6.8M15.4 8.6l-6.8 6.8"/>"#
            }
            Icon::Info => r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5.6M12 7.8h.01"/>"#,
            Icon::Off => r#"<circle cx="12" cy="12" r="9"/><path d="M8 12h8"/>"#,
            Icon::Run => {
                r#"<circle cx="12" cy="12" r="9" opacity=".25"/><path d="M12 3a9 9 0 019 9"/>"#
            }
            Icon::Search => r#"<circle cx="10.5" cy="10.5" r="6.5"/><path d="M15.5 15.5L21 21"/>"#,
            Icon::Play => r#"<path d="M7 4.6v14.8L19.4 12z"/>"#,
            Icon::Stop => r#"<rect x="6" y="6" width="12" height="12" rx="2"/>"#,
            Icon::Chev => r#"<path d="M9 5l7 7-7 7"/>"#,
            Icon::Chevd => r#"<path d="M5 9l7 7 7-7"/>"#,
            Icon::Up => r#"<path d="M12 19V5M6 11l6-6 6 6"/>"#,
            Icon::Down => r#"<path d="M12 5v14M6 13l6 6 6-6"/>"#,
            Icon::Dl => r#"<path d="M12 4v11M7 11l5 5 5-5M4.5 20h15"/>"#,
            Icon::Folder => {
                r#"<path d="M3 7.2c0-1 .8-1.7 1.7-1.7h4.2l2 2.2h8.4c.9 0 1.7.8 1.7 1.7v8.2c0 1-.8 1.7-1.7 1.7H4.7c-.9 0-1.7-.7-1.7-1.7z"/>"#
            }
            Icon::Copy => {
                r#"<rect x="8.5" y="8.5" width="11" height="11" rx="2"/><path d="M15.5 8.5V5.7c0-1-.7-1.7-1.7-1.7H5.7C4.7 4 4 4.7 4 5.7v8.1c0 1 .7 1.7 1.7 1.7h2.8"/>"#
            }
            Icon::Term => {
                r#"<rect x="3" y="4.5" width="18" height="15" rx="2.4"/><path d="M7 9.5l3 2.5-3 2.5M12.5 15h4.5"/>"#
            }
            Icon::Lock => {
                r#"<rect x="5" y="10.5" width="14" height="10" rx="2.4"/><path d="M8.2 10.5V7.8a3.8 3.8 0 017.6 0v2.7M12 14.6v2.4"/>"#
            }
            Icon::Refresh => {
                r#"<path d="M19.5 12a7.5 7.5 0 01-13 5.1M4.5 12a7.5 7.5 0 0113-5.1M17.5 3.5v3.4h-3.4M6.5 20.5v-3.4h3.4"/>"#
            }
            Icon::Plus => r#"<path d="M12 5v14M5 12h14"/>"#,
            Icon::X => r#"<path d="M6 6l12 12M18 6L6 18"/>"#,
            Icon::Undo => r#"<path d="M9 7L4.5 11.5 9 16M5 11.500h9.500a5 5 0 010 10H12"/>"#,
            Icon::Bolt => r#"<path d="M13 3L5 13.500h6L10 21l8-10.500h-6z"/>"#,
            Icon::Flag => r#"<path d="M5 21V4M5 4h11l-1.5 3.5L16 11H5"/>"#,
            Icon::Flask => {
                r#"<path d="M9 3.5h6M10 3.5v5.2L4.6 18.2c-.6 1.1.2 2.3 1.4 2.3h12c1.2 0 2-1.2 1.4-2.3L14 8.7V3.5M7.4 14h9.2"/>"#
            }
            Icon::Camera => {
                r#"<rect x="3" y="7" width="18" height="13" rx="2.4"/><circle cx="12" cy="13.5" r="3.6"/><path d="M8.5 7l1.4-2.5h4.2L15.5 7"/>"#
            }
            Icon::Clock => r#"<circle cx="12" cy="12" r="9"/><path d="M12 7v5.200l3.4 2"/>"#,
            Icon::Box => {
                r#"<rect x="3.5" y="4" width="17" height="5" rx="1.4"/><path d="M5 9v9.200c0 .8.6 1.3 1.3 1.300h11.400c.7 0 1.3-.5 1.3-1.300V9M10 13h4"/>"#
            }
            Icon::Sliders => {
                r#"<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2.2"/><circle cx="10" cy="17" r="2.2"/>"#
            }
            Icon::Trash => {
                r#"<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l1 12.5c.1.8.7 1.5 1.5 1.5h6c.8 0 1.4-.7 1.5-1.5L17.5 7M10 11v6M14 11v6"/>"#
            }
            Icon::Edit => r#"<path d="M4 20h4.2L19.4 8.8a2.4 2.4 0 00-3.4-3.4L4.8 16.6 4 20z"/>"#,
            Icon::Dup => {
                r#"<rect x="8" y="8" width="12" height="12" rx="2.2"/><path d="M16 8V5.8C16 4.8 15.2 4 14.2 4H5.8C4.8 4 4 4.8 4 5.8v8.4c0 1 .8 1.8 1.8 1.8H8"/>"#
            }
            Icon::Help => {
                r#"<circle cx="12" cy="12" r="9"/><path d="M9.4 9.400a2.7 2.7 0 115 1.300c-.8 1.1-2.4 1.5-2.4 3M12 17h.01"/>"#
            }
            Icon::Star => {
                r#"<path d="M12 3.500l2.6 5.4 5.9.8-4.3 4.1 1 5.800L12 16.8 6.8 19.600l1-5.800L3.5 9.700l5.9-.8z"/>"#
            }
            Icon::Link => {
                r#"<path d="M10 14a4 4 0 005.7 0l3-3a4 4 0 00-5.7-5.700l-1 1M14 10a4 4 0 00-5.7 0l-3 3a4 4 0 005.7 5.700l1-1"/>"#
            }
            Icon::Ext => {
                r#"<path d="M14 4h6v6M20 4l-9 9M18 14v4.5c0 .8-.7 1.5-1.5 1.5h-11C4.7 20 4 19.3 4 18.5v-11C4 6.7 4.7 6 5.5 6H10"/>"#
            }
            Icon::User => {
                r#"<circle cx="12" cy="8.5" r="3.8"/><path d="M4.5 20.5c.9-3.8 3.9-6 7.5-6s6.6 2.2 7.5 6"/>"#
            }
            Icon::Drive => {
                r#"<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M5 13l2.2-7.4c.2-.6.8-1.1 1.5-1.1h6.6c.7 0 1.3.5 1.5 1.1L19 13M16.5 16.5h.01"/>"#
            }
            Icon::Eye => {
                r#"<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="3"/>"#
            }
            Icon::Shield => {
                r#"<path d="M12 3l7.5 3v5.4c0 4.6-3.2 8.2-7.5 9.6-4.3-1.4-7.5-5-7.5-9.6V6z"/><path d="M8.6 12.2l2.4 2.4 4.4-4.8"/>"#
            }
            Icon::Redo => r#"<path d="M15 7l4.5 4.5L15 16M19 11.5H9.5a5 5 0 000 10H12"/>"#,
            Icon::Key => {
                r#"<circle cx="8" cy="15" r="4.2"/><path d="M11 12l9-9M16 7l2.4 2.4M13.6 9.400l2 2"/>"#
            }
            Icon::Pin => r#"<path d="M9 3.500h6l-1 5 3 3.500H7l3-3.500zM12 12v8.5"/>"#,
            Icon::More => r#"<path d="M5.5 12h.01M12 12h.01M18.5 12h.01" stroke-width="3"/>"#,
            Icon::Folderplus => {
                r#"<path d="M3 7.2c0-1 .8-1.7 1.7-1.7h4.2l2 2.2h8.4c.9 0 1.7.8 1.7 1.7v8.2c0 1-.8 1.7-1.7 1.7H4.7c-.9 0-1.7-.7-1.7-1.7z"/><path d="M12 11v5M9.5 13.5h5"/>"#
            }
            Icon::Code => r#"<path d="M8.5 7L3.5 12l5 5M15.5 7l5 5-5 5M13.5 4.5l-3 15"/>"#,
            Icon::Grip => {
                r#"<path d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01" stroke-width="3"/>"#
            }
            Icon::Pad => {
                r#"<path d="M7.5 7h9c2.6 0 4.5 2.8 4.5 6.6 0 3-1.2 4.4-2.6 4.4-1.2 0-2-1-3-2.4h-7.8c-1 1.4-1.8 2.4-3 2.4C3.2 18 2 16.6 2 13.6 2 9.8 4.9 7 7.5 7z"/><path d="M7 10.5v3M5.5 12h3M16 11h.01M18 13h.01"/>"#
            }
            Icon::Audio => {
                r#"<path d="M4 10v4h3.500l4.500 3.500v-11L7.500 10zM15.500 9a4 4 0 010 6M18 6.500a7.500 7.500 0 010 11"/>"#
            }
            Icon::Back => r#"<path d="M15 5l-7 7 7 7"/>"#,
            Icon::Chevu => r#"<path d="M5 15l7-7 7 7"/>"#,
            Icon::Chip => {
                r#"<rect x="7" y="7" width="10" height="10" rx="1.800"/><path d="M9.500 3.500v3.500M14.500 3.500v3.500M9.500 17v3.500M14.500 17v3.500M3.500 9.500H7M3.500 14.500H7M17 9.500h3.500M17 14.500h3.500"/>"#
            }
            Icon::Display => {
                r#"<rect x="3" y="4.500" width="18" height="12" rx="2"/><path d="M9 20h6M12 16.500V20"/>"#
            }
            Icon::Game => {
                r#"<path d="M6 8h12l2 8a2 2 0 01-3.500 1.500L15 16H9l-1.500 1.500A2 2 0 014 16z"/>"#
            }
            Icon::Hand => {
                r#"<path d="M8 12.5V6a1.500 1.500 0 013 0v5M11 11V4.500a1.500 1.500 0 013 0V11M14 11V6a1.500 1.500 0 013 0v7.500a6.500 6.500 0 01-6.500 6.500H11a6 6 0 01-4.800-2.400L3.500 14a1.500 1.500 0 012.400-1.700L8 14.500"/>"#
            }
            Icon::Archive => {
                r#"<rect x="3.5" y="4" width="17" height="5" rx="1.4"/><path d="M5 9v9.2c0 .8.6 1.3 1.3 1.3h11.4c.7 0 1.3-.5 1.3-1.3V9M10 13h4"/>"#
            }
        }
    }
}

/// The side of the demo's icon grid.
const GRID: f32 = 24.0;
/// The demo's stroke width on that grid.
const STROKE: f32 = 1.6;
/// How many straight pieces a full circle or ellipse is flattened to.
const CIRCLE_STEPS: usize = 96;
/// How many pieces a quarter turn of a rounded corner is flattened to.
const CORNER_STEPS: usize = 12;
/// How many pieces a Bezier curve is flattened to.
const CURVE_STEPS: usize = 24;

/// One drawn piece of an icon: a polyline on the grid.
#[derive(Debug, Clone)]
struct Piece {
    points: Vec<Pos2>,
    closed: bool,
    /// The stroke width on the grid.
    width: f32,
    /// A piece shorter than a point is a dot: drawn as a filled disc of the stroke's width.
    dot: bool,
    /// The share of the colour drawn (the demo's `opacity`).
    alpha: f32,
}

thread_local! {
    static CACHE: RefCell<HashMap<Icon, Rc<Vec<Piece>>>> = RefCell::new(HashMap::new());
}

fn pieces(icon: Icon) -> Rc<Vec<Piece>> {
    CACHE.with(|c| {
        c.borrow_mut()
            .entry(icon)
            .or_insert_with(|| Rc::new(parse(icon.markup())))
            .clone()
    })
}

/// The value of attribute `name` in an element's text.
fn attribute<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    let key = format!(" {name}=\"");
    let start = element.find(&key)? + key.len();
    let end = element[start..].find('"')? + start;
    Some(&element[start..end])
}

fn number(element: &str, name: &str) -> f32 {
    attribute(element, name)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

fn ellipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    const STEPS: usize = CIRCLE_STEPS;
    (0..STEPS)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / STEPS as f32;
            Pos2::new(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}

fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Pos2> {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return vec![
            Pos2::new(x, y),
            Pos2::new(x + w, y),
            Pos2::new(x + w, y + h),
            Pos2::new(x, y + h),
        ];
    }
    let mut out = Vec::new();
    for (cx, cy, from) in [
        (x + w - r, y + r, -90.0_f32),
        (x + w - r, y + h - r, 0.0),
        (x + r, y + h - r, 90.0),
        (x + r, y + r, 180.0),
    ] {
        for i in 0..=CORNER_STEPS {
            let a = (from + 90.0 * i as f32 / CORNER_STEPS as f32).to_radians();
            out.push(Pos2::new(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    out
}

fn parse(markup: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    for element in markup.split('<').filter(|e| !e.is_empty()) {
        let element = format!(" {element}");
        let width = attribute(&element, "stroke-width")
            .and_then(|v| v.parse().ok())
            .unwrap_or(STROKE);
        let alpha = attribute(&element, "opacity")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        let piece = |points: Vec<Pos2>, closed: bool| Piece {
            points,
            closed,
            width,
            dot: false,
            alpha,
        };
        let kind = element.trim_start().split([' ', '/']).next().unwrap_or("");
        match kind {
            "circle" => {
                let r = number(&element, "r");
                let c = Pos2::new(number(&element, "cx"), number(&element, "cy"));
                out.push(piece(ellipse(c, r, r), true));
            }
            "rect" => out.push(piece(
                rounded_rect(
                    number(&element, "x"),
                    number(&element, "y"),
                    number(&element, "width"),
                    number(&element, "height"),
                    number(&element, "rx"),
                ),
                true,
            )),
            "path" => {
                if let Some(d) = attribute(&element, "d") {
                    for (points, closed) in path(d) {
                        let length: f32 = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
                        let mut p = piece(points, closed);
                        p.dot = length < 0.05;
                        out.push(p);
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// A reader over SVG path data.
struct Reader<'a> {
    chars: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self
            .chars
            .get(self.at)
            .is_some_and(|c| c.is_ascii_whitespace() || *c == b',')
        {
            self.at += 1;
        }
    }

    fn more(&mut self) -> bool {
        self.skip();
        self.chars
            .get(self.at)
            .is_some_and(|c| !c.is_ascii_alphabetic())
    }

    fn command(&mut self) -> Option<u8> {
        self.skip();
        let c = *self.chars.get(self.at)?;
        c.is_ascii_alphabetic().then(|| {
            self.at += 1;
            c
        })
    }

    fn flag(&mut self) -> bool {
        self.skip();
        let on = self.chars.get(self.at) == Some(&b'1');
        self.at += 1;
        on
    }

    fn num(&mut self) -> f32 {
        self.skip();
        let start = self.at;
        if matches!(self.chars.get(self.at), Some(b'-' | b'+')) {
            self.at += 1;
        }
        let mut dot = false;
        while let Some(c) = self.chars.get(self.at) {
            if c.is_ascii_digit() {
                self.at += 1;
            } else if *c == b'.' && !dot {
                dot = true;
                self.at += 1;
            } else {
                break;
            }
        }
        std::str::from_utf8(&self.chars[start..self.at])
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0)
    }
}

fn cubic(a: Pos2, b: Pos2, c: Pos2, d: Pos2, out: &mut Vec<Pos2>) {
    for i in 1..=CURVE_STEPS {
        let t = i as f32 / CURVE_STEPS as f32;
        let u = 1.0 - t;
        out.push(Pos2::new(
            u * u * u * a.x + 3.0 * u * u * t * b.x + 3.0 * u * t * t * c.x + t * t * t * d.x,
            u * u * u * a.y + 3.0 * u * u * t * b.y + 3.0 * u * t * t * c.y + t * t * t * d.y,
        ));
    }
}

/// An SVG elliptical arc from `from` to `to`, appended as points (the endpoint-to-centre conversion of the SVG
/// specification, for an unrotated ellipse, which is all the demo's icons use).
fn arc(
    from: Pos2,
    (rx, ry): (f32, f32),
    (large, sweep): (bool, bool),
    to: Pos2,
    out: &mut Vec<Pos2>,
) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx == 0.0 || ry == 0.0 || from == to {
        out.push(to);
        return;
    }
    let (dx, dy) = ((from.x - to.x) / 2.0, (from.y - to.y) / 2.0);
    let lambda = (dx / rx).powi(2) + (dy / ry).powi(2);
    if lambda > 1.0 {
        let s = lambda.sqrt();
        rx *= s;
        ry *= s;
    }
    let num = rx * rx * ry * ry - rx * rx * dy * dy - ry * ry * dx * dx;
    let den = rx * rx * dy * dy + ry * ry * dx * dx;
    let mut k = (num / den).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let (cxp, cyp) = (k * rx * dy / ry, -k * ry * dx / rx);
    let (cx, cy) = (
        cxp + f32::midpoint(from.x, to.x),
        cyp + f32::midpoint(from.y, to.y),
    );
    let start = ((from.y - cy) / ry).atan2((from.x - cx) / rx);
    let end = ((to.y - cy) / ry).atan2((to.x - cx) / rx);
    let mut delta = end - start;
    if sweep && delta < 0.0 {
        delta += std::f32::consts::TAU;
    } else if !sweep && delta > 0.0 {
        delta -= std::f32::consts::TAU;
    }
    let steps = ((delta.abs() / (std::f32::consts::PI / 32.0)).ceil() as usize).max(2);
    for i in 1..=steps {
        let a = start + delta * i as f32 / steps as f32;
        out.push(Pos2::new(cx + rx * a.cos(), cy + ry * a.sin()));
    }
}

/// The subpaths of path data `d`, each as points and whether it is closed.
fn path(d: &str) -> Vec<(Vec<Pos2>, bool)> {
    let mut r = Reader {
        chars: d.as_bytes(),
        at: 0,
    };
    let mut subpaths: Vec<(Vec<Pos2>, bool)> = Vec::new();
    let mut now = Pos2::ZERO;
    let mut begin = Pos2::ZERO;
    let mut last_control = Pos2::ZERO;
    let mut cmd = b'M';
    while r.at < r.chars.len() {
        if let Some(c) = r.command() {
            cmd = c;
            if cmd == b'Z' || cmd == b'z' {
                if let Some(s) = subpaths.last_mut() {
                    s.1 = true;
                }
                now = begin;
                continue;
            }
        } else if !r.more() {
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        let base = if rel { now } else { Pos2::ZERO };
        let line_to = |to: Pos2, subpaths: &mut Vec<(Vec<Pos2>, bool)>| {
            if let Some(s) = subpaths.last_mut() {
                s.0.push(to);
            }
        };
        match cmd.to_ascii_uppercase() {
            b'M' => {
                let to = Pos2::new(base.x + r.num(), base.y + r.num());
                subpaths.push((vec![to], false));
                begin = to;
                now = to;
                cmd = if rel { b'l' } else { b'L' };
            }
            b'L' => {
                now = Pos2::new(base.x + r.num(), base.y + r.num());
                line_to(now, &mut subpaths);
            }
            b'H' => {
                now = Pos2::new(base.x + r.num(), now.y);
                line_to(now, &mut subpaths);
            }
            b'V' => {
                now = Pos2::new(now.x, base.y + r.num());
                line_to(now, &mut subpaths);
            }
            b'C' | b'S' => {
                let first = if cmd.eq_ignore_ascii_case(&b'C') {
                    Pos2::new(base.x + r.num(), base.y + r.num())
                } else {
                    Pos2::new(2.0 * now.x - last_control.x, 2.0 * now.y - last_control.y)
                };
                let second = Pos2::new(base.x + r.num(), base.y + r.num());
                let to = Pos2::new(base.x + r.num(), base.y + r.num());
                if let Some(s) = subpaths.last_mut() {
                    cubic(now, first, second, to, &mut s.0);
                }
                last_control = second;
                now = to;
            }
            b'Q' => {
                let control = Pos2::new(base.x + r.num(), base.y + r.num());
                let to = Pos2::new(base.x + r.num(), base.y + r.num());
                let c1 = now + (control - now) * (2.0 / 3.0);
                let c2 = to + (control - to) * (2.0 / 3.0);
                if let Some(s) = subpaths.last_mut() {
                    cubic(now, c1, c2, to, &mut s.0);
                }
                now = to;
            }
            b'A' => {
                let radii = (r.num(), r.num());
                let _rotation = r.num();
                let flags = (r.flag(), r.flag());
                let to = Pos2::new(base.x + r.num(), base.y + r.num());
                if let Some(s) = subpaths.last_mut() {
                    arc(now, radii, flags, to, &mut s.0);
                }
                now = to;
            }
            _ => break,
        }
    }
    subpaths
}

/// Paints `icon` in `colour` filling `rect` (the 24 point grid scaled to the rect's width), with the demo's stroke.
pub fn paint(p: &egui::Painter, rect: Rect, icon: Icon, colour: Color32) {
    paint_turned(p, rect, icon, colour, 0.0);
}

/// [`paint`], turned by `angle` radians about the rect's centre (the spinner's turn).
pub fn paint_turned(p: &egui::Painter, rect: Rect, icon: Icon, colour: Color32, angle: f32) {
    paint_styled(p, rect, icon, colour, angle, None);
}

/// [`paint_turned`] with a stroke of `stroke` grid units instead of the demo's 1.6 (the welcome art's gear is drawn
/// at 1.5, as the demo's `welcomeMark` does). The stroke always scales with the icon: on a 16 point icon the demo's
/// 1.6 units are about 1.07 points, never thicker.
pub fn paint_styled(
    p: &egui::Painter,
    rect: Rect,
    icon: Icon,
    colour: Color32,
    angle: f32,
    stroke: Option<f32>,
) {
    let scale = rect.width().min(rect.height()) / GRID;
    let origin = rect.center() - egui::vec2(GRID, GRID) * (scale / 2.0);
    let (sin, cos) = angle.sin_cos();
    let place = |q: Pos2| {
        let v = q - Pos2::new(GRID / 2.0, GRID / 2.0);
        let turned = egui::vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos);
        origin + (turned + egui::vec2(GRID / 2.0, GRID / 2.0)) * scale
    };
    for piece in pieces(icon).iter() {
        let colour = colour.gamma_multiply(piece.alpha);
        let width = stroke_points(piece.width, scale, stroke);
        if piece.dot {
            p.circle_filled(place(piece.points[0]), width / 2.0, colour);
            continue;
        }
        let points: Vec<Pos2> = piece.points.iter().map(|q| place(*q)).collect();
        if !piece.closed {
            for end in [points.first(), points.last()].into_iter().flatten() {
                p.circle_filled(*end, width / 2.0, colour);
            }
        }
        // The demo's joins are round, egui's are mitred and draw a sharp turn as a spike. So the line is cut at every
        // vertex that turns sharply, each piece is stroked on its own and a disc of the stroke's width joins them.
        let mut line = points.clone();
        if piece.closed
            && let Some(first) = points.first()
        {
            line.push(*first);
        }
        let stroke = Stroke::new(width, colour);
        let mut start = 0;
        for i in 1..line.len().saturating_sub(1) {
            let (a, b) = (line[i] - line[i - 1], line[i + 1] - line[i]);
            if a.length() > 0.01 && b.length() > 0.01 && a.normalized().dot(b.normalized()) < 0.8 {
                p.add(Shape::line(line[start..=i].to_vec(), stroke));
                p.circle_filled(line[i], width / 2.0, colour);
                start = i;
            }
        }
        p.add(Shape::line(line[start..].to_vec(), stroke));
        if piece.closed {
            p.circle_filled(line[0], width / 2.0, colour);
        }
    }
}

/// The markup of `icon` in the demo's subset of SVG, the one source of its shape: the launcher icon's SVG carries
/// the same path data.
pub const fn markup_of(icon: Icon) -> &'static str {
    icon.markup()
}

/// The strokes of `icon` on the 24 unit grid for code that rasterises it without the painter (the launcher icon):
/// each is its points (a closed shape ends where it began; a dot is one point) and its width in grid units.
pub fn strokes(icon: Icon) -> Vec<(Vec<Pos2>, f32)> {
    pieces(icon)
        .iter()
        .map(|piece| {
            let mut points = piece.points.clone();
            if piece.closed
                && let Some(first) = points.first().copied()
            {
                points.push(first);
            }
            if piece.dot {
                points.truncate(1);
            }
            (points, piece.width)
        })
        .collect()
}

/// The width in points of a piece drawn `width` grid units thick when the grid is scaled by `scale`: the demo's
/// `stroke-width` in a `viewBox`, so it scales with the icon. A piece that has its own width (the dots) keeps it.
pub(crate) fn stroke_points(width: f32, scale: f32, stroke: Option<f32>) -> f32 {
    let units = match stroke {
        Some(s) if (width - STROKE).abs() < f32::EPSILON => s,
        _ => width,
    };
    units * scale
}

/// The width in grid units of the strokes of an icon: the demo's `stroke-width`.
pub const fn grid_stroke() -> f32 {
    STROKE
}

/// Allocates a `size` square in `ui` and paints `icon` in it, hidden from assistive technology (the words that
/// follow an icon name it). Returns the square's response.
pub fn show(ui: &mut egui::Ui, icon: Icon, size: f32, colour: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    paint(ui.painter(), rect, icon, colour);
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every icon of the set.
    const ALL: &[Icon] = &[
        Icon::Home,
        Icon::Mods,
        Icon::Load,
        Icon::Lod,
        Icon::Versions,
        Icon::Doctor,
        Icon::Settings,
        Icon::Ttw,
        Icon::App,
        Icon::Check,
        Icon::Ok,
        Icon::Warn,
        Icon::Err,
        Icon::Info,
        Icon::Off,
        Icon::Run,
        Icon::Search,
        Icon::Play,
        Icon::Stop,
        Icon::Chev,
        Icon::Chevd,
        Icon::Up,
        Icon::Down,
        Icon::Dl,
        Icon::Folder,
        Icon::Copy,
        Icon::Term,
        Icon::Lock,
        Icon::Refresh,
        Icon::Plus,
        Icon::X,
        Icon::Undo,
        Icon::Bolt,
        Icon::Flag,
        Icon::Flask,
        Icon::Camera,
        Icon::Clock,
        Icon::Box,
        Icon::Sliders,
        Icon::Trash,
        Icon::Edit,
        Icon::Dup,
        Icon::Help,
        Icon::Star,
        Icon::Link,
        Icon::Ext,
        Icon::User,
        Icon::Drive,
        Icon::Eye,
        Icon::Shield,
        Icon::Redo,
        Icon::Key,
        Icon::Pin,
        Icon::More,
        Icon::Folderplus,
        Icon::Code,
        Icon::Archive,
        Icon::Grip,
        Icon::Pad,
        Icon::Audio,
        Icon::Back,
        Icon::Chevu,
        Icon::Chip,
        Icon::Display,
        Icon::Game,
        Icon::Hand,
    ];

    #[test]
    fn every_icon_parses_to_pieces_inside_the_grid() {
        for icon in [
            Icon::Home,
            Icon::Mods,
            Icon::Load,
            Icon::Lod,
            Icon::Versions,
            Icon::Doctor,
            Icon::Settings,
            Icon::Ttw,
            Icon::App,
            Icon::Check,
            Icon::Ok,
            Icon::Warn,
            Icon::Err,
            Icon::Info,
            Icon::Off,
            Icon::Run,
            Icon::Search,
            Icon::Play,
            Icon::Stop,
            Icon::Chev,
            Icon::Chevd,
            Icon::Up,
            Icon::Down,
            Icon::Dl,
            Icon::Folder,
            Icon::Refresh,
            Icon::Plus,
            Icon::X,
            Icon::Undo,
            Icon::Bolt,
            Icon::Flag,
            Icon::Flask,
            Icon::Camera,
            Icon::Trash,
            Icon::Sliders,
            Icon::Star,
            Icon::More,
        ] {
            let pieces = pieces(icon);
            assert!(!pieces.is_empty(), "{icon:?} has no shapes");
            for piece in pieces.iter() {
                for q in &piece.points {
                    assert!(
                        q.x.is_finite()
                            && q.y.is_finite()
                            && (-1.0..=25.0).contains(&q.x)
                            && (-1.0..=25.0).contains(&q.y),
                        "{icon:?} leaves the grid at {q:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_path_with_packed_arc_flags_and_relative_moves_reads_as_the_demo_draws_it() {
        // The demo's `err`: a circle and a cross; the settings wrench packs its arc flags ("0 00-4.2 6.5").
        let wrench = pieces(Icon::Settings);
        assert!(
            wrench.iter().any(|p| p.points.len() > 10),
            "the wrench's arc has points"
        );
        let dots = pieces(Icon::More);
        assert_eq!(
            dots.iter().filter(|p| p.dot).count(),
            3,
            "the three dots of the more icon"
        );
    }

    #[test]
    fn every_icon_of_the_set_has_shapes_in_the_grid() {
        for icon in ALL.iter().copied() {
            let pieces = pieces(icon);
            assert!(!pieces.is_empty(), "{icon:?} has no shapes");
            assert!(
                pieces
                    .iter()
                    .flat_map(|p| p.points.iter())
                    .all(|q| q.x.is_finite()
                        && (-1.0..=25.0).contains(&q.x)
                        && (-1.0..=25.0).contains(&q.y)),
                "{icon:?} leaves the grid"
            );
        }
    }

    #[test]
    fn every_icon_paints_at_any_turn_and_in_a_small_size() {
        let mut h = egui_kittest::Harness::builder()
            .with_size([200.0, 200.0])
            .build_ui(|ui| {
                for icon in ALL.iter().copied() {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                    paint(ui.painter(), rect, icon, Color32::WHITE);
                    paint_turned(ui.painter(), rect, icon, Color32::WHITE, 1.0);
                    show(ui, icon, 12.0, Color32::WHITE);
                }
            });
        h.run();
    }

    #[test]
    fn path_data_reads_curves_smooth_curves_arcs_and_closing() {
        let shapes = path("M1 1 Q2 3 3 1 S5 -1 6 1 C7 2 8 2 9 1 z m1 1 l2 0 h1 v1 a2 2 0 11 2 2");
        assert_eq!(
            shapes.len(),
            2,
            "a close ends the first piece, m starts the next"
        );
        assert!(shapes[0].1, "the closed piece is closed");
        assert!(shapes[0].0.len() > 20, "the curves are flattened to points");
        assert!(!shapes[1].1);
        // A zero-sized arc is a straight line to its end; an unknown command ends the path.
        let flat = path("M0 0 A0 5 0 00 4 4");
        assert_eq!(flat[0].0.last().copied(), Some(Pos2::new(4.0, 4.0)));
        let stopped = path("M0 0 L1 1 X 5 5 L9 9");
        assert_eq!(stopped[0].0.len(), 2, "nothing after an unknown command");
        assert_eq!(path("").len(), 0);
    }

    #[test]
    fn a_square_rect_a_round_rect_and_an_unknown_element_parse() {
        let square = parse(r#"<rect x="1" y="1" width="4" height="4"/>"#);
        assert_eq!(square[0].points.len(), 4, "no radius is four corners");
        let round = parse(r#"<rect x="1" y="1" width="8" height="8" rx="2"/>"#);
        assert!(round[0].points.len() > 4);
        assert!(
            parse(r#"<text x="1"/>"#).is_empty(),
            "elements the set does not use are skipped"
        );
        let dim = parse(r#"<circle cx="5" cy="5" r="4" opacity=".25"/>"#);
        assert!((dim[0].alpha - 0.25).abs() < f32::EPSILON);
    }

    #[test]
    fn strokes_close_shapes_keep_dots_single_and_report_the_grids_width() {
        let wheel = strokes(Icon::Ok);
        let circle = &wheel[0];
        assert_eq!(
            circle.0.first(),
            circle.0.last(),
            "a closed shape ends where it began"
        );
        assert!((circle.1 - grid_stroke()).abs() < f32::EPSILON);
        let dots = strokes(Icon::Grip);
        assert!(
            dots.iter()
                .all(|(points, width)| points.len() == 1 && (*width - 3.0).abs() < 0.01)
        );
        assert_eq!(markup_of(Icon::Plus), r#"<path d="M12 5v14M5 12h14"/>"#);
    }
}
