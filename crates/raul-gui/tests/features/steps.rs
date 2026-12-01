// SPDX-License-Identifier: GPL-3.0-only
//! The step definitions the feature files use. They drive the window through `egui_kittest` and check what is on
//! screen. Text is matched the way the feature writes it: a label containing the text, or a button with that label.

use super::world::World;
use cucumber::{given, then, when};
use egui_kittest::kittest::{NodeT, Queryable};

/// The quoted strings in a step's list, in order: `"Welcome", "Game"` gives `Welcome` and `Game`.
fn quoted(list: &str) -> Vec<String> {
    list.split('"')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, s)| s.to_owned())
        .collect()
}

impl World {
    /// Lets the window draw a few frames, so what the steps just did shows.
    fn settle(&mut self) {
        self.win().harness.run_steps(4);
    }

    /// Asserts a label or text on screen contains `text`.
    fn shows(&mut self, text: &str) {
        self.settle();
        assert!(
            self.win().harness.query_by_label_contains(text).is_some(),
            "the window does not show {text:?}"
        );
    }

    /// Asserts no label on screen contains `text`.
    fn hides(&mut self, text: &str) {
        self.settle();
        assert!(
            self.win().harness.query_by_label_contains(text).is_none(),
            "the window shows {text:?}, and it should not"
        );
    }

    /// Clicks the button or control labelled `label`.
    fn press(&mut self, label: &str) {
        self.settle();
        let h = &mut self.win().harness;
        if let Some(node) = h.query_by_label(label) {
            node.click();
        } else {
            h.get_by_label_contains(label).click();
        }
        self.settle();
    }

    /// Whether the button labelled `label` is disabled.
    fn disabled(&mut self, label: &str) -> bool {
        self.settle();
        self.win()
            .harness
            .get_by_label(label)
            .accesskit_node()
            .is_disabled()
    }
}

#[given("the demo is open with its state cleared")]
fn demo_open(w: &mut World) {
    w.open_fresh();
}

#[given("setup has not been finished")]
fn setup_not_finished(_w: &mut World) {
    // A fresh window has not finished setup: nothing to do.
}

#[then(regex = r#"^the header shows "(.*)"$"#)]
fn header_shows(w: &mut World, text: String) {
    w.shows(&text);
}

#[then(regex = r#"^the page shows "(.*)"$"#)]
fn page_shows(w: &mut World, text: String) {
    w.shows(&text);
}

#[then(regex = r#"^the step bar lists (.+)$"#)]
fn step_bar_lists(w: &mut World, list: String) {
    for step in quoted(&list) {
        w.shows(&step);
    }
}

#[then(regex = r#"^the only action is "(.*)"$"#)]
fn only_action_is(w: &mut World, label: String) {
    w.shows(&label);
    w.hides("Next");
}

#[when(regex = r#"^I press "(.*)"$"#)]
fn i_press(w: &mut World, label: String) {
    w.press(&label);
}

#[then(regex = r#"^the "(.*)" button is (enabled|disabled)$"#)]
fn button_state(w: &mut World, label: String, state: String) {
    let disabled = w.disabled(&label);
    assert_eq!(disabled, state == "disabled", "the {label:?} button is {state} wrongly");
}
