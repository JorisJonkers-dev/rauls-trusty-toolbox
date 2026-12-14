// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiColumns.vue`: the column header row of a list. The sort lives here: each sortable column has its
//! stacked arrows; a press sorts ascending, then descending. It uses the list's grid (`parts`, or the parts of the
//! group around it), so each label sits over its column; `cols` names the label of each part.
//!
//! The demo keys `cols` by the name of a part (`name`, `tags`, `meta0`, `bar`, `acts`); here the key is a
//! [`Key`]. An unsorted sortable column says `aria-sort="none"` in the demo; the accessibility tree here has no
//! such value, so it says nothing until the column is sorted.

use super::grid::{self, Part, RowParts};
use super::icon::Icon;
use super::tokens;
use super::types::{IconName, ListState, SortDir};
use eframe::egui::{self, Stroke};

/// The text size of the header row.
pub const FONT: f32 = tokens::rem(0.82);
/// The side of one arrow of a sortable column.
pub const ARROW: f32 = 10.0;
/// How far the two arrows overlap each other and the line above and below (`margin: -2px 0`).
pub const ARROW_OVERLAP: f32 = 2.0;
/// The side padding of the sort button, which also stands that far left of its column.
pub const SORT_PX: f32 = 4.0;
/// The opacity of an arrow that does not sort now.
pub const ARROW_DIM: f32 = 0.55;

/// The column a label sits over: a part of the row grid, or one of its meta columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// A named part (`name`, `tags`, `lead`, `bar`, `acts`).
    Part(Part),
    /// A meta column by its number (`meta0`, `meta1`).
    Meta(usize),
}

/// The label of one column (`Column`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    /// The words over the column.
    pub label: String,
    /// What the list is sorted by when this column is pressed; a column without it does not sort.
    pub sort: Option<String>,
}

impl Column {
    /// A column that does not sort.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            sort: None,
        }
    }

    /// `sort`: a press sorts the list by `id`.
    #[must_use]
    pub fn sort(mut self, id: impl Into<String>) -> Self {
        self.sort = Some(id.into());
        self
    }
}

/// The column header row of a list (`UiColumns`).
#[must_use]
pub struct Columns<'a> {
    cols: &'a [(Key, Column)],
    parts: Option<RowParts>,
    state: &'a mut ListState,
}

/// `sort`: the list is sorted by `id`, ascending first, the other way on a second press.
fn sort(state: &mut ListState, id: &str) {
    if state.s == id {
        state.d = match state.d {
            SortDir::Asc => SortDir::Desc,
            SortDir::Desc => SortDir::Asc,
        };
    } else {
        id.clone_into(&mut state.s);
        state.d = SortDir::Asc;
    }
}

/// `dir`: the direction `column` sorts the list in now, if it does.
fn dir(state: &ListState, column: &Column) -> Option<SortDir> {
    let id = column.sort.as_ref()?;
    (state.s == *id).then_some(state.d)
}

impl<'a> Columns<'a> {
    /// The header row with the labels `cols` over the list whose state is `state` (the `v-model`).
    pub fn new(cols: &'a [(Key, Column)], state: &'a mut ListState) -> Self {
        Self {
            cols,
            parts: None,
            state,
        }
    }

    /// `parts`: the parts of the list's rows, when no group around the header provides them.
    pub fn parts(mut self, parts: RowParts) -> Self {
        self.parts = Some(parts);
        self
    }

