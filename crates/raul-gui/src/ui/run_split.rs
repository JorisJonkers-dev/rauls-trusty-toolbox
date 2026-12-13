// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiRunSplit.vue`: the Run button with its settings: one accent button in two halves. The left half
//! reports `run`; the caret opens the settings of the run (`items`) in `UiMenu`, like `UiMore`.
//!
//! A pick reports the index of the item in `items`; the demo's `run()` of an item is the caller's to do. The demo
//! pushes the button to the right end of its row (`margin-left: auto`) and keeps its width in the page bar: here the
//! parent places it, and a button never shrinks.

use super::button::{Button, Kind, Pop};
use super::context::{self, Place};
use super::menu::{Close, Menu};
use super::state;
use super::types::{IconName, MenuItem};
use eframe::egui;

crate::texts!(TEXTS {
    RUN = "Run";
    SETTINGS = "Settings of the run";
});

/// What a split run button reports (`RunSplitOutput`).
#[derive(Debug)]
pub struct RunSplitOutput {
    /// The response of the two halves together.
    pub response: egui::Response,
    /// `run`: the left half was pressed.
    pub run: bool,
    /// `pick`: the index in `items` of the setting that was picked.
    pub pick: Option<usize>,
}

/// The Run button with its settings (`UiRunSplit`).
#[derive(Debug, Clone)]
#[must_use]
pub struct RunSplit<'a> {
    items: &'a [MenuItem],
    label: String,
    icon: IconName,
    menu_title: String,
    dis: bool,
    busy: bool,
    title: Option<String>,
}

impl<'a> RunSplit<'a> {
    /// A split run button whose caret opens `items`.
    pub fn new(items: &'a [MenuItem]) -> Self {
        Self {
            items,
            label: RUN.to_owned(),
            icon: IconName::Play,
            menu_title: SETTINGS.to_owned(),
            dis: false,
            busy: false,
            title: None,
        }
    }

    /// `label`: the words of the left half; "Run" without one.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `icon`: the icon of the left half; the play triangle without one.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// `menuTitle`: the name of the caret and of its menu.
    pub fn menu_title(mut self, menu_title: impl Into<String>) -> Self {
        self.menu_title = menu_title.into();
        self
    }

    /// `dis`: the left half is disabled.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// `busy`: the run is going: the left half shows it and the caret is disabled.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// `title`: the tooltip of the left half.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Draws the two halves (and the menu while it is open) and returns what they report.
    pub fn show(self, ui: &mut egui::Ui) -> RunSplitOutput {
        let id = ui.next_auto_id().with("run-split");
        let mut open = !self.busy && state::get::<bool>(ui.ctx(), id).unwrap_or(false);
        let mut run = false;
        let mut pick = None;
        let response = context::in_place(ui, Place::Split, |ui| {
            let row = ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                let mut left = Button::new()
                    .kind(Kind::Primary)
                    .label(self.label.clone())
                    .icon(self.icon)
                    .dis(self.dis)
                    .busy(self.busy);
                if let Some(title) = &self.title {
                    left = left.title(title.clone());
                }
                run = left.show(ui).clicked();
                Button::new()
                    .kind(Kind::Primary)
                    .icon(IconName::Chevd)
                    .pop(Pop::Menu)
                    .exp(open)
                    .title(self.menu_title.clone())
                    .dis(self.busy)
                    .last(true)
                    .show(ui)
            });
            let caret = row.inner;
            if caret.clicked() {
                open = !open;
            }
            if open {
                let out = Menu::new(self.menu_title.clone(), self.items)
                    .anchor(row.response.rect)
                    .show(ui);
                if out.pick.is_some() {
                    pick = out.pick;
                    open = false;
                }
                match out.close {
                    Some(Close::Escape) => {
                        open = false;
                        caret.request_focus();
                    }
                    Some(Close::Tab | Close::Outside) => open = false,
                    None => {}
                }
            }
            row.response
        });
        state::set(ui.ctx(), id, open);
        RunSplitOutput {
            response,
            run,
            pick,
        }
    }
}

