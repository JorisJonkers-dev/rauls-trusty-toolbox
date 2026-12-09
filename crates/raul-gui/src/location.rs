// SPDX-License-Identifier: GPL-3.0-only
//! The one row for a file or folder location (the demo's `.loc`): Settings' game folders, storage folder and
//! download cache, the Tale of Two Wastelands row, and the TTW flow's Fallout 3 and installer file rows.
//!
//! Every location row is the same grid, so the status and the actions line up across rows:
//!
//! - the label, with its help after a dot, and the path under it as plain muted monospace text: the middle of a long
//!   path is cut, the whole path is in the tooltip, and a click copies it. A path the person cannot type into is
//!   never drawn as a field;
//! - the status, in a track of fixed width ([`STATUS_WIDTH`]);
//! - the actions, icon buttons with their names as tooltips, right-aligned in a track of fixed width
//!   ([`ACTIONS_WIDTH`]).
//!
//! The status and the actions sit on the row's vertical centre. A row whose path is being typed (Browse where no
//! folder dialog can open) draws its field in the path's place, under the label.

use crate::icons::Icon;
use crate::theme;
use crate::widgets;
use eframe::egui;

/// The status track's width (the demo's `170px`).
pub const STATUS_WIDTH: f32 = 170.0;
/// The actions track's width: room for three icon buttons.
pub const ACTIONS_WIDTH: f32 = 3.0 * widgets::sizes::ICON_BUTTON + 2.0 * ACTION_GAP;
/// The gap between the tracks (the demo's `gap:12px`).
pub const TRACK_GAP: f32 = 12.0;
/// The gap between two icon buttons (the demo's `.la` `gap:4px`).
const ACTION_GAP: f32 = 4.0;
/// The gap between the label and the path under it.
const LINE_GAP: f32 = 2.0;
/// The height the status is laid out in.
const STATUS_HEIGHT: f32 = 24.0;

/// What a location row shows on its left: the label, its help and its path.
#[derive(Debug, Clone, Copy)]
pub struct Location<'a> {
    /// The label (`Storage folder`).
    pub label: &'a str,
    /// What it is for, after the label; empty for none.
    pub help: &'a str,
    /// The path, when there is one.
    pub path: Option<&'a str>,
    /// What stands in the path's place when there is none (`Not set`).
    pub none: &'a str,
    /// The path is being typed: the row's `cell` draws the field under the label in its place.
    pub editing: bool,
}

/// The part of a location row its caller draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// The field under the label, when [`Location::editing`].
    Field,
    /// The status track.
    Status,
    /// The actions track, laid out right to left: the first button added is the rightmost.
    Actions,
}

/// Where a location row drew its parts, kept for tests under [`geometry_id`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    /// The whole row.
    pub row: egui::Rect,
    /// The label's text.
    pub label: egui::Rect,
    /// The path's text, or what stands in for it, or the field.
    pub path: egui::Rect,
    /// The status track.
    pub status: egui::Rect,
    /// What the status drew.
    pub status_drawn: egui::Rect,
    /// What the actions drew.
    pub actions_drawn: egui::Rect,
}

/// The id a row's [`Geometry`] is kept under.
#[must_use]
pub fn geometry_id(label: &str) -> egui::Id {
    egui::Id::new("location-row").with(label)
}

/// The response of the path's text: clicked to copy it.
#[derive(Debug, Default, Clone, Copy)]
pub struct Shown {
    /// The path was clicked and copied.
    pub copied: bool,
}

