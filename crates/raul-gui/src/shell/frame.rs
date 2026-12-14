// SPDX-License-Identifier: GPL-3.0-only
//! The frame of the window, built from `crate::ui` only (the demo's `App.vue`): the top bar over everything, the
//! sidebar and the page side by side, the footer under everything. Setup has the top bar's Setup chip and no sidebar.
//!
//! This is the seam every page port follows: [`show`] takes plain data ([`ShellView`]) and the page
//! ([`PageSlots`]), draws, and hands back what the person did ([`FrameEvents`]). It keeps no state and runs no
//! command; [`super::App`] builds the view data and acts on the events.
//!
//! The demo's `UiWindow` is the window of its desk; here the system draws the window and its title bar, so the frame
//! is the window's content. Below [`NARROW`] the app has no room for the demo's sidebar: the pages wrap in a bar under
//! the top bar instead, as the app did before.

use super::play::{PlayButton, PlayPress};
use super::status::{FooterView, Tone};
use crate::catalogue as msg;
use crate::ui::button::{Button, Kind};
use crate::ui::dot::Dot;
use crate::ui::footer::Footer;
use crate::ui::kbd::Kbd;
use crate::ui::page::Page;
use crate::ui::setup_layout::SetupLayout;
use crate::ui::sidebar::Sidebar;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tokens;
use crate::ui::top_bar::{self, TopBar};
use crate::ui::types::NavGroup;
use eframe::egui;
use raul_ui_model::pages::PageId;

crate::texts!(TEXTS {
    MAIN_SETUP = "Setup";
    SHORTCUT_KEY = "?";
});

/// Below this width the sidebar wraps into a bar under the top bar.
pub const NARROW: f32 = 860.0;
/// The sidebar's column (`grid-template-columns: 184px 1fr`).
pub const SIDEBAR_W: f32 = 184.0;
/// The widest the content of a page gets: the scrolling area's side padding grows past it (`--gut`).
pub const CONTENT_MAX: f32 = 1200.0;
/// The room between the items of the narrow bar of pages.
const NARROW_GAP: f32 = tokens::GAP_S;

/// What the window shows: the top bar's mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Setup: the brand and the Setup chip, no sidebar.
    Setup,
    /// The app: history, the profile, the search and Play, and the sidebar.
    App,
}

/// Everything the frame draws, as plain data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellView {
    /// Setup or the app.
    pub mode: Mode,
    /// The name of the active profile.
    pub profile: String,
    /// There is a view to go back to.
    pub can_back: bool,
    /// There is a view to go forward to.
    pub can_fwd: bool,
    /// The profile menu is open.
    pub profile_open: bool,
    /// The Play button.
    pub play: PlayButton,
    /// The sidebar's groups.
    pub nav: Vec<NavGroup>,
    /// The id of the sidebar item of the page on show.
    pub cur: String,
    /// The footer.
    pub footer: FooterView,
    /// The key of the page on show, which tells one page from the next.
    pub page_key: String,
    /// What the page area is called (`<main aria-label>`).
    pub title: String,
}

/// A press in the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// A page in the sidebar.
    Nav(PageId),
    /// Back.
    Back,
    /// Forward.
    Forward,
    /// The search, which opens the palette.
    Search,
    /// Play, and what it asks for.
    Play(PlayPress),
    /// The brand during setup: leave setup for Home.
    LeaveSetup,
    /// Shortcuts in the footer.
    Shortcuts,
    /// Copy details of a failed status line.
    CopyDetails(msg::ErrorText),
}

/// What the person did in the frame.
#[derive(Debug, Default)]
pub struct FrameEvents {
    /// What was pressed, if anything.
    pub press: Option<Press>,
    /// The profile chip, which the profile menu opens under; `None` in setup.
    pub profile_chip: Option<egui::Response>,
}

