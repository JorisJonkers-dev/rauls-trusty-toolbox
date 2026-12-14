// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiMenu.vue`: the one menu of the app: the more and profile menus, the run settings, the lists of
//! the drop-downs. Headings, separators and items; an item with `cur` is a radio item. With an anchor (the rectangle
//! of what opened it) it floats next to it inside the window: under it, aligned to its right edge (`Align::Left`:
//! to its left edge), above it when there is no room below, never outside the window. Without an anchor it sits
//! where it is drawn. `listbox`: the list of a drop-down (options, the chosen one ticked, as wide as the anchor);
//! `search`: a field that filters the items. Up, Down, Home and End move between the items, Escape and Tab report
//! `close`; so does a press outside.
//!
//! A pick reports the index of the item in `items`. The menu is as wide as its widest item, also while a search
//! hides that item. It fades in; the demo's 3 % growth while it does is not drawn.

use super::icon::Icon;
use super::state;
use super::tokens::{self, Colors};
use super::types::{IconName, MenuItem};
use eframe::egui::{self, Color32, Stroke};
use std::sync::Arc;

/// The least width of a menu.
pub const MIN_WIDTH: f32 = 220.0;
/// The most a list takes.
pub const LIST_MAX_WIDTH: f32 = 420.0;
/// The most a menu is high before it scrolls.
pub const MAX_HEIGHT: f32 = 360.0;
/// The padding of a menu.
pub const PAD: f32 = 6.0;
/// The height of an item of a menu.
pub const ITEM_H: f32 = 38.0;
/// The side padding of an item of a menu and the gap between its parts.
pub const ITEM_PAD: (f32, f32) = (12.0, 10.0);
/// The side padding of an option of a list and the gap between its parts.
pub const OPTION_PAD: (f32, f32) = (10.0, tokens::GAP_M);
/// The side of the icon of an item, and of the tick of the chosen option.
pub const ICON: (f32, f32) = (16.0, 14.0);
/// The room between the anchor and the menu.
pub const ANCHOR_GAP: f32 = 6.0;
/// The room between the menu and the edge of the window.
pub const WINDOW_GAP: f32 = 8.0;
/// The height of the search field.
pub const SEARCH_H: f32 = 30.0;
/// The height of the chip of an item and its side padding.
const CHIP: (f32, f32) = (18.0, 8.0);
/// The room before the note of an item.
const NOTE_BEFORE: f32 = 12.0;

crate::texts!(TEXTS {
    SEARCH_LABEL = "Search the list";
    NO_MATCH = "No match";
});

/// `align`: the edge of the anchor the menu lines up with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Align {
    /// The left edge.
    Left,
    /// The right edge. The default.
    #[default]
    Right,
}

/// Why a menu asks to be closed (`close`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Close {
    /// Escape was pressed.
    Escape,
    /// Tab took the focus on.
    Tab,
    /// A press outside the menu and its anchor.
    Outside,
}

/// What a menu reports (`MenuOutput`).
#[derive(Debug)]
pub struct MenuOutput {
    /// The response of the menu as a whole.
    pub response: egui::Response,
    /// `pick`: the index in `items` of the item that was picked.
    pub pick: Option<usize>,
    /// `close`: the menu asks to be closed.
    pub close: Option<Close>,
}

/// The menu (`UiMenu`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Menu<'a> {
    label: String,
    items: &'a [MenuItem],
    anchor: Option<egui::Rect>,
    align: Align,
    listbox: bool,
    search: Option<String>,
}

/// The indexes of the items that show for the search `q`: all of them, or the items whose label holds it.
fn shown(items: &[MenuItem], q: &str) -> Vec<usize> {
    let word = q.trim().to_lowercase();
    (0..items.len())
        .filter(|&i| {
            let item = &items[i];
            word.is_empty()
                || (item.is_item()
                    && item
                        .label
                        .as_ref()
                        .is_some_and(|label| label.to_lowercase().contains(&word)))
        })
        .collect()
}

/// A key that moves the focus between the items.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    Down,
    Up,
    Home,
    End,
}

/// The item the focus goes to from `current` among `count` items, wrapping at both ends.
fn moved(count: usize, current: Option<usize>, key: Move) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (key, current) {
        (Move::Home, _) | (Move::Down, None) => 0,
        (Move::End, _) | (Move::Up, None) => count - 1,
        (Move::Down, Some(i)) => (i + 1) % count,
        (Move::Up, Some(i)) => (i + count - 1) % count,
    })
}

/// Where a menu of `size` floats next to `anchor` inside `window`.
fn place(anchor: egui::Rect, size: egui::Vec2, window: egui::Rect, align: Align) -> egui::Pos2 {
    let wanted = match align {
        Align::Left => anchor.left(),
        Align::Right => anchor.right() - size.x,
    };
    let most = window.right() - size.x - WINDOW_GAP;
    let left = wanted.min(most).max(window.left() + WINDOW_GAP);
    let mut top = anchor.bottom() + ANCHOR_GAP;
    if top + size.y > window.bottom() - WINDOW_GAP {
        top = (anchor.top() - size.y - ANCHOR_GAP).max(window.top() + WINDOW_GAP);
    }
    egui::pos2(left, top)
}

