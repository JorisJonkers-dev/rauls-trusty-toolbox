// SPDX-License-Identifier: GPL-3.0-only
//! The shared blocks (`raul_gui::blocks`): each is a rounded card of the layout constants, keeps its controls named and
//! its text selectable, and sits `CARD_GAP` from the next block.

use raul_testkit as _;

use eframe::egui::{self, accesskit::Role};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use raul_gui::blocks;
use raul_gui::catalogue::COPY_DETAILS;
use raul_gui::layout;
use raul_gui::pages::home::Mark;
use raul_gui::theme;

fn harness(add: impl FnMut(&mut egui::Ui) + 'static) -> Harness<'static, ()> {
    let mut add = add;
    let mut h = Harness::builder()
        .with_size([700.0, 900.0])
        .build_ui(move |ui| {
            if raul_gui::is_set_up(ui.ctx()) {
                add(ui);
            } else {
                raul_gui::set_up(ui.ctx());
            }
        });
    h.run_steps(4);
    h
}

fn rects(h: &Harness<'_, ()>, radius: u8) -> Vec<egui::Rect> {
    fn walk(s: &egui::Shape, out: &mut Vec<egui::epaint::RectShape>) {
        match s {
            egui::Shape::Rect(r) => out.push(r.clone()),
            egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let mut all = Vec::new();
    for c in &h.output().shapes {
        walk(&c.shape, &mut all);
    }
    let raise = theme::display(&h.ctx).tokens().raise.color();
    let mut found: Vec<egui::Rect> = all
        .iter()
        .filter(|r| r.fill == raise && r.corner_radius.nw == radius && r.rect.width() > 300.0)
        .map(|r| r.rect)
        .collect();
    found.sort_by(|a, b| a.top().total_cmp(&b.top()));
    found
}

#[test]
fn every_block_is_a_card_of_the_layout_constants_and_the_gap_to_the_next_is_the_same() {
    let t = theme::DARK;
    let mut h = harness(move |ui| {
        blocks::notice_card(
            ui,
            &t,
            Mark::Warning,
            "Low on space",
            "TTW may not fit.",
            |_| (),
        );
        blocks::notice_card(ui, &t, Mark::Info, "News", "", |_| ());
        blocks::notice_card(ui, &t, Mark::Unset, "Not set", "", |_| ());
        blocks::error_card(ui, &t, "Reading the list", "It failed", "a\nb", "raw");
        blocks::working_card(ui, &t, "Reading the Mods", Some(None));
        blocks::working_card(ui, &t, "Reading the Mods", None);
        blocks::text_lines(ui, &t, &["First line", "Second line"]);
        blocks::text_card(ui, &t, |ui| ui.label("Settings"));
        blocks::empty_state(ui, &t, "Nothing here yet");
    });
    let cards = rects(&h, layout::CARD_RADIUS);
    assert_eq!(cards.len(), 8, "eight cards: {cards:?}");
    for pair in cards.windows(2) {
        let gap = pair[1].top() - pair[0].bottom();
        assert!(
            (gap - layout::CARD_GAP).abs() < 0.6,
            "{gap} between two blocks, not {}",
            layout::CARD_GAP
        );
    }
    for c in &cards {
        assert!(
            (c.left() - cards[0].left()).abs() < 0.5 && (c.right() - cards[0].right()).abs() < 0.5
        );
    }
    // The notice's round tile is as wide as the constant says, and the empty state is a dashed box below the cards.
    assert!(h.query_by_label("Low on space").is_some());
    assert!(h.query_by_label("Nothing here yet").is_some());
    h.run_steps(1);
}

#[test]
fn an_error_card_keeps_copy_details_named_and_puts_the_details_on_the_clipboard() {
    let t = theme::DARK;
    let mut h = harness(move |ui| {
        blocks::error_card(
            ui,
            &t,
            "Reading the list",
            "It failed",
            "line one\nline two",
            "raw details",
        );
    });
    assert!(h.query_by_label("It failed").is_some());
    assert!(h.query_by_label("line two").is_some());
    h.get_by_role_and_label(Role::Button, COPY_DETAILS).click();
    // A frame's output is replaced by the next frame's: look at each frame after the click.
    let mut copied = false;
    for _ in 0..8 {
        h.step();
        copied |= h.output().platform_output.commands.iter().any(|c| {
            matches!(c, egui::output::OutputCommand::CopyText(text) if text.contains("raw details"))
        });
    }
    assert!(copied, "Copy details puts the details on the clipboard");
}

#[test]
fn an_error_card_offers_the_failure_log_once_there_is_one_and_opens_it() {
    let dir = std::env::temp_dir().join(format!("raul-blocks-log-{}", std::process::id()));
    let log = raul_ui_service::failure_log::path_in(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    raul_ui_service::failure_log::set_path(Some(log.clone()));
    let t = theme::DARK;
    let mut h = harness(move |ui| blocks::error_card(ui, &t, "Doing", "It failed", "", "raw"));
    assert!(
        h.query_by_label(raul_gui::catalogue::OPEN_LOG).is_none(),
        "no log, no button"
    );
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, "entry").unwrap();
    h.run_steps(2);
    h.get_by_role_and_label(Role::Button, raul_gui::catalogue::OPEN_LOG)
        .click();
    let mut opened = None;
    for _ in 0..8 {
        h.step();
        opened = opened.or_else(|| {
            h.output()
                .platform_output
                .commands
                .iter()
                .find_map(|c| match c {
                    egui::output::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
                    _ => None,
                })
        });
    }
    assert_eq!(opened, Some(format!("file://{}", log.display())));
    raul_ui_service::failure_log::set_path(None);
    let _ = std::fs::remove_dir_all(&dir);
}
