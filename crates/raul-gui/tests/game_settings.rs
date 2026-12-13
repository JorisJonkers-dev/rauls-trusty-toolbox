// SPDX-License-Identifier: GPL-3.0-only
//! The Game settings page: a change waits in the unsaved bar and is written once, into every Profile, when Save changes
//! is pressed; Discard puts the saved set back; Borderless and the display choice are disabled until their keys are
//! verified; the match row offers the numbers and no result. The game files are answered by a fake command.

use raul_testkit as _;

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_core::game_settings::Values;
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_service::{Exec, Output};
use std::sync::Mutex;
use std::time::Duration;

/// Records every command line and answers with the options it was given, or the defaults.
#[derive(Default)]
struct Game {
    calls: Mutex<Vec<Vec<String>>>,
}

impl Exec for Game {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        self.calls.lock().unwrap().push(args.to_vec());
        let doc = serde_json::json!({
            "contract": "raul-game",
            "version": 1,
            "profile": "Default",
            "settings": Values::default(),
            "changed": true,
            "profiles": [],
            "error": null,
        });
        Ok(Output {
            code: Some(0),
            stdout: doc.to_string(),
            stderr: String::new(),
        })
    }
}

impl Game {
    /// The command lines that wrote the game files.
    fn writes(&self) -> Vec<Vec<String>> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.get(..2) == Some(&["game".to_owned(), "set".to_owned()][..]))
            .cloned()
            .collect()
    }
}

fn open(name: &str, game: std::sync::Arc<Game>) -> Harness<'static, App> {
    open_sized(name, game, [1280.0, 1000.0])
}

/// [`open`] in a window of `size`: one tall enough for every control of the page, so a click reaches each.
fn open_sized(name: &str, game: std::sync::Arc<Game>, size: [f32; 2]) -> Harness<'static, App> {
    let fixture = pages::fixtures()
        .into_iter()
        .find(|f| {
            f.name == name
                && f.page.view()
                    == raul_ui_model::pages::View::Page(raul_ui_model::pages::PageId::GameSettings)
        })
        .unwrap_or_else(|| panic!("no fixture {name}"));
    let app = App::fixture(
        fixture,
        Jobs::new(game).scripted(&["game-show", "game-set"]),
    );
    Harness::builder().with_size(size).build_eframe(|cc| {
        raul_gui::set_up(&cc.egui_ctx);
        app
    })
}

/// Lets the frames and the jobs settle, as a person waiting for the page would.
fn settle(h: &mut Harness<'static, App>) {
    for _ in 0..6 {
        h.run_steps(8);
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(10)));
    }
    h.run_steps(8);
}

#[test]
fn the_page_shows_the_five_cards_and_the_seventeen_options() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("options", game.clone());
    settle(&mut h);
    assert!(
        h.query_all_by_label("Display").count() > 0,
        "the Display card and row are shown"
    );
    for label in [
        "Resolution",
        "Window mode",
        "Frame rate limit",
        "V-sync",
        "Upscaling",
        "Look",
        "Shadow distance",
        "Texture filtering",
        "Field of view",
        "Subtitles",
        "Master volume",
        "Music",
        "Mouse sensitivity",
        "Mouse acceleration",
        "Vertical = horizontal",
        "Invert mouse Y",
        "Match sensitivity from",
    ] {
        assert!(
            h.query_all_by_label(label).next().is_some(),
            "{label} is shown"
        );
    }
    assert!(h.query_by_label("17 options").is_some());
    assert!(
        h.query_by_label("Unsaved settings").is_none(),
        "no bar before a change"
    );
    assert!(
        game.writes().is_empty(),
        "nothing is written by opening the page"
    );
}

#[test]
fn a_change_waits_in_the_unsaved_bar_and_is_written_once_for_every_profile() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("options", game.clone());
    settle(&mut h);
    h.get_by_role_and_label(egui::Role::Switch, "V-sync")
        .click();
    settle(&mut h);
    assert!(
        h.query_by_label("Unsaved settings").is_some(),
        "the bar shows the change"
    );
    assert!(
        game.writes().is_empty(),
        "a change is not written until Save changes"
    );
    h.get_by_label("Save changes").click();
    settle(&mut h);
    let writes = game.writes();
    assert_eq!(writes.len(), 1, "{writes:?}");
    assert!(writes[0].iter().any(|w| w == "--all-profiles"));
    assert!(writes[0].iter().any(|w| w == "--values"));
    assert!(
        h.query_by_label("Game settings saved for every profile.")
            .is_some()
    );
    assert!(
        h.query_by_label("Unsaved settings").is_none(),
        "the bar goes after saving"
    );
}

#[test]
fn discard_puts_the_saved_set_back_without_writing() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("unsaved-bar", game.clone());
    settle(&mut h);
    assert!(h.query_by_label("Unsaved settings").is_some());
    h.get_by_label("Discard").click();
    settle(&mut h);
    assert!(h.query_by_label("Unsaved settings").is_none());
    assert_eq!(game.writes().len(), 0);
}

#[test]
fn borderless_and_the_display_choice_cannot_be_chosen_yet() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("options", game.clone());
    settle(&mut h);
    h.get_by_label("Borderless").click();
    settle(&mut h);
    assert!(
        h.query_by_label("Unsaved settings").is_none(),
        "Borderless is disabled"
    );
    assert!(
        h.query_all_by_label("Display").next().is_some(),
        "the display choice is shown, disabled"
    );
}

