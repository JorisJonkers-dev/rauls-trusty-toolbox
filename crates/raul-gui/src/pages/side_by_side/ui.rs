// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Side by side page from its [`Snapshot`](super::view::Snapshot) with the `ui` components (`PicsPage.vue`)
//! and answers with [`Act`]s. It holds no state of the page's own: what a menu remembers between frames (whether it is
//! open) stays with the menu.

use super::view::{
    Act, Art, BarView, Blank, Body, ErrorView, JobView, MenuAct, Pane, ProfileMenu, Take,
};
use super::{
    COPY_ERROR, EXPORT_LOG, HIDE_LOG, LOCATIONS, LOG_NONE, LOG_SCROLL, PIC_LOADING, TAKE_PICTURES,
    TAKE_PICTURES_OF_THIS, TAKE_PICTURES_OLDER, VIEW_LOG,
};
use crate::pages::mods_test::CANCEL_RUN;
use crate::ui::button::{Button, Kind as ButtonKind, Pop};
use crate::ui::chip_strip::ChipStrip;
use crate::ui::job_card::JobCard;
use crate::ui::log_box::LogBox;
use crate::ui::menu::{Close, Menu};
use crate::ui::more::More;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::pair::Pair;
use crate::ui::picture::{Picture, SceneKind};
use crate::ui::state;
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::tokens;
use crate::ui::types::{IconName, MenuItem, Tone};
use eframe::egui;

/// What the person did in the page this frame: the slots of a component all push here, so it is shared, not borrowed.
#[derive(Debug, Default)]
pub struct Acts(std::cell::RefCell<Vec<Act>>);

impl Acts {
    /// Records one act.
    pub fn push(&self, act: Act) {
        self.0.borrow_mut().push(act);
    }

    /// Every act recorded, in order.
    pub fn take(&self) -> Vec<Act> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: the title, Take pictures (or Cancel while a run goes on) and the ⋮ menu.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    PageBar::new(crate::catalogue::PAGE_SIDE_BY_SIDE)
        .icon(IconName::Camera)
        .actions(|ui| {
            if bar.running {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .label(CANCEL_RUN)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::Cancel);
                }
            } else if Button::new()
                .kind(ButtonKind::Primary)
                .icon(IconName::Camera)
                .label(TAKE_PICTURES)
                .dis(bar.refusal.is_some())
                .title(bar.refusal.unwrap_or(bar.hover))
                .show(ui)
                .clicked()
            {
                acts.push(Act::Take(None));
            }
            if bar.items.is_empty() {
                return;
            }
            let more = More::new(&bar.items, crate::pages::parts::page_acts::MORE).show(ui);
            if let Some(act) = more.pick.and_then(|at| bar.acts.get(at)).copied().flatten() {
                acts.push(match act {
                    MenuAct::Profile(which) => Act::OpenProfiles(which),
                    MenuAct::Compare(compare) => Act::Compare(compare),
                });
            }
            if let Some(menu) = &bar.profiles {
                profile_menu(ui, menu, more.response.rect, acts);
            }
        })
        .show(ui);
}

