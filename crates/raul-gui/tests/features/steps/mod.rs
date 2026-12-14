// SPDX-License-Identifier: GPL-3.0-only
//! The step definitions. Each area of the features has a module here (`start`, and one more per feature file as they are
//! wired); the steps every area uses are in this file. A step drives the window through `egui_kittest` and checks what
//! is on screen, or what the real `raul` command line wrote, and never a private field of the app.

// Cucumber hands each step its quoted text as an owned String, so the step functions take it by value.
#![allow(clippy::needless_pass_by_value)]

pub mod start;
pub mod start_after;
pub mod start_jobs;

use super::world::World;
use cucumber::{given, then, when};
use egui_kittest::kittest::{NodeT, Queryable};

/// The quoted strings in a list, in order: `"Welcome", "Game"` gives `Welcome` and `Game`.
pub fn quoted(list: &str) -> Vec<String> {
    list.split('"')
        .enumerate()
        .filter(|(i, _)| i % 2 == 1)
        .map(|(_, s)| s.to_owned())
        .collect()
}

/// Whether the last frame painted text containing `needle`: the cards of a choice and the text under the sentence of an
/// inline notice are painted, not nodes of the accessibility tree.
fn painted<S>(h: &egui_kittest::Harness<'_, S>, needle: &str) -> bool {
    fn walk(shape: &eframe::egui::Shape, needle: &str) -> bool {
        match shape {
            eframe::egui::Shape::Text(t) => t.galley.text().contains(needle),
            eframe::egui::Shape::Vec(all) => all.iter().any(|s| walk(s, needle)),
            _ => false,
        }
    }
    h.output().shapes.iter().any(|c| walk(&c.shape, needle))
}

