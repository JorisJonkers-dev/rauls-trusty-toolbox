// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPager.vue`: the paginator: which rows show, Prev, the page numbers with an ellipsis, Next, the
//! rows per page. Nothing when one page of the smallest size holds everything. `page` (from 0) and `size` are the
//! page's (`v-model:page` and `v-model:size`); a new size goes back to the first page.
//!
//! The count stands at the left, the rows per page at the right and the numbers in the middle of the room between
//! them; that middle is found from the widths of the frame before. The demo's line wraps in a narrow window: here it
//! stays one line.

use super::button::{Button, Kind};
use super::select::{self, Select};
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    PAGES = "Pages";
    PREV = "Prev";
    NEXT = "Next";
    OF = "of";
    PER_PAGE = "per page";
    ROWS_PER_PAGE = "Rows per page";
    ELLIPSIS = "\u{2026}";
});

/// The rows a page can hold (`PAGE_SIZES` in `list.ts`).
pub const PAGE_SIZES: [usize; 4] = [10, 25, 50, 100];
/// The room above, beside and under the paginator.
pub const PAD: (f32, f32, f32) = (10.0, tokens::GAP_S, 2.0);
/// The least width of the count, so the buttons do not move.
pub const COUNT_MIN_W: f32 = 90.0;
/// The least width of a page number.
pub const NUMBER_MIN_W: f32 = 32.0;

/// What the paginator shows for `total` rows, `size` rows a page and the wanted `page`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    /// The rows a page holds: at least one.
    per: usize,
    /// How many pages there are: at least one.
    pages: usize,
    /// The page that shows: the wanted one, or the last.
    cur: usize,
    /// The first row that shows, from 0.
    a: usize,
    /// One past the last row that shows.
    b: usize,
}

impl Span {
    fn of(total: usize, size: usize, page: usize) -> Span {
        let per = size.max(1);
        let pages = total.div_ceil(per).max(1);
        let cur = page.min(pages - 1);
        let a = cur * per;
        Span {
            per,
            pages,
            cur,
            a,
            b: total.min(a + per),
        }
    }

    /// The page numbers that show: the first, the last and the ones beside the current; `None` is an ellipsis.
    fn nums(self) -> Vec<Option<usize>> {
        let mut out = Vec::new();
        for i in 0..self.pages {
            if i == 0 || i == self.pages - 1 || i.abs_diff(self.cur) <= 1 {
                out.push(Some(i));
            } else if out.last() != Some(&None) {
                out.push(None);
            }
        }
        out
    }
}