/// The page the frame shows in its page area. Its three parts are drawn in this order.
pub trait PageSlots {
    /// The page's bar, which stays at the top while the body scrolls (`UiPage`'s `bar`).
    fn bar(&mut self, ui: &mut egui::Ui);
    /// The page's body, in the page's scrolling area.
    fn body(&mut self, ui: &mut egui::Ui);
    /// What floats over the bottom of the page area (the action bars), drawn last in the `Ui` of the whole area.
    fn over(&mut self, ui: &mut egui::Ui);
    /// The widest column the page keeps, centred in the page area (Setup's `.wiz .inner`); `None` for the width of
    /// the content (`--gut`).
    fn column(&self) -> Option<f32> {
        None
    }
    /// Whether the body keeps the room after its last block itself (the old pages' adapter does); the frame leaves the
    /// room after the body of every other page.
    fn keeps_end_room(&self) -> bool {
        false
    }
    /// Whether the page area is Setup's screen (`UiSetupLayout`) instead of an app page: `Some((welcome, key))` puts
    /// the stepper (the bar slot, left out on the welcome screen), the step (the body slot) and Back and Next (the
    /// nav slot) in the layout that centres them and scrolls only what is taller than the window; a new `key` starts
    /// the screen at its top. Setup is the only page that does; `None`, the default, is an app page.
    fn setup_screen(&self) -> Option<(bool, String)> {
        None
    }
    /// Back and Next under the step, for Setup's screen.
    fn nav(&mut self, ui: &mut egui::Ui) {
        let _ = ui;
    }
}

/// The side padding of the scrolling area of a page in a page area `width` wide (`--gut`).
pub fn gutter(width: f32) -> f32 {
    ((width - CONTENT_MAX) / 2.0).max(tokens::PAD)
}

/// Draws the frame around `page` in the whole of `ui` and reports what the person did.
pub fn show(ui: &mut egui::Ui, view: &ShellView, page: &mut dyn PageSlots) -> FrameEvents {
    let c = tokens::colors(ui);
    let full = ui.max_rect();
    ui.painter().rect_filled(full, 0.0, c.bg);
    let mut events = FrameEvents::default();
    let top = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), top_bar::ROW_H));
    let foot = egui::Rect::from_min_max(
        egui::pos2(full.left(), full.bottom() - crate::ui::footer::HEIGHT),
        full.max,
    );
    region(ui, "top", top, |ui| top_row(ui, view, &mut events));
    let mut middle =
        egui::Rect::from_min_max(egui::pos2(full.left(), top.bottom()), foot.right_top());
    if view.mode == Mode::App {
        if full.width() < NARROW {
            let used = region(ui, "pages", middle, |ui| {
                narrow_nav(ui, &view.nav, &view.cur, &mut events);
            });
            middle.min.y = used.bottom();
        } else {
            let side = egui::Rect::from_min_max(
                middle.min,
                egui::pos2(middle.left() + SIDEBAR_W, middle.bottom()),
            );
            region(ui, "side", side, |ui| {
                let out = Sidebar::new(&view.nav, &view.cur).show(ui);
                if let Some(page) = out.nav.as_deref().and_then(super::nav::page_of) {
                    events.press = Some(Press::Nav(page));
                }
            });
            middle.min.x = side.right();
        }
    }
    main(ui, view, middle, page);
    region(ui, "foot", foot, |ui| {
        footer(ui, &view.footer, &mut events);
    });
    events
}

