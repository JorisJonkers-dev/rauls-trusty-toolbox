// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiFilterBar.vue`: the filter bar: search, filter chips, drop-down filters and the count, in that
//! order. It never sorts: sorting lives on the column header row. The list's state ([`ListState`]) is the page's
//! (the `v-model`).
//!
//! The search, the chips and the drop-downs size themselves for this bar: they are drawn in the place `fbar`, or
//! `fbar-compact`. The count stands at the right end of its line; in a compact bar, which does not wrap, it follows
//! the filters.

use super::chip::{self, Chip};
use super::context::{self, Place};
use super::search::Search;
use super::seg::{self, Seg};
use super::select::Select;
use super::state;
use super::tokens;
use super::types::ListState;
use eframe::egui::{self, Color32};

crate::texts!(TEXTS {
    SEARCH = "Search";
    FILTER = "Filter";
    RESULT = "result";
    OF = "of";
});

/// The room under the bar.
pub const MARGIN_BOTTOM: f32 = 14.0;

/// One drop-down filter (`sels`): what the state calls it, its name and its choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sel {
    /// The key of its value in [`ListState::x`].
    pub id: String,
    /// Its name for assistive technology.
    pub label: String,
    /// The choices: the value the state holds and the words that show.
    pub opts: Vec<(String, String)>,
}

impl Sel {
    /// A drop-down filter `id` named `label` with `opts`, each a value and its words.
    pub fn new<V: Into<String>, L: Into<String>>(
        id: impl Into<String>,
        label: impl Into<String>,
        opts: impl IntoIterator<Item = (V, L)>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            opts: opts
                .into_iter()
                .map(|(value, label)| (value.into(), label.into()))
                .collect(),
        }
    }

    /// The words of the choice the state holds, or of the first one.
    fn chosen(&self, s: &ListState) -> String {
        let held = s.x.get(&self.id);
        self.opts
            .iter()
            .find(|opt| Some(&opt.0) == held)
            .or(self.opts.first())
            .map_or_else(String::new, |opt| opt.1.clone())
    }

    /// The value of the choice that shows as `label`.
    fn value_of(&self, label: &str) -> Option<&String> {
        self.opts
            .iter()
            .find(|opt| opt.1 == label)
            .map(|opt| &opt.0)
    }
}

/// The words of the count: how many of `total` the list shows.
fn counted(shown: usize, total: usize, noun: &str) -> String {
    if shown == total {
        let plural = if total == 1 { "" } else { "s" };
        format!("{total} {noun}{plural}")
    } else {
        format!("{shown} {OF} {total}")
    }
}

/// The filter bar (`UiFilterBar`).
#[derive(Debug)]
#[must_use]
pub struct FilterBar<'a> {
    s: &'a mut ListState,
    ph: String,
    label: String,
    chips: Option<Vec<seg::Opt>>,
    sels: Vec<Sel>,
    count: Option<(usize, usize)>,
    noun: String,
    search: bool,
    compact: bool,
}

impl<'a> FilterBar<'a> {
    /// A filter bar over the list's state `s` (the `v-model`).
    pub fn new(s: &'a mut ListState) -> Self {
        Self {
            s,
            ph: SEARCH.to_owned(),
            label: SEARCH.to_owned(),
            chips: None,
            sels: Vec::new(),
            count: None,
            noun: RESULT.to_owned(),
            search: true,
            compact: false,
        }
    }

    /// `ph`: the placeholder of the search; "Search" without one.
    pub fn ph(mut self, ph: impl Into<String>) -> Self {
        self.ph = ph.into();
        self
    }

    /// `label`: the name of the search for assistive technology; "Search" without one.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `chips`: the filter chips, each a value, its words and a count.
    pub fn chips(mut self, chips: impl IntoIterator<Item = seg::Opt>) -> Self {
        self.chips = Some(chips.into_iter().collect());
        self
    }