/// The menu that chooses the profile of a picture, under the ⋮ button.
fn profile_menu(ui: &mut egui::Ui, menu: &ProfileMenu, anchor: egui::Rect, acts: &Acts) {
    let out = Menu::new(menu.which.profile_name(), &menu.items)
        .anchor(anchor)
        .show(ui);
    if let Some(key) = out.pick.and_then(|at| menu.keys.get(at)) {
        acts.push(Act::Pick(menu.which, key.clone()));
        acts.push(Act::CloseProfiles);
    } else if out.close.is_some() {
        acts.push(Act::CloseProfiles);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page: the locations, the failure of the last round, the run or the pictures.
pub fn body(ui: &mut egui::Ui, body: &Body, acts: &Acts) {
    let mut place = body.place.clone();
    ChipStrip::new(&body.places, LOCATIONS, &mut place).show(ui);
    if place != body.place {
        acts.push(Act::Place(place));
    }
    // Every part that comes and goes is a scope of its own: egui numbers the widgets of a `Ui` as they are added, so a
    // part that leaves would renumber every part after it.
    ui.push_id("side-by-side-error", |ui| {
        if let Some(error) = &body.error {
            failure(ui, error, acts);
        }
    });
    ui.push_id("side-by-side-job", |ui| {
        if let Some(job) = &body.job {
            running(ui, job);
        }
    });
    if body.job.is_none() {
        panes(ui, body, acts);
    }
}

/// The card of a round that did not end well: its words, Copy, and the log of the round to view and to export.
fn failure(ui: &mut egui::Ui, error: &ErrorView, acts: &Acts) {
    let mut notice = Notice::new(NoticeKind::Err, error.headline.clone()).inline(true);
    if let Some(details) = &error.details {
        notice = notice.details(details.clone());
    }
    if error.details.is_some() {
        notice = notice.action(|ui| {
            if button(ui, Some(IconName::Copy), COPY_ERROR) {
                acts.push(Act::Copy);
            }
            if error.has_log {
                let label = if error.log_open { HIDE_LOG } else { VIEW_LOG };
                if button(ui, None, label) {
                    acts.push(Act::ToggleLog);
                }
                if button(ui, Some(IconName::Dl), EXPORT_LOG) {
                    acts.push(Act::ExportLog);
                }
            }
        });
    }
    notice.show(ui);
    if let Some(note) = &error.note {
        Text::new()
            .text(note.clone())
            .spacing(Spacing::Note)
            .show(ui);
    }
    if let Some(log) = &error.log {
        LogBox::new(log.clone()).label(LOG_SCROLL).show(ui);
    }
    if error.no_log {
        Text::new().text(LOG_NONE).spacing(Spacing::Note).show(ui);
    }
}

/// A small quiet button in the notice's action.
fn button(ui: &mut egui::Ui, icon: Option<IconName>, label: &str) -> bool {
    let mut button = Button::new().kind(ButtonKind::Ghost).sm(true).label(label);
    if let Some(icon) = icon {
        button = button.icon(icon);
    }
    button.show(ui).clicked()
}

/// The run that takes the pictures, on a job card.
fn running(ui: &mut egui::Ui, job: &JobView) {
    JobCard::new(job.title.clone(), job.bar.clone())
        .kind(IconName::Camera)
        .note(job.note.clone())
        .show(ui);
}

/// The pictures: one pane each, with the zoom and the pan they share.
fn panes(ui: &mut egui::Ui, body: &Body, acts: &Acts) {
    if body.panes.is_empty() {
        return;
    }
    Pair::new().one(body.panes.len() == 1).show(ui, |columns| {
        for (pane, ui) in body.panes.iter().zip(columns.iter_mut()) {
            one(ui, pane, body, acts);
        }
    });
}

/// One picture with its head (the letter and the version menu), its caption, and what the wheel and a drag did to it.
fn one(ui: &mut egui::Ui, pane: &Pane, body: &Body, acts: &Acts) {
    let colors = tokens::colors(ui);
    let font = tokens::regular(ui, tokens::FS);
    let picture = Picture::new(SceneKind::Town, pane.label.clone())
        .caption(pane.caption.clone())
        .view(body.zoom)
        .head(|ui| {
            if !pane.lone {
                Tag::new(pane.which.letter().to_string())
                    .tone(Tone::Acc)
                    .show(ui);
            }
            version_menu(ui, pane, acts);
        });
    let out = match &pane.art {
        Art::Ready(texture) => picture
            .texture(texture.id(), texture.resolution_vec2())
            .show(ui),
        Art::Loading => picture
            .paint(|painter, _| {
                painter.text(
                    painter.clip_rect().center(),
                    egui::Align2::CENTER_CENTER,
                    PIC_LOADING,
                    font.clone(),
                    colors.muted,
                );
            })
            .show(ui),
        Art::Broken(why) => picture
            .paint(|painter, _| {
                let frame = painter.clip_rect().shrink(tokens::GAP_L);
                let galley = painter.layout(why.clone(), font.clone(), colors.err, frame.width());
                let at = egui::Rect::from_center_size(frame.center(), galley.size());
                painter.galley(at.min, galley, colors.err);
            })
            .show(ui),
        Art::Blank(blank) => blank_frame(ui, picture.blank(true), pane, blank, acts),
    };
    if let Some(wheel) = out.zoom {
        acts.push(Act::Zoom(wheel));
    }
    if let Some(delta) = out.pan {
        acts.push(Act::Pan(delta));
    }
    if out.reset {
        acts.push(Act::ResetZoom);
    }
}

/// A picture that is not there: the words, and the button that makes it.
fn blank_frame(
    ui: &mut egui::Ui,
    picture: Picture<'_>,
    pane: &Pane,
    blank: &Blank,
    acts: &Acts,
) -> crate::ui::picture::PictureOutput {
    picture.show_with(ui, |ui| {
        if let Some(heading) = &blank.heading {
            ui.label(egui::RichText::new(heading.clone()).strong());
        }
        let c = tokens::colors(ui);
        let mut text = egui::RichText::new(blank.text.clone());
        if blank.failed {
            text = text.color(c.err);
        }
        ui.add(egui::Label::new(text).wrap());
        match &pane.take {
            Take::No => {}
            Take::Go(profile) => {
                if Button::new()
                    .sm(true)
                    .icon(IconName::Camera)
                    .label(TAKE_PICTURES_OF_THIS)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::Take(Some(profile.clone())));
                }
            }
            Take::Later => {
                // The Profile as it is now is what a run photographs: an older version cannot be asked for.
                Button::new()
                    .sm(true)
                    .icon(IconName::Camera)
                    .label(TAKE_PICTURES_OF_THIS)
                    .dis(true)
                    .title(TAKE_PICTURES_OLDER)
                    .show(ui);
            }
        }
    })
}