/// Draws `add` in a child of `ui` that holds `rect`, and returns what it used.
fn region(
    ui: &mut egui::Ui,
    salt: &str,
    rect: egui::Rect,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::Rect {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    add(&mut child);
    child.min_rect()
}

/// The top bar: Setup's, or the app's with Play.
fn top_row(ui: &mut egui::Ui, view: &ShellView, events: &mut FrameEvents) {
    if view.mode == Mode::Setup {
        let out = TopBar::new().setup(true).show(ui);
        if leave_setup(ui, out.response.rect) {
            events.press = Some(Press::LeaveSetup);
        }
        return;
    }
    let play = &view.play;
    let mut pressed = None;
    let out = TopBar::new()
        .profile(view.profile.clone())
        .can_back(view.can_back)
        .can_fwd(view.can_fwd)
        .profile_open(view.profile_open)
        .play(|ui| {
            if play_button(ui, play).clicked() {
                pressed = play.press;
            }
        })
        .show(ui);
    let clicked = |r: Option<egui::Response>| r.is_some_and(|r| r.clicked());
    events.press = if let Some(play) = pressed {
        Some(Press::Play(play))
    } else if clicked(out.hist_back) {
        Some(Press::Back)
    } else if clicked(out.hist_fwd) {
        Some(Press::Forward)
    } else if clicked(out.palette) {
        Some(Press::Search)
    } else {
        None
    };
    events.profile_chip = out.prof_menu;
}

/// Play as the view says.
fn play_button(ui: &mut egui::Ui, play: &PlayButton) -> egui::Response {
    let mut button = Button::new()
        .kind(play.kind)
        .icon(play.icon)
        .label(play.label.clone())
        .busy(play.busy)
        .dis(play.dis)
        .k(egui::Id::unique("shell-play"));
    if let Some(title) = &play.title {
        button = button.title(title.clone());
    }
    button.show(ui)
}

/// During setup the brand is the way out for a mouse or the keyboard, which the demo does not have: a button over the
/// brand of the bar in `row` that opens Home. Returns whether it was pressed.
fn leave_setup(ui: &mut egui::Ui, row: egui::Rect) -> bool {
    let c = tokens::colors(ui);
    let inner_left = row.left() + top_bar::MARGIN + top_bar::PAD_L;
    let inner_width = row.width() - 2.0 * top_bar::MARGIN - top_bar::PAD_L - top_bar::PAD_R;
    let words = if inner_width <= top_bar::BRAND_NARROW {
        0.0
    } else {
        tokens::GAP_M
            + ui.painter()
                .layout_no_wrap(
                    top_bar::BRAND.to_owned(),
                    tokens::bold(ui, tokens::FS),
                    c.brand,
                )
                .size()
                .x
    };
    let mid = (row.top() + top_bar::MARGIN + row.bottom()) / 2.0;
    let rect = egui::Rect::from_min_max(
        egui::pos2(inner_left, mid - top_bar::BRAND_ICON / 2.0),
        egui::pos2(
            inner_left + top_bar::BRAND_ICON + words,
            mid + top_bar::BRAND_ICON / 2.0,
        ),
    );
    let button = ui
        .interact(
            rect,
            egui::Id::unique("shell-leave-setup"),
            egui::Sense::click(),
        )
        .on_hover_text(msg::LEAVE_SETUP_HOVER)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, msg::LEAVE_SETUP));
    if button.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(tokens::FOCUS_OFFSET),
            tokens::BTN_R,
            egui::Stroke::new(tokens::FOCUS_WIDTH, c.focus),
            egui::StrokeKind::Outside,
        );
    }
    button.clicked()
}

/// The pages in a bar that wraps, for a window too narrow for the sidebar: each page a button, the open one pressed,
/// its attention dot after it.
fn narrow_nav(ui: &mut egui::Ui, groups: &[NavGroup], cur: &str, events: &mut FrameEvents) {
    ui.add_space(tokens::GAP_S);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(NARROW_GAP, NARROW_GAP);
        ui.add_space(top_bar::MARGIN);
        for item in groups.iter().flat_map(|g| g.items.iter()) {
            let pressed = Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .icon(item.icon)
                .label(item.label.clone())
                .pressed(item.on || item.id == cur)
                .k(egui::Id::unique(("shell-narrow-nav", item.id.as_str())))
                .show(ui)
                .clicked();
            if pressed {
                events.press = super::nav::page_of(&item.id).map(Press::Nav);
            }
            if let Some(dot) = &item.dot {
                Dot::new(dot.sev, dot.why.clone()).show(ui);
            }
        }
    });
    ui.add_space(tokens::GAP_S);
}

