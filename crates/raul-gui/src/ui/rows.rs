// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiRows.vue`: a list of rows without a group around it: the same square rows with dividers that a
//! group holds. `scroll`: a list that stops growing at 200 px (`tall`: 56 % of the window's height) and scrolls;
//! `spaced`: room above and below, for a list between two sentences; `divided`: a line and room above; `label`
//! names it for a screen reader. Where it sits (a panel, a download run) is a place its parent provides: the rows
//! are then boxes with a gap between them.

use super::context::{self, Area, Place};
use super::tokens;
use eframe::egui;

/// The height at which a scrolling list stops growing.
pub const SCROLL_H: f32 = 200.0;
/// The share of the window's height at which a tall scrolling list stops growing (`56vh`).
pub const TALL_SHARE: f32 = 0.56;
/// The room above and below a spaced list.
pub const SPACED: f32 = 10.0;

/// A list of rows (`UiRows`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Rows {
    scroll: bool,
    tall: bool,
    spaced: bool,
    divided: bool,
    label: Option<String>,
}

/// The gap between the rows of a list in `place` and `area`, in the order the demo's rules win.
pub fn gap(place: Option<Place>, area: Option<Area>) -> f32 {
    if area == Some(Area::Page) {
        return 0.0;
    }
    match place {
        Some(Place::Panel) => tokens::GAP_M,
        Some(Place::Run) => tokens::GAP_S,
        _ if area == Some(Area::Setup) => tokens::GAP_M,
        _ => 0.0,
    }
}

impl Rows {
    /// A list that grows with its rows.
    pub fn new() -> Self {
        Self::default()
    }

    /// `scroll`: the list stops growing at 200 px and scrolls.
    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    /// `tall`: a scrolling list stops growing at 56 % of the window's height instead.
    pub fn tall(mut self, tall: bool) -> Self {
        self.tall = tall;
        self
    }

    /// `spaced`: room above and below, for a list between two sentences.
    pub fn spaced(mut self, spaced: bool) -> Self {
        self.spaced = spaced;
        self
    }

    /// `divided`: a line and room above, for a list after another section in a card.
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// `label`: names the list for a screen reader.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The height at which the list starts to scroll, if it scrolls, in a window `window` high.
    fn max_height(&self, window: f32) -> Option<f32> {
        match (self.scroll, self.tall) {
            (false, _) => None,
            (true, false) => Some(SCROLL_H),
            (true, true) => Some(TALL_SHARE * window),
        }
    }

    /// Draws the list; the slot draws its rows.
    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let c = tokens::colors(ui);
        let gap = gap(context::place(ui), context::area(ui));
        let max_height = self.max_height(ui.ctx().content_rect().height());
        let mut builder = egui::UiBuilder::new();
        if let Some(label) = self.label {
            builder = builder
                .accessibility_role(egui::Role::List)
                .accessibility_label(label);
        }
        let (spaced, divided) = (self.spaced, self.divided);
        ui.scope_builder(builder, |ui| {
            let outer = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = 0.0;
            if spaced {
                ui.add_space(SPACED);
            }
            if divided {
                ui.add_space(tokens::GAP_S);
                let (line, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(line, 0.0, c.line);
                ui.add_space(tokens::PAD_CARD);
            }
            ui.spacing_mut().item_spacing.y = gap;
            let inner = if let Some(max_height) = max_height {
                egui::ScrollArea::vertical()
                    .id_salt(ui.next_auto_id())
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .show(ui, slot)
                    .inner
            } else {
                slot(ui)
            };
            ui.spacing_mut().item_spacing.y = 0.0;
            if spaced {
                ui.add_space(SPACED);
            }
            ui.spacing_mut().item_spacing.y = outer;
            inner
        })
    }
}

/// How far above and below the visible part of a scroll area a row is still drawn, so a quick scroll does not show an
/// empty gap before the next frame.
pub const WINDOW_MARGIN: f32 = 240.0;

/// The measured heights of the rows of one windowed list, for the width they were measured at, and the row that held
/// the keyboard focus when it was last drawn.
#[derive(Clone, Default)]
struct Measured {
    width: f32,
    by_row: std::collections::HashMap<String, f32>,
    /// The height of the row drawn last: what a row never measured is taken to be until it is.
    typical: Option<f32>,
    focus: Option<String>,
}

/// What [`windowed`] did in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Windowed {
    /// The rows laid out.
    pub drawn: usize,
    /// The rows a gap of their measured height stands in for.
    pub skipped: usize,
}

