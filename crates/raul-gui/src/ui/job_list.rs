// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiJobList.vue`: the job card's item list. Every item of the run in one list that scrolls; the
//! running item is marked and the list scrolls to it whenever a new one starts. Each row is the list row with a
//! name, one muted line (meta) and the right-hand column, which is the `end` slot: a status, a bar or the row's
//! buttons.
//!
//! The demo's item is generic over anything with a name; here that is the [`Item`] trait, which
//! [`types::JobItem`] has.

use super::context::{self, Place};
use super::grid::Track;
use super::row::{Cls, Row};
use super::state;
use super::types;
use eframe::egui;

/// The height of one row of the list.
pub const ROW_H: f32 = 44.0;
/// How many rows the list shows before it scrolls.
pub const ROWS: f32 = 5.0;
/// The room over the list.
pub const MARGIN_TOP: f32 = 8.0;
/// The width of the meta column.
pub const META_W: f32 = 220.0;
/// The width of the end column when none is given.
pub const END_W: f32 = 260.0;

/// One item of a job, as the list needs it (`JobItem` of the demo's list).
pub trait Item {
    /// Its name.
    fn name(&self) -> &str;
    /// A quiet word after the name.
    fn meta(&self) -> Option<&str> {
        None
    }
    /// The item's end column holds buttons, at its end.
    fn buttons(&self) -> bool {
        false
    }
}

impl Item for types::JobItem {
    fn name(&self) -> &str {
        &self.name
    }

    fn meta(&self) -> Option<&str> {
        self.meta.as_deref()
    }
}

/// The `end` slot: draws the end column of one item, given the item and its index.
type End<'a, T> = Box<dyn FnMut(&mut egui::Ui, &T, usize) + 'a>;

/// The job card's item list (`UiJobList`).
#[must_use]
pub struct JobList<'a, T: Item> {
    items: &'a [T],
    cur: usize,
    label: String,
    end_width: Track,
    end: Option<End<'a, T>>,
}

impl<'a, T: Item> JobList<'a, T> {
    /// The list of `items`, of which the one at `cur` runs; `label` names the list for a screen reader.
    pub fn new(items: &'a [T], cur: usize, label: impl Into<String>) -> Self {
        Self {
            items,
            cur,
            label: label.into(),
            end_width: Track::Px(END_W),
            end: None,
        }
    }

    /// `endWidth`: the width of the end column (260 px).
    pub fn end_width(mut self, end_width: Track) -> Self {
        self.end_width = end_width;
        self
    }

    /// The `end` slot: a status, a bar or the row's buttons, for each item.
    pub fn end(mut self, slot: impl FnMut(&mut egui::Ui, &T, usize) + 'a) -> Self {
        self.end = Some(Box::new(slot));
        self
    }