/// The button with the version a picture shows, and the menu of the versions of its profile under it.
fn version_menu(ui: &mut egui::Ui, pane: &Pane, acts: &Acts) {
    let id = ui.make_persistent_id(("side-by-side-version", pane.which.letter()));
    let mut open = state::get::<bool>(ui.ctx(), id).unwrap_or(false);
    let response = Button::new()
        .sm(true)
        .trail(IconName::Chevd)
        .label(pane.version.clone())
        .pop(Pop::Menu)
        .exp(open)
        .show(ui);
    if response.clicked() {
        open = !open;
    }
    if open {
        let items: Vec<MenuItem> = pane
            .versions
            .iter()
            .map(|v| MenuItem::item(v.label.clone()).cur(v.cur))
            .collect();
        let out = Menu::new(pane.which.menu_name(), &items)
            .anchor(response.rect)
            .align(crate::ui::menu::Align::Left)
            .show(ui);
        if let Some(version) = out.pick.and_then(|at| pane.versions.get(at)) {
            if !version.cur && !version.key.is_empty() {
                acts.push(Act::Pick(pane.which, version.key.clone()));
            }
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
    state::set(ui.ctx(), id, open);
}

#[cfg(test)]
mod tests {
    use super::super::view::{Snapshot, Version, Which};
    use super::*;
    use crate::ui::picture::Wheel;
    use crate::ui::testing;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_ui_model::pages::side_by_side::Compare;

    struct Seen {
        snap: Snapshot,
        acts: Vec<Act>,
    }

    fn bar_view() -> BarView {
        BarView {
            running: false,
            refusal: None,
            hover: "Hover",
            items: vec![
                MenuItem::item("Profile of A"),
                MenuItem::item("Profile of B"),
                MenuItem::sep(),
                MenuItem::item("Show one picture"),
            ],
            acts: vec![
                Some(MenuAct::Profile(Which::A)),
                Some(MenuAct::Profile(Which::B)),
                None,
                Some(MenuAct::Compare(Compare::Single)),
            ],
            profiles: None,
        }
    }

    fn pane(which: Which, art: Art) -> Pane {
        Pane {
            which,
            lone: false,
            version: "28 Nov".to_owned(),
            versions: vec![
                Version {
                    key: "Default/new".to_owned(),
                    label: "28 Nov".to_owned(),
                    cur: true,
                },
                Version {
                    key: "Default/old".to_owned(),
                    label: "27 Nov".to_owned(),
                    cur: false,
                },
            ],
            caption: "Default \u{b7} 28 Nov".to_owned(),
            label: format!("Picture {}, Novac", which.letter()),
            art,
            take: Take::No,
        }
    }

    fn blank(text: &str) -> Art {
        Art::Blank(Blank {
            heading: None,
            text: text.to_owned(),
            failed: false,
        })
    }

    fn body_view(panes: Vec<Pane>) -> Body {
        Body {
            places: vec![
                ("goodsprings".to_owned(), "Goodsprings".to_owned()),
                ("novac".to_owned(), "Novac".to_owned()),
            ],
            place: "goodsprings".to_owned(),
            error: None,
            job: None,
            panes,
            zoom: crate::ui::picture::View::default(),
        }
    }

    fn page(bar: BarView, body: Body) -> Harness<'static, Seen> {
        let seen = Seen {
            snap: Snapshot { bar, body },
            acts: Vec::new(),
        };
        let mut h = testing::harness_state(seen, |ui, seen| {
            let acts = Acts::default();
            super::bar(ui, &seen.snap.bar, &acts);
            super::body(ui, &seen.snap.body, &acts);
            seen.acts.extend(acts.take());
        });
        h.run_steps(3);
        h
    }

    fn settle(h: &mut Harness<'static, Seen>) {
        h.run_steps(4);
    }

    #[test]
    fn take_pictures_is_the_one_main_button_and_cancel_takes_its_place_while_a_run_goes() {
        let mut h = page(bar_view(), body_view(Vec::new()));
        h.get_by_label("Take pictures").click();
        settle(&mut h);
        assert_eq!(h.state().acts, [Act::Take(None)]);
        // Cancel stands where it was while the run goes.
        let mut running = bar_view();
        running.running = true;
        let mut h = page(running, body_view(Vec::new()));
        assert!(h.query_by_label("Take pictures").is_none());
        h.get_by_label(CANCEL_RUN).click();
        settle(&mut h);
        assert_eq!(h.state().acts, [Act::Cancel]);
    }

    #[test]
    fn a_refused_take_pictures_is_dimmed_and_presses_nothing() {
        let mut refused = bar_view();
        refused.refusal = Some("There is no Instance.");
        let mut h = page(refused, body_view(Vec::new()));
        let button = h.get_by_label("Take pictures");
        assert!(button.accesskit_node().is_disabled());
        button.click();
        settle(&mut h);
        assert_eq!(h.state().acts, Vec::<Act>::new());
    }

    #[test]
    fn the_more_menu_opens_the_profile_menu_and_changes_how_the_pictures_show() {
        let mut h = page(bar_view(), body_view(Vec::new()));
        h.get_by_label("More actions").click();
        settle(&mut h);
        h.get_by_label("Profile of B").click();
        settle(&mut h);
        h.get_by_label("More actions").click();
        settle(&mut h);
        h.get_by_label("Show one picture").click();
        settle(&mut h);
        assert_eq!(
            h.state().acts,
            [Act::OpenProfiles(Which::B), Act::Compare(Compare::Single)]
        );
        // A bar with nothing to choose has no menu.
        let mut none = bar_view();
        none.items.clear();
        none.acts.clear();
        let h = page(none, body_view(Vec::new()));
        assert!(h.query_by_label("More actions").is_none());
    }

    #[test]
    fn the_profile_menu_picks_a_profile_and_closes_with_escape() {
        let mut bar = bar_view();
        bar.profiles = Some(ProfileMenu {
            which: Which::A,
            items: vec![MenuItem::item("Default").cur(true), MenuItem::item("Other")],
            keys: vec!["Default/new".to_owned(), "Other/x".to_owned()],
        });
        let mut h = page(bar.clone(), body_view(Vec::new()));
        h.get_by_label("Other").click();
        settle(&mut h);
        assert_eq!(
            h.state().acts,
            [
                Act::Pick(Which::A, "Other/x".to_owned()),
                Act::CloseProfiles
            ]
        );
        let mut h = page(bar, body_view(Vec::new()));
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.state().acts.contains(&Act::CloseProfiles));
    }

    #[test]
    fn another_place_on_the_strip_is_reported() {
        let mut h = page(bar_view(), body_view(Vec::new()));
        h.get_by_role_and_label(egui::Role::Tab, "Novac").click();
        settle(&mut h);
        assert_eq!(h.state().acts, [Act::Place("novac".to_owned())]);
    }

    fn failure() -> ErrorView {
        ErrorView {
            headline: "The pictures could not be taken".to_owned(),
            details: Some("status 70".to_owned()),
            note: Some("Novac: not reached".to_owned()),
            copy: "copy".to_owned(),
            has_log: true,
            log_open: false,
            log: None,
            no_log: false,
        }
    }

    #[test]
    fn a_failure_offers_copy_and_the_log_and_says_where_it_failed() {
        let mut body = body_view(Vec::new());
        body.error = Some(failure());
        let mut h = page(bar_view(), body);
        assert!(h.query_by_label("Novac: not reached").is_some());
        for (label, act) in [
            ("Copy", Act::Copy),
            ("View log", Act::ToggleLog),
            ("Export log", Act::ExportLog),
        ] {
            h.get_by_label(label).click();
            settle(&mut h);
            assert_eq!(h.state().acts.last(), Some(&act), "{label}");
        }
        // With the log open it is shown, and the button hides it.
        let mut body = body_view(Vec::new());
        let mut open = failure();
        open.log_open = true;
        open.log = Some("hitch: 30 ms".to_owned());
        body.error = Some(open);
        let h = page(bar_view(), body);
        assert!(h.query_by_label("Hide log").is_some());
        assert!(h.query_by_label("Log of the pictures").is_some());
        // A failed round without a log says so; a refused press has no buttons.
        let mut body = body_view(Vec::new());
        let mut quiet = failure();
        quiet.has_log = false;
        quiet.no_log = true;
        body.error = Some(quiet);
        let h = page(bar_view(), body);
        assert!(h.query_by_label(super::LOG_NONE).is_some());
        assert!(h.query_by_label("View log").is_none());
        let mut body = body_view(Vec::new());
        body.error = Some(ErrorView {
            headline: "Pictures are already being taken.".to_owned(),
            details: None,
            note: None,
            copy: String::new(),
            has_log: false,
            log_open: false,
            log: None,
            no_log: false,
        });
        let h = page(bar_view(), body);
        assert!(h.query_by_label("Copy").is_none());
    }

    #[test]
    fn a_run_shows_its_card_and_no_pictures() {
        let mut body = body_view(vec![pane(Which::B, blank("hidden"))]);
        body.job = Some(JobView {
            title: "Taking pictures: Novac (2 of 4)".to_owned(),
            bar: crate::ui::types::TimeBar {
                pct: Some(25.0),
                total: Some(100.0),
                left: Some("0:05".to_owned()),
                ..crate::ui::types::TimeBar::default()
            },
            note: "The game starts".to_owned(),
        });
        let h = page(bar_view(), body);
        assert!(
            h.query_by_label("Taking pictures: Novac (2 of 4)")
                .is_some()
        );
        assert!(h.query_by_label("hidden").is_none());
    }

    #[test]
    fn a_blank_picture_says_what_is_missing_and_offers_the_picture_of_its_newest_version() {
        let mut p = pane(Which::B, blank("No picture of Novac."));
        p.take = Take::Go("Other".to_owned());
        let mut h = page(bar_view(), body_view(vec![p]));
        assert!(h.query_by_label("No picture of Novac.").is_some());
        h.get_by_label(TAKE_PICTURES_OF_THIS).click();
        settle(&mut h);
        assert_eq!(h.state().acts, [Act::Take(Some("Other".to_owned()))]);
        // An older version cannot be asked for.
        let mut p = pane(Which::B, blank("No picture of Novac."));
        p.take = Take::Later;
        let mut h = page(bar_view(), body_view(vec![p]));
        let button = h.get_by_label(TAKE_PICTURES_OF_THIS);
        assert!(button.accesskit_node().is_disabled());
        button.click();
        settle(&mut h);
        assert_eq!(h.state().acts, Vec::<Act>::new());
        // The words of a failure are in the tile too.
        let failed = Art::Blank(Blank {
            heading: Some("No pictures yet.".to_owned()),
            text: "No picture: why".to_owned(),
            failed: true,
        });
        let h = page(bar_view(), body_view(vec![pane(Which::B, failed)]));
        assert!(h.query_by_label("No pictures yet.").is_some());
        assert!(h.query_by_label("No picture: why").is_some());
    }

    #[test]
    fn the_version_menu_picks_another_version_and_the_one_shown_does_nothing() {
        let mut h = page(
            bar_view(),
            body_view(vec![pane(Which::A, blank("a")), pane(Which::B, blank("b"))]),
        );
        // The letter is on the picture's tag; each button says its version.
        let buttons: Vec<_> = h
            .query_all_by_role_and_label(egui::Role::Button, "28 Nov")
            .collect();
        assert_eq!(buttons.len(), 2);
        buttons[1].click();
        settle(&mut h);
        h.get_by_role_and_label(egui::Role::MenuItemRadio, "27 Nov")
            .click();
        settle(&mut h);
        assert_eq!(
            h.state().acts,
            [Act::Pick(Which::B, "Default/old".to_owned())]
        );
        // Escape shuts the menu; the one shown is already chosen and says nothing.
        h.query_all_by_role_and_label(egui::Role::Button, "28 Nov")
            .next()
            .unwrap()
            .click();
        settle(&mut h);
        h.key_press(egui::Key::Escape);
        settle(&mut h);
        assert!(h.query_by_role(egui::Role::MenuItemRadio).is_none());
        h.query_all_by_role_and_label(egui::Role::Button, "28 Nov")
            .next()
            .unwrap()
            .click();
        settle(&mut h);
        h.get_all_by_role_and_label(egui::Role::MenuItemRadio, "28 Nov")
            .next()
            .unwrap()
            .click();
        settle(&mut h);
        assert_eq!(
            h.state().acts.len(),
            1,
            "the version shown was picked again"
        );
    }

    fn texture() -> egui::TextureHandle {
        egui::Context::default().load_texture(
            "side-by-side-test",
            egui::ColorImage::example(),
            egui::TextureOptions::LINEAR,
        )
    }

    #[test]
    fn a_picture_that_is_loading_or_broken_says_so_and_the_wheel_and_a_drag_move_a_picture() {
        let h = page(
            bar_view(),
            body_view(vec![
                pane(Which::A, Art::Loading),
                pane(
                    Which::B,
                    Art::Broken("This picture cannot be shown: x".to_owned()),
                ),
            ]),
        );
        assert!(h.query_by_label("Picture A, Novac").is_some());
        assert!(h.query_by_label("Picture B, Novac").is_some());
        // A real picture reports the wheel, and a zoomed one reports a drag.
        let mut h = page(
            bar_view(),
            body_view(vec![pane(Which::B, Art::Ready(texture()))]),
        );
        let at = h.get_by_label("Picture B, Novac").rect().center();
        h.hover_at(at);
        h.run_steps(2);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Page,
            delta: egui::vec2(0.0, 1.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        h.run_steps(3);
        assert!(
            matches!(h.state().acts.as_slice(), [Act::Zoom(Wheel { by, .. })] if *by > 1.0),
            "{:?}",
            h.state().acts
        );
        h.state_mut().snap.body.zoom = crate::ui::picture::View {
            zoom: 2.0,
            pan: egui::Vec2::ZERO,
        };
        h.state_mut().acts.clear();
        h.run_steps(3);
        h.drag_at(at);
        h.run_steps(2);
        h.hover_at(at + egui::vec2(-30.0, 0.0));
        h.run_steps(3);
        h.drop_at(at + egui::vec2(-30.0, 0.0));
        h.run_steps(3);
        assert!(h.state().acts.iter().any(|a| matches!(a, Act::Pan(_))));
    }
}