    /// Draws the row and returns its response: `changed()` says that a press sorted the list.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let parts = self
            .parts
            .or_else(|| grid::row_parts(ui))
            .unwrap_or_default();
        let grid = grid::row_grid(&parts);
        let font = tokens::semibold(ui, FONT);
        let state = self.state;
        // Each label with its 1-based column and its width in the grid.
        let cells: Vec<(&Column, usize, std::sync::Arc<egui::Galley>)> = self
            .cols
            .iter()
            .filter_map(|(key, column)| {
                let col = match key {
                    Key::Part(part) => grid.col(*part),
                    Key::Meta(nth) => grid.meta.get(*nth).copied(),
                }?;
                let galley = ui.painter().layout_no_wrap(
                    column.label.clone(),
                    font.clone(),
                    egui::Color32::PLACEHOLDER,
                );
                Some((column, col, galley))
            })
            .collect();
        let width = |galley: &egui::Galley, sorts: bool| {
            if sorts {
                galley.size().x + tokens::GAP_S + ARROW + SORT_PX
            } else {
                galley.size().x
            }
        };
        let content = |index: usize| {
            cells
                .iter()
                .find(|(_, col, _)| *col == index + 1)
                .map_or(0.0, |(column, _, galley)| {
                    width(galley, column.sort.is_some())
                })
        };
        let mut changed = false;
        let builder = egui::UiBuilder::new()
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(egui::Role::Row);
        let mut response = ui
            .scope_builder(builder, |ui| {
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), tokens::H),
                    egui::Sense::hover(),
                );
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(1.0, c.line),
                );
                let inner = rect.shrink2(egui::vec2(tokens::GAP_M, 0.0));
                let spans = grid.columns(inner.width(), tokens::GAP_M, content);
                let mid = rect.top() + (tokens::H - 1.0) / 2.0;
                for (column, col, galley) in &cells {
                    let Some(span) = spans.get(col - 1) else {
                        continue;
                    };
                    let left = inner.left() + span.min;
                    // A label wider than its column is cut with an ellipsis: it never runs into the next one.
                    let sorts = column.sort.is_some();
                    let room = span.max - span.min - width(galley, sorts) + galley.size().x;
                    let galley = &if galley.size().x > room + 0.5 {
                        let mut job = egui::text::LayoutJob::simple_singleline(
                            column.label.clone(),
                            font.clone(),
                            egui::Color32::PLACEHOLDER,
                        );
                        job.wrap = egui::text::TextWrapping {
                            max_width: room.max(0.0),
                            max_rows: 1,
                            break_anywhere: true,
                            overflow_character: Some('\u{2026}'),
                        };
                        ui.painter().layout_job(job)
                    } else {
                        galley.clone()
                    };
                    let place = egui::Rect::from_x_y_ranges(
                        egui::Rangef::new(left, inner.left() + span.max),
                        rect.y_range(),
                    );
                    let mut cell = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt(("col", *col))
                            .max_rect(place)
                            .accessibility_role(egui::Role::ColumnHeader)
                            .accessibility_label(column.label.clone()),
                    );
                    let text_at = egui::pos2(left, mid - galley.size().y / 2.0);
                    let cell_id = cell.unique_id();
                    // The header is its whole cell, not only its label.
                    cell.allocate_rect(place, egui::Sense::hover());
                    'cell: {
                        let Some(id) = &column.sort else {
                            cell.allocate_rect(
                                egui::Rect::from_min_size(text_at, galley.size()),
                                egui::Sense::hover(),
                            );
                            cell.painter().galley(text_at, galley.clone(), c.muted);
                            break 'cell;
                        };
                        let sorted = dir(state, column);
                        if let Some(sorted) = sorted {
                            ui.ctx().accesskit_node_builder(cell.unique_id(), |node| {
                                node.set_sort_direction(match sorted {
                                    SortDir::Asc => egui::accesskit::SortDirection::Ascending,
                                    SortDir::Desc => egui::accesskit::SortDirection::Descending,
                                });
                            });
                        }
                        let button = egui::Rect::from_min_size(
                            egui::pos2(left - SORT_PX, mid - tokens::HSM / 2.0),
                            egui::vec2(width(galley, true) + SORT_PX, tokens::HSM),
                        );
                        let press = cell.allocate_rect(button, egui::Sense::click());
                        press.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::Button, true, &column.label)
                        });
                        if press.clicked() {
                            sort(state, id);
                            changed = true;
                        }
                        let colour = if sorted.is_some() || press.hovered() {
                            c.text
                        } else {
                            c.muted
                        };
                        cell.painter().galley(text_at, galley.clone(), colour);
                        let arrows = left + galley.size().x + tokens::GAP_S + ARROW / 2.0;
                        let step = ARROW / 2.0 - ARROW_OVERLAP;
                        for (name, lit, y) in [
                            (IconName::Chevu, SortDir::Asc, mid - step),
                            (IconName::Chevd, SortDir::Desc, mid + step),
                        ] {
                            let (colour, opacity) = if sorted == Some(lit) {
                                (c.accent, 1.0)
                            } else {
                                (c.muted, ARROW_DIM)
                            };
                            Icon::new(name)
                                .size(ARROW)
                                .color(colour)
                                .opacity(opacity)
                                .paint(
                                    &cell,
                                    egui::Rect::from_center_size(
                                        egui::pos2(arrows, y),
                                        egui::Vec2::splat(ARROW),
                                    ),
                                );
                        }
                        if press.has_focus() {
                            cell.painter().rect_stroke(
                                button.expand(tokens::FOCUS_OFFSET),
                                0.0,
                                Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                                egui::StrokeKind::Outside,
                            );
                        }
                        if press.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                    }
                    // A `Ui` has no bounds in the accessibility tree until its response reports them.
                    drop(cell);
                    if let Some(header) = ui.ctx().read_response(cell_id) {
                        header.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::ColumnHeader, true, &column.label)
                        });
                    }
                }
            })
            .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_VERSION = "Version";
    DEMO_FPS = "Average fps";
    DEMO_STATUS = "Status";
    DEMO_SIZE = "Size";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::grid::Track;
    use super::state;
    let cols = [
        (Key::Part(Part::Name), Column::new(DEMO_VERSION).sort("v")),
        (Key::Meta(0), Column::new(DEMO_FPS).sort("f")),
        (Key::Meta(1), Column::new(DEMO_STATUS)),
        (Key::Meta(2), Column::new(DEMO_SIZE).sort("z")),
    ];
    let parts = RowParts {
        meta: vec![Track::Px(110.0), Track::Px(120.0), Track::Px(80.0)],
        menu: true,
        ..RowParts::default()
    };
    let id = ui.scope_id().with("columns-demo");
    let start = || ListState {
        s: "v".to_owned(),
        ..ListState::default()
    };
    state::with(ui, id, start, |ui, list| {
        Columns::new(&cols, list).parts(parts).show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::grid::Track;
    use crate::ui::testing;
    use egui::accesskit::SortDirection;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn cols() -> Vec<(Key, Column)> {
        vec![
            (Key::Part(Part::Name), Column::new("Version").sort("v")),
            (Key::Meta(0), Column::new("FPS").sort("f")),
            (Key::Meta(1), Column::new("Status")),
            (Key::Part(Part::Bar), Column::new("Progress")),
            (Key::Meta(7), Column::new("Nowhere")),
        ]
    }

    fn parts() -> RowParts {
        RowParts {
            meta: vec![Track::Px(90.0), Track::Px(120.0)],
            menu: true,
            ..RowParts::default()
        }
    }

    #[derive(Default)]
    struct Seen {
        list: ListState,
        row: Option<egui::Rect>,
        changes: u32,
    }

    fn harness(cols: &[(Key, Column)]) -> egui_kittest::Harness<'_, Seen> {
        testing::harness_state(Seen::default(), move |ui, seen| {
            let response = Columns::new(cols, &mut seen.list).parts(parts()).show(ui);
            seen.row = Some(response.rect);
            if response.changed() {
                seen.changes += 1;
            }
        })
    }

    #[test]
    fn a_press_sorts_ascending_then_descending_and_another_column_starts_ascending() {
        let mut list = ListState::default();
        sort(&mut list, "v");
        assert_eq!((list.s.as_str(), list.d), ("v", SortDir::Asc));
        sort(&mut list, "v");
        assert_eq!((list.s.as_str(), list.d), ("v", SortDir::Desc));
        sort(&mut list, "v");
        assert_eq!(list.d, SortDir::Asc);
        sort(&mut list, "v");
        sort(&mut list, "f");
        assert_eq!((list.s.as_str(), list.d), ("f", SortDir::Asc));
        assert_eq!(
            dir(&list, &Column::new("FPS").sort("f")),
            Some(SortDir::Asc)
        );
        assert_eq!(dir(&list, &Column::new("Version").sort("v")), None);
        assert_eq!(dir(&list, &Column::new("Status")), None);
    }

    #[test]
    fn each_label_sits_over_its_column_of_the_lists_grid() {
        let cols = cols();
        let h = harness(&cols);
        let row = h.state().row.expect("drawn");
        testing::assert_close(row.height(), tokens::H);
        assert_eq!(h.query_all_by_role(egui::Role::Row).count(), 1);
        let grid = grid::row_grid(&parts());
        let spans = grid.columns(row.width() - 2.0 * tokens::GAP_M, tokens::GAP_M, |_| 0.0);
        let left = row.left() + tokens::GAP_M;
        let status = testing::node(&h, egui::Role::ColumnHeader, "Status").rect();
        testing::assert_close(status.left(), left + spans[2].min);
        let fps = testing::node(&h, egui::Role::Button, "FPS").rect();
        testing::assert_close(fps.left(), left + spans[1].min - SORT_PX);
        testing::assert_close(fps.height(), tokens::HSM);
        let version = testing::node(&h, egui::Role::Button, "Version").rect();
        testing::assert_close(version.left(), left - SORT_PX);
        // A header is its whole cell; its label is centred over the line under the row.
        testing::assert_close(status.height(), tokens::H);
        testing::assert_close(status.center().y, row.center().y);
        testing::assert_close(version.center().y, row.top() + (tokens::H - 1.0) / 2.0);
    }

    #[test]
    fn no_label_runs_into_the_next_column_at_a_wide_and_a_narrow_window() {
        // The history of Benchmarks, in both its grids, with headers wider than their columns.
        let sets: [(RowParts, Vec<(Key, Column)>); 2] = [
            (
                RowParts {
                    lead: Some(Track::Px(90.0)),
                    tags: Some(Track::Px(80.0)),
                    meta: vec![Track::Px(64.0), Track::Px(72.0)],
                    ..RowParts::default()
                },
                vec![
                    (Key::Part(Part::Lead), Column::new("Date").sort("d")),
                    (Key::Part(Part::Name), Column::new("Profile").sort("n")),
                    (Key::Meta(0), Column::new("Average fps").sort("a")),
                    (Key::Meta(1), Column::new("1 % low and then some")),
                ],
            ),
            (
                RowParts {
                    lead: Some(Track::Px(64.0)),
                    meta: vec![Track::Px(44.0), Track::Px(52.0)],
                    ..RowParts::default()
                },
                vec![
                    (Key::Part(Part::Lead), Column::new("Date").sort("d")),
                    (Key::Part(Part::Name), Column::new("Profile").sort("n")),
                    (Key::Meta(0), Column::new("Average fps").sort("a")),
                    (Key::Meta(1), Column::new("1 % low")),
                ],
            ),
        ];
        for (parts, cols) in sets {
            for width in [1280.0, 402.0] {
                let parts = parts.clone();
                let mut h = testing::harness_state(ListState::default(), |ui, list| {
                    ui.set_width(width);
                    Columns::new(&cols, list).parts(parts.clone()).show(ui);
                });
                h.run_steps(2);
                let mut heads: Vec<(egui::Rect, Option<egui::Rect>)> = cols
                    .iter()
                    .map(|(_, column)| {
                        let head = h
                            .query_all_by_role(egui::Role::ColumnHeader)
                            .find(|n| n.accesskit_node().label().as_deref() == Some(&column.label))
                            .map(|n| n.rect())
                            .expect("a header");
                        let button = h
                            .query_by_role_and_label(egui::Role::Button, &column.label)
                            .map(|n| n.rect());
                        (head, button)
                    })
                    .collect();
                heads.sort_by(|a, b| a.0.left().total_cmp(&b.0.left()));
                for pair in heads.windows(2) {
                    let next = pair[1].0.left();
                    assert!(pair[0].0.right() <= next + 0.5, "{pair:?} at {width}");
                    if let Some(button) = pair[0].1 {
                        assert!(button.right() <= next + 0.5, "{pair:?} at {width}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_label_for_a_part_the_grid_does_not_have_is_left_out() {
        let cols = cols();
        let h = harness(&cols);
        assert_eq!(h.query_all_by_role(egui::Role::ColumnHeader).count(), 3);
        assert!(h.query_by_label("Progress").is_none());
        assert!(h.query_by_label("Nowhere").is_none());
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 2);
    }

    #[test]
    fn a_press_on_a_sortable_column_sorts_the_list_and_says_so_in_the_tree() {
        let c = tokens::Colors::of(theme::Display::default());
        let cols = cols();
        let mut h = harness(&cols);
        let header = |h: &egui_kittest::Harness<'_, Seen>, label: &str| {
            testing::node(h, egui::Role::ColumnHeader, label)
                .accesskit_node()
                .sort_direction()
        };
        assert_eq!(header(&h, "Version"), None);
        assert_eq!(testing::text_colour(&h, "Version"), Some(c.muted));
        testing::node(&h, egui::Role::Button, "Version").click();
        h.run_steps(2);
        assert_eq!(
            (h.state().list.s.as_str(), h.state().list.d),
            ("v", SortDir::Asc)
        );
        assert_eq!(h.state().changes, 1);
        assert_eq!(header(&h, "Version"), Some(SortDirection::Ascending));
        assert_eq!(testing::text_colour(&h, "Version"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Status"), Some(c.muted));
        testing::node(&h, egui::Role::Button, "Version").click();
        h.run_steps(2);
        assert_eq!(h.state().list.d, SortDir::Desc);
        assert_eq!(header(&h, "Version"), Some(SortDirection::Descending));
        testing::node(&h, egui::Role::Button, "FPS").click();
        h.run_steps(2);
        assert_eq!(
            (h.state().list.s.as_str(), h.state().list.d),
            ("f", SortDir::Asc)
        );
        assert_eq!(header(&h, "Version"), None);
        assert_eq!(header(&h, "FPS"), Some(SortDirection::Ascending));
        assert_eq!(h.state().changes, 3);
    }

    #[test]
    fn the_header_uses_the_parts_of_the_group_around_it() {
        let cols = cols();
        let mut list = ListState::default();
        let h = testing::harness(|ui| {
            grid::with_row_parts(ui, parts(), |ui| {
                Columns::new(&cols, &mut list).show(ui);
            });
        });
        assert_eq!(h.query_all_by_role(egui::Role::ColumnHeader).count(), 3);
        drop(h);
        let h = testing::harness(|ui| {
            Columns::new(&cols, &mut list).show(ui);
        });
        assert_eq!(h.query_all_by_role(egui::Role::ColumnHeader).count(), 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
