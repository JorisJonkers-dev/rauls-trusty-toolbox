// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiMore.vue`: the overflow menu. The button opens `UiMenu` under it, aligned to its right edge; a
//! pick, Escape (the focus goes back to the button) or a press outside closes it.
//!
//! A pick reports the index of the item in `items`; the demo's `run()` of an item is the caller's to do. The place
//! the menu button sits in passes through to the button, except the page bar: there the button keeps its own size.

use super::button::{Button, Kind, Pop};
use super::context::{self, Place};
use super::menu::{Close, Menu};
use super::state;
use super::types::{IconName, MenuItem};
use eframe::egui;

/// What an overflow menu reports (`MoreOutput`).
#[derive(Debug)]
pub struct MoreOutput {
    /// The response of the button.
    pub response: egui::Response,
    /// `pick`: the index in `items` of the item that was picked.
    pub pick: Option<usize>,
}

/// The overflow menu (`UiMore`).
#[derive(Debug, Clone)]
#[must_use]
pub struct More<'a> {
    items: &'a [MenuItem],
    title: String,
    icon: IconName,
    k: Option<egui::Id>,
}

/// The place the button sits in, given the place of the overflow menu.
fn inner(outer: Option<Place>) -> Option<Place> {
    outer.filter(|&place| place != Place::Pbar)
}

impl<'a> More<'a> {
    /// An overflow menu with `items`; `title` names the button and the menu.
    pub fn new(items: &'a [MenuItem], title: impl Into<String>) -> Self {
        Self {
            items,
            title: title.into(),
            icon: IconName::More,
            k: None,
        }
    }

    /// `icon`: the icon of the button; the three dots without one.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// `k`: the id of the button, which a page can ask to focus.
    pub fn k(mut self, k: egui::Id) -> Self {
        self.k = Some(k);
        self
    }

