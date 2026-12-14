// SPDX-License-Identifier: GPL-3.0-only
//! Steps of start.feature after setup: the stability banner, Play and its checks, the profile menu, the search dialog,
//! Start setup again and the Collections link. Setup is finished by a preset state file before the window opens (the
//! wizard's own steps are in `start`), so these scenarios start on Home.

use super::super::world::World;
use super::quoted;
use cucumber::{given, then, when};
use eframe::egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase};
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::store::{AppState, Store};
use raul_ui_model::pages::setup::{Progress, Starting};
use raul_ui_model::profiles::{Profile, Profiles};

/// The four starting profiles of the Profile step, in the order of its cards.
const PROFILES: [&str; 4] = ["Vanilla+", "Beautiful", "Hardcore", "Empty"];

/// The banner of an untested setup, which the stability steps look for.
const UNTESTED: &str = "Not tested yet";

/// The text that every banner of Home's stability card carries; "hidden" means none of them is on screen.
const BANNERS: [&str; 4] = [
    UNTESTED,
    "Run stability test",
    "Revert to last stable",
    "Being tested",
];

/// The part of a feature text before its count: "Before you play: N warnings" is "Before you play:", since the count
/// on screen is a number the feature leaves open ("N", "NN %").
fn before_count(text: &str) -> &str {
    text.split(" N")
        .next()
        .unwrap_or(text)
        .split(" NN")
        .next()
        .unwrap_or(text)
}

/// The id of a starting profile, from its name.
fn id_of(name: &str) -> String {
    name.to_lowercase().replace('+', "plus")
}

/// Sets a preset in which setup is finished and `active` is the profile Home shows. The window opens on it.
fn finished_on(w: &mut World, active: &str) {
    assert!(
        w.window.is_none(),
        "the preset is set before the window opens"
    );
    assert!(
        PROFILES.contains(&active),
        "{active:?} is not a starting profile"
    );
    let list = PROFILES
        .iter()
        .map(|name| Profile {
            id: id_of(name),
            name: (*name).to_owned(),
            copied_from: None,
        })
        .collect();
    let mut state = AppState::default();
    state.shared.setup = Progress {
        started: true,
        finished: true,
        profile: Some(active.to_owned()),
        starting: Some(Starting::Beautiful),
        ..Progress::default()
    };
    state.shared.profiles = Some(Profiles::new(list, id_of(active)));
    w.preset = Some(state);
}

/// The state file the window of this world reads and writes.
fn state_of(w: &World) -> AppState {
    let path = w
        .scene
        .as_ref()
        .expect("the window is open")
        .path("state")
        .join("state.json");
    Store::at(path).load()
}

impl World {
    /// Turns the mouse wheel over the page down, far enough to reach its last section.
    fn scroll_to_bottom(&mut self) {
        self.settle_frames();
        let h = &mut self.win().harness;
        h.hover_at(eframe::egui::pos2(640.0, 400.0));
        for _ in 0..3 {
            h.event(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: eframe::egui::vec2(0.0, -4000.0),
                phase: TouchPhase::Move,
                source: MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            });
            h.run_steps(30);
        }
    }

    /// Lets the frames draw, without waiting for the window's jobs: for what is on screen while a job runs.
    fn frames_now(&mut self) {
        self.win().harness.run_steps(4);
    }

    /// Presses a key, then draws the frames it caused.
    fn key(&mut self, key: Key, modifiers: Modifiers) {
        self.settle_frames();
        let h = &mut self.win().harness;
        h.key_press_modifiers(modifiers, key);
        self.settle_frames();
    }

    /// Asserts none of the stability card's banners is on screen.
    fn no_banner(&mut self) {
        self.settle_frames();
        for text in BANNERS {
            assert!(
                self.win().harness.query_by_label_contains(text).is_none(),
                "the stability banner {text:?} is on screen"
            );
        }
    }
}

#[given("setup is finished")]
fn setup_finished(w: &mut World) {
    finished_on(w, "Hardcore");
}