/// The laid out words of one item and the room it needs.
struct Cells {
    label: Arc<egui::Galley>,
    sub: Option<Arc<egui::Galley>>,
    chip: Option<Arc<egui::Galley>>,
    note: Option<Arc<egui::Galley>>,
    width: f32,
    height: f32,
}

impl<'a> Menu<'a> {
    /// A menu named `label` for a screen reader, with `items`.
    pub fn new(label: impl Into<String>, items: &'a [MenuItem]) -> Self {
        Self {
            label: label.into(),
            items,
            anchor: None,
            align: Align::Right,
            listbox: false,
            search: None,
        }
    }

    /// `anchor`: the rectangle of what opened the menu; the menu floats next to it.
    pub fn anchor(mut self, anchor: impl Into<Option<egui::Rect>>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// `align`: the edge of the anchor the menu lines up with.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// `listbox`: the list of a drop-down.
    pub fn listbox(mut self, listbox: bool) -> Self {
        self.listbox = listbox;
        self
    }

    /// `search`: a field that filters the items, with this placeholder.
    pub fn search(mut self, placeholder: impl Into<String>) -> Self {
        self.search = Some(placeholder.into());
        self
    }

    /// The padding of the menu, and the side padding and the gap of its items.
    fn pads(&self) -> (f32, f32, f32) {
        if self.listbox {
            (tokens::GAP_S, OPTION_PAD.0, OPTION_PAD.1)
        } else {
            (PAD, ITEM_PAD.0, ITEM_PAD.1)
        }
    }

    /// Whether `item` is the chosen option of a list.
    fn is_on(&self, item: &MenuItem) -> bool {
        self.listbox && item.cur == Some(true)
    }

    /// Lays out the words of `item`.
    fn cells(&self, ui: &egui::Ui, item: &MenuItem) -> Cells {
        let (_, pad, gap) = self.pads();
        let colour = Color32::PLACEHOLDER;
        let painter = ui.painter();
        let face = if self.is_on(item) {
            tokens::semibold(ui, tokens::FS)
        } else {
            tokens::regular(ui, tokens::FS)
        };
        let label = item.label.clone().unwrap_or_default();
        let label = painter.layout_no_wrap(label, face, colour);
        let small = |text: Option<&String>, rem: f32| {
            let font = tokens::regular(ui, tokens::rem(rem));
            text.map(|text| painter.layout_no_wrap(text.clone(), font, colour))
        };
        let (sub, chip, note) = (
            small(item.sub.as_ref(), 0.76),
            small(item.chip.as_ref(), 0.75),
            small(item.note.as_ref(), 0.8),
        );
        let text_width = sub.as_ref().map_or(0.0, |g| g.size().x).max(label.size().x);
        let text_height = label.size().y + sub.as_ref().map_or(0.0, |g| g.size().y);
        let mut width = 2.0 * pad + text_width;
        if item.icon.is_some() {
            width += ICON.0 + gap;
        }
        if let Some(chip) = &chip {
            width += gap + chip.size().x + 2.0 * CHIP.1;
        }
        if let Some(note) = &note {
            width += gap + NOTE_BEFORE + note.size().x;
        }
        if self.is_on(item) {
            width += gap + ICON.1;
        }
        let height = if self.listbox {
            (text_height + 2.0 * tokens::GAP_S).max(tokens::HSM)
        } else {
            ITEM_H
        };
        Cells {
            label,
            sub,
            chip,
            note,
            width,
            height,
        }
    }

    /// The colour of the words of `item`.
    fn colour(&self, c: &Colors, item: &MenuItem) -> Color32 {
        if item.dis {
            c.muted
        } else if item.danger {
            c.err
        } else if self.is_on(item) {
            c.accent
        } else {
            c.text
        }
    }

    /// Draws the menu and returns what it reports.
    pub fn show(self, ui: &mut egui::Ui) -> MenuOutput {
        let id = ui.scope_id().with(("menu", &self.label));
        let Some(anchor) = self.anchor else {
            return self.body(ui, id, false);
        };
        let ctx = ui.ctx().clone();
        let now = ctx.cumulative_frame_nr();
        let last = state::get::<u64>(&ctx, id.with("frame"));
        // The menu was not there the frame before: it has no size yet, so it is placed and shown from the next.
        let fresh = last.is_none_or(|last| now.saturating_sub(last) > 1);
        state::set(&ctx, id.with("frame"), now);
        let size_id = id.with("size");
        let size = state::get::<egui::Vec2>(&ctx, size_id)
            .filter(|_| !fresh)
            .unwrap_or(egui::Vec2::ZERO);
        let at = place(anchor, size, ctx.content_rect(), self.align);
        let time = tokens::motion(ui).menu_pop;
        let opacity = ctx.animate_bool_with_time(id.with("pop"), !fresh, time);
        let area = egui::Area::new(id.with("area"))
            .order(egui::Order::Foreground)
            .fixed_pos(at);
        let mut out = area
            .show(&ctx, |ui| {
                ui.multiply_opacity(opacity);
                self.body(ui, id, fresh)
            })
            .inner;
        let rect = out.response.rect;
        if rect.size() != size {
            state::set(&ctx, size_id, rect.size());
            ctx.request_repaint();
        }
        let press = ctx.input(|i| {
            i.pointer
                .any_pressed()
                .then(|| i.pointer.interact_pos())
                .flatten()
        });
        if let Some(press) = press
            && !fresh
            && out.close.is_none()
            && !rect.contains(press)
            && !anchor.contains(press)
        {
            out.close = Some(Close::Outside);
        }
        out
    }

    /// The menu itself, where `ui` stands; `fresh` when it opened this frame and takes the focus.
    fn body(self, ui: &mut egui::Ui, id: egui::Id, fresh: bool) -> MenuOutput {
        let c = tokens::colors(ui);
        let (pad, _, _) = self.pads();
        let cells: Vec<Option<Cells>> = self
            .items
            .iter()
            .map(|item| item.is_item().then(|| self.cells(ui, item)))
            .collect();
        let widest = cells.iter().flatten().map(|c| c.width).fold(0.0, f32::max);
        let least = match (self.listbox, self.anchor) {
            (false, _) => MIN_WIDTH,
            (true, Some(anchor)) => anchor.width(),
            (true, None) => 0.0,
        };
        let mut width = widest.max(least - 2.0 * pad);
        if self.listbox {
            width = width.min(LIST_MAX_WIDTH - 2.0 * pad);
        }
        let role = if self.listbox {
            egui::Role::ListBox
        } else {
            egui::Role::Menu
        };
        // A child `Ui` takes over the layout of its parent: the rows are under each other in a row of things too.
        let builder = egui::UiBuilder::new()
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(role)
            .accessibility_label(self.label.clone());
        let frame = egui::Frame::new()
            .fill(c.raise2)
            .corner_radius(tokens::R_CARD)
            .inner_margin(egui::Margin::same(pad as i8))
            .shadow(tokens::shadow_float(&c));
        let anchored = self.anchor.is_some();
        let scope = ui.scope_builder(builder, |ui| {
            frame
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    self.rows(ui, id, &c, &cells, fresh)
                })
                .inner
        });
        let (pick, inside) = scope.inner;
        // A `Ui` has no bounds in the accessibility tree of its own; the menu is a thing with a place.
        let bounds = scope.response.rect;
        ui.ctx().accesskit_node_builder(scope.response.id, |node| {
            node.set_bounds(egui::accesskit::Rect {
                x0: bounds.min.x.into(),
                y0: bounds.min.y.into(),
                x1: bounds.max.x.into(),
                y1: bounds.max.y.into(),
            });
        });
        // A key closes the menu when the focus was in it before the key: Tab into the menu does not.
        let inside_id = id.with("inside");
        let was_inside = state::get::<bool>(ui.ctx(), inside_id).unwrap_or(false);
        state::set(ui.ctx(), inside_id, inside);
        let key = |key| ui.input(|i| i.key_pressed(key));
        let close = if (was_inside || anchored) && key(egui::Key::Escape) {
            Some(Close::Escape)
        } else if (was_inside || anchored) && key(egui::Key::Tab) {
            Some(Close::Tab)
        } else {
            None
        };
        MenuOutput {
            response: scope.response,
            pick,
            close,
        }
    }

    /// The search field and the rows; returns the pick and whether the focus is in the menu.
    fn rows(
        &self,
        ui: &mut egui::Ui,
        id: egui::Id,
        c: &Colors,
        cells: &[Option<Cells>],
        fresh: bool,
    ) -> (Option<usize>, bool) {
        let (pad, _, _) = self.pads();
        let mut q = String::new();
        let mut field = None;
        if let Some(placeholder) = &self.search {
            let q_id = id.with("q");
            q = state::get::<String>(ui.ctx(), q_id).unwrap_or_default();
            field = Some(Self::search_row(ui, id, c, placeholder, &mut q));
            state::set(ui.ctx(), q_id, q.clone());
        }
        let rows = shown(self.items, &q);
        let mut pick = None;
        // The items the focus can go to, and the one a fresh menu starts on.
        let mut stops: Vec<egui::Id> = Vec::new();
        let mut start = None;
        // Scopes next to each other share their scope id, so the scroll area is named after the menu.
        egui::ScrollArea::vertical()
            .id_salt(id.with("rows"))
            .max_height(MAX_HEIGHT - 2.0 * pad)
            .show(ui, |ui| {
                for &index in &rows {
                    let item = &self.items[index];
                    if let Some(head) = &item.head {
                        Self::head(ui, c, head);
                    } else if item.sep {
                        let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), 13.0));
                        let line = rect.shrink2(egui::vec2(8.0, 6.0));
                        ui.painter().rect_filled(line, 0.0, c.line);
                    } else if let Some(cells) = &cells[index] {
                        let response = self.item(ui, id.with(index), c, item, cells);
                        if response.clicked() {
                            pick = Some(index);
                        }
                        if !item.dis {
                            if self.is_on(item) && start.is_none() {
                                start = Some(response.id);
                            }
                            stops.push(response.id);
                        }
                    }
                }
                if self.search.is_some() && !rows.iter().any(|&i| self.items[i].is_item()) {
                    let font = tokens::regular(ui, tokens::FS);
                    let text = egui::RichText::new(NO_MATCH).font(font).color(c.muted);
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(12, 10))
                        .show(ui, |ui| ui.label(text));
                }
            });
        let focused = ui.memory(egui::Memory::focused);
        let current = focused.and_then(|f| stops.iter().position(|&stop| stop == f));
        let inside = current.is_some() || (focused.is_some() && focused == field);
        if fresh {
            if let Some(first) = field.or(start).or(stops.first().copied()) {
                ui.memory_mut(|m| m.request_focus(first));
            }
        } else if inside {
            let key = [
                (egui::Key::ArrowDown, Move::Down),
                (egui::Key::ArrowUp, Move::Up),
                (egui::Key::Home, Move::Home),
                (egui::Key::End, Move::End),
            ]
            .into_iter()
            .find(|(key, _)| ui.input(|i| i.key_pressed(*key)));
            if let Some((_, key)) = key
                && let Some(next) = moved(stops.len(), current, key)
            {
                ui.memory_mut(|m| m.request_focus(stops[next]));
            }
            // The arrows move between the items here, so they do not move the focus the way the window does.
            if let Some(focused) = focused {
                let filter = egui::EventFilter {
                    tab: false,
                    horizontal_arrows: false,
                    vertical_arrows: true,
                    escape: true,
                };
                ui.memory_mut(|m| m.set_focus_lock_filter(focused, filter));
            }
        }
        (pick, inside)
    }

    /// A heading line.
    fn head(ui: &mut egui::Ui, c: &Colors, head: &str) {
        let font = tokens::semibold(ui, tokens::rem(0.74));
        let galley = ui
            .painter()
            .layout_no_wrap(head.to_uppercase(), font, c.muted);
        let size = egui::vec2(ui.available_width(), galley.size().y + 12.0);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, head));
        let at = rect.min + egui::vec2(12.0, 8.0);
        ui.painter().galley(at, galley, c.muted);
    }

    /// The search field of the menu; returns the id of its input.
    fn search_row(
        ui: &mut egui::Ui,
        id: egui::Id,
        c: &Colors,
        placeholder: &str,
        q: &mut String,
    ) -> egui::Id {
        let edit_id = id.with("search");
        let size = egui::vec2(ui.available_width(), SEARCH_H + 6.0);
        let (_, rect) = ui.allocate_space(size);
        let row = egui::Rect::from_min_max(
            egui::pos2(rect.left() + 8.0, rect.top()),
            egui::pos2(rect.right() - 8.0, rect.top() + SEARCH_H),
        );
        let square = egui::Rect::from_center_size(
            egui::pos2(row.left() + ICON.1 / 2.0, row.center().y),
            egui::Vec2::splat(ICON.1),
        );
        Icon::new(IconName::Search).color(c.muted).paint(ui, square);
        let boxed = egui::Rect::from_min_max(
            egui::pos2(square.right() + tokens::GAP_M, row.top()),
            row.max,
        );
        ui.painter().rect_filled(boxed, tokens::R_ROW, c.sunk);
        ui.painter().rect_stroke(
            boxed,
            tokens::R_ROW,
            Stroke::new(1.0, c.line),
            egui::StrokeKind::Inside,
        );
        let room = boxed.shrink2(egui::vec2(11.0, 1.0));
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room).layout(layout));
        child.visuals_mut().weak_text_color = Some(c.muted);
        let font = tokens::regular(&child, tokens::FS);
        let edit = egui::TextEdit::singleline(q)
            .id(edit_id)
            .hint_text(placeholder.to_owned())
            .font(font)
            .text_color(c.text)
            .margin(egui::Margin::ZERO)
            .desired_width(room.width());
        child.add(crate::widgets::centred_edit(edit, room.height()));
        ui.ctx().accesskit_node_builder(edit_id, |node| {
            node.set_role(egui::accesskit::Role::SearchInput);
            node.set_label(SEARCH_LABEL);
        });
        edit_id
    }

    /// One item: a menu item, a radio item or an option of a list.
    fn item(
        &self,
        ui: &mut egui::Ui,
        id: egui::Id,
        c: &Colors,
        item: &MenuItem,
        cells: &Cells,
    ) -> egui::Response {
        let (_, pad, gap) = self.pads();
        let enabled = !item.dis && ui.is_enabled();
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (_, rect) = ui.allocate_space(egui::vec2(ui.available_width(), cells.height));
        let response = ui.interact(rect, id, sense);
        let label = item.label.clone().unwrap_or_default();
        let (listbox, cur) = (self.listbox, item.cur);
        response.widget_info(|| match (listbox, cur) {
            (true, _) => egui::WidgetInfo::labeled(egui::Role::ListBoxOption, enabled, &label),
            (false, Some(on)) => {
                egui::WidgetInfo::selected(egui::Role::MenuItemRadio, enabled, on, &label)
            }
            (false, None) => egui::WidgetInfo::labeled(egui::Role::MenuItem, enabled, &label),
        });
        // The second line, the chip and the note are read after the label, as the demo's markup is.
        let hints: Vec<&str> = [&item.sub, &item.chip, &item.note]
            .into_iter()
            .filter_map(|text| text.as_deref().filter(|t| !t.is_empty()))
            .collect();
        if listbox || !hints.is_empty() {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                if listbox {
                    node.set_selected(cur == Some(true));
                }
                if !hints.is_empty() {
                    node.set_description(hints.join(", "));
                }
            });
        }
        if ui.is_rect_visible(rect) {
            let on = self.is_on(item);
            let lit = enabled && (response.hovered() || response.has_focus());
            if on || lit {
                ui.painter().rect_filled(rect, tokens::R_ROW, c.sel);
            }
            let colour = self.colour(c, item);
            let middle = rect.center().y;
            let mut left = rect.left() + pad;
            if let Some(name) = item.icon {
                let square = egui::Rect::from_center_size(
                    egui::pos2(left + ICON.0 / 2.0, middle),
                    egui::Vec2::splat(ICON.0),
                );
                // The chosen item of a radio group has its icon in the accent.
                let tint = if cur == Some(true) { c.accent } else { colour };
                Icon::new(name).color(tint).paint(ui, square);
                left += ICON.0 + gap;
            }
            let mut right = rect.right() - pad;
            if on {
                let square = egui::Rect::from_center_size(
                    egui::pos2(right - ICON.1 / 2.0, middle),
                    egui::Vec2::splat(ICON.1),
                );
                Icon::new(IconName::Check).color(c.accent).paint(ui, square);
                right -= ICON.1 + gap;
            }
            if let Some(note) = &cells.note {
                right -= note.size().x;
                let at = egui::pos2(right, middle - note.size().y / 2.0);
                ui.painter().galley(at, note.clone(), c.muted);
                right -= NOTE_BEFORE + gap;
            }
            if let Some(chip) = &cells.chip {
                let size = egui::vec2(chip.size().x + 2.0 * CHIP.1, CHIP.0);
                let pill = egui::Rect::from_min_size(
                    egui::pos2(right - size.x, middle - size.y / 2.0),
                    size,
                );
                let (fill, text) = if cur == Some(true) {
                    (tokens::alpha(c.accent, 22.0), c.accent)
                } else {
                    (c.raise2, c.muted)
                };
                ui.painter().rect_filled(pill, tokens::R_PILL, fill);
                let at = pill.center() - chip.size() / 2.0;
                ui.painter().galley(at, chip.clone(), text);
                right -= size.x + gap;
            }
            // The words are cut where the room ends, as the demo's ellipsis does.
            let words = egui::Rect::from_min_max(
                egui::pos2(left, rect.top()),
                egui::pos2(right.max(left), rect.bottom()),
            );
            let painter = ui.painter().with_clip_rect(words);
            let sub_height = cells.sub.as_ref().map_or(0.0, |g| g.size().y);
            let top = middle - f32::midpoint(cells.label.size().y, sub_height);
            painter.galley(egui::pos2(left, top), cells.label.clone(), colour);
            if let Some(sub) = &cells.sub {
                let at = egui::pos2(left, top + cells.label.size().y);
                painter.galley(at, sub.clone(), c.muted);
            }
        }
        let response = if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };
        match &item.title {
            Some(title) => response.on_hover_text(title.clone()),
            None => response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_MORE = "More actions";
    DEMO_HEAD = "This mod";
    DEMO_OPEN = "Open the folder";
    DEMO_OPEN_NOTE = "Ctrl O";
    DEMO_REINSTALL = "Install again";
    DEMO_REINSTALL_TITLE = "Nothing to install yet";
    DEMO_SORT = "Sort";
    DEMO_BY_NAME = "By name";
    DEMO_BY_DATE = "By date";
    DEMO_DELETE = "Delete";
    DEMO_PROFILES = "Profiles";
    DEMO_PROFILE_A = "Viva New Vegas";
    DEMO_PROFILE_A_SUB = "The default list";
    DEMO_PROFILE_B = "Vanilla";
    DEMO_PROFILE_B_SUB = "No mods";
    DEMO_PROFILE_CHIP = "New";
    DEMO_GAMES = "Games";
    DEMO_FIND = "Find a game";
    DEMO_GAME_A = "New Vegas";
    DEMO_GAME_B = "Fallout 3";
    DEMO_GAME_C = "Tale of Two Wastelands";
    DEMO_PICKED = "Picked";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("menu-demo");
    let more = [
        MenuItem::head(DEMO_HEAD),
        MenuItem::item(DEMO_OPEN)
            .icon(IconName::Folder)
            .note(DEMO_OPEN_NOTE),
        MenuItem::item(DEMO_REINSTALL)
            .icon(IconName::Refresh)
            .dis(true)
            .title(DEMO_REINSTALL_TITLE),
        MenuItem::sep(),
        MenuItem::head(DEMO_SORT),
        MenuItem::item(DEMO_BY_NAME).icon(IconName::Check).cur(true),
        MenuItem::item(DEMO_BY_DATE)
            .icon(IconName::Check)
            .cur(false),
        MenuItem::sep(),
        MenuItem::item(DEMO_DELETE).icon(IconName::X).danger(true),
    ];
    let profiles = [
        MenuItem::item(DEMO_PROFILE_A)
            .sub(DEMO_PROFILE_A_SUB)
            .cur(true),
        MenuItem::item(DEMO_PROFILE_B)
            .sub(DEMO_PROFILE_B_SUB)
            .chip(DEMO_PROFILE_CHIP)
            .cur(false),
    ];
    let games = [
        MenuItem::item(DEMO_GAME_A).cur(true),
        MenuItem::item(DEMO_GAME_B).cur(false),
        MenuItem::item(DEMO_GAME_C).cur(false),
    ];
    state::with(ui, id, String::new, |ui, picked| {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = tokens::PAD;
            let lists = [
                Menu::new(DEMO_MORE, &more),
                Menu::new(DEMO_PROFILES, &profiles).listbox(true),
                Menu::new(DEMO_GAMES, &games)
                    .listbox(true)
                    .search(DEMO_FIND),
            ];
            for menu in lists {
                let items = menu.items;
                if let Some(index) = menu.show(ui).pick {
                    *picked = items[index].label.clone().unwrap_or_default();
                }
            }
        });
        if !picked.is_empty() {
            ui.label(format!("{DEMO_PICKED}: {picked}"));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn dark() -> Colors {
        Colors::of(theme::Display::default())
    }

    fn items() -> Vec<MenuItem> {
        vec![
            MenuItem::head("This mod"),
            MenuItem::item("Open the folder").icon(IconName::Folder),
            MenuItem::item("Install again").dis(true),
            MenuItem::sep(),
            MenuItem::item("By name").cur(true),
            MenuItem::item("By date").cur(false),
            MenuItem::item("Delete").danger(true).note("Del"),
        ]
    }

    /// What a page keeps of a menu: the last pick and the last reason to close.
    type Seen = (Option<usize>, Option<Close>);

    fn menu_harness<'a>(
        build: impl Fn(Menu<'_>) -> Menu<'_> + 'a,
    ) -> egui_kittest::Harness<'a, Seen> {
        testing::harness_state((None, None), move |ui, seen: &mut Seen| {
            let items = items();
            let out = build(Menu::new("More actions", &items)).show(ui);
            seen.0 = out.pick.or(seen.0);
            seen.1 = out.close.or(seen.1);
        })
    }

    #[test]
    fn a_search_keeps_the_items_whose_label_holds_the_word() {
        let items = items();
        assert_eq!(shown(&items, "  "), [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(shown(&items, " BY "), [4, 5]);
        assert_eq!(shown(&items, "mod"), Vec::<usize>::new(), "not a heading");
        assert_eq!(shown(&items, "e"), [1, 4, 5, 6]);
    }

    #[test]
    fn the_keys_move_between_the_items_and_wrap() {
        assert_eq!(moved(0, None, Move::Down), None);
        assert_eq!(moved(3, None, Move::Down), Some(0));
        assert_eq!(moved(3, None, Move::Up), Some(2));
        assert_eq!(moved(3, Some(2), Move::Down), Some(0));
        assert_eq!(moved(3, Some(0), Move::Up), Some(2));
        assert_eq!(moved(3, Some(1), Move::Up), Some(0));
        assert_eq!(moved(3, Some(1), Move::Home), Some(0));
        assert_eq!(moved(3, Some(1), Move::End), Some(2));
    }

    #[test]
    fn the_menu_floats_under_its_anchor_inside_the_window() {
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let size = egui::vec2(220.0, 200.0);
        let anchor = egui::Rect::from_min_size(egui::pos2(400.0, 100.0), egui::vec2(100.0, 32.0));
        assert_eq!(
            place(anchor, size, window, Align::Right),
            egui::pos2(280.0, 138.0)
        );
        assert_eq!(
            place(anchor, size, window, Align::Left),
            egui::pos2(400.0, 138.0)
        );
        let low = anchor.translate(egui::vec2(0.0, 400.0));
        assert_eq!(
            place(low, size, window, Align::Left).y,
            500.0 - 200.0 - ANCHOR_GAP
        );
        let edge = egui::Rect::from_min_size(egui::pos2(0.0, 100.0), egui::vec2(40.0, 32.0));
        assert_eq!(place(edge, size, window, Align::Right).x, WINDOW_GAP);
        let far = anchor.translate(egui::vec2(350.0, 0.0));
        assert_eq!(
            place(far, size, window, Align::Left).x,
            800.0 - 220.0 - WINDOW_GAP
        );
        let tall = egui::vec2(220.0, 590.0);
        assert_eq!(place(low, tall, window, Align::Left).y, WINDOW_GAP);
    }

    #[test]
    fn the_menu_has_its_role_name_and_items_and_a_click_picks() {
        let mut h = menu_harness(|menu| menu);
        let menu = h.get_by_role_and_label(egui::Role::Menu, "More actions");
        assert!(menu.rect().width() >= MIN_WIDTH - 0.1);
        let open = h.get_by_role_and_label(egui::Role::MenuItem, "Open the folder");
        testing::assert_close(open.rect().height(), ITEM_H);
        testing::assert_close(open.rect().width(), menu.rect().width() - 2.0 * PAD);
        let by_name = h.get_by_role_and_label(egui::Role::MenuItemRadio, "By name");
        assert_eq!(by_name.accesskit_node().toggled(), Some(Toggled::True));
        let by_date = h.get_by_role_and_label(egui::Role::MenuItemRadio, "By date");
        assert_eq!(by_date.accesskit_node().toggled(), Some(Toggled::False));
        assert!(h.query_by_label("This mod").is_some(), "the heading");
        assert_eq!(testing::text_colour(&h, "THIS MOD"), Some(dark().muted));
        assert_eq!(testing::text_colour(&h, "Delete"), Some(dark().err));
        assert_eq!(testing::text_colour(&h, "Del"), Some(dark().muted));
        by_date.click();
        h.run_steps(2);
        assert_eq!(*h.state(), (Some(5), None));
    }

    #[test]
    fn a_disabled_item_does_not_pick() {
        let mut h = menu_harness(|menu| menu);
        let item = h.get_by_role_and_label(egui::Role::MenuItem, "Install again");
        assert!(item.accesskit_node().is_disabled());
        assert_eq!(
            testing::text_colour(&h, "Install again"),
            Some(dark().muted)
        );
        item.click();
        h.run_steps(2);
        assert_eq!(*h.state(), (None, None));
    }

    #[test]
    fn a_list_has_options_and_the_chosen_one_is_selected_and_lit() {
        let c = dark();
        let h = menu_harness(|menu| menu.listbox(true));
        assert!(
            h.query_by_role_and_label(egui::Role::ListBox, "More actions")
                .is_some()
        );
        let on = h.get_by_role_and_label(egui::Role::ListBoxOption, "By name");
        assert_eq!(on.accesskit_node().is_selected(), Some(true));
        assert!(on.rect().height() >= tokens::HSM - 0.1 && on.rect().height() < ITEM_H);
        let off = h.get_by_role_and_label(egui::Role::ListBoxOption, "By date");
        assert_eq!(off.accesskit_node().is_selected(), Some(false));
        assert_eq!(testing::text_colour(&h, "By name"), Some(c.accent));
        assert_eq!(testing::text_colour(&h, "By date"), Some(c.text));
        assert!(testing::painted(&h, c.sel));
    }

    #[test]
    fn the_arrows_move_the_focus_and_escape_and_tab_ask_to_close() {
        let mut h = menu_harness(|menu| menu);
        h.get_by_label("Open the folder").focus();
        h.run_steps(2);
        assert!(testing::painted(&h, dark().sel), "the focused item is lit");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        assert!(
            h.get_by_label("By name").is_focused(),
            "past the disabled item"
        );
        h.key_press(egui::Key::End);
        h.run_steps(2);
        assert!(h.get_by_label("Delete").is_focused());
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        assert!(h.get_by_label("Open the folder").is_focused(), "it wraps");
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(2);
        assert!(h.get_by_label("Delete").is_focused());
        h.key_press(egui::Key::Home);
        h.run_steps(2);
        assert!(h.get_by_label("Open the folder").is_focused());
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0, Some(1));
        assert_eq!(h.state().1, None);
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state().1, Some(Close::Escape));
    }

    #[test]
    fn a_menu_that_is_not_focused_leaves_the_keys_alone() {
        let mut h = menu_harness(|menu| menu);
        h.key_press(egui::Key::Escape);
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        assert_eq!(h.state().1, None);
    }

    #[test]
    fn tab_asks_to_close() {
        let mut h = menu_harness(|menu| menu);
        h.get_by_label("Delete").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        assert_eq!(h.state().1, Some(Close::Tab));
    }

    #[test]
    fn an_anchored_menu_floats_under_its_anchor_takes_the_focus_and_closes_on_a_press_outside() {
        let anchor = egui::Rect::from_min_size(egui::pos2(300.0, 40.0), egui::vec2(120.0, 32.0));
        let mut h = menu_harness(move |menu| menu.anchor(anchor).align(Align::Left));
        h.run_steps(4);
        let menu = h.get_by_role_and_label(egui::Role::Menu, "More actions");
        testing::assert_close(menu.rect().left(), anchor.left());
        testing::assert_close(menu.rect().top(), anchor.bottom() + ANCHOR_GAP);
        assert!(h.get_by_label("Open the folder").is_focused());
        assert_eq!(h.state().1, None);
        let inside = h.get_by_label("By date").rect().center();
        h.drag_at(inside);
        h.drop_at(inside);
        h.run_steps(2);
        assert_eq!(h.state().1, None, "a press in the menu is not outside");
        h.drag_at(egui::pos2(5.0, 5.0));
        h.drop_at(egui::pos2(5.0, 5.0));
        h.run_steps(2);
        assert_eq!(h.state().1, Some(Close::Outside));
    }

    #[test]
    fn a_list_is_as_wide_as_its_anchor_and_starts_on_the_chosen_option() {
        let anchor = egui::Rect::from_min_size(egui::pos2(100.0, 40.0), egui::vec2(380.0, 32.0));
        let mut h = menu_harness(move |menu| menu.anchor(anchor).listbox(true));
        h.run_steps(4);
        let list = h.get_by_role_and_label(egui::Role::ListBox, "More actions");
        testing::assert_close(list.rect().width(), 380.0);
        testing::assert_close(list.rect().right(), anchor.right());
        assert!(h.get_by_label("By name").is_focused());
    }

    #[test]
    fn the_search_filters_the_items_and_says_when_nothing_matches() {
        let mut h = menu_harness(|menu| menu.search("Find an action"));
        let field = h.get_by_role_and_label(egui::Role::SearchInput, SEARCH_LABEL);
        let placeholder = field
            .accesskit_node()
            .data()
            .placeholder()
            .map(str::to_owned);
        assert_eq!(placeholder.as_deref(), Some("Find an action"));
        field.focus();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH_LABEL)
            .type_text("by");
        h.run_steps(2);
        assert!(h.query_by_label("By name").is_some());
        assert!(h.query_by_label("Delete").is_none());
        assert!(h.query_by_label("This mod").is_none());
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        assert!(
            h.get_by_label("By name").is_focused(),
            "from the field down"
        );
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH_LABEL)
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH_LABEL)
            .type_text("zzz");
        h.run_steps(2);
        assert!(h.query_by_label(NO_MATCH).is_some());
        assert!(h.query_by_label("By name").is_none());
    }

    #[test]
    fn the_hints_of_an_item_are_its_description_for_a_screen_reader() {
        use egui_kittest::kittest::NodeT;
        let items = [
            MenuItem::item("Open").sub("In a window").note("Ctrl O"),
            MenuItem::item("Delete").chip("New"),
            MenuItem::item("Plain"),
        ];
        let h = testing::harness(|ui| {
            Menu::new("Actions", &items).show(ui);
        });
        let description = |label: &str| {
            testing::node(&h, egui::Role::MenuItem, label)
                .accesskit_node()
                .description()
        };
        assert_eq!(description("Open").as_deref(), Some("In a window, Ctrl O"));
        assert_eq!(description("Delete").as_deref(), Some("New"));
        assert_eq!(description("Plain"), None);
    }

    #[test]
    fn the_parts_of_an_item_widen_the_menu() {
        let wide = [MenuItem::item("A long label for an item of a menu")
            .icon(IconName::Folder)
            .sub("With a second line")
            .chip("New")
            .note("Ctrl Shift O")
            .title("What it does")
            .cur(true)];
        let plain = [MenuItem::item("A long label for an item of a menu")];
        let width = |items: &[MenuItem], listbox: bool| {
            let h = testing::harness(|ui| {
                Menu::new("Wide", items).listbox(listbox).show(ui);
            });
            let role = if listbox {
                egui::Role::ListBox
            } else {
                egui::Role::Menu
            };
            h.get_by_role_and_label(role, "Wide").rect().width()
        };
        assert!(width(&wide, false) > width(&plain, false) + 100.0);
        assert!(
            width(&wide, true) > width(&wide, false),
            "the tick of the chosen option"
        );
        let short = [MenuItem::item("Short")];
        assert!(width(&short, true) < MIN_WIDTH, "a list has no least width");
        testing::assert_close(width(&short, false), MIN_WIDTH);
    }

    #[test]
    fn the_demo_draws_and_a_pick_is_shown() {
        let mut h = testing::harness(demo);
        h.get_by_role_and_label(egui::Role::MenuItem, "Open the folder")
            .click();
        h.run_steps(3);
        assert!(h.query_by_label("Picked: Open the folder").is_some());
    }
}