    /// Draws the list and returns the response of its room.
    pub fn show(mut self, ui: &mut egui::Ui) -> egui::Response {
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Group)
            .accessibility_label(self.label.clone());
        ui.scope_builder(builder, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add_space(MARGIN_TOP);
            // The list follows the running item whenever a new one starts.
            let key = ui.scope_id().with("cur");
            let follow = state::get::<usize>(ui.ctx(), key) != Some(self.cur);
            state::set(ui.ctx(), key, self.cur);
            egui::ScrollArea::vertical()
                .id_salt(ui.next_auto_id())
                .max_height(ROWS * ROW_H)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    context::in_place(ui, Place::Jobs, |ui| {
                        for (i, item) in self.items.iter().enumerate() {
                            let mut row = Row::new()
                                .name(item.name())
                                .meta([item.meta().unwrap_or_default()])
                                .mw([Track::Px(META_W)])
                                .bar(true)
                                .bw(self.end_width)
                                .bar_end(item.buttons())
                                .last(i + 1 == self.items.len());
                            if i == self.cur {
                                row = row.cls(Cls::Jnow);
                            }
                            if let Some(end) = self.end.as_mut() {
                                row = row.bar_slot(|ui| end(ui, item, i));
                            }
                            let rect = row.show(ui).response.rect;
                            if follow && i == self.cur {
                                // One row stays in sight over the running one.
                                let from = rect.translate(egui::vec2(0.0, -rect.height()));
                                ui.scroll_to_rect(from, Some(egui::Align::TOP));
                            }
                        }
                    });
                });
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Files";
    DEMO_FILE = "Texture pack, part";
    DEMO_SIZE = "MB";
    DEMO_DONE = "Downloaded";
    DEMO_NOW = "Downloading";
    DEMO_QUEUED = "Queued";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::status::{Kind, Status};
    let files: Vec<types::JobItem> = (1..=12)
        .map(|n| types::JobItem {
            name: format!("{DEMO_FILE} {n}"),
            meta: Some(format!("{} {DEMO_SIZE}", 40 * n)),
        })
        .collect();
    JobList::new(&files, 6, DEMO_LABEL)
        .end(|ui, _, index| {
            let (kind, label) = match index.cmp(&6) {
                std::cmp::Ordering::Less => (Kind::Ok, DEMO_DONE),
                std::cmp::Ordering::Equal => (Kind::Dling, DEMO_NOW),
                std::cmp::Ordering::Greater => (Kind::Wait, DEMO_QUEUED),
            };
            Status::new().kind(kind).label(label).show(ui);
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens;
    use egui_kittest::kittest::Queryable;

    struct File {
        name: String,
        buttons: bool,
    }

    impl Item for File {
        fn name(&self) -> &str {
            &self.name
        }

        fn buttons(&self) -> bool {
            self.buttons
        }
    }

    fn files(count: usize) -> Vec<types::JobItem> {
        (0..count)
            .map(|n| types::JobItem {
                name: format!("File {n}"),
                meta: (n % 2 == 0).then(|| format!("{n} MB")),
            })
            .collect()
    }

    #[test]
    fn a_job_item_gives_its_name_and_meta_and_no_buttons() {
        let item = &files(1)[0];
        assert_eq!(
            (item.name(), item.meta(), item.buttons()),
            ("File 0", Some("0 MB"), false)
        );
        let own = File {
            name: "Own".to_owned(),
            buttons: true,
        };
        assert_eq!((own.name(), own.meta(), own.buttons()), ("Own", None, true));
    }

    #[test]
    fn the_list_is_named_shows_five_rows_and_gives_each_item_its_end_column() {
        let items = files(12);
        let mut seen = Vec::new();
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut ends = Vec::new();
            let list = JobList::new(&items, 0, "Files")
                .end(|ui, item, index| {
                    ends.push((item.name.clone(), index, context::place(ui)));
                    ui.label(format!("End {index}"));
                })
                .show(ui);
            seen = vec![(list.rect, ends)];
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Group, "Files")
                .is_some()
        );
        let row = h.get_by_role_and_label(egui::Role::Label, "File 0").rect();
        let meta = h.get_by_role_and_label(egui::Role::Label, "0 MB").rect();
        let end = h.get_by_label("End 0").rect();
        assert!(row.left() < meta.left() && meta.left() < end.left());
        testing::assert_close(end.left() - meta.left(), META_W + tokens::GAP_M);
        let c = tokens::Colors::of(theme::Display::default());
        assert_eq!(testing::text_colour(&h, "File 0"), Some(c.text));
        drop(h);
        let (rect, ends) = seen.pop().expect("drawn");
        testing::assert_close(rect.height(), MARGIN_TOP + ROWS * ROW_H);
        assert_eq!(ends.len(), 12, "every item, also those out of sight");
        assert_eq!(ends[3], ("File 3".to_owned(), 3, Some(Place::Row)));
    }

    #[test]
    fn the_list_scrolls_to_the_running_item_when_a_new_one_starts() {
        let items = files(30);
        let mut h = testing::harness_state(20_usize, |ui, cur| {
            JobList::new(&items, *cur, "Files").show(ui);
        });
        h.run_steps(40);
        let limit = 8.0 + MARGIN_TOP + ROWS * ROW_H;
        let running = h.get_by_role_and_label(egui::Role::Label, "File 20").rect();
        assert!(
            running.top() > 8.0 && running.bottom() <= limit + 1.0,
            "{running:?}"
        );
        *h.state_mut() = 2;
        h.run_steps(40);
        let running = h.get_by_role_and_label(egui::Role::Label, "File 2").rect();
        assert!(
            running.top() > 8.0 && running.bottom() <= limit + 1.0,
            "{running:?}"
        );
    }

    #[test]
    fn an_item_with_buttons_has_them_at_the_end_of_its_row_and_the_width_can_be_set() {
        let items = [
            File {
                name: "With buttons".to_owned(),
                buttons: true,
            },
            File {
                name: "Without".to_owned(),
                buttons: false,
            },
        ];
        let mut h = testing::harness(|ui| {
            JobList::new(&items, 1, "Files")
                .end_width(Track::Px(300.0))
                .end(|ui, _, index| {
                    ui.label(format!("End {index}"));
                })
                .show(ui);
        });
        h.run_steps(3);
        let at_end = h.get_by_label("End 0").rect();
        let at_start = h.get_by_label("End 1").rect();
        let right = testing::SIZE[0] - 8.0 - tokens::GAP_M;
        testing::assert_close(at_end.right(), right);
        testing::assert_close(at_start.left(), right - 300.0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