impl World {
    /// Asserts a label or text on screen contains `text`. A page shows what a job wrote a moment after the job ends
    /// (a file watcher, a toast), so the window is given a few seconds to show it.
    pub fn shows(&mut self, text: &str) {
        self.settle_frames();
        let start = std::time::Instant::now();
        loop {
            let h = &mut self.win().harness;
            h.run_steps(2);
            if h.query_all_by_label_contains(text).next().is_some() || painted(h, text) {
                return;
            }
            if start.elapsed() > std::time::Duration::from_secs(10) {
                let shown: Vec<String> = h
                    .query_all_by_label_contains("")
                    .filter_map(|n| {
                        n.accesskit_node()
                            .label()
                            .or_else(|| n.accesskit_node().value())
                    })
                    .take(80)
                    .collect();
                panic!("the window does not show {text:?}; it shows {shown:?}");
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Asserts no label on screen contains `text`.
    pub fn hides(&mut self, text: &str) {
        self.settle_frames();
        let h = &self.win().harness;
        assert!(
            h.query_all_by_label_contains(text).next().is_none() && !painted(h, text),
            "the window shows {text:?}, and it should not"
        );
    }

    /// Clicks the button or control labelled `label`: the one labelled exactly, else the first that contains it. When
    /// several have the label (a Find on each row), the last one on the page: the rows that a feature names come
    /// after the rows above them.
    pub fn press(&mut self, label: &str) {
        self.settle_frames();
        let h = &mut self.win().harness;
        // A button with that label first, the last one drawn: a label can appear on more than one node (a row and its
        // button, a button and its tooltip), and the control is the one drawn last.
        let button = eframe::egui::accesskit::Role::Button;
        let by_role: Vec<_> = h.query_all_by_role_and_label(button, label).collect();
        let exact: Vec<_> = h.query_all_by_label(label).collect();
        if let Some(node) = by_role.last().or(exact.last()) {
            // A step taller than the window has its buttons below the fold.
            if node.rect().bottom() > 770.0 {
                node.scroll_to_me();
                h.run_steps(12);
            }
            let by_role: Vec<_> = h.query_all_by_role_and_label(button, label).collect();
            let exact: Vec<_> = h.query_all_by_label(label).collect();
            by_role
                .last()
                .or(exact.last())
                .expect("still there")
                .click();
        } else {
            let contains: Vec<_> = h.query_all_by_label_contains(label).collect();
            assert!(
                !contains.is_empty(),
                "no button or control labelled {label:?}"
            );
            contains.last().expect("one").click();
        }
        self.win().harness.run_steps(1);
    }

    /// Whether a label on screen contains `text` now, with no waiting: for what a window shows while a job runs.
    pub fn shows_now(&mut self, text: &str) -> bool {
        self.win().harness.run_steps(1);
        let h = &self.win().harness;
        h.query_all_by_label_contains(text).next().is_some() || painted(h, text)
    }

    /// Makes the next folder dialog answer `path`, as if the person had chosen it.
    pub fn pick_next(&mut self, path: std::path::PathBuf) {
        use raul_gui::picker::{Picker, Reply, fake::Answers};
        self.win().harness.state_mut().shell_mut().picker =
            Picker::with(std::sync::Arc::new(Answers::new(Reply::Chosen(path))));
    }

    /// Presses the picker's "Other" row: "Other folder…", or "Other file…" in a file picker.
    pub fn press_other(&mut self) {
        self.settle_frames();
        let h = &mut self.win().harness;
        let label = if h.query_all_by_label("Other folder…").next().is_some() {
            "Other folder…"
        } else {
            "Other file…"
        };
        h.query_all_by_label(label)
            .next()
            .unwrap_or_else(|| panic!("the picker has no {label:?} row"))
            .click();
        self.settle_frames();
    }

    /// Presses Escape in the window.
    pub fn escape(&mut self) {
        self.win().harness.key_press(eframe::egui::Key::Escape);
        self.settle_frames();
    }

    /// Whether the button labelled `label` is disabled.
    pub fn disabled(&mut self, label: &str) -> bool {
        self.settle_frames();
        self.win()
            .harness
            .get_by_label(label)
            .accesskit_node()
            .is_disabled()
    }

    /// Draws frames and lets the window's jobs end, so what the last step did, and what the window started, shows.
    /// A TTW install held at its line (see `start_jobs`) is not waited for: it ends when the feature lets it.
    pub fn settle_frames(&mut self) {
        for _ in 0..3 {
            if self.ttw_held() {
                self.win().harness.run_steps(4);
                continue;
            }
            let h = &mut self.win().harness;
            h.run_steps(4);
            assert!(
                h.state_mut()
                    .wait_for_jobs(std::time::Duration::from_secs(60))
            );
        }
        self.win().harness.run_steps(4);
    }

    /// Whether the TTW install stands at its held line.
    pub fn ttw_held(&self) -> bool {
        self.ttw_hold.as_ref().is_some_and(|h| h.is_parked())
    }
}

#[given("the demo is open with its state cleared")]
fn demo_open(_w: &mut World) {
    // The window opens at the first step that needs it, after the test situations are set.
}

#[given(regex = r#"^the test situation "(.*)" is on$"#)]
fn situation_on(w: &mut World, name: String) {
    w.situations.insert(name);
    // A window that is open has its world already: the next step opens it again on the situation.
    if w.window.is_some() {
        w.reopen();
    }
}

#[then(regex = r#"^the header shows "([^"]*)"$"#)]
fn header_shows(w: &mut World, text: String) {
    w.shows(&text);
}

/// The text a row of a page shows for a text the feature writes. The demo writes a Windows path of its own
/// (`C:\Users\Player\Downloads\...`); the app shows the path of the machine the test runs on, so the check is the
/// part of the path the demo and the app share: the folder and the file name.
pub fn file_text(text: &str) -> String {
    match text.strip_prefix(r"C:\Users\Player\") {
        Some(rest) => rest.replace('\\', "/"),
        None => text.to_owned(),
    }
}

/// `the Engine row reads "Not installed"`; a row can name several texts: `the row reads "Found" and "Install"`.
#[then(regex = r#"^(?:and )?(?:then )?the (.+) row (?:shows|reads) ("[^"]*"(?: and "[^"]*")*)$"#)]
fn row_shows(w: &mut World, row: String, texts: String) {
    drop(row);
    for text in quoted(&texts) {
        w.shows(&file_text(&text));
    }
}

#[then(regex = r#"^the banner (?:text )?reads "([^"]*)"$"#)]
fn banner_reads(w: &mut World, text: String) {
    w.shows(&text);
}

#[then(regex = r#"^the page shows "([^"]*)"$"#)]
fn page_shows(w: &mut World, text: String) {
    w.shows(&text);
}

#[then(regex = r"^the step bar lists (.+)$")]
fn step_bar_lists(w: &mut World, list: String) {
    for step in quoted(&list) {
        w.shows(&step);
    }
}

#[then(regex = r#"^the only action is "([^"]*)"$"#)]
fn only_action_is(w: &mut World, label: String) {
    w.shows(&label);
    w.hides("Next");
}

#[given(regex = r#"^I press "([^"]*)"$"#)]
#[when(regex = r#"^I press "([^"]*)"$"#)]
fn i_press(w: &mut World, label: String) {
    w.press(&label);
}

#[then(regex = r#"^the "(.*)" button is (enabled|disabled)$"#)]
fn button_state(w: &mut World, label: String, state: String) {
    let disabled = w.disabled(&label);
    assert_eq!(
        disabled,
        state == "disabled",
        "the {label:?} button is not {state}"
    );
}