/// The page area: the page in its container, in the padded scrolling area of an app page, then what floats over it.
fn main(ui: &mut egui::Ui, view: &ShellView, area: egui::Rect, page: &mut dyn PageSlots) {
    let label = if view.mode == Mode::Setup {
        MAIN_SETUP.to_owned()
    } else {
        view.title.clone()
    };
    let builder = egui::UiBuilder::new()
        .id_salt("main")
        .max_rect(area)
        .layout(egui::Layout::top_down(egui::Align::Min))
        .accessibility_role(egui::Role::Main)
        .accessibility_label(label);
    let scope = ui.scope_builder(builder, |ui| {
        ui.set_clip_rect(area.intersect(ui.clip_rect()));
        ui.set_min_size(area.size());
        if let Some((welcome, key)) = page.setup_screen() {
            let slots = std::cell::RefCell::new(&mut *page);
            let mut layout = SetupLayout::new()
                .welcome(welcome)
                .page_key(key)
                .nav(|ui| slots.borrow_mut().nav(ui));
            if !welcome {
                layout = layout.stepper(|ui| slots.borrow_mut().bar(ui));
            }
            layout.show(ui, |ui| slots.borrow_mut().body(ui));
            page.over(ui);
            return;
        }
        let gut = page.column().map_or_else(
            || gutter(area.width()),
            |column| ((area.width() - column) / 2.0).max(tokens::PAD),
        );
        let room = egui::Rect::from_min_max(
            egui::pos2(area.left() + gut, area.top() + tokens::PAD),
            egui::pos2(area.right() - gut, area.bottom()),
        );
        let mut inner = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("page")
                .max_rect(room)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let slots = std::cell::RefCell::new(&mut *page);
        Page::new(view.page_key.clone())
            .bar(|ui| slots.borrow_mut().bar(ui))
            .show(&mut inner, |ui| {
                let top = ui.max_rect().top();
                slots.borrow_mut().body(ui);
                if !slots.borrow().keeps_end_room() {
                    end_room(ui, top);
                }
            });
        drop(inner);
        page.over(ui);
    });
    // A `Ui` has no bounds in the accessibility tree of its own; the page area is a thing with a place.
    ui.ctx().accesskit_node_builder(scope.response.id, |node| {
        node.set_bounds(egui::accesskit::Rect {
            x0: area.min.x.into(),
            y0: area.min.y.into(),
            x1: area.max.x.into(),
            y1: area.max.y.into(),
        });
    });
}

/// The room after the last block of a body that does not fit, so scrolling clears it from the action bar over the page;
/// a body that ends above the bar has no use for it and does not scroll into empty space (the same rule as the old
/// pages'). `top` is where the body's content starts.
fn end_room(ui: &mut egui::Ui, top: f32) {
    let bar = crate::layout::ABAR_BOTTOM + crate::layout::ABAR_HEIGHT;
    let viewport = ui.clip_rect().height();
    let drawn = ui.min_rect().bottom();
    if drawn - top > viewport - bar {
        // From where the next block would start, whether or not a gap already follows the last one.
        ui.add_space((drawn + crate::layout::PAGE_END_ROOM - ui.cursor().min.y).max(0.0));
    }
    #[cfg(test)]
    {
        let probe = super::legacy_page::PageScroll {
            content_height: ui.min_rect().height(),
            drawn_bottom: drawn,
            content_top: top,
            viewport_height: viewport,
        };
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::unique(super::legacy_page::PAGE_SCROLL_PROBE),
                probe,
            );
        });
    }
}

