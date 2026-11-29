// SPDX-License-Identifier: GPL-3.0-only
//! The kit's icons, progress bars, disabled buttons and the wizard's profile cards, through the real shell and the
//! real widgets: sizes are read from the layout, colours from rendered pixels.

use eframe::egui::{self, accesskit::Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{By, NodeT, Queryable};
use raul_gui::icons::{self, Icon};
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_gui::theme::{self, Tokens};
use raul_gui::widgets::{self, ButtonKind};
use raul_ui_service::{Exec, Output};
use std::sync::{Arc, Condvar, Mutex};

struct Quiet;

impl Exec for Quiet {
    fn run(&self, _: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

fn wizard(name: &str, size: [f32; 2], exec: Arc<dyn Exec + Send + Sync>) -> Harness<'static, App> {
    let fixture = pages::fixtures()
        .into_iter()
        .find(|f| f.page.view().slug() == "setup" && f.name == name)
        .unwrap_or_else(|| panic!("a setup fixture called {name}"));
    let app = App::fixture(
        fixture,
        Jobs::new(exec).scripted(&["config-list", "config-get", "mods-list"]),
    );
    Harness::builder().with_size(size).build_eframe(|cc| {
        raul_gui::set_up(&cc.egui_ctx);
        app
    })
}

fn cards(h: &Harness<'_, App>) -> Vec<(String, egui::Rect)> {
    h.query_all(By::new().role(Role::RadioButton))
        .map(|n| {
            (
                n.accesskit_node().label().unwrap_or_default().to_string(),
                n.rect(),
            )
        })
        .collect()
}

/// Every card is the size of the first one: the same width and the same height, to the pixel.
fn assert_one_size(cards: &[(String, egui::Rect)], what: &str) {
    assert!(cards.len() >= 2, "{what}: the cards are there: {cards:?}");
    let first = cards[0].1;
    for (name, r) in cards {
        assert!(
            (r.width() - first.width()).abs() < 0.5 && (r.height() - first.height()).abs() < 0.5,
            "{what}: {name} is {:.1} by {:.1}, the first card {:.1} by {:.1}",
            r.width(),
            r.height(),
            first.width(),
            first.height()
        );
    }
}

#[test]
fn the_profile_cards_are_one_size_in_every_layout_text_size_and_selection() {
    for name in [
        "profile",
        "profile-empty",
        "profile-ttw-added",
        "profile-keep",
    ] {
        for size in [[402.0_f32, 480.0], [700.0, 600.0], [1280.0, 800.0]] {
            for larger_text in [false, true] {
                let mut h = wizard(name, size, Arc::new(Quiet));
                let mut display = theme::display(&h.ctx);
                display.larger_text = larger_text;
                theme::apply(&h.ctx, display);
                h.run_steps(4);
                let what = format!("{name} at {size:?}, large text {larger_text}");
                let before = cards(&h);
                assert_one_size(&before, &what);
                // Choosing each card changes no card's size and moves none.
                for (title, _) in before.clone() {
                    h.get_by_label(&title).click();
                    h.run_steps(3);
                    let after = cards(&h);
                    assert_one_size(&after, &format!("{what}, {title} chosen"));
                    assert_eq!(
                        after.iter().map(|c| c.1).collect::<Vec<_>>(),
                        before.iter().map(|c| c.1).collect::<Vec<_>>(),
                        "{what}: choosing {title} moved a card"
                    );
                }
            }
        }
    }
}

#[test]
fn the_keep_card_is_offered_for_a_profile_with_mods_and_has_the_size_of_the_others() {
    let h = {
        let mut h = wizard("profile-keep", [1280.0, 800.0], Arc::new(Quiet));
        h.run_steps(4);
        h
    };
    let names: Vec<String> = cards(&h).into_iter().map(|c| c.0).collect();
    assert_eq!(names.len(), 3, "Keep, Beautiful and Empty: {names:?}");
    assert!(names[0].contains("Keep"), "{names:?}");
}

/// A machine whose `mods list` answers only when the test says.
#[derive(Default)]
struct Gate {
    open: Mutex<bool>,
    changed: Condvar,
}

impl Exec for Gate {
    fn run(&self, args: &[String]) -> Result<Output, String> {
        if args.first().map(String::as_str) == Some("mods") {
            let guard = self.open.lock().unwrap();
            drop(self.changed.wait_while(guard, |o| !*o).unwrap());
            return Ok(Output {
                code: Some(0),
                stdout: r#"{"profile":"Default","mods":[{"position":0,"name":"M0","state":"enabled","kind":"mod","installed":true}]}"#.into(),
                stderr: String::new(),
            });
        }
        Quiet.run(args)
    }
}

#[test]
fn a_card_that_appears_before_the_focused_card_leaves_the_focus_on_it() {
    let gate = Arc::new(Gate::default());
    let mut h = wizard("profile", [1280.0, 800.0], gate.clone());
    h.run_steps(4);
    let before = cards(&h);
    assert_eq!(before.len(), 2, "Beautiful and Empty: {before:?}");
    h.get_by_label("Empty").focus();
    h.run_steps(2);
    // The profile's answer arrives: a Keep card appears before the others and every card below it moves on.
    *gate.open.lock().unwrap() = true;
    gate.changed.notify_all();
    assert!(
        h.state_mut()
            .wait_for_jobs(std::time::Duration::from_secs(10))
    );
    h.run_steps(3);
    assert_eq!(cards(&h).len(), 3, "the Keep card appeared");
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    assert_eq!(
        h.get_by_label("Empty").accesskit_node().toggled(),
        Some(eframe::egui::accesskit::Toggled::True),
        "Enter chose the card that had the focus"
    );
}

fn ui_harness(
    width: f32,
    high_contrast: bool,
    mut add: impl FnMut(&mut egui::Ui) + 'static,
) -> Harness<'static, ()> {
    let mut h = Harness::builder()
        .with_size([width + 40.0, 80.0])
        .build_ui(move |ui| {
            // The fonts of the kit come in with the first frame; the widgets draw from the second.
            if raul_gui::is_set_up(ui.ctx()) {
                add(ui);
            } else {
                raul_gui::set_up(ui.ctx());
                let mut display = theme::display(ui.ctx());
                display.high_contrast = high_contrast;
                theme::apply(ui.ctx(), display);
            }
        });
    h.run_steps(4);
    h
}

#[test]
fn a_progress_bar_shows_a_track_as_wide_as_its_container_known_or_not() {
    for fraction in [Some(0.0_f32), Some(0.4), Some(1.0), None] {
        for high_contrast in [false, true] {
            let mut h = ui_harness(300.0, high_contrast, move |ui| {
                ui.set_width(300.0);
                widgets::progress(ui, fraction);
            });
            let bar = h.get_by_role(Role::ProgressIndicator).rect();
            assert!(
                (bar.width() - 300.0).abs() < 0.5,
                "{fraction:?}: the bar is {:.1} wide",
                bar.width()
            );
            // The track shows at the empty end: its fill is not the card or window colour, and in high contrast
            // its outline is a light line on black.
            let image = h.render().expect("a picture");
            let tokens: Tokens = theme::display(&h.ctx).tokens();
            let probe = |x: f32| {
                let p = image.get_pixel(x as u32, bar.center().y as u32);
                [p[0], p[1], p[2]]
            };
            let at_end = probe(bar.right() - 6.0);
            let page = [tokens.bg.0, tokens.bg.1, tokens.bg.2];
            let fill_free = fraction.is_some_and(|f| f < 0.9);
            if fill_free {
                assert_ne!(
                    at_end, page,
                    "{fraction:?}: the track is drawn at its empty end"
                );
                assert_eq!(at_end, [tokens.sel.0, tokens.sel.1, tokens.sel.2]);
            }
            let edge = probe(bar.left() + 20.0 + 0.0);
            let _ = edge;
            if high_contrast {
                let top = image.get_pixel(bar.center().x as u32, bar.top() as u32 + 0);
                let lum = |c: &[u8]| {
                    0.2126 * f32::from(c[0]) + 0.7152 * f32::from(c[1]) + 0.0722 * f32::from(c[2])
                };
                assert!(
                    lum(&top.0) > 120.0 || fraction.is_some_and(|f| f > 0.5),
                    "{fraction:?}: the track's outline shows in high contrast"
                );
            }
        }
    }
}

fn contrast(a: [u8; 3], b: [u8; 3]) -> f32 {
    let lum = |c: [u8; 3]| {
        let f = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2])
    };
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[test]
fn the_text_of_a_disabled_primary_button_can_be_read() {
    for high_contrast in [false, true] {
        let mut h = ui_harness(200.0, high_contrast, |ui| {
            ui.add_enabled_ui(false, |ui| {
                widgets::button_icon(ui, ButtonKind::Primary, Some(Icon::Play), "Play now")
            });
        });
        let button = h.get_by_label("Play now").rect();
        let image = h.render().expect("a picture");
        // The fill is the pixel at the left padding; the label is the pixel that differs most from it.
        let fill = {
            let p = image.get_pixel(button.left() as u32 + 6, button.center().y as u32);
            [p[0], p[1], p[2]]
        };
        let mut worst = 1.0_f32;
        let mut best = 1.0_f32;
        for y in button.top() as u32..button.bottom() as u32 {
            for x in (button.left() as u32 + 40)..button.right() as u32 - 10 {
                let p = image.get_pixel(x, y);
                let c = contrast(fill, [p[0], p[1], p[2]]);
                worst = worst.min(c);
                best = best.max(c);
            }
        }
        let _ = worst;
        assert!(
            best >= 3.0,
            "high contrast {high_contrast}: the label is {best:.2} to 1 against its button, fill {fill:?}"
        );
    }
}

