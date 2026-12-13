// SPDX-License-Identifier: GPL-3.0-only
//! `PageActs.vue`: the actions at the right end of a page bar, the way every page shows them: the one main button,
//! and every other action in the ⋮ menu.

use crate::ui::button::{Button, Kind};
use crate::ui::more::More;
use crate::ui::types::{IconName, MenuItem};
use eframe::egui;

crate::texts!(TEXTS {
    MORE = "More actions";
});

/// One action of the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    /// The words of the button or of the menu item.
    pub label: String,
    /// The icon of the main button, or of the menu item.
    pub icon: Option<IconName>,
    /// What it says on hover.
    pub title: Option<String>,
    /// It cannot be pressed now.
    pub dis: bool,
}

impl Act {
    /// An action called `label`.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            title: None,
            dis: false,
        }
    }

    /// The icon of the action.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// What it says on hover.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// It cannot be pressed now.
    #[must_use]
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }
}

/// What the person did in the actions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pressed {
    /// The main button was pressed.
    pub main: bool,
    /// The id of the main button, for what opens from it to give the focus back.
    pub main_id: Option<egui::Id>,
    /// The index in `rest` of the menu item that was picked.
    pub pick: Option<usize>,
}

/// Draws the main button and, when there are more actions, the menu with them. `focus_main` gives the main button
/// the keyboard focus (a dialog it opened has just closed).
pub fn show(ui: &mut egui::Ui, main: Option<&Act>, rest: &[Act], focus_main: bool) -> Pressed {
    let mut out = Pressed::default();
    if let Some(act) = main {
        let mut button = Button::new()
            .kind(Kind::Primary)
            .label(act.label.clone())
            .dis(act.dis);
        if let Some(icon) = act.icon {
            button = button.icon(icon);
        }
        if let Some(title) = &act.title {
            button = button.title(title.clone());
        }
        let response = button.show(ui);
        if focus_main {
            response.request_focus();
        }
        out.main_id = Some(response.id);
        out.main = response.clicked();
    }
    if !rest.is_empty() {
        let items: Vec<MenuItem> = rest
            .iter()
            .map(|act| {
                let mut item = MenuItem::item(act.label.clone()).dis(act.dis);
                if let Some(icon) = act.icon {
                    item = item.icon(icon);
                }
                if let Some(title) = &act.title {
                    item = item.title(title.clone());
                }
                item
            })
            .collect();
        out.pick = More::new(&items, MORE).show(ui).pick;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn bar(main: Option<Act>, rest: Vec<Act>) -> egui_kittest::Harness<'static, Pressed> {
        let mut h = testing::harness_state(Pressed::default(), move |ui, seen| {
            let out = show(ui, main.as_ref(), &rest, false);
            seen.main |= out.main;
            seen.pick = seen.pick.or(out.pick);
        });
        h.run_steps(2);
        h
    }

    #[test]
    fn the_main_button_reports_a_press_and_a_disabled_one_does_not() {
        let mut h = bar(Some(Act::new("Install mod…").icon(IconName::Plus)), vec![]);
        h.get_by_label("Install mod…").click();
        h.run_steps(2);
        assert!(h.state().main);
        let mut h = bar(Some(Act::new("Install mod…").dis(true)), vec![]);
        h.get_by_label("Install mod…").click();
        h.run_steps(2);
        assert!(!h.state().main);
    }

    #[test]
    fn the_other_actions_are_in_the_menu_and_a_pick_reports_its_index() {
        let mut h = bar(
            Some(Act::new("Install mod…")),
            vec![
                Act::new("Undo").title("Undo: Moved Flora"),
                Act::new("Other"),
            ],
        );
        assert!(h.query_by_label("Undo").is_none(), "closed menu");
        h.get_by_label(MORE).click();
        h.run_steps(3);
        h.get_by_label("Undo").click();
        h.run_steps(3);
        assert_eq!(h.state().pick, Some(0));
    }

    #[test]
    fn without_other_actions_there_is_no_menu() {
        let h = bar(Some(Act::new("Install mod…")), vec![]);
        assert!(h.query_by_label(MORE).is_none());
    }
}