/// The footer: Shortcuts at the right, in the demo's footer, and at the left the app's status line, with Copy details
/// when it failed. The demo's footer has no status; the line sits in the room the right end leaves.
fn footer(ui: &mut egui::Ui, view: &FooterView, events: &mut FrameEvents) {
    let foot = Footer::new().show(ui, |ui| {
        if view.shortcuts
            && Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .label(msg::SHORTCUTS)
                .show_with(ui, |ui| {
                    Kbd::new().show(ui, |ui| {
                        ui.add(egui::Label::new(SHORTCUT_KEY).selectable(false));
                    });
                })
                .clicked()
        {
            events.press = Some(Press::Shortcuts);
        }
    });
    let end = crate::ui::toolbar::end_size(ui.ctx(), foot.id.with("end")).map_or(0.0, |s| s.x);
    let room = egui::Rect::from_min_max(
        egui::pos2(foot.rect.left() + tokens::PAD, foot.rect.top()),
        egui::pos2(
            (foot.rect.right() - tokens::PAD - end - crate::ui::footer::GAP)
                .max(foot.rect.left() + tokens::PAD),
            foot.rect.bottom(),
        ),
    );
    let mut line = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("status")
            .max_rect(room)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    line.set_clip_rect(room.intersect(ui.clip_rect()));
    line.spacing_mut().item_spacing.x = crate::ui::footer::GAP;
    let c = tokens::colors(&line);
    let line_font = tokens::regular(&line, crate::ui::footer::FONT);
    let words = |text: &str, colour| {
        egui::Label::new(
            egui::RichText::new(text)
                .font(line_font.clone())
                .color(colour),
        )
        .truncate()
        .selectable(false)
    };
    match view.tone {
        Tone::Failed(why) => {
            // Copy details keeps its place at the end of the room; the line before it is cut short when the room is.
            line.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if Button::new()
                    .kind(Kind::Ghost)
                    .sm(true)
                    .label(msg::COPY_DETAILS)
                    .show(ui)
                    .clicked()
                {
                    events.press = Some(Press::CopyDetails(why));
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    Status::new()
                        .kind(StatusKind::Err)
                        .title(why.detail)
                        .show(ui);
                    ui.add(words(&view.line, c.err));
                });
            });
        }
        Tone::Busy => {
            Status::new()
                .kind(StatusKind::Info)
                .title(crate::ui::sidebar::RUNNING)
                .show(&mut line);
            line.add(words(&view.line, c.muted));
        }
        Tone::Idle => {
            line.add(words(&view.line, c.muted));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play_state::PlayState;
    use crate::shell::{nav, play};
    use crate::ui::testing;
    use crate::ui::types::{NavDot, Sev};
    use egui::accesskit::AriaCurrent;
    use egui_kittest::kittest::{By, NodeT, Queryable};
    use raul_ui_model::pages::View;

    /// What the frame reported and where it put the page, over the frames a test ran.
    #[derive(Default)]
    struct Seen {
        view: Option<ShellView>,
        presses: Vec<Press>,
        chip: u32,
        full: Option<egui::Rect>,
        page: Option<egui::Rect>,
        area: Option<egui::Rect>,
        clicks: u32,
    }

    /// A page that reports where it was put and counts the presses of its one button.
    struct Probe<'a> {
        page: &'a mut Option<egui::Rect>,
        area: &'a mut Option<egui::Rect>,
        clicks: &'a mut u32,
    }

    impl PageSlots for Probe<'_> {
        fn bar(&mut self, ui: &mut egui::Ui) {
            ui.label("The page's bar");
        }

        fn body(&mut self, ui: &mut egui::Ui) {
            *self.page = Some(ui.max_rect());
            if Button::new().label("In the page").show(ui).clicked() {
                *self.clicks += 1;
            }
        }

        fn over(&mut self, ui: &mut egui::Ui) {
            *self.area = Some(ui.max_rect());
        }
    }

    /// The app at Home: Load order has a warning, LOD runs a job, and Back and Forward both have somewhere to go.
    fn app_view() -> ShellView {
        let dot_of = |page| {
            (page == PageId::LoadOrder).then(|| NavDot {
                sev: Sev::Warn,
                why: "1 warning".to_owned(),
            })
        };
        let view = View::Page(PageId::Home);
        ShellView {
            mode: Mode::App,
            profile: "Default".to_owned(),
            can_back: true,
            can_fwd: true,
            profile_open: false,
            play: play::play_button(&PlayState::Ready, 0),
            nav: nav::nav_groups(view, dot_of, &[PageId::Lod]),
            cur: nav::current_id(view).to_owned(),
            footer: FooterView {
                line: "Ready".to_owned(),
                tone: Tone::Idle,
                shortcuts: true,
            },
            page_key: "home".to_owned(),
            title: "Home".to_owned(),
        }
    }

    fn harness<'a>(view: ShellView, size: [f32; 2]) -> egui_kittest::Harness<'a, Seen> {
        let seen = Seen {
            view: Some(view),
            ..Seen::default()
        };
        let mut h = egui_kittest::Harness::builder()
            .with_size(size)
            .with_context_setup(crate::set_up)
            .build_ui_state(
                |ui, seen: &mut Seen| {
                    let view = seen.view.clone().expect("a view");
                    seen.full = Some(ui.max_rect());
                    let mut page = Probe {
                        page: &mut seen.page,
                        area: &mut seen.area,
                        clicks: &mut seen.clicks,
                    };
                    let out = show(ui, &view, &mut page);
                    seen.presses.extend(out.press);
                    seen.chip += u32::from(out.profile_chip.is_some_and(|r| r.clicked()));
                },
                seen,
            );
        h.run_steps(4);
        h
    }

    #[test]
    fn every_page_in_the_sidebar_reports_itself_when_pressed() {
        let mut h = harness(app_view(), [1280.0, 800.0]);
        for page in PageId::ALL {
            testing::node(&h, egui::Role::Button, nav::page_title(page)).click();
            h.run_steps(2);
            assert_eq!(
                h.state().presses.last(),
                Some(&Press::Nav(page)),
                "{page:?}"
            );
        }
        assert_eq!(h.state().presses.len(), PageId::ALL.len());
    }

    #[test]
    fn a_dot_and_a_spinner_sit_in_their_items_and_the_open_page_is_current() {
        let h = harness(app_view(), [1280.0, 800.0]);
        let order = testing::node(&h, egui::Role::Button, nav::page_title(PageId::LoadOrder));
        let dot = testing::node(&h, egui::Role::Image, "1 warning");
        assert!(
            order.rect().contains_rect(dot.rect()),
            "the dot is in Load order"
        );
        let lod = testing::node(&h, egui::Role::Button, nav::page_title(PageId::Lod));
        let running = format!("{}: running", nav::page_title(PageId::Lod));
        let spinner = testing::node(&h, egui::Role::Image, &running);
        assert!(
            lod.rect().contains_rect(spinner.rect()),
            "the spinner is in LOD"
        );
        let home = testing::node(&h, egui::Role::Button, nav::page_title(PageId::Home));
        assert_eq!(
            home.accesskit_node().aria_current(),
            Some(AriaCurrent::Page)
        );
        assert_eq!(order.accesskit_node().aria_current(), None);
    }

    #[test]
    fn the_top_bar_reports_history_the_profile_search_and_play() {
        let mut h = harness(app_view(), [1280.0, 800.0]);
        for label in [
            top_bar::BACK,
            top_bar::FORWARD,
            "Profile Default",
            top_bar::SEARCH,
            msg::PLAY,
        ] {
            testing::node(&h, egui::Role::Button, label).click();
            h.run_steps(2);
        }
        let seen = h.state();
        assert_eq!(seen.chip, 1);
        assert_eq!(
            seen.presses,
            vec![
                Press::Back,
                Press::Forward,
                Press::Search,
                Press::Play(PlayPress::Play)
            ]
        );
    }

    #[test]
    fn play_that_cannot_be_pressed_reports_nothing() {
        let mut view = app_view();
        view.play = play::play_button(&PlayState::Starting, 0);
        let mut h = harness(view, [1280.0, 800.0]);
        let play = h
            .query_all_by_role(egui::Role::Button)
            .find(|n| n.accesskit_node().is_disabled())
            .expect("a Play that cannot be pressed");
        play.click();
        h.run_steps(2);
        assert_eq!(h.state().presses, Vec::new());
    }

    #[test]
    fn the_frame_follows_the_demos_grid() {
        let h = harness(app_view(), [1280.0, 800.0]);
        let seen = h.state();
        let (full, area) = (seen.full.expect("drawn"), seen.area.expect("drawn"));
        // `grid-template-rows: 52px 1fr 28px` and `grid-template-columns: 184px 1fr`.
        testing::assert_close(area.top() - full.top(), top_bar::ROW_H);
        testing::assert_close(area.left() - full.left(), SIDEBAR_W);
        testing::assert_close(full.bottom() - area.bottom(), crate::ui::footer::HEIGHT);
        testing::assert_close(area.right(), full.right());
        let page = seen.page.expect("drawn");
        let gut = gutter(area.width());
        testing::assert_close(page.left(), area.left() + gut);
        testing::assert_close(page.right(), area.right() - gut);
        let home = testing::node(&h, egui::Role::Button, nav::page_title(PageId::Home));
        assert!(
            home.rect().right() <= full.left() + SIDEBAR_W + 0.5,
            "{:?}",
            home.rect()
        );
    }

    #[test]
    fn a_wide_window_keeps_the_content_at_its_widest_and_centres_it() {
        let h = harness(app_view(), [1920.0, 800.0]);
        let page = h.state().page.expect("drawn");
        testing::assert_close(page.width(), CONTENT_MAX);
        testing::assert_close(
            gutter(1920.0 - SIDEBAR_W),
            (1920.0 - SIDEBAR_W - CONTENT_MAX) / 2.0,
        );
        testing::assert_close(gutter(600.0), tokens::PAD);
    }

    #[test]
    fn the_page_is_in_the_main_area_that_names_it_and_takes_its_own_presses() {
        let mut h = harness(app_view(), [1280.0, 800.0]);
        let main = h.get_by_role_and_label(egui::Role::Main, "Home");
        let inside = testing::node(&h, egui::Role::Button, "In the page");
        assert!(main.rect().contains_rect(inside.rect()));
        assert!(h.query_by_label("The page's bar").is_some());
        inside.click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn setup_has_the_brand_that_leaves_it_and_no_sidebar_history_or_play() {
        let mut view = app_view();
        view.mode = Mode::Setup;
        let mut h = harness(view, [1280.0, 800.0]);
        assert!(
            h.query_by_role(egui::Role::Navigation).is_none(),
            "no sidebar"
        );
        for gone in [top_bar::BACK, top_bar::SEARCH, msg::PLAY, "Profile Default"] {
            assert!(h.query_by_label(gone).is_none(), "{gone}");
        }
        assert!(
            h.query_by_role_and_label(egui::Role::Label, top_bar::SETUP)
                .is_some()
        );
        h.get_by_role_and_label(egui::Role::Main, MAIN_SETUP);
        let leave = testing::node(&h, egui::Role::Button, msg::LEAVE_SETUP);
        let brand = h.get_by_role_and_label(egui::Role::Label, top_bar::BRAND);
        assert!(
            leave.rect().intersects(brand.rect()),
            "{:?} over {:?}",
            leave.rect(),
            brand.rect()
        );
        leave.click();
        h.run_steps(2);
        assert_eq!(h.state().presses, vec![Press::LeaveSetup]);
        // The page has the whole width: no sidebar beside it.
        let seen = h.state();
        testing::assert_close(
            seen.area.expect("drawn").left(),
            seen.full.expect("drawn").left(),
        );
    }

    #[test]
    fn the_keyboard_goes_through_the_top_bar_then_the_sidebar_then_the_page_then_the_footer() {
        let view = app_view();
        let pages: Vec<String> = view
            .nav
            .iter()
            .flat_map(|g| g.items.iter().map(|i| i.label.clone()))
            .collect();
        let mut h = harness(view, [1280.0, 800.0]);
        let mut order = Vec::new();
        for _ in 0..pages.len() + 7 {
            h.key_press(egui::Key::Tab);
            h.run_steps(2);
            let focused = h
                .root()
                .query_all(By::new())
                .find(|n| n.accesskit_node().is_focused())
                .and_then(|n| n.accesskit_node().label())
                .unwrap_or_default();
            order.push(focused);
        }
        let mut want: Vec<String> = [
            top_bar::BACK,
            top_bar::FORWARD,
            "Profile Default",
            top_bar::SEARCH,
            msg::PLAY,
        ]
        .map(str::to_owned)
        .to_vec();
        want.extend(pages);
        want.push("In the page".to_owned());
        want.push(msg::SHORTCUTS.to_owned());
        assert_eq!(order[..want.len()], want, "{order:?}");
    }

    #[test]
    fn the_footer_reports_shortcuts_and_a_failure_it_can_copy() {
        let mut view = app_view();
        view.footer = FooterView {
            line: msg::STATUS_FAILED.what.to_owned(),
            tone: Tone::Failed(msg::STATUS_FAILED),
            shortcuts: true,
        };
        let mut h = harness(view, [1280.0, 800.0]);
        assert!(h.query_by_label(msg::STATUS_FAILED.what).is_some());
        testing::node(&h, egui::Role::Button, msg::COPY_DETAILS).click();
        h.run_steps(2);
        testing::node(&h, egui::Role::Button, msg::SHORTCUTS).click();
        h.run_steps(2);
        let seen = h.state();
        assert_eq!(
            seen.presses,
            vec![Press::CopyDetails(msg::STATUS_FAILED), Press::Shortcuts]
        );
    }

    #[test]
    fn work_that_runs_shows_its_line_with_the_running_mark_and_setup_has_no_shortcuts() {
        let mut view = app_view();
        view.mode = Mode::Setup;
        view.footer = FooterView {
            line: "Sorting · 42 %".to_owned(),
            tone: Tone::Busy,
            shortcuts: false,
        };
        let h = harness(view, [1280.0, 800.0]);
        assert!(h.query_by_label("Sorting · 42 %").is_some());
        assert!(
            h.query_by_label(crate::ui::sidebar::RUNNING).is_some(),
            "the running mark"
        );
        assert!(h.query_by_label(msg::SHORTCUTS).is_none());
    }

    #[test]
    fn a_narrow_window_puts_the_pages_in_a_bar_that_reports_them() {
        let mut h = harness(app_view(), [600.0, 800.0]);
        assert!(
            h.query_by_role(egui::Role::Navigation).is_none(),
            "no sidebar"
        );
        assert!(h.query_by_label("PLAY").is_none(), "no group heads");
        let lod = testing::node(&h, egui::Role::Button, nav::page_title(PageId::Lod));
        let bar_bottom = lod.rect().bottom();
        assert!(lod.rect().right() <= 600.0);
        lod.click();
        assert!(h.query_by_label("1 warning").is_some(), "the dot is kept");
        h.run_steps(2);
        assert_eq!(h.state().presses, vec![Press::Nav(PageId::Lod)]);
        let area = h.state().area.expect("drawn");
        assert!(
            area.top() > bar_bottom - 0.5,
            "the page starts under the bar"
        );
    }
}