#[test]
fn the_custom_frame_cap_field_shows_with_its_unit() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("custom-frame-cap", game.clone());
    settle(&mut h);
    assert!(h.query_by_label("fps").is_some());
    assert!(h.query_by_label("Unsaved settings").is_none());
}

#[test]
fn the_match_row_offers_the_numbers_and_no_result() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("match-sensitivity", game.clone());
    settle(&mut h);
    assert!(
        h.query_by_label("Matching needs a measured New Vegas value")
            .is_some()
    );
    assert!(h.query_by_label_contains("cm per 360").is_none());
    assert!(h.query_all_by_label("Mouse DPI").next().is_some());
}

#[test]
fn an_option_row_folds_open_and_hands_its_value_to_the_ini_file() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("options", game.clone());
    settle(&mut h);
    h.get_by_role_and_label(egui::Role::Button, "Shadow distance")
        .click();
    settle(&mut h);
    h.get_by_role_and_label(egui::Role::Switch, "Edit in the INI file instead")
        .click();
    settle(&mut h);
    assert!(
        h.query_by_label("Edited in INI").is_some(),
        "the row says it is edited in the INI"
    );
    h.get_by_label("Open in INI").click();
    settle(&mut h);
    assert!(
        h.query_by_label("Game files").is_some(),
        "Open in INI shows the game files"
    );
    assert_eq!(
        game.writes().len(),
        0,
        "a hand edit is a draft until Save changes"
    );
}

#[test]
fn an_ini_line_edited_by_hand_is_a_draft_until_saved() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("ini-line", game.clone());
    settle(&mut h);
    h.get_by_label("fShadowDistance").click();
    h.get_by_label("fShadowDistance").type_text("0");
    settle(&mut h);
    assert!(
        h.query_by_label("Unsaved settings").is_some(),
        "the edited line waits in the bar"
    );
    assert_eq!(game.writes().len(), 0);
}

#[test]
fn handing_an_option_back_asks_first_and_use_slider_gives_it_to_the_page() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("edit-in-ini", game.clone());
    settle(&mut h);
    h.get_by_role_and_label(egui::Role::Switch, "Edit in the INI file instead")
        .click();
    settle(&mut h);
    assert!(
        h.query_by_label("Go back to the slider?").is_some(),
        "the hand-off asks first"
    );
    h.get_by_label("Use slider").click();
    settle(&mut h);
    assert!(
        h.query_by_label("Edited in INI").is_none(),
        "the slider has the option again"
    );
}

#[test]
fn the_choice_controls_write_the_draft() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("options", game.clone());
    settle(&mut h);
    for label in ["Windowed", "FSR", "Modern", "16x"] {
        h.get_by_label(label).click();
        settle(&mut h);
    }
    assert!(h.query_by_label("Unsaved settings").is_some());
    assert_eq!(game.writes().len(), 0);
}

#[test]
fn the_switches_and_sliders_write_the_draft() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open_sized("options", game.clone(), [1280.0, 2000.0]);
    settle(&mut h);
    for label in [
        "Music",
        "Subtitles",
        "Mouse acceleration",
        "Invert mouse Y",
        "Vertical = horizontal",
    ] {
        h.get_by_role_and_label(egui::Role::Switch, label).click();
        settle(&mut h);
    }
    for label in [
        "Master volume",
        "Field of view",
        "Shadow distance",
        "Mouse sensitivity",
    ] {
        h.get_by_role_and_label(egui::Role::Slider, label).click();
        settle(&mut h);
    }
    assert!(h.query_by_label("Unsaved settings").is_some());
}

#[test]
fn the_resolution_and_the_frame_rate_lists_write_the_draft() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("options", game.clone());
    settle(&mut h);
    h.get_by_role_and_label(egui::Role::ComboBox, "Resolution")
        .click();
    settle(&mut h);
    h.get_by_label("2560 × 1440").click();
    settle(&mut h);
    assert!(h.query_by_label("Unsaved settings").is_some());
    h.get_by_role_and_label(egui::Role::ComboBox, "Frame rate limit")
        .click();
    settle(&mut h);
    h.get_by_label("Custom…").click();
    settle(&mut h);
    assert!(
        h.query_by_label("fps").is_some(),
        "Custom… shows the number field"
    );
}

#[test]
fn a_custom_frame_rate_outside_the_range_is_refused_inline() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("custom-frame-cap", game.clone());
    settle(&mut h);
    h.get_by_label("Frame rate limit in fps").click();
    h.get_by_label("Frame rate limit in fps").type_text("5");
    h.key_press(egui::Key::Enter);
    settle(&mut h);
    assert!(
        h.query_by_label("Use 20 to 500").is_some(),
        "a number out of range is refused"
    );
}

#[test]
fn the_ini_tab_edits_the_other_lines_and_opens_a_locked_option() {
    let game = std::sync::Arc::new(Game::default());
    let mut h = open("ini-files", game.clone());
    settle(&mut h);
    assert!(
        h.query_all_by_label("Set in Options").next().is_some(),
        "the lines Options sets are listed"
    );
    h.get_by_label("uGridsToLoad").click();
    h.get_by_label("uGridsToLoad").type_text("7");
    settle(&mut h);
    assert!(
        h.query_by_label("Unsaved settings").is_some(),
        "an other line waits in the bar"
    );
    h.get_all_by_label("Open option")
        .next()
        .expect("a locked line")
        .click();
    settle(&mut h);
    assert!(
        h.query_all_by_label("Resolution").next().is_some(),
        "Open option shows the Options tab"
    );
}