#[given("Home is shown")]
fn home_shown(w: &mut World) {
    finished_on(w, "Hardcore");
    w.settle_frames();
}

#[given(regex = r#"^Home is shown for profile "(.*)"$"#)]
fn home_shown_for(w: &mut World, profile: String) {
    finished_on(w, &profile);
    w.settle_frames();
}

#[given(regex = r#"^Home shows "(.*)"$"#)]
fn home_shows(w: &mut World, text: String) {
    w.mod_on = true;
    finished_on(w, "Hardcore");
    w.shows(&text);
}

#[given(regex = r#"^Home shows the banner with "(.*)"$"#)]
fn home_shows_banner(w: &mut World, text: String) {
    // A setup with a Mod on has a setup to test, so the banner about an untested setup can show.
    w.mod_on = true;
    finished_on(w, "Hardcore");
    w.shows(&text);
}

#[given("Play is checking")]
fn play_is_checking(w: &mut World) {
    finished_on(w, "Hardcore");
    w.press("Play");
    w.frames_now();
    w.shows("Checking this profile");
}

#[given("Play shows its warnings")]
fn play_shows_warnings(w: &mut World) {
    finished_on(w, "Hardcore");
    w.press("Play");
    w.shows("Before you play");
}

#[when(regex = r#"^I press the "(.*)" chip$"#)]
fn press_chip(w: &mut World, label: String) {
    // The chip is named "Profile" and the active profile's name ("Profile Hardcore"); the bare word is a heading too.
    w.settle_frames();
    let h = &mut w.win().harness;
    let chip = h
        .query_all_by_label_contains(&label)
        .find(|n| {
            n.accesskit_node()
                .label()
                .is_some_and(|l| l.len() > label.len() && l.starts_with(&label))
        })
        .expect("the profile chip is on the top bar");
    chip.click();
    w.settle_frames();
}

#[when(regex = r#"^I press "(.*)" in the list of profiles$"#)]
fn press_in_profiles(w: &mut World, name: String) {
    w.press(&name);
}

#[when("I press Ctrl K")]
fn press_ctrl_k(w: &mut World) {
    w.key(Key::K, Modifiers::COMMAND);
}

#[when("I reload the page")]
fn reload_page(w: &mut World) {
    w.reload();
    w.settle_frames();
}

#[when(regex = r"^I go to Home$")]
fn go_home(w: &mut World) {
    w.press("Home");
}

#[when("the checks finish")]
fn checks_finish(w: &mut World) {
    w.settle_frames();
}

#[when(regex = r#"^I open Settings and expand "(.*)"$"#)]
fn open_settings(w: &mut World, section: String) {
    w.press("Settings");
    // The Advanced group is on the More tab of the page.
    w.settle_frames();
    let more = {
        let h = &w.win().harness;
        let tab = h
            .query_all_by_role_and_label(eframe::egui::accesskit::Role::Tab, "More")
            .next();
        tab.map(|t| t.click()).is_some()
    };
    if more {
        w.settle_frames();
    }
    // A section is open unless it is folded, and the last one sits below the page's fold: scroll to it first, and
    // press its header only when its content is still not there.
    w.scroll_to_bottom();
    if w.win()
        .harness
        .query_all_by_label_contains("Start setup again…")
        .next()
        .is_none()
    {
        w.press(&section);
        w.scroll_to_bottom();
    }
    w.shows("Start setup again…");
}

#[when(regex = r#"^I press "(.*)" and confirm "(.*)"$"#)]
fn press_and_confirm(w: &mut World, first: String, confirm: String) {
    w.press(&first);
    w.press(&confirm);
}

#[then(regex = r#"^the menu has the heading "(.*)"$"#)]
fn menu_heading(w: &mut World, heading: String) {
    // The menu sets its headings in capitals (the demo's small caps), so the text on screen is the upper-case one.
    w.shows(&heading.to_uppercase());
}

