// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTopBar.vue`: the top bar of the app: the brand, Back and Forward, the profile chip, the search,
//! and Play (`play`). Setup passes `setup`: only the brand and a Setup chip.
//!
//! The demo's bar gets its height from the grid of the app (`App.vue`: a row of 52 px); here it is [`ROW_H`].
//! The demo's legacy script finds the four controls by `data-act` and `data-k`; here [`TopBarOutput`] hands
//! their responses back, so the app reads a press with `clicked()`, focuses one with `request_focus()` and
//! opens the profile menu under the chip's rectangle.

use super::button::{Button, Kind};
use super::context::Place;
use super::icon::Icon;
use super::tokens::{self, Colors};
use super::toolbar::{self, Slot};
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    BRAND = "Raul's Toolbox";
    SETUP = "Setup";
    HISTORY = "History";
    BACK = "Back (Alt+Left)";
    FORWARD = "Forward (Alt+Right)";
    PROFILE = "Profile";
    SEARCH = "Search (Ctrl K)";
    SEARCH_HINT = "Search pages, mods and settings";
    SEARCH_KEY = "Ctrl K";
});

/// The height of the row the bar sits in: the first row of the app's grid.
pub const ROW_H: f32 = 52.0;
/// The room over the bar and at its sides.
pub const MARGIN: f32 = 8.0;
/// The padding at the left of the bar.
pub const PAD_L: f32 = 16.0;
/// The padding at the right of the bar.
pub const PAD_R: f32 = 10.0;
/// The side of the brand's icon.
pub const BRAND_ICON: f32 = 22.0;
/// The room after the brand.
pub const BRAND_AFTER: f32 = 10.0;
/// How far the history buttons stand left of their place.
pub const HIST_PULL: f32 = 4.0;
/// The side of the icons of the profile chip and the search.
pub const ICON: f32 = 16.0;
/// The side of the chevron of the profile chip.
pub const CHEVRON: f32 = 14.0;
/// The width the search asks for.
pub const SEARCH_W: f32 = 360.0;
/// The padding at the left of the search.
pub const SEARCH_PL: f32 = 10.0;
/// The padding at the right of the search.
pub const SEARCH_PR: f32 = 6.0;
/// The text size of the key cap of the search.
pub const KEY_FONT: f32 = tokens::rem(0.72);
/// The padding of the key cap of the search: sideways and up and down.
pub const KEY_PAD: egui::Vec2 = egui::vec2(6.0, 2.0);
/// The width of the room for Play.
pub const PLAY_W: f32 = 150.0;
/// The widest bar that shows the brand as its icon only.
pub const BRAND_NARROW: f32 = 600.0;
/// The widest bar that shows the search as its glass only.
pub const SEARCH_NARROW: f32 = 640.0;

/// What the top bar reports back (`UiTopBar`): the responses of its controls; all `None` in Setup.
#[derive(Debug, Clone)]
pub struct TopBarOutput {
    /// The response of the whole row.
    pub response: egui::Response,
    /// `histBack`: the Back button.
    pub hist_back: Option<egui::Response>,
    /// `histFwd`: the Forward button.
    pub hist_fwd: Option<egui::Response>,
    /// `profMenu`: the profile chip, which opens the profile menu.
    pub prof_menu: Option<egui::Response>,
    /// `palette`: the search, which opens the search-or-go-to box.
    pub palette: Option<egui::Response>,
}

/// The top bar of the app (`UiTopBar`).
#[derive(Default)]
#[must_use]
pub struct TopBar<'a> {
    setup: bool,
    profile: Option<String>,
    can_back: bool,
    can_fwd: bool,
    profile_open: bool,
    play: Option<Slot<'a>>,
}

/// Where the search and the room around it lie in a bar whose content is `inner` wide, after a left group that
/// is `left` wide: the offset of the search from the left edge and its width. The two spacers share the room
/// that is left; a search that does not fit gets narrower, down to `least`.
fn search_span(inner: f32, left: f32, basis: f32, least: f32) -> (f32, f32) {
    let play = PLAY_W + tokens::GAP_S;
    // The gaps around the two spacers and the search: chip, spacer, search, spacer, Play.
    let gaps = 4.0 * tokens::GAP_M;
    let free = inner - left - basis - play - gaps;
    let (spacer, width) = if free >= 0.0 {
        (free / 2.0, basis)
    } else {
        (0.0, (basis + free).max(least))
    };
    (left + tokens::GAP_M + spacer + tokens::GAP_M, width)
}

