// SPDX-License-Identifier: GPL-3.0-only
//! Steps of start.feature: the setup wizard (Welcome, Game and Storage here), Home, Play, the top bar and Start setup
//! again. The Engine, TTW and LOD steps are in `start_jobs.rs`, and Play, the banners and the rest in `start_after.rs`.

// Cucumber hands each step its quoted text as an owned String, so the step functions take it by value.
#![allow(clippy::needless_pass_by_value)]

use super::super::world::{Fixture, World};
use cucumber::{given, then, when};
use egui_kittest::kittest::{NodeT, Queryable};

impl World {
    /// Whether the wizard's Welcome page is on screen.
    fn on_welcome(&mut self) -> bool {
        self.shows_now("Let's get New Vegas ready.")
    }

    /// Whether the step bar marks the wizard's step `n` (1 is the Game step): the stepper's current step is the one that
    /// is `aria-current`.
    fn at_step(&mut self, n: u8) -> bool {
        const STEPS: [&str; 8] = [
            "Game", "Storage", "Engine", "TTW", "Profile", "Mods", "LOD", "Done",
        ];
        self.settle_frames();
        let name = STEPS[usize::from(n) - 1];
        let h = &self.win().harness;
        h.query_all_by_role_and_label(eframe::egui::accesskit::Role::Label, name)
            .any(|node| {
                node.accesskit_node().aria_current()
                    == Some(eframe::egui::accesskit::AriaCurrent::Step)
            })
    }

    /// Walks the wizard forward until its step `n` (1 is Game, 2 is Storage, and so on), pressing Start and then
    /// Next. Next is never disabled: the step's check (the game lookup, for Game) finishes in a job that is not always
    /// done at once, so Next is pressed again until the step moves on.
    pub fn wizard_to(&mut self, n: u8) {
        self.settle_frames();
        if self.on_welcome() {
            self.press("Start");
            self.settle_frames();
        }
        let mut step = 1;
        while step < n {
            let mut tries = 0;
            loop {
                self.press("Next");
                self.settle_frames();
                if self.at_step(step + 1) || tries >= 30 {
                    break;
                }
                tries += 1;
            }
            step += 1;
        }
        assert!(self.at_step(n), "the wizard is not on step {n}");
    }
}

/// The first scenario's Background: nothing is set up, so the window opens on the welcome step.
#[given("setup has not been finished")]
fn setup_not_finished(_w: &mut World) {}

#[given("I am on the Game step")]
fn on_game(w: &mut World) {
    w.wizard_to(1);
}

#[given("I am on the Game step with the game not found")]
fn on_game_not_found(w: &mut World) {
    w.situations.insert("Game folder missing".to_owned());
    w.wizard_to(1);
}

#[given("I am on the Storage step")]
fn on_storage(w: &mut World) {
    w.wizard_to(2);
}

/// Next is never disabled: a step that is not ready answers a press with its reason ("Required") and stays.
#[then(regex = r#"^pressing "Next" stays on the step and shows "([^"]*)"$"#)]
fn next_is_refused(w: &mut World, reason: String) {
    w.press("Next");
    w.shows(&reason);
}

#[then(regex = r#"^the Game row shows "(.*)" while searching$"#)]
fn game_row_while_searching(w: &mut World, text: String) {
    assert!(
        w.shows_now(&text),
        "the Game row does not show {text:?} while the lookup runs"
    );
}

#[when(regex = r#"^I press "Browse for the folder" and pick "([^"]*)"$"#)]
fn browse_and_pick(w: &mut World, what: String) {
    // The folder the person means: "Other folder…" opens the system dialog, which answers with it; the dialog then
    // shows it selected, and "Use this folder" is the step that uses it.
    let fixture = w.fixture();
    let path = match what.as_str() {
        "Downloads" => {
            let p = fixture.path("home/Downloads");
            std::fs::create_dir_all(&p).expect("the Downloads folder");
            p
        }
        "Steam library" => {
            let game = fixture.steam_game();
            if !game.exists() {
                Fixture::write_new_vegas(&game);
            }
            game
        }
        "USB stick" => {
            let usb = fixture.path("usb");
            std::fs::create_dir_all(&usb).expect("the USB stick folder");
            // A small stick: it has less than the 25 GB TTW needs.
            fixture.space.set(usb.clone(), 3_000_000_000);
            usb
        }
        other => panic!("no folder named {other:?} in this world"),
    };
    w.pick_next(path);
    w.press("Browse for the folder");
    w.press_other();
}

#[when(regex = r"^I press Escape$")]
fn press_escape(w: &mut World) {
    w.escape();
}

#[then(regex = r#"^the dialog "(.*)" is closed$"#)]
fn dialog_closed(w: &mut World, title: String) {
    w.hides(&title);
}

#[then(regex = r#"^the dialog "(.*)" is shown$"#)]
fn dialog_shown(w: &mut World, title: String) {
    w.shows(&title);
}

#[then("the Storage row shows the storage folder and the free space")]
fn storage_row(w: &mut World) {
    let folder = w.fixture().path("storage");
    w.shows(&folder.to_string_lossy());
    w.shows("free");
}

#[then(regex = r#"^no "(.*)" banner is shown$"#)]
fn no_banner(w: &mut World, title: String) {
    w.hides(&title);
}