#[then(regex = r"^the menu offers (.+)$")]
fn menu_offers(w: &mut World, list: String) {
    for item in quoted(&list) {
        w.shows(&item);
    }
}

#[then(regex = r#"^the top bar shows the profile "(.*)"$"#)]
fn top_bar_profile(w: &mut World, name: String) {
    // The chip names the profile: "Profile" and its name.
    w.settle_frames();
    let chip = format!("Profile {name}");
    assert!(
        w.win().harness.query_by_label(&chip).is_some(),
        "the top bar does not show the chip {chip:?}"
    );
}

#[then(regex = r"^the search dialog is (shown|closed)$")]
fn search_dialog(w: &mut World, state: String) {
    // The palette's search field is the one text field the open palette has; its name is the field's hint.
    const FIELD: &str = "Pages, actions, profiles, mods";
    if state == "shown" {
        w.shows(FIELD);
    } else {
        w.hides(FIELD);
    }
}

#[then(regex = r#"^the dialog reads "(.*)"$"#)]
fn dialog_reads(w: &mut World, text: String) {
    w.shows(&text);
}

#[then("no toast is shown")]
fn no_toast(w: &mut World) {
    // A toast carries a dismiss button named "×", and no other control of the window does.
    w.settle_frames();
    assert!(
        w.win().harness.query_by_label("×").is_none(),
        "a toast is on screen"
    );
}

#[then("the setup is unchanged")]
fn setup_unchanged(w: &mut World) {
    w.hides("Start setup again?");
    assert!(
        state_of(w).shared.setup.finished,
        "the setup was finished before and still is"
    );
}

#[then(regex = r#"^the banner reads "(.*)" with "(.*)"$"#)]
fn banner_reads_with(w: &mut World, text: String, button: String) {
    w.shows(before_count(&text));
    w.shows(&button);
}

#[then("the banner is hidden")]
fn banner_hidden(w: &mut World) {
    w.no_banner();
}

#[then("the banner is still hidden")]
fn banner_still_hidden(w: &mut World) {
    w.no_banner();
}

#[then(regex = r#"^the toast reads "(.*)"$"#)]
fn toast_reads(w: &mut World, text: String) {
    w.shows(&text);
}

#[then(regex = r#"^the card reads "(.*)"$"#)]
fn card_reads(w: &mut World, text: String) {
    w.shows(before_count(&text));
}

#[then(regex = r#"^the card has the button "(.*)"$"#)]
fn card_has_button(w: &mut World, label: String) {
    w.shows(&label);
}

#[then(regex = r#"^the top bar shows "(.*)"$"#)]
fn top_bar_shows(w: &mut World, label: String) {
    w.shows(&label);
}

#[then(regex = r#"^the page does not show "(.*)"$"#)]
fn page_does_not_show(w: &mut World, text: String) {
    w.hides(&text);
}

#[then(regex = r"^Home is shown normally$")]
fn home_normal(w: &mut World) {
    w.settle_frames();
    w.shows("Play");
}

#[then(regex = r"^the (Collections|Stability tests) page is shown$")]
fn page_is_shown(w: &mut World, page: String) {
    w.shows(&page);
}

/// Home is the page with the status card, which shows when the profile was last played.
#[then("the Home page is shown")]
fn home_page_shown(w: &mut World) {
    w.shows("Last played");
}

#[then(regex = r#"^the Collections page is shown with the profile "(.*)"$"#)]
fn collections_with_profile(w: &mut World, profile: String) {
    w.shows("Collections");
    w.shows(&profile);
}

#[then(regex = r#"^the Checks row "(.*)" reads "(.*)"$"#)]
fn checks_row_reads(w: &mut World, row: String, text: String) {
    w.shows(&row);
    w.shows(&text);
}

#[then(regex = r#"^the status reads "(.*)"$"#)]
fn status_reads(w: &mut World, text: String) {
    w.shows(&text);
}

#[then(regex = r#"^the (?:top button|footer) reads "(.*)"$"#)]
fn top_button_reads(w: &mut World, text: String) {
    w.shows(&text);
}