    /// `sels`: the drop-down filters.
    pub fn sels(mut self, sels: impl IntoIterator<Item = Sel>) -> Self {
        self.sels = sels.into_iter().collect();
        self
    }

    /// `count`: how many rows the list shows, and how many it has.
    pub fn count(mut self, shown: usize, total: usize) -> Self {
        self.count = Some((shown, total));
        self
    }

    /// `noun`: what one row is called in the count; "result" without one.
    pub fn noun(mut self, noun: impl Into<String>) -> Self {
        self.noun = noun.into();
        self
    }

    /// `search`: whether the bar has a search field; it has one unless told otherwise.
    pub fn search(mut self, search: bool) -> Self {
        self.search = search;
        self
    }

    /// `compact`: the bar stays one line and its parts take less room.
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// The parts of the bar in their line; returns whether the state moved.
    fn parts(self, ui: &mut egui::Ui) -> bool {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(tokens::GAP_L);
        let mut changed = false;
        if self.search {
            let field = Search::new(&mut self.s.q, self.label.clone()).ph(self.ph.clone());
            changed |= field.show(ui).changed();
        }
        if let Some(chips) = self.chips {
            changed |= Seg::new(&mut self.s.f, chips, FILTER).show(ui).changed();
        }
        for sel in &self.sels {
            let mut value = sel.chosen(self.s);
            let labels = sel.opts.iter().map(|opt| opt.1.clone());
            let picked = Select::new(&mut value, labels, sel.label.clone()).show(ui);
            if picked.changed()
                && let Some(to) = sel.value_of(&value)
            {
                self.s.x.insert(sel.id.clone(), to.clone());
                changed = true;
            }
        }
        if let Some((shown, total)) = self.count {
            let words = counted(shown, total, &self.noun);
            if !self.compact {
                // The count goes to the right end of its line: the room the chip needs is the chip's own sum.
                let font = tokens::semibold(ui, tokens::rem(chip::FONT_REM));
                let text = ui
                    .painter()
                    .layout_no_wrap(words.clone(), font, Color32::PLACEHOLDER);
                let width = (text.size().x + 2.0 * chip::PAD_X).max(chip::MIN_WIDTH);
                // What is left of this line: in a line that wraps the available width is the whole line.
                let free = ui.available_rect_before_wrap().width() - width - 1.0;
                if free > 0.0 {
                    ui.add_space(free);
                }
            }
            let response = Chip::n(words.clone()).show(ui);
            // A status is named by its label, where the chip's words are a value.
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_role(egui::accesskit::Role::Status);
                node.set_label(words);
            });
        }
        changed
    }

    /// Draws the bar and returns its response: `changed()` is the `v-model` update.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let (place, compact) = if self.compact {
            (Place::FbarCompact, true)
        } else {
            (Place::Fbar, false)
        };
        let whole = ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let changed = context::in_place(ui, place, |ui| {
                if compact {
                    ui.horizontal(|ui| self.parts(ui)).inner
                } else {
                    ui.horizontal_wrapped(|ui| self.parts(ui)).inner
                }
            });
            ui.allocate_exact_size(egui::vec2(0.0, MARGIN_BOTTOM), egui::Sense::hover());
            changed
        });
        let mut response = whole.response;
        if whole.inner {
            response.mark_changed();
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_PH = "Search the mods";
    DEMO_ALL = "All";
    DEMO_ON = "Enabled";
    DEMO_OFF = "Disabled";
    DEMO_CATEGORY = "Category";
    DEMO_ANY = "Any category";
    DEMO_ARMOUR = "Armour";
    DEMO_WEAPONS = "Weapons";
    DEMO_NOUN = "mod";
    DEMO_STATE = "The list shows";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("filter-bar-demo");
    let init = || ListState {
        f: "all".to_owned(),
        ..ListState::default()
    };
    state::with(ui, id, init, |ui, s| {
        let total = 42;
        let shown = match (s.f.as_str(), s.q.is_empty()) {
            ("all", true) => total,
            ("all", false) => 7,
            ("on", _) => 30,
            _ => 12,
        };
        let chips = || {
            [
                seg::Opt::new("all", DEMO_ALL).count(42),
                seg::Opt::new("on", DEMO_ON).count(30),
                seg::Opt::new("off", DEMO_OFF).count(12),
            ]
        };
        let sels = || {
            [Sel::new(
                "cat",
                DEMO_CATEGORY,
                [
                    ("", DEMO_ANY),
                    ("armour", DEMO_ARMOUR),
                    ("weapons", DEMO_WEAPONS),
                ],
            )]
        };
        FilterBar::new(s)
            .ph(DEMO_PH)
            .label(DEMO_PH)
            .chips(chips())
            .sels(sels())
            .count(shown, total)
            .noun(DEMO_NOUN)
            .show(ui);
        ui.push_id("compact", |ui| {
            FilterBar::new(s)
                .search(false)
                .sels(sels())
                .count(shown, total)
                .compact(true)
                .show(ui);
        });
        let category = s.x.get("cat").cloned().unwrap_or_default();
        ui.label(format!("{DEMO_STATE}: {} {} {category}", s.f, s.q));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::search;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    const SEARCH_ROLE: egui::Role = egui::Role::SearchInput;

    fn category() -> Sel {
        Sel::new(
            "cat",
            "Category",
            [
                ("", "Any category"),
                ("armour", "Armour"),
                ("weapons", "Weapons"),
            ],
        )
    }

    fn chips() -> [seg::Opt; 2] {
        [seg::Opt::new("all", "All"), seg::Opt::new("on", "Enabled")]
    }

    /// The state of the list and how often the bar said it changed.
    type Model = (ListState, u32);

    fn start() -> Model {
        let s = ListState {
            f: "all".to_owned(),
            ..ListState::default()
        };
        (s, 0)
    }

    fn page(ui: &mut egui::Ui, (s, changes): &mut Model) {
        let bar = FilterBar::new(s)
            .ph("Find a mod")
            .label("Search the mods")
            .chips(chips())
            .sels([category()])
            .count(3, 12)
            .noun("mod");
        if bar.show(ui).changed() {
            *changes += 1;
        }
    }

    #[test]
    fn the_count_says_how_many_show() {
        assert_eq!(counted(12, 12, "mod"), "12 mods");
        assert_eq!(counted(1, 1, "mod"), "1 mod");
        assert_eq!(counted(0, 0, "result"), "0 results");
        assert_eq!(counted(3, 12, "mod"), "3 of 12");
    }

    #[test]
    fn a_drop_down_shows_the_choice_the_state_holds_or_the_first() {
        let sel = category();
        let mut s = ListState::default();
        assert_eq!(sel.chosen(&s), "Any category");
        s.x.insert("cat".to_owned(), "weapons".to_owned());
        assert_eq!(sel.chosen(&s), "Weapons");
        s.x.insert("cat".to_owned(), "gone".to_owned());
        assert_eq!(sel.chosen(&s), "Any category");
        assert_eq!(sel.value_of("Armour").map(String::as_str), Some("armour"));
        assert_eq!(sel.value_of("Nothing"), None);
        let none = Sel::new("x", "Empty", Vec::<(String, String)>::new());
        assert_eq!(none.chosen(&s), "");
    }

    #[test]
    fn the_tree_has_the_search_the_chips_the_drop_downs_and_the_count_in_that_order() {
        let h = testing::harness_state((start(), 0.0_f32), |ui, (model, right)| {
            *right = ui.max_rect().right();
            page(ui, model);
        });
        let field = testing::node(&h, SEARCH_ROLE, "Search the mods").rect();
        let group = testing::node(&h, egui::Role::Group, "Filter").rect();
        let select = testing::node(&h, egui::Role::ComboBox, "Category").rect();
        let count = testing::node(&h, egui::Role::Status, "3 of 12").rect();
        // The input is the pill without its icon and its padding.
        assert!(field.width() > search::FBAR_MIN && field.width() < search::MAX_GROW);
        assert!(field.right() < group.left());
        assert!(group.right() < select.left());
        assert!(
            select.right() < count.left(),
            "{field:?} {group:?} {select:?} {count:?}"
        );
        assert!(group.left() - field.right() >= tokens::GAP_L);
        testing::assert_close(select.left() - group.right(), tokens::GAP_L);
        let right = h.state().1;
        assert!(
            (right - count.right()).abs() <= 2.0,
            "the count is at the right end: {count:?}"
        );
        assert!(select.width() < 190.0, "a drop-down of the bar: {select:?}");
    }

    #[test]
    fn typing_a_chip_and_a_drop_down_change_the_state() {
        let mut h = testing::harness_state(start(), page);
        h.get_by_role_and_label(SEARCH_ROLE, "Search the mods")
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(SEARCH_ROLE, "Search the mods")
            .type_text("armor");
        h.run_steps(2);
        assert_eq!(h.state().0.q, "armor");
        assert_eq!(h.state().1, 1);
        h.get_by_role_and_label(egui::Role::Button, "Enabled")
            .click();
        h.run_steps(3);
        assert_eq!(h.state().0.f, "on");
        assert_eq!(h.state().1, 2);
        h.get_by_role_and_label(egui::Role::ComboBox, "Category")
            .click();
        h.run_steps(4);
        h.get_by_role_and_label(egui::Role::ListBoxOption, "Weapons")
            .click();
        h.run_steps(3);
        assert_eq!(
            h.state().0.x.get("cat").map(String::as_str),
            Some("weapons")
        );
        assert_eq!(h.state().1, 3);
        let select = testing::node(&h, egui::Role::ComboBox, "Category");
        assert_eq!(select.accesskit_node().value().as_deref(), Some("Weapons"));
    }

    #[test]
    fn the_bar_leaves_room_under_it() {
        let h = testing::harness_state(None, |ui, bar| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut s = ListState::default();
            *bar = Some(FilterBar::new(&mut s).show(ui).rect);
            ui.label("Below");
        });
        let bar = h.state().expect("the bar was drawn");
        let below = h.get_by_label("Below").rect();
        testing::assert_close(bar.height(), tokens::H + MARGIN_BOTTOM);
        testing::assert_close(below.top(), bar.bottom());
        assert_eq!(h.query_all_by_role(SEARCH_ROLE).count(), 1);
        assert_eq!(h.query_all_by_role(egui::Role::Status).count(), 0);
        assert_eq!(h.query_all_by_role(egui::Role::Group).count(), 0);
    }

    #[test]
    fn a_bar_without_a_search_has_none() {
        let h = testing::harness(|ui| {
            let mut s = ListState::default();
            FilterBar::new(&mut s).search(false).count(5, 5).show(ui);
        });
        assert_eq!(h.query_all_by_role(SEARCH_ROLE).count(), 0);
        assert!(
            h.query_by_role_and_label(egui::Role::Status, "5 results")
                .is_some()
        );
    }

    #[test]
    fn in_a_compact_bar_the_count_follows_the_filters() {
        let h = testing::harness(|ui| {
            let mut s = ListState::default();
            FilterBar::new(&mut s)
                .chips(chips())
                .count(3, 12)
                .compact(true)
                .show(ui);
        });
        let group = testing::node(&h, egui::Role::Group, "Filter").rect();
        let count = testing::node(&h, egui::Role::Status, "3 of 12").rect();
        testing::assert_close(count.left() - group.right(), tokens::GAP_L);
    }

    #[test]
    fn the_demo_shows_its_state() {
        let mut h = testing::harness(demo);
        assert!(h.query_by_label("42 mods").is_some());
        h.get_by_role_and_label(egui::Role::Button, "Disabled 12")
            .click();
        h.run_steps(3);
        assert_eq!(h.query_all_by_label("12 of 42").count(), 2);
    }
}