crate::texts!(DEMO {
    DEMO_WINDOWED = "Windowed";
    DEMO_FULL = "Full screen";
    DEMO_LOG = "Open the log";
    DEMO_BUILD = "Build";
    DEMO_BUILD_SETTINGS = "Settings of the build";
    DEMO_START = "Start";
    DEMO_NOT_READY = "Nothing to start yet";
    DEMO_RUNS = "Runs";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("run-split-demo");
    state::with(
        ui,
        id,
        || (0_u32, true),
        |ui, (runs, windowed)| {
            let items = [
                MenuItem::item(DEMO_WINDOWED).cur(*windowed),
                MenuItem::item(DEMO_FULL).cur(!*windowed),
                MenuItem::sep(),
                MenuItem::item(DEMO_LOG).icon(IconName::Term),
            ];
            ui.horizontal_wrapped(|ui| {
                let out = RunSplit::new(&items).show(ui);
                if out.run {
                    *runs += 1;
                }
                match out.pick {
                    Some(0) => *windowed = true,
                    Some(1) => *windowed = false,
                    _ => {}
                }
                ui.label(format!("{DEMO_RUNS}: {runs}"));
                RunSplit::new(&items)
                    .label(DEMO_BUILD)
                    .icon(IconName::Box)
                    .menu_title(DEMO_BUILD_SETTINGS)
                    .busy(true)
                    .show(ui);
                RunSplit::new(&items)
                    .label(DEMO_START)
                    .dis(true)
                    .title(DEMO_NOT_READY)
                    .show(ui);
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::menu;
    use crate::ui::testing;
    use egui::accesskit::HasPopup;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn items() -> [MenuItem; 2] {
        [MenuItem::item("Windowed"), MenuItem::item("Full screen")]
    }

    /// The runs and the picks the page got.
    type Seen = (u32, Vec<usize>);

    fn page(ui: &mut egui::Ui, (runs, picks): &mut Seen) {
        let items = items();
        let out = RunSplit::new(&items).show(ui);
        if out.run {
            *runs += 1;
        }
        picks.extend(out.pick);
        ui.add_space(300.0);
        ui.label("Elsewhere");
    }

    #[test]
    fn the_two_halves_touch_and_the_caret_says_it_opens_a_menu() {
        let h = testing::harness_state(Seen::default(), page);
        let run = testing::node(&h, egui::Role::Button, "Run");
        let caret = testing::node(&h, egui::Role::Button, "Settings of the run");
        testing::assert_close(run.rect().right(), caret.rect().left());
        testing::assert_close(run.rect().height(), caret.rect().height());
        let data = caret.accesskit_node();
        assert_eq!(data.data().has_popup(), Some(HasPopup::Menu));
        assert_eq!(data.data().is_expanded(), Some(false));
        assert_eq!(run.accesskit_node().data().has_popup(), None);
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
    }

    #[test]
    fn the_left_half_runs_and_opens_nothing() {
        let mut h = testing::harness_state(Seen::default(), page);
        h.get_by_role_and_label(egui::Role::Button, "Run").click();
        h.run_steps(3);
        assert_eq!(*h.state(), (1, Vec::new()));
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
    }

    #[test]
    fn the_caret_opens_the_settings_under_both_halves_and_a_pick_closes_them() {
        // Far enough from the left edge of the window for the menu to line up with the right edge of the button.
        let mut h = testing::harness_state(Seen::default(), |ui, seen| {
            ui.horizontal(|ui| {
                ui.add_space(400.0);
                ui.vertical(|ui| page(ui, seen));
            });
        });
        h.get_by_role_and_label(egui::Role::Button, "Settings of the run")
            .click();
        h.run_steps(4);
        let caret = testing::node(&h, egui::Role::Button, "Settings of the run");
        assert_eq!(caret.accesskit_node().data().is_expanded(), Some(true));
        let item = testing::node(&h, egui::Role::MenuItem, "Windowed").rect();
        assert!(item.top() >= caret.rect().bottom());
        assert!(
            (item.right() + menu::PAD - caret.rect().right()).abs() <= 1.0,
            "aligned to the right edge: {item:?}"
        );
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 1);
        h.get_by_role_and_label(egui::Role::MenuItem, "Full screen")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), (0, vec![1]));
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
    }

    #[test]
    fn a_second_click_or_a_press_outside_closes_the_settings() {
        let mut h = testing::harness_state(Seen::default(), page);
        for (role, close) in [
            (egui::Role::Button, "Settings of the run"),
            (egui::Role::Label, "Elsewhere"),
        ] {
            h.get_by_role_and_label(egui::Role::Button, "Settings of the run")
                .click();
            h.run_steps(4);
            assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 1);
            h.get_by_role_and_label(role, close).click();
            h.run_steps(3);
            assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0, "{close}");
        }
        assert_eq!(*h.state(), Seen::default());
    }

    #[test]
    fn escape_closes_the_settings_and_gives_the_focus_back_to_the_caret() {
        let mut h = testing::harness_state(Seen::default(), page);
        h.get_by_role_and_label(egui::Role::Button, "Settings of the run")
            .click();
        h.run_steps(4);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Menu).count(), 0);
        assert!(
            h.get_by_role_and_label(egui::Role::Button, "Settings of the run")
                .is_focused()
        );
    }

    #[test]
    fn a_busy_run_disables_both_halves_and_a_disabled_one_only_the_left() {
        let h = testing::harness(|ui| {
            let items = items();
            RunSplit::new(&items)
                .label("Build")
                .icon(IconName::Box)
                .menu_title("Settings of the build")
                .busy(true)
                .show(ui);
            RunSplit::new(&items).dis(true).title("Not yet").show(ui);
        });
        let off = |label: &str| {
            testing::node(&h, egui::Role::Button, label)
                .accesskit_node()
                .is_disabled()
        };
        assert!(off("Build") && off("Settings of the build"));
        assert!(off("Run") && !off("Settings of the run"));
    }

    #[test]
    fn the_demo_counts_the_runs() {
        let mut h = testing::harness(demo);
        assert!(h.query_by_label("Runs: 0").is_some());
        h.get_by_role_and_label(egui::Role::Button, "Run").click();
        h.run_steps(3);
        assert!(h.query_by_label("Runs: 1").is_some());
    }
}