/// `text` on one line, cut short with an ellipsis at `max_width`.
fn one_line(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::simple_singleline(text.to_owned(), font, Color32::PLACEHOLDER);
    job.wrap = egui::text::TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        ..Default::default()
    };
    ui.painter().layout_job(job)
}

impl<'a> TopBar<'a> {
    /// The bar of the app, with nowhere to go back or forward to and no profile named.
    pub fn new() -> Self {
        Self::default()
    }

    /// `setup`: only the brand and a Setup chip.
    pub fn setup(mut self, setup: bool) -> Self {
        self.setup = setup;
        self
    }

    /// `profile`: the name of the profile in use.
    pub fn profile(mut self, profile: impl Into<String>) -> Self {
        self.profile = Some(profile.into());
        self
    }

    /// `canBack`: there is a page to go back to.
    pub fn can_back(mut self, can_back: bool) -> Self {
        self.can_back = can_back;
        self
    }

    /// `canFwd`: there is a page to go forward to.
    pub fn can_fwd(mut self, can_fwd: bool) -> Self {
        self.can_fwd = can_fwd;
        self
    }

    /// `profileOpen`: the profile menu is open.
    pub fn profile_open(mut self, profile_open: bool) -> Self {
        self.profile_open = profile_open;
        self
    }

    /// `#play`: the Play button, at the right.
    pub fn play(mut self, play: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.play = Some(Box::new(play));
        self
    }

    /// Draws the bar and hands back the responses of its controls.
    pub fn show(self, ui: &mut egui::Ui) -> TopBarOutput {
        let c = tokens::colors(ui);
        let (row, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), ROW_H),
            egui::Sense::hover(),
        );
        let bar = egui::Rect::from_min_max(
            egui::pos2(row.left() + MARGIN, row.top() + MARGIN),
            egui::pos2(row.right() - MARGIN, row.bottom()),
        );
        let border = if c.high_contrast {
            Stroke::new(1.0, c.line)
        } else {
            Stroke::NONE
        };
        ui.painter().rect(
            bar,
            tokens::R_TOP,
            c.raise,
            border,
            egui::StrokeKind::Inside,
        );
        let inner = egui::Rect::from_min_max(
            egui::pos2(bar.left() + PAD_L, bar.top()),
            egui::pos2(bar.right() - PAD_R, bar.bottom()),
        );
        let id = response.id;
        let mut out = TopBarOutput {
            response,
            hist_back: None,
            hist_fwd: None,
            prof_menu: None,
            palette: None,
        };
        let mut x = brand(ui, &c, id, inner) + tokens::GAP_M;
        if self.setup {
            setup_chip(ui, &c, id, egui::pos2(x, inner.center().y));
            return out;
        }
        // Back and Forward.
        x -= HIST_PULL;
        let hist = egui::Rect::from_min_size(
            egui::pos2(x, inner.top()),
            egui::vec2(2.0 * tokens::HSM + tokens::GAP_M, inner.height()),
        );
        let mut group = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(id.with("hist"))
                .max_rect(hist)
                .layout(egui::Layout::left_to_right(egui::Align::Center))
                .accessibility_role(egui::Role::Group)
                .accessibility_label(HISTORY),
        );
        group.spacing_mut().item_spacing.x = tokens::GAP_M;
        let nav = |icon: IconName, title: &str, can: bool| {
            Button::new()
                .kind(Kind::Ghost)
                .place(Place::Nav)
                .icon(icon)
                .title(title)
                .dis(!can)
        };
        out.hist_back = Some(nav(IconName::Back, BACK, self.can_back).show(&mut group));
        out.hist_fwd = Some(nav(IconName::Chev, FORWARD, self.can_fwd).show(&mut group));
        drop(group);
        x = hist.right() + tokens::GAP_M + tokens::GAP_M;
        // The profile chip.
        let chip = profile_chip(
            ui,
            &c,
            id,
            egui::pos2(x, inner.center().y),
            self.profile.as_deref().unwrap_or_default(),
            self.profile_open,
        );
        let left = chip.rect.right() - inner.left();
        out.prof_menu = Some(chip);
        // The search, in the middle of the room between the chip and Play.
        let narrow = inner.width() <= SEARCH_NARROW;
        let glass = SEARCH_PL + ICON + SEARCH_PR + 2.0;
        let basis = if narrow { glass } else { SEARCH_W };
        let (offset, width) = search_span(inner.width(), left, basis, glass);
        let place = egui::Rect::from_min_size(
            egui::pos2(
                inner.left() + offset,
                inner.center().y - tokens::BTN_H / 2.0,
            ),
            egui::vec2(width, tokens::BTN_H),
        );
        out.palette = Some(search(ui, &c, id, place, narrow));
        // Play, at one width whatever its label.
        if let Some(play) = self.play {
            toolbar::end_aligned(
                ui,
                id.with("play"),
                inner,
                egui::UiBuilder::new().id_salt(id.with("play")),
                play,
            );
        }
        out
    }
}