/// Lays out `items` one under the other, but only the ones in or near the visible part of the scroll area around
/// them, so a list of thousands of rows costs a frame of about a screenful. A row that is far off screen and was
/// measured before is not laid out: a gap of its measured height stands in its place, so the scroll bar and the
/// position stay right. A row never measured, or measured at another width, is taken to be as high as the row drawn
/// before it while it is out of view, and laid out to learn its height when it comes into view: the first frame of a
/// list of thousands lays out a screenful too, and the scroll bar corrects itself as rows are measured.
/// A row is always laid out while it holds the keyboard focus (the list remembers which one did, so Tab, an arrow
/// or a screen reader finds it after a scroll), and while `pin` says so (the selected row, the one that takes the
/// focus next, the one that is dragged). `key` names a row for its measured height; it must be unique in the list.
///
/// A skipped row draws no widgets: it is not in the accessibility tree, and nothing in it can take a click.
pub fn windowed<T>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    items: &[T],
    key: impl Fn(&T) -> String,
    pin: impl Fn(&T) -> bool,
    draw: impl FnMut(&mut egui::Ui, usize, &T),
) -> Windowed {
    windowed_with(ui, id, items, key, pin, draw, |_, _, _| {})
}

/// [`windowed`] that also tells `skipped` the rectangle of every row it did not lay out, for a page that needs
/// where the rows are (the line a dragged row would land on).
pub fn windowed_with<T>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    items: &[T],
    key: impl Fn(&T) -> String,
    pin: impl Fn(&T) -> bool,
    mut draw: impl FnMut(&mut egui::Ui, usize, &T),
    mut skipped: impl FnMut(usize, &T, egui::Rect),
) -> Windowed {
    let store = egui::Id::unique(("windowed", ui.scope_id(), id));
    let width = ui.available_width();
    let mut measured = ui
        .data_mut(|d| d.get_temp::<Measured>(store))
        .filter(|m| (m.width - width).abs() < 0.5)
        .unwrap_or_else(|| Measured {
            width,
            ..Measured::default()
        });
    let clip = ui.clip_rect().expand2(egui::vec2(0.0, WINDOW_MARGIN));
    let gap = ui.spacing().item_spacing.y;
    let focus = measured.focus.take();
    let mut out = Windowed::default();
    for (i, item) in items.iter().enumerate() {
        let row = key(item);
        let top = ui.cursor().min.y;
        let height = measured.by_row.get(&row).copied().or(measured.typical);
        if let Some(height) = height
            && !pin(item)
            && focus.as_deref() != Some(row.as_str())
            && (top + height < clip.top() || top > clip.bottom())
        {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(width, (height - gap).max(0.0)),
                egui::Sense::hover(),
            );
            skipped(i, item, rect);
            out.skipped += 1;
            continue;
        }
        draw(ui, i, item);
        out.drawn += 1;
        let bottom = ui.cursor().min.y;
        measured.by_row.insert(row.clone(), bottom - top);
        measured.typical = Some(bottom - top);
        let rows = egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), top..=bottom);
        if holds_focus(ui, rows) {
            measured.focus = Some(row);
        }
    }
    ui.data_mut(|d| d.insert_temp(store, measured));
    out
}

/// Whether the widget with the keyboard focus lies in `rect`.
fn holds_focus(ui: &egui::Ui, rect: egui::Rect) -> bool {
    ui.memory(egui::Memory::focused)
        .and_then(|id| ui.ctx().read_response(id))
        .is_some_and(|r| r.rect.intersects(rect))
}

crate::texts!(DEMO {
    DEMO_LABEL = "Sample rows";
    DEMO_FIRST = "Wasteland Flora Overhaul";
    DEMO_SECOND = "Interior Lighting Overhaul";
    DEMO_THIRD = "Weapon Mods Expanded";
    DEMO_ROW = "Row";
    DEMO_BETWEEN = "A spaced, divided list that scrolls:";
    DEMO_PANEL = "In a panel the rows are boxes:";
    DEMO_LONG = "A list of 5000 rows lays out only the rows in view:";
    DEMO_LAID_OUT = "{n} of 5000 rows laid out";
    DEMO_LONG_LABEL = "Long list";
});