/// Draws one location row in a row frame; `cell` draws the field, the status and the actions.
pub fn row(
    ui: &mut egui::Ui,
    loc: &Location<'_>,
    mut cell: impl FnMut(&mut egui::Ui, Cell),
) -> Shown {
    let mut shown = Shown::default();
    widgets::row_frame(ui, false, |ui| {
        let t = theme::display(ui.ctx()).tokens();
        let full = ui.available_rect_before_wrap();
        let left_width = (full.width() - STATUS_WIDTH - ACTIONS_WIDTH - 2.0 * TRACK_GAP).max(80.0);
        let left_max = egui::Rect::from_min_size(full.min, egui::vec2(left_width, f32::INFINITY));

        // The label and the path under it, which give the row its height.
        let mut left = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(left_max)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        left.spacing_mut().item_spacing.y = LINE_GAP;
        let label_rect = left
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let name = ui.add(
                    egui::Label::new(egui::RichText::new(loc.label).color(t.text.color()))
                        .selectable(false),
                );
                if !loc.help.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(" \u{b7} {}", loc.help))
                                .color(t.muted.color()),
                        )
                        .truncate()
                        .selectable(false),
                    );
                }
                name.rect
            })
            .inner;
        let path_rect = if loc.editing {
            let before = left.next_widget_position();
            let r = left.scope(|ui| cell(ui, Cell::Field)).response.rect;
            if r.height() > 0.0 { r } else { egui::Rect::from_min_size(before, egui::Vec2::ZERO) }
        } else {
            match loc.path {
                Some(path) => {
                    let r = path_text(&mut left, &t, path);
                    if r.clicked() {
                        left.ctx().copy_text(path.to_owned());
                        shown.copied = true;
                    }
                    r.rect
                }
                None => {
                    left.add(
                        egui::Label::new(egui::RichText::new(loc.none).color(t.muted.color()))
                            .selectable(false),
                    )
                    .rect
                }
            }
        };
        let content = left.min_rect();
        let min_inner = widgets::sizes::ROW_MIN_HEIGHT - 2.0 * widgets::sizes::ROW_FRAME_PADDING_Y;
        let height = content.height().max(min_inner);
        let centre = full.top() + height / 2.0;

        let status = egui::Rect::from_center_size(
            egui::pos2(full.left() + left_width + TRACK_GAP + STATUS_WIDTH / 2.0, centre),
            egui::vec2(STATUS_WIDTH, STATUS_HEIGHT),
        );
        let mut status_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(status)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        status_ui.set_clip_rect(status.expand2(egui::vec2(0.0, 4.0)).intersect(ui.clip_rect()));
        cell(&mut status_ui, Cell::Status);
        let status_drawn = status_ui.min_rect();

        let actions = egui::Rect::from_center_size(
            egui::pos2(full.right() - ACTIONS_WIDTH / 2.0, centre),
            egui::vec2(ACTIONS_WIDTH, widgets::sizes::ICON_BUTTON),
        );
        let mut actions_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(actions)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        actions_ui.spacing_mut().item_spacing.x = ACTION_GAP;
        cell(&mut actions_ui, Cell::Actions);
        let actions_drawn = actions_ui.min_rect();

        let row = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), height));
        ui.allocate_rect(row, egui::Sense::hover());
        let geometry = Geometry {
            row,
            label: label_rect,
            path: path_rect,
            status,
            status_drawn,
            actions_drawn,
        };
        ui.ctx()
            .data_mut(|d| d.insert_temp(geometry_id(loc.label), geometry));
    });
    shown
}

/// The path as plain muted monospace text with its middle cut to fit, the whole in the tooltip; a click copies it.
fn path_text(ui: &mut egui::Ui, t: &theme::Tokens, path: &str) -> egui::Response {
    let font = egui::TextStyle::Monospace.resolve(ui.style());
    let shown = middle_cut(ui, path, &font, ui.available_width());
    let galley = ui
        .painter()
        .layout_no_wrap(shown, font, t.muted.color());
    let (rect, response) = ui.allocate_exact_size(galley.size(), egui::Sense::click());
    let colour = if response.hovered() {
        t.text.color()
    } else {
        t.muted.color()
    };
    ui.painter().galley_with_override_text_color(rect.min, galley, colour);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, path));
    response
        .on_hover_cursor(egui::CursorIcon::Copy)
        .on_hover_text(format!("{path}\n{COPY_HINT}"))
}

/// The tooltip's second line under a path.
pub const COPY_HINT: &str = "Click to copy";

/// `text` with its middle replaced by an ellipsis so it fits `room` points in `font`; the start and the end stay.
fn middle_cut(ui: &egui::Ui, text: &str, font: &egui::FontId, room: f32) -> String {
    let measure = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::WHITE)
            .size()
            .x
    };
    if measure(text) <= room {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let cut = |keep: usize| -> String {
        let head = keep.div_ceil(2);
        let tail = keep / 2;
        chars[..head]
            .iter()
            .chain(std::iter::once(&'\u{2026}'))
            .chain(chars[chars.len() - tail..].iter())
            .collect()
    };
    (0..chars.len())
        .rev()
        .map(cut)
        .find(|s| measure(s) <= room)
        .unwrap_or_else(|| "\u{2026}".to_owned())
}

/// An icon button of an actions track, with its name as tooltip and accessible name.
pub fn action(ui: &mut egui::Ui, icon: Icon, name: &str) -> egui::Response {
    widgets::icon_button_drawn(ui, icon, name).on_hover_text(name)
}