/// Draws the brand at the left of `inner` and returns where it ends, the room after it included.
fn brand(ui: &egui::Ui, c: &Colors, id: egui::Id, inner: egui::Rect) -> f32 {
    let mid = inner.center().y;
    let icon = egui::Rect::from_min_size(
        egui::pos2(inner.left(), mid - BRAND_ICON / 2.0),
        egui::Vec2::splat(BRAND_ICON),
    );
    Icon::new(IconName::App)
        .size(BRAND_ICON)
        .color(c.brand)
        .paint(ui, icon);
    if inner.width() <= BRAND_NARROW {
        // A narrow window: only the icon is left.
        return icon.right() + tokens::GAP_S + BRAND_AFTER;
    }
    let galley =
        ui.painter()
            .layout_no_wrap(BRAND.to_owned(), tokens::bold(ui, tokens::FS), c.brand);
    let at = egui::pos2(icon.right() + tokens::GAP_M, mid - galley.size().y / 2.0);
    let words = egui::Rect::from_min_size(at, galley.size());
    ui.interact(words, id.with("brand"), egui::Sense::hover())
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, BRAND));
    ui.painter().galley(at, galley, c.brand);
    words.right() + BRAND_AFTER
}

/// Draws the chip of Setup, which does nothing, with its left centre at `at`.
fn setup_chip(ui: &egui::Ui, c: &Colors, id: egui::Id, at: egui::Pos2) {
    let galley = ui.painter().layout_no_wrap(
        SETUP.to_owned(),
        tokens::regular(ui, tokens::FS),
        Color32::PLACEHOLDER,
    );
    let rect = egui::Rect::from_min_size(
        egui::pos2(at.x, at.y - tokens::BTN_HS / 2.0),
        egui::vec2(galley.size().x + 2.0 * tokens::BTN_PXS, tokens::BTN_HS),
    );
    let response = ui.interact(rect, id.with("setup"), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, SETUP));
    let hovered = response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, tokens::BTN_R, c.raise2);
    }
    let colour = if hovered { c.text } else { c.muted };
    let text_at = egui::pos2(rect.left() + tokens::BTN_PXS, at.y - galley.size().y / 2.0);
    ui.painter().galley(text_at, galley, colour);
}

