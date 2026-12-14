// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiGroup.vue`: the one group: a rounded container, a square header and its rows, square with
//! dividers. `parts` is the grid of the list (`grid.rs`); the header and every row inside use it, so they line
//! up: the handle in the grip column, the title from the number column to the name column, then the `extra` slot
//! (a bar or a button) and the count chip (`chip`) up to the switch column, the group switch or lock (`ctl`) in
//! the switch column, `menu` in the menu column, the fold in the chevron column.
//!
//! `v-model:open` is [`Group::open`]; a group that is not given one keeps whether it is open itself (open at
//! first). The header's own controls never fold it. As for the row, `reorder` takes only the focus key: the page
//! reads [`GroupOutput::moved`] and [`GroupOutput::grip`].
//!
//! egui cannot clip to a rounded corner, so the last row of a group says so itself (`Row::last`). The body fades
//! in when the group opens; it does not slide. The `extra` slot is laid out from the right, so that a bar in it
//! takes the room that is left: what it draws first sits rightmost.

use super::context::{self, Place};
use super::grid::{self, Part, RowParts};
use super::icon::Icon;
use super::row::{self, Cell, Hold, Move, Slot};
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

crate::texts!(TEXTS {
    GRIP_GROUP = "Drag to move the group";
    MOVE_NAMED = "Move {name}";
    FOLD = "Fold";
    UNFOLD = "Unfold";
});

/// `grip`: the drag handle of the group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Grip {
    /// No handle; its column is kept (`false`).
    #[default]
    No,
    /// A handle (`true`).
    Yes,
    /// A handle that cannot be dragged: muted (`'fixed'`).
    Fixed,
}

/// The side of the fold button.
pub const FOLD_SIZE: f32 = 24.0;
/// The gap between the extra slot and the chip.
pub const MID_GAP: f32 = 10.0;
/// The width of the outline of a group a dragged mod would drop into.
pub const DROP_OUTLINE: f32 = 2.0;
/// The opacity of the group that is being dragged.
pub const LIFTED_OPACITY: f32 = 0.35;
/// How long the body takes to fade in, in seconds.
const BODY_IN: f32 = 0.15;
/// How much of the text colour lights the header under the pointer, in percent.
const HOVER_MIX: f32 = 5.0;

/// What [`Group::show`] reports.
#[derive(Debug)]
pub struct GroupOutput<R> {
    /// The response of the title: the button that folds a foldable group. `changed()` says the group was folded
    /// or unfolded this frame.
    pub response: egui::Response,
    /// What the default slot returned; `None` while the group is folded.
    pub inner: Option<R>,
    /// Alt+Up or Alt+Down was pressed on the title of a group that can be reordered.
    pub moved: Option<Move>,
    /// The handle of a group that can be reordered: the page reads its drag.
    pub grip: Option<egui::Response>,
}

/// The one group (`UiGroup`).
#[must_use]
pub struct Group<'a> {
    title: String,
    parts: Option<RowParts>,
    foldable: bool,
    grip: Grip,
    reorder: Option<egui::Id>,
    lifted: bool,
    drop: bool,
    open: Option<&'a mut bool>,
    extra: Option<Slot<'a>>,
    chip: Option<Slot<'a>>,
    ctl: Option<Slot<'a>>,
    menu: Option<Slot<'a>>,
}