/// How many rows the long list of the demo has.
const DEMO_LONG_ROWS: usize = 5000;

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::row::Row;
    Rows::new().label(DEMO_LABEL).show(ui, |ui| {
        for name in [DEMO_FIRST, DEMO_SECOND, DEMO_THIRD] {
            Row::new().name(name).show(ui);
        }
    });
    ui.label(DEMO_BETWEEN);
    Rows::new()
        .scroll(true)
        .spaced(true)
        .divided(true)
        .show(ui, |ui| {
            for n in 1..=12 {
                Row::new().name(format!("{DEMO_ROW} {n}")).show(ui);
            }
        });
    ui.label(DEMO_PANEL);
    context::in_place(ui, Place::Panel, |ui| {
        Rows::new().show(ui, |ui| {
            for name in [DEMO_FIRST, DEMO_SECOND] {
                Row::new().name(name).show(ui);
            }
        });
    });
    ui.label(DEMO_LONG);
    let names: Vec<String> = (1..=DEMO_LONG_ROWS)
        .map(|n| format!("{DEMO_ROW} {n}"))
        .collect();
    let mut laid_out = Windowed::default();
    Rows::new()
        .scroll(true)
        .tall(true)
        .label(DEMO_LONG_LABEL)
        .show(ui, |ui| {
            laid_out = windowed(
                ui,
                DEMO_LONG_LABEL,
                &names,
                Clone::clone,
                |_| false,
                |ui, _, name| {
                    Row::new().name(name.as_str()).show(ui);
                },
            );
        });
    ui.label(DEMO_LAID_OUT.replace("{n}", &laid_out.drawn.to_string()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::row::Row;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_gap_follows_the_place_and_the_area() {
        assert_eq!(gap(None, None), 0.0);
        assert_eq!(gap(Some(Place::Grouped), None), 0.0);
        assert_eq!(gap(Some(Place::Panel), None), tokens::GAP_M);
        assert_eq!(gap(Some(Place::Run), None), tokens::GAP_S);
        assert_eq!(gap(None, Some(Area::Setup)), tokens::GAP_M);
        assert_eq!(gap(Some(Place::Run), Some(Area::Setup)), tokens::GAP_S);
        assert_eq!(gap(Some(Place::Panel), Some(Area::Page)), 0.0);
        assert_eq!(gap(Some(Place::Run), Some(Area::Page)), 0.0);
    }

    #[test]
    fn a_named_list_is_a_list_in_the_tree_and_an_unnamed_one_is_not() {
        let h = testing::harness(|ui| {
            Rows::new().label("Mods").show(ui, |ui| {
                Row::new().name("Flora").show(ui);
            });
            Rows::new().show(ui, |ui| {
                Row::new().name("Lights").show(ui);
            });
        });
        assert!(
            h.query_by_role_and_label(egui::Role::List, "Mods")
                .is_some()
        );
        assert_eq!(h.query_all_by_role(egui::Role::List).count(), 1);
        assert!(h.query_by_label("Lights").is_some());
    }

    #[test]
    fn the_rows_follow_each_other_without_a_gap_and_with_one_in_a_panel() {
        let mut tops = Vec::new();
        let mut h = testing::harness(|ui| {
            let mut seen = Vec::new();
            let inner = Rows::new().show(ui, |ui| {
                seen.push(Row::new().name("a").show(ui).response.rect);
                seen.push(Row::new().name("b").show(ui).response.rect);
                7
            });
            assert_eq!(inner.inner, 7, "the slot's value comes back");
            context::in_place(ui, Place::Panel, |ui| {
                Rows::new().show(ui, |ui| {
                    seen.push(Row::new().name("c").show(ui).response.rect);
                    seen.push(Row::new().name("d").show(ui).response.rect);
                });
            });
            tops = seen;
        });
        h.run_steps(2);
        drop(h);
        // A row is its grid line and the line under it.
        testing::assert_close(tops[1].top() - tops[0].bottom(), 1.0);
        testing::assert_close(tops[3].top() - tops[2].bottom(), 1.0 + tokens::GAP_M);
    }

    #[test]
    fn a_scrolling_list_stops_growing_and_a_tall_one_later() {
        let mut heights = Vec::new();
        let mut h = testing::harness(|ui| {
            let many = |ui: &mut egui::Ui| {
                for n in 0..40 {
                    Row::new().name(format!("Row {n}")).show(ui);
                }
            };
            let short = Rows::new().scroll(true).show(ui, many).response.rect;
            let tall = Rows::new()
                .scroll(true)
                .tall(true)
                .show(ui, many)
                .response
                .rect;
            let few = Rows::new()
                .scroll(true)
                .show(ui, |ui| {
                    Row::new().name("Only").show(ui);
                })
                .response
                .rect;
            heights = vec![short.height(), tall.height(), few.height()];
        });
        h.run_steps(2);
        drop(h);
        testing::assert_close(heights[0], SCROLL_H);
        testing::assert_close(heights[1], TALL_SHARE * testing::SIZE[1]);
        assert!(
            heights[2] < SCROLL_H / 2.0,
            "a short list is as high as its rows"
        );
        assert!(Rows::new().tall(true).max_height(600.0).is_none());
        assert_eq!(
            Rows::new().scroll(true).tall(true).max_height(1000.0),
            Some(560.0)
        );
    }

    #[test]
    fn spaced_and_divided_add_their_room_and_the_line() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut heights = Vec::new();
        let h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let empty = |_: &mut egui::Ui| {};
            let plain = Rows::new().show(ui, empty).response.rect.height();
            let spaced = Rows::new()
                .spaced(true)
                .show(ui, empty)
                .response
                .rect
                .height();
            let divided = Rows::new()
                .divided(true)
                .show(ui, empty)
                .response
                .rect
                .height();
            heights = vec![plain, spaced, divided];
        });
        assert!(testing::painted(&h, c.line));
        drop(h);
        testing::assert_close(heights[0], 0.0);
        testing::assert_close(heights[1], 2.0 * SPACED);
        testing::assert_close(heights[2], tokens::GAP_S + 1.0 + tokens::PAD_CARD);
    }

    /// A place past the end of every list of these tests: the scroll area clamps it to the end.
    const PAST_THE_END: f32 = 1.0e6;
    /// The frames a scroll area takes to arrive where it was sent: it glides there.
    const SETTLE: usize = 40;

    /// What a frame of a windowed list reported, and where the scroll area is told to be.
    #[derive(Default)]
    struct Frame {
        /// Where the scroll area goes in the next frame; after that it keeps its own place.
        jump: Option<f32>,
        selected: Option<usize>,
        drawn: Vec<usize>,
        laid: Windowed,
        content: f32,
        bottom: f32,
    }

    /// Runs `windowed` over `rows` rows in a scroll area; every row is a clickable [`Row`] named "Row n", 40 high
    /// unless `uneven`, when they are 20 to 100.
    fn list(rows: usize, uneven: bool) -> egui_kittest::Harness<'static, Frame> {
        let items: Vec<usize> = (0..rows).collect();
        testing::harness_state(Frame::default(), move |ui, f| {
            f.drawn.clear();
            let mut drawn = Vec::new();
            let selected = f.selected;
            let mut area = egui::ScrollArea::vertical();
            if let Some(offset) = f.jump.take() {
                area = area.vertical_scroll_offset(offset);
            }
            let out = area.show(ui, |ui| {
                    let laid = windowed(
                        ui,
                        "rows",
                        &items,
                        ToString::to_string,
                        |n| Some(*n) == selected,
                        |ui, i, _| {
                            drawn.push(i);
                            if uneven {
                                let h = 20.0 + (i % 5) as f32 * 20.0;
                                ui.allocate_exact_size(
                                    egui::vec2(100.0, h - ui.spacing().item_spacing.y),
                                    egui::Sense::click(),
                                );
                            } else {
                                Row::new().name(format!("Row {i}")).click(true).show(ui);
                            }
                        },
                    );
                    (laid, ui.min_rect().bottom())
                });
            f.drawn = drawn;
            f.laid = out.inner.0;
            f.bottom = out.inner.1 - out.inner_rect.top() + out.state.clamped_offset().y;
            f.content = out.content_size.y;
        })
    }

    #[test]
    fn a_list_of_5000_rows_lays_out_only_the_rows_in_view_from_the_first_frame() {
        let mut h = list(5000, false);
        let first = h.state().laid;
        assert!(
            first.drawn < 40,
            "{} rows laid out in the first frame",
            first.drawn
        );
        assert_eq!(first.drawn + first.skipped, 5000);
        h.run_steps(3);
        let settled = h.state().laid;
        assert!(settled.drawn < 40, "{} rows laid out", settled.drawn);
        assert_eq!(h.state().drawn[0], 0);
        assert!(h.query_by_label("Row 0").is_some());
        assert!(h.query_by_label("Row 4000").is_none());
        let total = h.query_all_by_role(egui::Role::Button).count();
        assert!(total < 40, "{total} rows in the accessibility tree");
    }

    #[test]
    fn scrolling_reaches_the_first_row_and_the_last() {
        let mut h = list(5000, false);
        h.run_steps(3);
        h.state_mut().jump = Some(PAST_THE_END);
        h.run_steps(SETTLE);
        assert!(h.state().drawn.contains(&4999), "{:?}", h.state().drawn);
        assert!(h.state().laid.drawn < 40);
        assert!(h.query_by_label("Row 4999").is_some());
        assert!(h.query_by_label("Row 0").is_none());
        // The last row ends where the content ends: nothing is left to scroll to.
        let last = h.get_by_label("Row 4999").rect().bottom();
        assert!(
            last > testing::SIZE[1] - 120.0,
            "the last row is in view, at {last}"
        );
        h.state_mut().jump = Some(0.0);
        h.run_steps(SETTLE);
        assert!(h.state().drawn.contains(&0));
        assert!(h.query_by_label("Row 0").is_some());
        assert!(h.query_by_label("Row 4999").is_none());
    }

    #[test]
    fn a_list_of_uneven_rows_scrolls_to_its_last_row_whatever_the_estimates_were() {
        let mut h = list(300, true);
        h.run_steps(3);
        h.state_mut().jump = Some(PAST_THE_END);
        h.run_steps(SETTLE);
        assert!(h.state().drawn.contains(&299), "{:?}", h.state().drawn);
        // Once the last rows are measured, the content ends where the last row ends.
        let state = h.state();
        assert!(
            (state.content - state.bottom).abs() < 1.5,
            "content {} against the end of the rows {}",
            state.content,
            state.bottom
        );
    }

    #[test]
    fn a_pinned_row_is_laid_out_far_from_the_view_and_a_gap_keeps_the_others_in_place() {
        let mut h = list(1000, false);
        h.state_mut().selected = Some(700);
        h.run_steps(4);
        assert!(h.state().drawn.contains(&700), "{:?}", h.state().drawn);
        assert!(h.state().laid.drawn < 45);
        // The rows after it keep their places: 700 rows of 40 above, so the scroll area is as long as 1000 rows.
        h.state_mut().jump = Some(PAST_THE_END);
        h.run_steps(SETTLE);
        assert!(h.state().drawn.contains(&999));
        assert!(h.state().drawn.contains(&700));
    }

    #[test]
    fn the_row_with_the_keyboard_focus_stays_laid_out_and_focused_after_a_scroll() {
        let mut h = list(1000, false);
        h.run_steps(3);
        h.get_by_label("Row 3").focus();
        h.run_steps(3);
        assert!(h.get_by_label("Row 3").is_focused());
        h.state_mut().jump = Some(20_000.0);
        h.run_steps(SETTLE);
        assert!(h.state().drawn.contains(&500), "the view is far down");
        assert!(h.state().drawn.contains(&3), "{:?}", h.state().drawn);
        assert!(h.get_by_label("Row 3").is_focused(), "still focused");
        // The keyboard still works on it: Enter opens it, as on any row.
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert!(h.get_by_label("Row 3").is_focused());
    }

    #[test]
    fn a_selection_kept_by_the_page_survives_scrolling_away_and_back() {
        let mut h = list(1000, false);
        h.run_steps(3);
        h.get_by_label("Row 5").click();
        h.state_mut().selected = Some(5);
        h.run_steps(3);
        h.state_mut().jump = Some(30_000.0);
        h.run_steps(SETTLE);
        assert!(h.state().drawn.contains(&5), "the selected row is laid out");
        h.state_mut().jump = Some(0.0);
        h.run_steps(SETTLE);
        assert_eq!(h.state().selected, Some(5));
        assert!(h.query_by_label("Row 5").is_some());
    }

    #[test]
    fn the_rows_in_view_are_named_by_their_own_names() {
        let mut h = list(2000, false);
        h.state_mut().jump = Some(8000.0);
        h.run_steps(SETTLE);
        // 8000 px of rows 41 high: row 195 is at the top of the view.
        let named: Vec<String> = h
            .query_all_by_role(egui::Role::Button)
            .filter_map(|n| n.accesskit_node().label())
            .collect();
        assert!(!named.is_empty());
        for (i, n) in h.state().drawn.clone().into_iter().enumerate() {
            let label = format!("Row {n}");
            assert!(named.contains(&label), "row {i} ({label}) in {named:?}");
        }
        assert!(h.query_by_label("Row 1").is_none());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(h.query_by_label_contains("rows laid out").is_some());
    }
}