/// Draws the profile chip with its left centre at `at` and returns its response.
fn profile_chip(
    ui: &egui::Ui,
    c: &Colors,
    id: egui::Id,
    at: egui::Pos2,
    profile: &str,
    open: bool,
) -> egui::Response {
    let word = ui.painter().layout_no_wrap(
        PROFILE.to_owned(),
        tokens::regular(ui, tokens::FS),
        Color32::PLACEHOLDER,
    );
    let name =
        ui.painter()
            .layout_no_wrap(profile.to_owned(), tokens::semibold(ui, tokens::FS), c.text);
    let gap = tokens::BTN_IG;
    let width =
        2.0 * tokens::BTN_PXS + ICON + gap + word.size().x + gap + name.size().x + gap + CHEVRON;
    let rect = egui::Rect::from_min_size(
        egui::pos2(at.x, at.y - tokens::BTN_HS / 2.0),
        egui::vec2(width, tokens::BTN_HS),
    );
    let response = ui.interact(rect, id.with("profile"), egui::Sense::click());
    let label = format!("{PROFILE} {profile}").trim_end().to_owned();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_has_popup(egui::accesskit::HasPopup::Menu);
        node.set_expanded(open);
    });
    let hovered = response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, tokens::BTN_R, c.raise2);
    }
    let colour = if hovered { c.text } else { c.muted };
    let square = |x: f32, side: f32| {
        egui::Rect::from_min_size(egui::pos2(x, at.y - side / 2.0), egui::Vec2::splat(side))
    };
    let mut x = rect.left() + tokens::BTN_PXS;
    Icon::new(IconName::User)
        .size(ICON)
        .color(colour)
        .paint(ui, square(x, ICON));
    x += ICON + gap;
    ui.painter().galley(
        egui::pos2(x, at.y - word.size().y / 2.0),
        word.clone(),
        colour,
    );
    x += word.size().x + gap;
    ui.painter().galley(
        egui::pos2(x, at.y - name.size().y / 2.0),
        name.clone(),
        c.text,
    );
    x += name.size().x + gap;
    Icon::new(IconName::Chevd)
        .size(CHEVRON)
        .color(colour)
        .paint(ui, square(x, CHEVRON));
    focus_ring(ui, c, &response, rect);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Draws the search in `rect` and returns its response; `narrow` leaves only the glass.
fn search(
    ui: &egui::Ui,
    c: &Colors,
    id: egui::Id,
    rect: egui::Rect,
    narrow: bool,
) -> egui::Response {
    let response = ui.interact(rect, id.with("search"), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, SEARCH));
    let hovered = response.hovered();
    let (line, colour) = if hovered {
        (c.ctl, c.text)
    } else {
        (c.line, c.muted)
    };
    ui.painter().rect(
        rect,
        tokens::BTN_R,
        c.bg,
        Stroke::new(1.0, line),
        egui::StrokeKind::Inside,
    );
    let mid = rect.center().y;
    let glass = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 1.0 + SEARCH_PL, mid - ICON / 2.0),
        egui::Vec2::splat(ICON),
    );
    Icon::new(IconName::Search)
        .size(ICON)
        .color(colour)
        .paint(ui, glass);
    if !narrow {
        let key =
            ui.painter()
                .layout_no_wrap(SEARCH_KEY.to_owned(), tokens::mono(ui, KEY_FONT), c.muted);
        let cap = egui::Rect::from_min_size(
            egui::pos2(
                rect.right() - 1.0 - SEARCH_PR - key.size().x - 2.0 * KEY_PAD.x,
                mid - key.size().y / 2.0 - KEY_PAD.y,
            ),
            key.size() + 2.0 * KEY_PAD,
        );
        let hint_at = glass.right() + tokens::GAP_M;
        let hint = one_line(
            ui,
            SEARCH_HINT,
            tokens::regular(ui, tokens::FS),
            cap.left() - tokens::GAP_M - hint_at,
        );
        ui.painter()
            .galley(egui::pos2(hint_at, mid - hint.size().y / 2.0), hint, colour);
        ui.painter().rect_filled(cap, tokens::R_ROW, c.raise2);
        ui.painter().galley(cap.min + KEY_PAD, key, c.muted);
    }
    focus_ring(ui, c, &response, rect);
    response.on_hover_cursor(egui::CursorIcon::Text)
}

/// The keyboard focus ring around `rect` when `response` has the focus.
fn focus_ring(ui: &egui::Ui, c: &Colors, response: &egui::Response, rect: egui::Rect) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(tokens::FOCUS_OFFSET),
            tokens::BTN_R,
            Stroke::new(tokens::FOCUS_WIDTH, c.focus),
            egui::StrokeKind::Outside,
        );
    }
}