    /// Draws the button (and its menu while it is open) and returns what it reports.
    pub fn show(self, ui: &mut egui::Ui) -> MoreOutput {
        let id = self.k.unwrap_or_else(|| ui.next_auto_id()).with("more");
        let mut open = state::get::<bool>(ui.ctx(), id).unwrap_or(false);
        let place = inner(context::place(ui));
        let mut pick = None;
        let response = context::in_place(ui, place, |ui| {
            let mut button = Button::new()
                .kind(Kind::Ghost)
                .icon(self.icon)
                .pop(Pop::Menu)
                .exp(open)
                .title(self.title.clone());
            if let Some(k) = self.k {
                button = button.k(k);
            }
            let response = button.show(ui);
            if response.clicked() {
                open = !open;
            }
            if open {
                let out = Menu::new(self.title.clone(), self.items)
                    .anchor(response.rect)
                    .show(ui);
                if out.pick.is_some() {
                    pick = out.pick;
                    open = false;
                }
                match out.close {
                    Some(Close::Escape) => {
                        open = false;
                        response.request_focus();
                    }
                    Some(Close::Tab | Close::Outside) => open = false,
                    None => {}
                }
            }
            response
        });
        state::set(ui.ctx(), id, open);
        MoreOutput { response, pick }
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "More actions";
    DEMO_OPEN = "Open the folder";
    DEMO_RENAME = "Rename";
    DEMO_DELETE = "Delete";
    DEMO_SORT = "Sort the list";
    DEMO_BY_NAME = "By name";
    DEMO_BY_DATE = "By date";
    DEMO_NONE = "Nothing picked yet";
    DEMO_PICKED = "Picked";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let items = [
        MenuItem::item(DEMO_OPEN).icon(IconName::Folder),
        MenuItem::item(DEMO_RENAME).icon(IconName::Edit),
        MenuItem::sep(),
        MenuItem::item(DEMO_DELETE)
            .icon(IconName::Trash)
            .danger(true),
    ];
    let id = ui.scope_id().with("more-demo");
    state::with(
        ui,
        id,
        || (None::<String>, true),
        |ui, (picked, name)| {
            let sort = [
                MenuItem::item(DEMO_BY_NAME).cur(*name),
                MenuItem::item(DEMO_BY_DATE).cur(!*name),
            ];
            ui.horizontal(|ui| {
                if let Some(n) = More::new(&items, DEMO_TITLE).show(ui).pick {
                    picked.clone_from(&items[n].label);
                }
                let out = More::new(&sort, DEMO_SORT).icon(IconName::Sliders).show(ui);
                if let Some(n) = out.pick {
                    *name = n == 0;
                    picked.clone_from(&sort[n].label);
                }
                match picked {
                    Some(label) => ui.label(format!("{DEMO_PICKED}: {label}")),
                    None => ui.label(DEMO_NONE),
                };
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui::accesskit::HasPopup;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn items() -> [MenuItem; 3] {
        [
            MenuItem::item("Open"),
            MenuItem::sep(),
            MenuItem::item("Delete").danger(true),
        ]
    }

    fn page(ui: &mut egui::Ui, picks: &mut Vec<usize>) {
        let items = items();
        if let Some(n) = More::new(&items, "More actions").show(ui).pick {
            picks.push(n);
        }
        ui.add_space(300.0);
        ui.label("Elsewhere");
    }

    fn expanded<S>(h: &egui_kittest::Harness<'_, S>) -> Option<bool> {
        testing::node(h, egui::Role::Button, "More actions")
            .accesskit_node()
            .data()
            .is_expanded()
    }

    #[test]
    fn the_page_bar_does_not_reach_the_button() {
        assert_eq!(inner(Some(Place::Pbar)), None);
        assert_eq!(inner(Some(Place::Row)), Some(Place::Row));
        assert_eq!(inner(None), None);
    }

    #[test]
    fn the_button_is_named_by_the_title_and_says_it_opens_a_menu() {
        let h = testing::harness_state(Vec::new(), page);
        let node = testing::node(&h, egui::Role::Button, "More actions");
        assert_eq!(
            node.accesskit_node().data().has_popup(),
            Some(HasPopup::Menu)
        );
        assert_eq!(expanded(&h), Some(false));
        testing::assert_close(node.rect().width(), node.rect().height());
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
    }

    #[test]
    fn a_click_opens_the_menu_under_the_button_and_a_pick_closes_it() {
        let mut h = testing::harness_state(Vec::new(), page);
        h.get_by_role_and_label(egui::Role::Button, "More actions")
            .click();
        h.run_steps(4);
        assert_eq!(expanded(&h), Some(true));
        let button = testing::node(&h, egui::Role::Button, "More actions").rect();
        let first = testing::node(&h, egui::Role::MenuItem, "Open").rect();
        assert!(first.top() >= button.bottom(), "{first:?} under {button:?}");
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 1);
        assert_eq!(h.query_all_by_role(egui::Role::MenuItem).count(), 2);
        h.get_by_role_and_label(egui::Role::MenuItem, "Delete")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), [2], "the index among all the lines");
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
        assert_eq!(expanded(&h), Some(false));
    }

    #[test]
    fn a_second_click_or_a_press_outside_closes_the_menu() {
        let mut h = testing::harness_state(Vec::new(), page);
        for outside in [false, true] {
            h.get_by_role_and_label(egui::Role::Button, "More actions")
                .click();
            h.run_steps(4);
            assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 1);
            if outside {
                h.get_by_label("Elsewhere").click();
            } else {
                h.get_by_role_and_label(egui::Role::Button, "More actions")
                    .click();
            }
            h.run_steps(3);
            assert_eq!(
                h.query_all_by_role(egui::Role::Menu).count(),
                0,
                "outside: {outside}"
            );
        }
        assert!(h.state().is_empty());
    }

    #[test]
    fn escape_closes_the_menu_and_gives_the_focus_back_to_the_button() {
        let mut h = testing::harness_state(Vec::new(), page);
        h.get_by_role_and_label(egui::Role::Button, "More actions")
            .click();
        h.run_steps(4);
        assert!(
            h.get_by_role_and_label(egui::Role::MenuItem, "Open")
                .is_focused(),
            "the menu takes the focus"
        );
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
        assert!(
            h.get_by_role_and_label(egui::Role::Button, "More actions")
                .is_focused()
        );
    }

    #[test]
    fn the_button_takes_the_id_and_the_icon_it_is_given() {
        let key = egui::Id::unique("the more button");
        let mut h = testing::harness(|ui| {
            let items = items();
            let out = More::new(&items, "Sort")
                .icon(IconName::Sliders)
                .k(key)
                .show(ui);
            assert_eq!(out.response.id, key);
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Sort")
                .is_some()
        );
    }

    #[test]
    fn the_demo_draws_and_shows_a_pick() {
        let mut h = testing::harness(demo);
        assert!(h.query_by_label("Nothing picked yet").is_some());
        h.get_by_role_and_label(egui::Role::Button, "Sort the list")
            .click();
        h.run_steps(4);
        h.get_by_role_and_label(egui::Role::MenuItemRadio, "By date")
            .click();
        h.run_steps(3);
        assert!(h.query_by_label("Picked: By date").is_some());
    }
}