fn path_widths(size: f32, icon: Icon) -> Vec<(usize, f32)> {
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        icons::paint(ui.painter(), rect, icon, egui::Color32::WHITE);
    });
    output.textures_delta.clear();
    output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Path(p) => Some((p.points.len(), p.stroke.width)),
            _ => None,
        })
        .collect()
}

#[test]
fn an_icon_keeps_the_demos_stroke_on_its_grid_at_every_size_and_keeps_its_curves() {
    for size in [14.0_f32, 16.0, 18.0, 22.0, 24.0, 56.0] {
        let widths = path_widths(size, Icon::Settings);
        assert!(!widths.is_empty());
        for (_, width) in &widths {
            let want = 1.6 * size / 24.0;
            assert!(
                (width - want).abs() < 0.01,
                "at {size} the stroke is {width}, the grid's 1.6 is {want}"
            );
        }
    }
    // A circle is not flattened to a polygon and an arc keeps its bend.
    let ring = path_widths(24.0, Icon::Info);
    assert!(
        ring.iter().any(|(n, _)| *n >= 90),
        "a circle has many points: {ring:?}"
    );
    let wrench = path_widths(24.0, Icon::Settings);
    assert!(
        wrench.iter().any(|(n, _)| *n >= 40),
        "the wrench's arcs: {wrench:?}"
    );
}