crate::texts!(DEMO {
    DEMO_PROFILE = "Beautiful";
    DEMO_PLAY = "Play";
    DEMO_PLAYING = "Playing";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    TopBar::new()
        .profile(DEMO_PROFILE)
        .can_back(true)
        .can_fwd(true)
        .play(|ui| {
            Button::new()
                .kind(Kind::Primary)
                .icon(IconName::Play)
                .label(DEMO_PLAY)
                .show(ui);
        })
        .show(ui);
    TopBar::new()
        .profile(DEMO_PROFILE)
        .can_back(true)
        .profile_open(true)
        .play(|ui| {
            Button::new()
                .icon(IconName::Play)
                .label(DEMO_PLAYING)
                .busy(true)
                .show(ui);
        })
        .show(ui);
    TopBar::new().setup(true).show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::HasPopup;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[derive(Default)]
    struct Seen {
        room: Option<egui::Rect>,
        row: Option<egui::Rect>,
        back: u32,
        fwd: u32,
        profile: u32,
        palette: u32,
        play: u32,
        setup: bool,
        can: bool,
        open: bool,
        narrow: Option<f32>,
    }

    fn clicked(response: Option<&egui::Response>) -> u32 {
        u32::from(response.is_some_and(egui::Response::clicked))
    }

    fn harness<'a>(seen: Seen) -> egui_kittest::Harness<'a, Seen> {
        let mut h = testing::harness_state(seen, |ui, seen| {
            if let Some(width) = seen.narrow {
                ui.set_max_width(width);
            }
            seen.room = Some(ui.max_rect());
            let play = &mut seen.play;
            let out = TopBar::new()
                .setup(seen.setup)
                .profile("Beautiful")
                .can_back(seen.can)
                .can_fwd(seen.can)
                .profile_open(seen.open)
                .play(|ui| {
                    if Button::new().label("Play").show(ui).clicked() {
                        *play += 1;
                    }
                })
                .show(ui);
            seen.row = Some(out.response.rect);
            seen.back += clicked(out.hist_back.as_ref());
            seen.fwd += clicked(out.hist_fwd.as_ref());
            seen.profile += clicked(out.prof_menu.as_ref());
            seen.palette += clicked(out.palette.as_ref());
        });
        h.run_steps(3);
        h
    }

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn the_search_sits_in_the_middle_of_the_room_and_shrinks_when_it_does_not_fit() {
        let play = PLAY_W + tokens::GAP_S;
        let gaps = 4.0 * tokens::GAP_M;
        let (offset, width) = search_span(1000.0, 300.0, SEARCH_W, 34.0);
        assert_eq!(width, SEARCH_W);
        let before = offset - 300.0;
        let after = 1000.0 - play - (offset + width);
        testing::assert_close(before, after);
        testing::assert_close(
            before,
            (1000.0 - 300.0 - SEARCH_W - play - gaps) / 2.0 + 2.0 * tokens::GAP_M,
        );
        let (offset, width) = search_span(700.0, 300.0, SEARCH_W, 34.0);
        assert_eq!(offset, 300.0 + 2.0 * tokens::GAP_M);
        assert_eq!(width, 700.0 - 300.0 - play - gaps);
        assert_eq!(search_span(400.0, 300.0, SEARCH_W, 34.0).1, 34.0);
    }

    #[test]
    fn the_bar_is_a_raised_rounded_bar_in_the_first_row_of_the_app() {
        let c = colours();
        let h = harness(Seen::default());
        let (room, row) = (
            h.state().room.expect("drawn"),
            h.state().row.expect("drawn"),
        );
        testing::assert_close(row.height(), ROW_H);
        testing::assert_close(row.width(), room.width());
        let bar = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise)
            .expect("the bar is painted");
        assert_eq!(bar.corner_radius, egui::CornerRadius::from(tokens::R_TOP));
        testing::assert_close(bar.rect.left() - row.left(), MARGIN);
        testing::assert_close(bar.rect.top() - row.top(), MARGIN);
        testing::assert_close(row.right() - bar.rect.right(), MARGIN);
        testing::assert_close(bar.rect.bottom(), row.bottom());
        assert_eq!(bar.stroke, Stroke::NONE);
        testing::node(&h, egui::Role::Label, BRAND);
        assert_eq!(testing::text_colour(&h, BRAND), Some(c.brand));
    }

    #[test]
    fn the_brand_is_bold_and_the_profile_semibold_as_in_the_demo() {
        let h = harness(Seen::default());
        let family = |text: &str| testing::text_font(&h, text).map(|f| f.family);
        assert_eq!(family(BRAND), Some(testing::face(theme::BOLD)));
        assert_eq!(family("Beautiful"), Some(testing::face(theme::SEMIBOLD)));
    }

    #[test]
    fn the_history_buttons_are_a_named_group_and_dead_without_a_page_to_go_to() {
        let h = harness(Seen::default());
        testing::node(&h, egui::Role::Group, HISTORY);
        for title in [BACK, FORWARD] {
            let node = testing::node(&h, egui::Role::Button, title);
            assert!(node.accesskit_node().is_disabled(), "{title}");
            testing::assert_close(node.rect().width(), tokens::HSM);
            testing::assert_close(node.rect().height(), tokens::HSM);
        }
        let back = testing::node(&h, egui::Role::Button, BACK).rect();
        let fwd = testing::node(&h, egui::Role::Button, FORWARD).rect();
        testing::assert_close(fwd.left() - back.right(), tokens::GAP_M);
        let live = harness(Seen {
            can: true,
            ..Seen::default()
        });
        for title in [BACK, FORWARD] {
            let node = testing::node(&live, egui::Role::Button, title);
            assert!(!node.accesskit_node().is_disabled(), "{title}");
        }
    }

    #[test]
    fn every_control_reports_its_press() {
        let mut h = harness(Seen {
            can: true,
            ..Seen::default()
        });
        for label in [BACK, FORWARD, "Profile Beautiful", SEARCH, "Play"] {
            testing::node(&h, egui::Role::Button, label).click();
            h.run_steps(2);
        }
        let seen = h.state();
        assert_eq!(
            (seen.back, seen.fwd, seen.profile, seen.palette, seen.play),
            (1, 1, 1, 1, 1)
        );
    }

    #[test]
    fn the_profile_chip_opens_a_menu_and_says_whether_it_is_open() {
        let c = colours();
        for open in [false, true] {
            let h = harness(Seen {
                open,
                ..Seen::default()
            });
            let chip = testing::node(&h, egui::Role::Button, "Profile Beautiful");
            let data = chip.accesskit_node().data();
            assert_eq!(data.has_popup(), Some(HasPopup::Menu));
            assert_eq!(data.is_expanded(), Some(open));
            testing::assert_close(chip.rect().height(), tokens::BTN_HS);
            assert_eq!(testing::text_colour(&h, PROFILE), Some(c.muted));
            assert_eq!(testing::text_colour(&h, "Beautiful"), Some(c.text));
        }
    }

    #[test]
    fn the_search_is_a_field_between_the_chip_and_play_which_keeps_to_the_right() {
        let c = colours();
        let h = harness(Seen::default());
        let row = h.state().row.expect("drawn");
        let chip = testing::node(&h, egui::Role::Button, "Profile Beautiful").rect();
        let field = testing::node(&h, egui::Role::Button, SEARCH).rect();
        let play = testing::node(&h, egui::Role::Button, "Play").rect();
        testing::assert_close(field.height(), tokens::BTN_H);
        assert!(field.width() <= SEARCH_W + 0.1 && field.width() > 34.0);
        assert!(chip.right() < field.left() && field.right() < play.left());
        assert!(
            (play.right() - (row.right() - MARGIN - PAD_R)).abs() <= 1.0,
            "{play:?}"
        );
        assert!(testing::text_colour(&h, SEARCH_KEY).is_some());
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.line));
    }

    #[test]
    fn a_narrow_bar_keeps_the_icon_of_the_brand_and_the_glass_of_the_search() {
        let h = harness(Seen {
            narrow: Some(560.0),
            ..Seen::default()
        });
        assert!(h.query_by_label(BRAND).is_none());
        assert!(testing::text_colour(&h, SEARCH_KEY).is_none());
        let field = testing::node(&h, egui::Role::Button, SEARCH).rect();
        testing::assert_close(field.width(), SEARCH_PL + ICON + SEARCH_PR + 2.0);
    }

    #[test]
    fn setup_shows_only_the_brand_and_a_still_chip() {
        let c = colours();
        let h = harness(Seen {
            setup: true,
            ..Seen::default()
        });
        testing::node(&h, egui::Role::Label, BRAND);
        testing::node(&h, egui::Role::Label, SETUP);
        assert_eq!(testing::text_colour(&h, SETUP), Some(c.muted));
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 0);
        assert_eq!(h.state().play, 0);
    }

    #[test]
    fn high_contrast_adds_a_border() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let c = Colors::of(hc);
        let h = testing::harness_in(hc, |ui| {
            TopBar::new().setup(true).show(ui);
        });
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.fill == c.raise && r.stroke == Stroke::new(1.0, c.line))
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