impl<'a> Group<'a> {
    /// A foldable group called `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            parts: None,
            foldable: true,
            grip: Grip::No,
            reorder: None,
            lifted: false,
            drop: false,
            open: None,
            extra: None,
            chip: None,
            ctl: None,
            menu: None,
        }
    }

    /// `parts`: the grid of the list; the rows inside use it too.
    pub fn parts(mut self, parts: RowParts) -> Self {
        self.parts = Some(parts);
        self
    }

    /// `foldable`: a click on the header folds the group (the default).
    pub fn foldable(mut self, foldable: bool) -> Self {
        self.foldable = foldable;
        self
    }

    /// `grip`: the drag handle.
    pub fn grip(mut self, grip: Grip) -> Self {
        self.grip = grip;
        self
    }

    /// `reorder`: the group can be moved by dragging its handle or with Alt+Up and Alt+Down on its title; `k` is
    /// the focus key the title gets.
    pub fn reorder(mut self, k: egui::Id) -> Self {
        self.reorder = Some(k);
        self
    }

    /// `lifted`: this group is the one being dragged: faint.
    pub fn lifted(mut self, lifted: bool) -> Self {
        self.lifted = lifted;
        self
    }

    /// `drop`: a dragged mod would land in this (folded) group: outlined.
    pub fn drop(mut self, drop: bool) -> Self {
        self.drop = drop;
        self
    }

    /// `v-model:open`: whether the group is open; a fold writes it.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The `extra` slot: a bar or a button after the title.
    pub fn extra(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.extra = Some(Box::new(slot));
        self
    }

    /// The `chip` slot: the count chip.
    pub fn chip(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.chip = Some(Box::new(slot));
        self
    }

    /// The `ctl` slot: the group switch or lock, in the switch column.
    pub fn ctl(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.ctl = Some(Box::new(slot));
        self
    }

    /// The `menu` slot: the menu button, in the menu column.
    pub fn menu(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.menu = Some(Box::new(slot));
        self
    }

    /// The list's grid: the header always has a handle slot, and a fold column when it folds.
    fn header_parts(&self) -> RowParts {
        let given = self.parts.clone().unwrap_or_default();
        RowParts {
            grip: true,
            chev: given.chev || self.foldable,
            ..given
        }
    }

    /// Draws the group; the slot draws its rows.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) -> R,
    ) -> GroupOutput<R> {
        ui.scope(|ui| self.draw(ui, slot)).inner
    }

    fn draw<R>(
        mut self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) -> R,
    ) -> GroupOutput<R> {
        let c = tokens::colors(ui);
        let on_page = context::place(ui) == Some(Place::Page);
        let parts = self.header_parts();
        let grid = grid::row_grid(&parts);
        let spacing = ui.ctx().global_style().spacing.item_spacing;
        ui.spacing_mut().item_spacing.y = 0.0;
        if self.lifted {
            ui.multiply_opacity(LIFTED_OPACITY);
        }
        let back = ui.painter().add(egui::Shape::Noop);

        let id = ui.next_auto_id();
        let open_key = id.with("open");
        let mut open = self
            .open
            .as_deref()
            .copied()
            .unwrap_or_else(|| state::get::<bool>(ui.ctx(), open_key).unwrap_or(true));
        let sense = if self.foldable {
            egui::Sense::CLICK
        } else {
            egui::Sense::hover()
        };
        let (head, bar) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), tokens::HEAD_H), sense);
        let over = ui.rect_contains_pointer(head);
        let r = tokens::R_CARD as u8;
        let below = if open { 0 } else { r };
        let round = CornerRadius {
            nw: r,
            ne: r,
            sw: below,
            se: below,
        };
        let fill = if self.drop {
            c.tint
        } else if self.foldable && over {
            tokens::mix(c.text, HOVER_MIX, c.raise)
        } else {
            Color32::TRANSPARENT
        };
        if fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(head, round, fill);
        }
        if self.drop {
            ui.painter().rect_stroke(
                head,
                round,
                Stroke::new(DROP_OUTLINE, c.accent),
                egui::StrokeKind::Inside,
            );
        }
        if open {
            let under = egui::Rect::from_min_max(
                egui::pos2(head.left(), head.bottom() - 1.0),
                head.right_bottom(),
            );
            ui.painter().rect_filled(under, CornerRadius::ZERO, c.line);
        }

        let inner = head.shrink2(egui::vec2(tokens::GAP_M, 0.0));
        let columns = grid.columns(inner.width(), tokens::GAP_M, |_| 0.0);
        let column = |n: usize| {
            let range = columns[n - 1];
            egui::Rect::from_x_y_ranges(
                egui::Rangef::new(inner.left() + range.min, inner.left() + range.max),
                inner.y_range(),
            )
        };
        let span =
            |from: usize, to: usize| egui::Rect::from_min_max(column(from).min, column(to - 1).max);
        let mid = inner.center().y;
        let widths_key = id.with("group");
        let was = state::get::<[f32; 2]>(ui.ctx(), widths_key).unwrap_or_default();
        let mut now = [0.0_f32; 2];
        let grip_col = grid.col(Part::Grip).unwrap_or(1);
        let name_from = grip_col + 1;
        let name_to = grid.col(Part::Name).unwrap_or(1) + 1;
        let mid_to = [
            grid.col(Part::Sw),
            grid.col(Part::Menu),
            grid.col(Part::Chev),
            Some(grid.count + 1),
        ]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(grid.count + 1);
        // The parts of the header that do what they do, and never fold the group.
        let mut own = Vec::new();

        // The handle.
        let mut handle_response = None;
        if self.grip != Grip::No {
            let rect = column(grip_col);
            let hit = egui::Rect::from_min_size(rect.min, egui::vec2(row::GRIP_W, rect.height()));
            let fixed = self.grip == Grip::Fixed;
            let drags = self.reorder.is_some() && !fixed;
            let handle = ui.interact(
                hit,
                id.with("grip"),
                if drags {
                    egui::Sense::drag()
                } else {
                    egui::Sense::hover()
                },
            );
            let opacity = if fixed {
                LIFTED_OPACITY
            } else if over {
                1.0
            } else {
                0.5
            };
            let square =
                egui::Rect::from_center_size(hit.center(), egui::Vec2::splat(row::GRIP_ICON));
            Icon::new(IconName::Grip)
                .color(c.muted)
                .opacity(opacity)
                .paint(ui, square);
            let handle = if fixed {
                handle
                    .on_hover_cursor(egui::CursorIcon::NotAllowed)
                    .on_hover_text(row::GRIP_FIXED)
            } else {
                if drags {
                    let named = MOVE_NAMED.replace("{name}", &self.title);
                    handle.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, &named)
                    });
                }
                handle
                    .on_hover_cursor(egui::CursorIcon::Grab)
                    .on_hover_text(GRIP_GROUP)
            };
            if drags {
                handle_response = Some(handle);
            }
        }

        // The title.
        let title_text = self.title.clone();
        let title_span = span(name_from, name_to);
        let galley = row::one_line(
            ui,
            &[(
                title_text.as_str(),
                row::text_format(tokens::semibold(ui, tokens::FS), c.text),
            )],
            title_span.width(),
        );
        let title_rect = egui::Rect::from_min_size(
            egui::pos2(title_span.left(), mid - galley.size().y / 2.0),
            egui::vec2(title_span.width(), galley.size().y),
        );
        ui.painter().galley(title_rect.min, galley, c.text);
        let mut moved = None;
        let mut title = if self.foldable {
            let title = ui.interact(
                title_rect,
                self.reorder.unwrap_or_else(|| id.with("title")),
                egui::Sense::click(),
            );
            title.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &title_text));
            ui.ctx()
                .accesskit_node_builder(title.id, |node| node.set_expanded(open));
            if title.has_focus() {
                if self.reorder.is_some() {
                    moved = row::alt_arrows(ui, title.id);
                }
                row::focus_ring(ui, title_rect);
            }
            title.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            row::text_node(ui, title_rect, id.with("title"), &title_text)
        };

        // The middle: the extra slot and the chip, up to the first of switch, menu and fold.
        if mid_to > name_to {
            let room = span(name_to, mid_to);
            own.push(room);
            let (extra, chip) = (self.extra.take(), self.chip.take());
            if extra.is_some() || chip.is_some() {
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("mid")
                        .max_rect(room)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                );
                child.spacing_mut().item_spacing = egui::vec2(MID_GAP, spacing.y);
                if let Some(chip) = chip {
                    context::in_place(&mut child, Place::Group, chip);
                }
                if let Some(extra) = extra {
                    context::in_place(&mut child, Place::Group, extra);
                }
            }
        }

        // The group switch or lock, and the menu.
        let controls = [
            (grid.col(Part::Sw), self.ctl.take(), "ctl"),
            (grid.col(Part::Menu), self.menu.take(), "menu"),
        ];
        for (i, (col, slot, salt)) in controls.into_iter().enumerate() {
            let Some(n) = col else { continue };
            let rect = column(n);
            own.push(rect);
            if let Some(slot) = slot {
                let cell = Cell {
                    rect,
                    was: was[i],
                    hold: Hold::Centre,
                    spacing,
                    place: Place::Group,
                    colour: None,
                };
                now[i] = cell.show(ui, salt, slot).x;
            }
        }

        // The fold.
        let mut folded = false;
        if let Some(n) = grid.col(Part::Chev) {
            let rect = column(n);
            own.push(rect);
            if self.foldable {
                let square =
                    egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(FOLD_SIZE));
                let fold = ui.interact(square, id.with("fold"), egui::Sense::click());
                let label = format!("{} {title_text}", if open { FOLD } else { UNFOLD });
                fold.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                ui.ctx()
                    .accesskit_node_builder(fold.id, |node| node.set_expanded(open));
                let turn = ui.ctx().animate_bool_with_time(
                    id.with("turn"),
                    open,
                    tokens::motion(ui).chevron,
                );
                crate::icons::paint_turned(
                    ui.painter(),
                    egui::Rect::from_center_size(
                        square.center(),
                        egui::Vec2::splat(row::GRIP_ICON),
                    ),
                    IconName::Chev,
                    if over { c.text } else { c.muted },
                    turn * std::f32::consts::FRAC_PI_2,
                );
                if fold.has_focus() {
                    row::focus_ring(ui, square);
                }
                folded = fold.clicked();
                let _ = fold.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        }

        // A click on the header folds the group, except on its own controls.
        let on_header = bar.clicked()
            && bar
                .interact_pointer_pos()
                .is_none_or(|at| !own.iter().any(|rect| rect.contains(at)));
        if self.foldable && (folded || title.clicked() || on_header) {
            open = !open;
            if let Some(bound) = self.open.as_deref_mut() {
                *bound = open;
            } else {
                state::set(ui.ctx(), open_key, open);
            }
            title.mark_changed();
        }

        // The rows.
        let time = if tokens::motion(ui).spin_pulses {
            0.0
        } else {
            BODY_IN
        };
        let fade = ui.ctx().animate_bool_with_time(id.with("body"), open, time);
        let provided = self.parts.is_some().then_some(parts);
        let inner = open.then(|| {
            ui.scope(|ui| {
                ui.multiply_opacity(fade);
                let body = |ui: &mut egui::Ui| context::in_place(ui, Place::Grouped, slot);
                if let Some(parts) = provided {
                    grid::with_row_parts(ui, parts, body)
                } else {
                    body(ui)
                }
            })
            .inner
        });

        let whole = egui::Rect::from_min_max(
            head.min,
            egui::pos2(head.right(), ui.min_rect().bottom().max(head.bottom())),
        );
        ui.painter().set(
            back,
            egui::epaint::RectShape::filled(whole, tokens::R_CARD, c.raise),
        );
        if !on_page {
            ui.add_space(tokens::PAD_CARD);
        }
        if now.iter().zip(&was).any(|(a, b)| (a - b).abs() > 0.5) {
            // The widths of the header's controls are known once they are drawn.
            state::set(ui.ctx(), widths_key, now);
            ui.ctx().request_repaint();
        }
        GroupOutput {
            response: title,
            inner,
            moved,
            grip: handle_response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "Gameplay";
    DEMO_COUNT = "3 mods";
    DEMO_FIRST = "Wasteland Flora Overhaul";
    DEMO_SECOND = "Interior Lighting Overhaul";
    DEMO_THIRD = "Weapon Mods Expanded";
    DEMO_VERSION = "2.4";
    DEMO_OPTIONS = "Gameplay options";
    DEMO_FIXED = "A group that stays open";
    DEMO_DROP = "A folded group a mod would drop into";
    DEMO_LIFTED = "The group that is dragged";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind};
    use super::grid::Track;
    use super::row::Row;
    let key = ui.scope_id().with("group-demo");
    let list = RowParts {
        grip: true,
        num: true,
        meta: vec![Track::Px(80.0)],
        menu: true,
        chev: true,
        ..RowParts::default()
    };
    state::with(
        ui,
        key,
        || (true, false),
        |ui, (open, dropped)| {
            Group::new(DEMO_TITLE)
                .parts(list.clone())
                .grip(Grip::Yes)
                .reorder(key.with("move"))
                .open(open)
                .chip(|ui| {
                    ui.label(DEMO_COUNT);
                })
                .menu(|ui| {
                    Button::new()
                        .kind(Kind::Ghost)
                        .icon(IconName::More)
                        .title(DEMO_OPTIONS)
                        .show(ui);
                })
                .show(ui, |ui| {
                    let names = [DEMO_FIRST, DEMO_SECOND, DEMO_THIRD];
                    for (i, name) in names.into_iter().enumerate() {
                        Row::new()
                            .grip(row::Grip::Yes)
                            .num(i + 1)
                            .name(name)
                            .meta([DEMO_VERSION])
                            .chev(row::Chev::Off)
                            .last(i + 1 == names.len())
                            .show(ui);
                    }
                });
            Group::new(DEMO_FIXED)
                .foldable(false)
                .grip(Grip::Fixed)
                .show(ui, |ui| {
                    Row::new().name(DEMO_FIRST).last(true).show(ui);
                });
            Group::new(DEMO_DROP)
                .drop(true)
                .open(dropped)
                .show(ui, |ui| {
                    Row::new().name(DEMO_SECOND).last(true).show(ui);
                });
            Group::new(DEMO_LIFTED).lifted(true).show(ui, |ui| {
                Row::new().name(DEMO_THIRD).last(true).show(ui);
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::grid::Track;
    use crate::ui::row::Row;
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn list() -> RowParts {
        RowParts {
            num: true,
            meta: vec![Track::Px(80.0)],
            sw: true,
            menu: true,
            ..RowParts::default()
        }
    }

    #[test]
    fn the_header_always_has_a_handle_slot_and_a_fold_column_when_it_folds() {
        let css = |group: &Group<'_>| grid::row_grid(&group.header_parts()).template_css();
        assert_eq!(css(&Group::new("a")), "16px minmax(0,1fr) 28px");
        assert_eq!(css(&Group::new("a").foldable(false)), "16px minmax(0,1fr)");
        assert_eq!(
            css(&Group::new("a").parts(list())),
            "16px 30px minmax(0,1fr) 80px 48px 32px 28px"
        );
        let with_chev = RowParts {
            chev: true,
            ..RowParts::default()
        };
        assert_eq!(
            css(&Group::new("a").foldable(false).parts(with_chev)),
            "16px minmax(0,1fr) 28px"
        );
    }

    #[test]
    fn a_click_on_the_title_or_the_fold_folds_a_group_that_keeps_its_own_state() {
        let mut h = testing::harness_state(0_u32, |ui, changes| {
            let out = Group::new("Gameplay").show(ui, |ui| {
                Row::new().name("Flora").last(true).show(ui);
            });
            if out.response.changed() {
                *changes += 1;
            }
        });
        h.run_steps(2);
        let title = h.get_by_role_and_label(egui::Role::Button, "Gameplay");
        assert_eq!(title.accesskit_node().data().is_expanded(), Some(true));
        assert!(h.query_by_label("Flora").is_some());
        title.click();
        h.run_steps(3);
        assert_eq!(*h.state(), 1);
        assert!(h.query_by_label("Flora").is_none(), "folded");
        let title = h.get_by_role_and_label(egui::Role::Button, "Gameplay");
        assert_eq!(title.accesskit_node().data().is_expanded(), Some(false));
        let unfold = h.get_by_role_and_label(egui::Role::Button, "Unfold Gameplay");
        testing::assert_close(unfold.rect().width(), FOLD_SIZE);
        unfold.click();
        h.run_steps(3);
        assert_eq!(*h.state(), 2);
        assert!(h.query_by_label("Flora").is_some());
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Fold Gameplay")
                .is_some()
        );
        // Enter on the title folds it too.
        h.get_by_role_and_label(egui::Role::Button, "Gameplay")
            .focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(*h.state(), 3);
    }

    #[test]
    fn the_bound_value_is_written_and_the_header_folds_but_its_own_controls_do_not() {
        let mut h = testing::harness_state((true, 0_u32), |ui, (open, presses)| {
            Group::new("Gameplay")
                .parts(list())
                .open(open)
                .ctl(|ui| {
                    if Button::new().label("Lock").sm(true).show(ui).clicked() {
                        *presses += 1;
                    }
                })
                .show(ui, |ui| {
                    Row::new().name("Flora").show(ui);
                });
        });
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::Button, "Lock").click();
        h.run_steps(3);
        assert_eq!(*h.state(), (true, 1), "the control did its own thing");
        // The handle column is part of the header: a click there folds.
        let title = h
            .get_by_role_and_label(egui::Role::Button, "Gameplay")
            .rect();
        h.hover_at(egui::pos2(18.0, title.center().y));
        h.run_steps(1);
        h.drag_at(egui::pos2(18.0, title.center().y));
        h.run_steps(1);
        h.drop_at(egui::pos2(18.0, title.center().y));
        h.run_steps(3);
        assert!(!h.state().0, "the header folded the group");
        assert!(h.query_by_label("Flora").is_none());
    }

    #[test]
    fn a_group_that_does_not_fold_has_a_title_and_no_buttons() {
        let mut h = testing::harness_state(0_u32, |ui, changes| {
            let out = Group::new("Built in").foldable(false).show(ui, |ui| {
                Row::new().name("Flora").last(true).show(ui);
            });
            if out.response.changed() {
                *changes += 1;
            }
        });
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 0);
        h.get_by_role_and_label(egui::Role::Label, "Built in")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), 0);
        assert!(h.query_by_label("Flora").is_some());
    }

    #[test]
    fn the_slots_sit_in_the_headers_columns_and_in_the_group_place() {
        let mut seen = Vec::new();
        let mut h = testing::harness(|ui| {
            let places = std::cell::RefCell::new(Vec::new());
            let out = Group::new("Gameplay")
                .parts(list())
                .extra(|ui| {
                    places.borrow_mut().push(context::place(ui));
                    ui.label("Extra");
                })
                .chip(|ui| {
                    places.borrow_mut().push(context::place(ui));
                    ui.label("Chip");
                })
                .ctl(|ui| {
                    places.borrow_mut().push(context::place(ui));
                    ui.label("Ctl");
                })
                .menu(|ui| {
                    places.borrow_mut().push(context::place(ui));
                    ui.label("Menu");
                })
                .show(ui, |ui| (context::place(ui), grid::row_parts(ui)));
            let alone = Group::new("Alone").show(ui, |ui| grid::row_parts(ui));
            seen = vec![(places.into_inner(), out.inner, alone.inner)];
        });
        h.run_steps(3);
        let x = |label: &str| h.get_by_label(label).rect().center().x;
        let order = [x("Gameplay"), x("Extra"), x("Chip"), x("Ctl"), x("Menu")];
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
        assert!(x("Menu") < h.get_by_label("Fold Gameplay").rect().center().x);
        let head = h.get_by_label("Ctl").rect().center().y;
        testing::assert_close(head, 8.0 + tokens::HEAD_H / 2.0);
        drop(h);
        let (places, inner, alone) = seen.pop().expect("drawn");
        assert_eq!(places, [Some(Place::Group); 4]);
        let (place, parts) = inner.expect("open");
        assert_eq!(place, Some(Place::Grouped));
        let parts = parts.expect("the group provides its grid");
        assert!(parts.grip && parts.chev && parts.num && parts.sw);
        assert_eq!(
            alone,
            Some(None),
            "without parts the rows keep their own grid"
        );
    }

    #[test]
    fn the_group_is_a_header_high_and_leaves_room_under_it_except_on_a_page() {
        let mut seen = Vec::new();
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut open = false;
            let top = ui.cursor().top();
            Group::new("a").open(&mut open).show(ui, |_| {});
            let folded = ui.cursor().top() - top;
            let top = ui.cursor().top();
            context::in_place(ui, Place::Page, |ui| {
                Group::new("b").open(&mut open).show(ui, |_| {});
            });
            seen = vec![folded, ui.cursor().top() - top];
        });
        h.run_steps(2);
        drop(h);
        testing::assert_close(seen[0], tokens::HEAD_H + tokens::PAD_CARD);
        testing::assert_close(seen[1], tokens::HEAD_H);
    }

    #[test]
    fn a_group_that_can_be_reordered_moves_with_alt_and_the_arrows_and_has_a_handle() {
        let k = egui::Id::unique("gameplay");
        let mut h =
            testing::harness_state((Vec::<Move>::new(), false), move |ui, (moves, has_grip)| {
                let out = Group::new("Gameplay")
                    .grip(Grip::Yes)
                    .reorder(k)
                    .show(ui, |_| {});
                assert_eq!(out.response.id, k);
                moves.extend(out.moved);
                *has_grip = out.grip.is_some();
                let fixed = Group::new("Fixed")
                    .grip(Grip::Fixed)
                    .reorder(k.with("fixed"))
                    .show(ui, |_| {});
                assert!(fixed.grip.is_none());
                let plain = Group::new("Plain").grip(Grip::Yes).show(ui, |_| {});
                assert!(plain.grip.is_none(), "no handle to drag without reorder");
            });
        h.run_steps(2);
        assert!(h.state().1);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Move Gameplay")
                .is_some(),
            "the handle is a named thing"
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Move Fixed")
                .is_none()
        );
        h.get_by_role_and_label(egui::Role::Button, "Gameplay")
            .focus();
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
        h.run_steps(2);
        assert_eq!(h.state().0, [Move::Up, Move::Down]);
    }

    #[test]
    fn the_group_is_a_raised_card_and_a_drop_target_is_outlined() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Group::new("Gameplay").show(ui, |ui| {
                Row::new().name("Flora").last(true).show(ui);
            });
        });
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise)
            .expect("the card");
        assert_eq!(card.corner_radius, CornerRadius::from(tokens::R_CARD));
        assert!(
            testing::painted(&h, c.line),
            "the line under the open header"
        );
        assert_eq!(testing::text_colour(&h, "Gameplay"), Some(c.text));
        let mut shut = false;
        let h = testing::harness(move |ui| {
            Group::new("Target")
                .drop(true)
                .open(&mut shut)
                .show(ui, |_| {});
        });
        assert!(
            testing::rects(&h).iter().any(|r| r.stroke.color == c.accent
                && (r.stroke.width - DROP_OUTLINE).abs() < f32::EPSILON)
        );
        assert!(testing::painted(&h, c.tint));
        assert!(!testing::painted(&h, c.line), "a folded group has no line");
        let mut h = testing::harness(|ui| {
            Group::new("Lifted").lifted(true).show(ui, |_| {});
        });
        h.run_steps(2);
        assert!(h.query_by_label("Lifted").is_some());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