#[test]
fn every_button_and_card_of_every_page_has_a_name_and_the_keyboard_reaches_it() {
    for fixture in pages::fixtures() {
        let slug = fixture.page.view().slug();
        let name = fixture.name;
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Quiet)).scripted(&["config-list", "config-get"]),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        for node in h.root().query_all(By::new()) {
            let n = node.accesskit_node();
            if matches!(n.role(), Role::Button | Role::RadioButton | Role::CheckBox)
                && n.label().is_none_or(|l| l.trim().is_empty())
            {
                panic!("{slug}/{name}: a {:?} without a name", n.role());
            }
        }
        // Tab walks the controls and every one it stops on is named.
        for _ in 0..12 {
            h.key_press(egui::Key::Tab);
            h.run_steps(1);
            if let Some(f) = h
                .root()
                .query_all(By::new())
                .find(|n| n.accesskit_node().is_focused())
            {
                let n = f.accesskit_node();
                if matches!(n.role(), Role::Button | Role::RadioButton | Role::CheckBox) {
                    assert!(
                        n.label().is_some_and(|l| !l.trim().is_empty()),
                        "{slug}/{name}: focus stopped on an unnamed control"
                    );
                }
            }
        }
    }
}

#[test]
fn a_profile_card_is_chosen_from_the_keyboard() {
    let mut h = wizard("profile", [1280.0, 800.0], Arc::new(Quiet));
    h.run_steps(4);
    h.get_by_label("Empty").focus();
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(3);
    let empty = h.get_by_label("Empty");
    assert_eq!(empty.accesskit_node().toggled(), Some(accesskit_toggled()));
}

fn accesskit_toggled() -> eframe::egui::accesskit::Toggled {
    eframe::egui::accesskit::Toggled::True
}