/// Tells assistive technology where a part is: a `Ui` that takes no focus has no bounds of its own.
fn bounds(ctx: &egui::Context, response: &egui::Response) {
    let rect = response.rect;
    ctx.accesskit_node_builder(response.id, |node| {
        node.set_bounds(egui::accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

/// The words of the choice of `size` rows a page.
fn per_page(size: usize) -> String {
    format!("{size} {PER_PAGE}")
}

/// The paginator (`UiPager`).
#[derive(Debug)]
#[must_use]
pub struct Pager<'a> {
    page: &'a mut usize,
    size: &'a mut usize,
    total: usize,
}

impl<'a> Pager<'a> {
    /// A paginator over the page's `page` (from 0) and `size` (the rows a page holds) for `total` rows.
    pub fn new(page: &'a mut usize, size: &'a mut usize, total: usize) -> Self {
        Self { page, size, total }
    }

    /// One page number.
    fn number(ui: &mut egui::Ui, n: usize, current: bool) -> egui::Response {
        let c = tokens::colors(ui);
        let label = (n + 1).to_string();
        let font = tokens::regular(ui, tokens::FS);
        let words = ui
            .painter()
            .layout_no_wrap(label.clone(), font, Color32::PLACEHOLDER);
        let width = (words.size().x + 2.0 * tokens::GAP_M).max(NUMBER_MIN_W);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, tokens::BTN_HS), egui::Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
        if current {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_aria_current(egui::accesskit::AriaCurrent::Page);
            });
        }
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            if current {
                painter.rect_filled(rect, tokens::BTN_R, c.sel);
            }
            if response.has_focus() {
                painter.rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::BTN_R,
                    Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
            let colour = if current || response.hovered() {
                c.text
            } else {
                c.muted
            };
            painter.galley(rect.center() - words.size() / 2.0, words, colour);
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// Prev, the numbers and Next; returns the page a press goes to.
    fn numbers(ui: &mut egui::Ui, span: Span) -> Option<usize> {
        ui.spacing_mut().item_spacing.x = tokens::GAP_S;
        let c = tokens::colors(ui);
        let mut to = None;
        let prev = Button::new()
            .kind(Kind::Ghost)
            .sm(true)
            .icon(IconName::Back)
            .label(PREV)
            .dis(span.cur == 0);
        if prev.show(ui).clicked() {
            to = span.cur.checked_sub(1);
        }
        for n in span.nums() {
            if let Some(n) = n {
                if Self::number(ui, n, n == span.cur).clicked() {
                    to = Some(n);
                }
            } else {
                let dots = egui::RichText::new(ELLIPSIS)
                    .font(tokens::regular(ui, tokens::FS))
                    .color(c.muted);
                ui.add_space(tokens::GAP_S);
                ui.add(egui::Label::new(dots).selectable(false));
                ui.add_space(tokens::GAP_S);
            }
        }
        let next = Button::new()
            .kind(Kind::Ghost)
            .sm(true)
            .trail(IconName::Chev)
            .label(NEXT)
            .dis(span.cur + 1 >= span.pages);
        if next.show(ui).clicked() {
            to = Some(span.cur + 1);
        }
        to
    }

    /// Draws the paginator and returns its response: `changed()` when the page or the size moved. It draws nothing
    /// and takes no room when one page of the smallest size holds everything.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let id = ui.next_auto_id().with("pager");
        if self.total <= PAGE_SIZES[0] {
            let at = egui::Rect::from_min_size(ui.cursor().min, egui::Vec2::ZERO);
            return ui.interact(at, id, egui::Sense::hover());
        }
        let c = tokens::colors(ui);
        let span = Span::of(self.total, *self.size, *self.page);
        let nav = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Navigation)
            .accessibility_label(PAGES);
        let mut to = None;
        let mut size_to = None;
        let scope = ui.scope_builder(nav, |ui| {
            let room = ui.available_rect_before_wrap();
            let line = egui::Rect::from_min_max(
                egui::pos2(room.left() + PAD.1, room.top() + PAD.0),
                egui::pos2(room.right() - PAD.1, room.top() + PAD.0 + tokens::BTN_HS),
            );
            // The widths of the numbers and of the drop-down in the frame before.
            let (numbers_w, select_w) =
                state::get::<(f32, f32)>(ui.ctx(), id).unwrap_or((0.0, select::MIN_WIDTH));
            let across = egui::Layout::left_to_right(egui::Align::Center);
            let part = |salt: &'static str, rect: egui::Rect, layout: egui::Layout| {
                egui::UiBuilder::new()
                    .id_salt(id.with(salt))
                    .max_rect(rect)
                    .layout(layout)
            };
            let mut count = ui.new_child(part("count", line, across));
            let words =
                egui::RichText::new(format!("{}-{} {OF} {}", span.a + 1, span.b, self.total))
                    .font(tokens::regular(&count, tokens::FS))
                    .color(c.muted);
            let counted = count.add(egui::Label::new(words).selectable(false));
            let left = line.left() + counted.rect.width().max(COUNT_MIN_W) + tokens::GAP_L;
            let right = (line.right() - select_w - tokens::GAP_L).max(left);
            let start = left + ((right - left - numbers_w) / 2.0).max(0.0);
            let middle = line.with_min_x(start);
            let mut numbers = ui.new_child(part("numbers", middle, across));
            to = Self::numbers(&mut numbers, span);
            let numbers_now = numbers.min_rect().width();
            let last = egui::Layout::right_to_left(egui::Align::Center);
            let mut sizes = ui.new_child(part("sizes", line, last));
            let mut value = per_page(span.per);
            let picked =
                Select::new(&mut value, PAGE_SIZES.map(per_page), ROWS_PER_PAGE).show(&mut sizes);
            if picked.changed() {
                size_to = PAGE_SIZES.into_iter().find(|&n| per_page(n) == value);
            }
            let now = (numbers_now, picked.rect.width());
            if now != (numbers_w, select_w) {
                state::set(ui.ctx(), id, now);
                ui.ctx().request_repaint();
            }
            let whole =
                egui::Rect::from_min_max(room.min, egui::pos2(room.right(), line.bottom() + PAD.2));
            ui.allocate_rect(whole, egui::Sense::hover());
        });
        bounds(ui.ctx(), &scope.response);
        let mut response = scope.response;
        if let Some(size) = size_to {
            *self.size = size;
            *self.page = 0;
            response.mark_changed();
        } else if let Some(page) = to {
            *self.page = page;
            response.mark_changed();
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_ROWS = "Rows";
    DEMO_SHORT = "A list of 8 rows has no paginator.";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("pager-demo");
    state::with(
        ui,
        id,
        || (3_usize, 10_usize),
        |ui, (page, size)| {
            let total = 137;
            let span = Span::of(total, *size, *page);
            ui.label(format!("{DEMO_ROWS} {}-{}", span.a + 1, span.b));
            Pager::new(page, size, total).show(ui);
            let (mut page, mut size) = (0, 10);
            Pager::new(&mut page, &mut size, 8).show(ui);
            ui.label(DEMO_SHORT);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui::accesskit::AriaCurrent;
    use egui_kittest::kittest::{NodeT, Queryable};

    /// The page, the size and how often the paginator said it changed.
    type Model = (usize, usize, u32);

    fn page(ui: &mut egui::Ui, (page, size, changes): &mut Model) {
        if Pager::new(page, size, 137).show(ui).changed() {
            *changes += 1;
        }
    }

    #[test]
    fn the_span_is_the_rows_of_the_page_that_shows() {
        let span = Span::of(137, 10, 3);
        assert_eq!((span.pages, span.cur, span.a, span.b), (14, 3, 30, 40));
        let last = Span::of(137, 10, 13);
        assert_eq!((last.a, last.b), (130, 137));
        let past = Span::of(137, 25, 99);
        assert_eq!((past.pages, past.cur, past.b), (6, 5, 137), "the last page");
        let none = Span::of(0, 10, 0);
        assert_eq!((none.pages, none.cur, none.a, none.b), (1, 0, 0, 0));
        assert_eq!(Span::of(5, 0, 0).per, 1, "never a page of no rows");
    }

    #[test]
    fn the_numbers_keep_the_ends_and_the_neighbours_of_the_current_page() {
        let nums = |total, page| Span::of(total, 10, page).nums();
        assert_eq!(nums(30, 0), [Some(0), Some(1), Some(2)]);
        assert_eq!(nums(100, 0), [Some(0), Some(1), None, Some(9)]);
        assert_eq!(
            nums(100, 5),
            [Some(0), None, Some(4), Some(5), Some(6), None, Some(9)]
        );
        assert_eq!(nums(100, 9), [Some(0), None, Some(8), Some(9)]);
        assert_eq!(nums(5, 0), [Some(0)]);
    }

    #[test]
    fn a_short_list_has_no_paginator_and_it_takes_no_room() {
        let h = testing::harness(|ui| {
            let (mut page, mut size) = (0, 10);
            let before = ui.cursor().min;
            let response = Pager::new(&mut page, &mut size, 10).show(ui);
            assert!(!response.changed());
            assert_eq!(ui.cursor().min, before);
        });
        assert_eq!(h.query_all_by_role(egui::Role::Navigation).count(), 0);
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 0);
    }

    #[test]
    fn the_tree_has_the_count_the_numbers_and_the_rows_per_page() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness_state((3, 10, 0), page);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Navigation, "Pages")
                .is_some()
        );
        assert_eq!(testing::text_colour(&h, "31-40 of 137"), Some(c.muted));
        for label in ["Prev", "1", "3", "4", "5", "14", "Next"] {
            let node = testing::node(&h, egui::Role::Button, label);
            assert!(!node.accesskit_node().is_disabled(), "{label}");
            let current = node.accesskit_node().data().aria_current();
            assert_eq!(current.is_some(), label == "4", "{label}");
        }
        assert_eq!(
            testing::node(&h, egui::Role::Button, "4")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(AriaCurrent::Page)
        );
        assert!(h.query_by_role_and_label(egui::Role::Button, "7").is_none());
        assert_eq!(testing::text_colour(&h, "4"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "5"), Some(c.muted));
        assert!(testing::painted(&h, c.sel));
        let sizes = testing::node(&h, egui::Role::ComboBox, "Rows per page");
        assert_eq!(
            sizes.accesskit_node().value().as_deref(),
            Some("10 per page")
        );
    }

    #[test]
    fn the_count_is_at_the_left_the_sizes_at_the_right_and_the_numbers_between() {
        let mut h = testing::harness_state((3, 10, 0), page);
        h.run_steps(3);
        let nav = testing::node(&h, egui::Role::Navigation, "Pages").rect();
        let count = h.get_by_label("31-40 of 137").rect();
        let prev = testing::node(&h, egui::Role::Button, "Prev").rect();
        let next = testing::node(&h, egui::Role::Button, "Next").rect();
        let sizes = testing::node(&h, egui::Role::ComboBox, "Rows per page").rect();
        testing::assert_close(count.left(), nav.left() + PAD.1);
        testing::assert_close(sizes.right(), nav.right() - PAD.1);
        testing::assert_close(prev.top(), nav.top() + PAD.0);
        testing::assert_close(nav.bottom(), prev.bottom() + PAD.2);
        let (before, after) = (
            prev.left() - (nav.left() + PAD.1 + COUNT_MIN_W + tokens::GAP_L),
            sizes.left() - tokens::GAP_L - next.right(),
        );
        assert!((before - after).abs() <= 1.0, "{before} and {after}");
        let four = testing::node(&h, egui::Role::Button, "4").rect();
        testing::assert_close(four.width(), NUMBER_MIN_W);
        testing::assert_close(four.height(), tokens::BTN_HS);
    }

    #[test]
    fn prev_next_and_a_number_move_the_page() {
        let mut h = testing::harness_state((3, 10, 0), page);
        for (label, to) in [("Next", 4), ("Prev", 3), ("14", 13), ("1", 0)] {
            h.get_by_role_and_label(egui::Role::Button, label).click();
            h.run_steps(3);
            assert_eq!(h.state().0, to, "{label}");
        }
        assert_eq!(*h.state(), (0, 10, 4));
    }

    #[test]
    fn the_ends_disable_prev_and_next() {
        let off = |h: &egui_kittest::Harness<'_, Model>, label: &str| {
            testing::node(h, egui::Role::Button, label)
                .accesskit_node()
                .is_disabled()
        };
        let first = testing::harness_state((0, 10, 0), page);
        assert!(off(&first, "Prev") && !off(&first, "Next"));
        // A page past the end shows the last one, and is left as the caller set it.
        let last = testing::harness_state((99, 10, 0), page);
        assert!(!off(&last, "Prev") && off(&last, "Next"));
        assert!(last.query_by_label("131-137 of 137").is_some());
        assert_eq!(*last.state(), (99, 10, 0));
    }

    #[test]
    fn a_new_size_goes_back_to_the_first_page() {
        let mut h = testing::harness_state((3, 10, 0), page);
        h.get_by_role_and_label(egui::Role::ComboBox, "Rows per page")
            .click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::ListBoxOption).count(), 4);
        h.get_by_role_and_label(egui::Role::ListBoxOption, "25 per page")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), (0, 25, 1));
        assert!(h.query_by_label("1-25 of 137").is_some());
        assert!(h.query_by_role_and_label(egui::Role::Button, "6").is_some());
        assert!(h.query_by_role_and_label(egui::Role::Button, "7").is_none());
    }

    #[test]
    fn a_number_shows_the_focus() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness_state((3, 10, 0), page);
        h.get_by_role_and_label(egui::Role::Button, "5").focus();
        h.run_steps(2);
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0, 4);
    }

    #[test]
    fn the_demo_pages_through_its_rows() {
        let mut h = testing::harness(demo);
        assert!(h.query_by_label("Rows 31-40").is_some());
        assert_eq!(h.query_all_by_role(egui::Role::Navigation).count(), 1);
        h.get_by_role_and_label(egui::Role::Button, "Next").click();
        h.run_steps(3);
        assert!(h.query_by_label("Rows 41-50").is_some());
    }
}
