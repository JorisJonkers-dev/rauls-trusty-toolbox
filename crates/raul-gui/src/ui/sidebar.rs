// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSidebar.vue`: the sidebar of the app: headed groups of pages; the current page is marked, a
//! running job shows a spinner, and attention shows as the shared dot.
//!
//! The demo's legacy script hears a press through `data-act="nav"`; here [`SidebarOutput::nav`] names the page
//! that was pressed.

use super::dot::Dot;
use super::icon::{self, Icon};
use super::tokens::{self, Colors};
use super::types::{IconName, NavGroup, NavItem};
use eframe::egui::{self, Stroke};

crate::texts!(TEXTS {
    PAGES = "Pages";
    RUNNING = "Running";
    RUNNING_AFTER = "running";
});

/// The padding of the sidebar: sideways and up and down.
pub const PAD: egui::Vec2 = egui::vec2(6.0, 8.0);
/// The text size of a group's heading.
pub const HEAD_FONT: f32 = tokens::rem(0.7);
/// The room between the letters of a heading, in em.
pub const HEAD_SPACING: f32 = 0.08;
/// The room over a heading.
pub const HEAD_PT: f32 = 10.0;
/// The room under a heading.
pub const HEAD_PB: f32 = 4.0;
/// The height of an item.
pub const ITEM_H: f32 = 32.0;
/// The side padding of an item, and of a heading.
pub const ITEM_PX: f32 = 10.0;
/// The gap between the icon and the words of an item.
pub const ITEM_GAP: f32 = 9.0;
/// The side of the spinner of a running job.
pub const SPIN: f32 = 16.0;

/// What the sidebar reports back (`UiSidebar`).
#[derive(Debug, Clone)]
pub struct SidebarOutput {
    /// The response of the whole sidebar.
    pub response: egui::Response,
    /// `nav`: the id of the page whose item was pressed.
    pub nav: Option<String>,
}

/// The sidebar of the app (`UiSidebar`).
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Sidebar<'a> {
    groups: &'a [NavGroup],
    cur: &'a str,
}

/// What assistive technology calls the spinner of the item `label`.
fn running(label: &str) -> String {
    format!("{label}: {RUNNING_AFTER}")
}

impl<'a> Sidebar<'a> {
    /// The sidebar with `groups` of pages, of which `cur` is the open one.
    pub fn new(groups: &'a [NavGroup], cur: &'a str) -> Self {
        Self { groups, cur }
    }

    /// Draws the sidebar and reports a press on one of its items.
    pub fn show(self, ui: &mut egui::Ui) -> SidebarOutput {
        let c = tokens::colors(ui);
        let mut nav = None;
        let builder = egui::UiBuilder::new()
            .layout(egui::Layout::top_down(egui::Align::Min))
            .accessibility_role(egui::Role::Navigation)
            .accessibility_label(PAGES);
        let response = ui
            .scope_builder(builder, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("pages")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                        let width = ui.available_width();
                        ui.add_space(PAD.y);
                        for group in self.groups {
                            head(ui, &c, width, &group.head);
                            for item in &group.items {
                                if entry(ui, &c, width, item, self.cur) {
                                    nav = Some(item.id.clone());
                                }
                            }
                        }
                        // Room that nothing follows has to be taken, or the sidebar ends at its last item.
                        ui.allocate_space(egui::vec2(width, PAD.y));
                    });
            })
            .response;
        SidebarOutput { response, nav }
    }
}

/// Draws the heading of a group.
fn head(ui: &mut egui::Ui, c: &Colors, width: f32, text: &str) {
    let font = tokens::bold(ui, HEAD_FONT);
    let format = egui::text::TextFormat {
        extra_letter_spacing: HEAD_SPACING * font.size,
        font_id: font,
        color: c.muted,
        ..Default::default()
    };
    let galley = ui
        .painter()
        .layout_job(egui::text::LayoutJob::single_section(
            text.to_owned(),
            format,
        ));
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, HEAD_PT + galley.size().y + HEAD_PB),
        egui::Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    let at = egui::pos2(rect.left() + PAD.x + ITEM_PX, rect.top() + HEAD_PT);
    ui.painter().galley(at, galley, c.muted);
}

/// Draws one item and returns whether it was pressed.
fn entry(ui: &mut egui::Ui, c: &Colors, width: f32, item: &NavItem, cur: &str) -> bool {
    let (_, outer) = ui.allocate_space(egui::vec2(width, ITEM_H));
    let rect = outer.shrink2(egui::vec2(PAD.x, 0.0));
    let id = ui.scope_id().with("nav").with(&item.id);
    let response = ui.interact(rect, id, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &item.label));
    let current = item.id == cur;
    if current {
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_aria_current(egui::accesskit::AriaCurrent::Page);
        });
    }
    let on = item.on || current;
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let (fill, colour) = if on {
            (Some(c.raise2), c.text)
        } else if hovered {
            (Some(c.raise), c.text)
        } else {
            (None, c.muted)
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, tokens::BTN_R, fill);
        }
        let mid = rect.center().y;
        let icon_at = egui::pos2(rect.left() + ITEM_PX, mid - icon::SIZE / 2.0);
        Icon::new(item.icon)
            .color(if on { c.accent } else { colour })
            .paint(
                ui,
                egui::Rect::from_min_size(icon_at, egui::Vec2::splat(icon::SIZE)),
            );
        let galley = ui.painter().layout_no_wrap(
            item.label.clone(),
            tokens::medium(ui, tokens::FS),
            colour,
        );
        let text_at = egui::pos2(
            icon_at.x + icon::SIZE + ITEM_GAP,
            mid - galley.size().y / 2.0,
        );
        ui.painter().galley(text_at, galley, colour);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(tokens::FOCUS_OFFSET),
                tokens::BTN_R,
                Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                egui::StrokeKind::Outside,
            );
        }
    }
    if item.busy || item.dot.is_some() {
        // The spinner and the dot sit at the right edge, the dot last.
        let mut trail = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(id.with("trail"))
                .max_rect(rect.shrink2(egui::vec2(ITEM_PX, 0.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        trail.spacing_mut().item_spacing = egui::Vec2::ZERO;
        if let Some(dot) = &item.dot {
            Dot::new(dot.sev, dot.why.clone())
                .after(item.busy)
                .show(&mut trail);
        }
        if item.busy {
            let (spot, spinner) =
                trail.allocate_exact_size(egui::Vec2::splat(SPIN), egui::Sense::hover());
            let name = running(&item.label);
            spinner.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &name));
            Icon::new(IconName::Refresh)
                .size(SPIN)
                .color(c.accent)
                .spin(true)
                .paint(&trail, spot);
            let _spinner = spinner.on_hover_text(RUNNING);
        }
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

crate::texts!(DEMO {
    DEMO_PLAY = "PLAY";
    DEMO_MODS = "MODS";
    DEMO_HOME = "Home";
    DEMO_GAME = "Game settings";
    DEMO_INSTALLED = "Installed";
    DEMO_LOAD = "Load order";
    DEMO_DOCTOR = "Doctor";
    DEMO_WARNING = "1 warning: A plugin is missing its master";
    DEMO_PROBLEM = "2 problems: Two checks failed";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::state;
    use super::types::{NavDot, Sev};
    let item = |id: &str, label: &str, icon: IconName| NavItem {
        id: id.to_owned(),
        label: label.to_owned(),
        icon,
        on: false,
        busy: false,
        dot: None,
    };
    let groups = [
        NavGroup {
            head: DEMO_PLAY.to_owned(),
            items: vec![
                item("home", DEMO_HOME, IconName::Home),
                item("game", DEMO_GAME, IconName::Settings),
            ],
        },
        NavGroup {
            head: DEMO_MODS.to_owned(),
            items: vec![
                NavItem {
                    busy: true,
                    ..item("mods", DEMO_INSTALLED, IconName::Mods)
                },
                NavItem {
                    busy: true,
                    dot: Some(NavDot {
                        sev: Sev::Warn,
                        why: DEMO_WARNING.to_owned(),
                    }),
                    ..item("load", DEMO_LOAD, IconName::Mods)
                },
                NavItem {
                    dot: Some(NavDot {
                        sev: Sev::Err,
                        why: DEMO_PROBLEM.to_owned(),
                    }),
                    ..item("doctor", DEMO_DOCTOR, IconName::Doctor)
                },
            ],
        },
    ];
    let id = ui.scope_id().with("sidebar-demo");
    state::with(
        ui,
        id,
        || "game".to_owned(),
        |ui, cur| {
            // The app gives the sidebar a column of 184 px.
            ui.set_max_width(184.0);
            if let Some(page) = Sidebar::new(&groups, cur).show(ui).nav {
                *cur = page;
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::dot;
    use crate::ui::testing;
    use crate::ui::types::{NavDot, Sev};
    use egui::accesskit::AriaCurrent;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn item(id: &str, label: &str) -> NavItem {
        NavItem {
            id: id.to_owned(),
            label: label.to_owned(),
            icon: IconName::Home,
            on: false,
            busy: false,
            dot: None,
        }
    }

    fn groups() -> Vec<NavGroup> {
        let dot = |why: &str| {
            Some(NavDot {
                sev: Sev::Warn,
                why: why.to_owned(),
            })
        };
        vec![
            NavGroup {
                head: "PLAY".to_owned(),
                items: vec![item("home", "Home"), item("game", "Game")],
            },
            NavGroup {
                head: "MODS".to_owned(),
                items: vec![
                    NavItem {
                        busy: true,
                        ..item("mods", "Mods")
                    },
                    NavItem {
                        busy: true,
                        dot: dot("After the spinner"),
                        ..item("load", "Load")
                    },
                    NavItem {
                        dot: dot("At the edge"),
                        ..item("doctor", "Doctor")
                    },
                    NavItem {
                        on: true,
                        ..item("lists", "Lists")
                    },
                ],
            },
        ]
    }

    #[derive(Default)]
    struct Seen {
        room: Option<egui::Rect>,
        side: Option<egui::Rect>,
        nav: Vec<String>,
    }

    fn harness(groups: &[NavGroup]) -> egui_kittest::Harness<'_, Seen> {
        testing::harness_state(Seen::default(), move |ui, seen| {
            ui.set_max_width(184.0);
            seen.room = Some(ui.max_rect());
            let out = Sidebar::new(groups, "game").show(ui);
            seen.side = Some(out.response.rect);
            seen.nav.extend(out.nav);
        })
    }

    #[test]
    fn the_sidebar_is_a_navigation_of_headed_groups_of_buttons() {
        let c = tokens::Colors::of(theme::Display::default());
        let groups = groups();
        let h = harness(&groups);
        testing::node(&h, egui::Role::Navigation, PAGES);
        for head in ["PLAY", "MODS"] {
            testing::node(&h, egui::Role::Label, head);
            assert_eq!(testing::text_colour(&h, head), Some(c.muted));
        }
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 6);
        let (room, side) = (
            h.state().room.expect("drawn"),
            h.state().side.expect("drawn"),
        );
        testing::assert_close(side.width(), room.width());
        let home = testing::node(&h, egui::Role::Button, "Home").rect();
        let game = testing::node(&h, egui::Role::Button, "Game").rect();
        testing::assert_close(home.height(), ITEM_H);
        testing::assert_close(home.width(), room.width() - 2.0 * PAD.x);
        testing::assert_close(home.left() - room.left(), PAD.x);
        testing::assert_close(game.top(), home.bottom());
        let head = testing::node(&h, egui::Role::Label, "PLAY").rect();
        testing::assert_close(head.top() - side.top(), PAD.y);
        testing::assert_close(home.top(), head.bottom());
    }

    #[test]
    fn the_headings_are_bold_and_the_pages_medium_as_in_the_demo() {
        let groups = groups();
        let h = harness(&groups);
        let family = |text: &str| testing::text_font(&h, text).map(|f| f.family);
        assert_eq!(family("PLAY"), Some(testing::face(theme::BOLD)));
        assert_eq!(family("Home"), Some(testing::face(theme::MEDIUM)));
        assert_eq!(family("Game"), Some(testing::face(theme::MEDIUM)));
    }

    #[test]
    fn the_open_page_is_marked_and_named_as_the_current_one() {
        let c = tokens::Colors::of(theme::Display::default());
        let groups = groups();
        let h = harness(&groups);
        let current = |label: &str| {
            testing::node(&h, egui::Role::Button, label)
                .accesskit_node()
                .aria_current()
        };
        assert_eq!(current("Game"), Some(AriaCurrent::Page));
        assert_eq!(current("Home"), None);
        assert_eq!(current("Lists"), None, "on, but not the open page");
        assert_eq!(testing::text_colour(&h, "Game"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Lists"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Home"), Some(c.muted));
        let marked = testing::rects(&h)
            .iter()
            .filter(|r| r.fill == c.raise2)
            .count();
        assert_eq!(marked, 2);
    }

    #[test]
    fn a_press_names_the_page_and_the_pointer_lights_an_item() {
        let c = tokens::Colors::of(theme::Display::default());
        let groups = groups();
        let mut h = harness(&groups);
        assert!(!testing::painted(&h, c.raise));
        testing::node(&h, egui::Role::Button, "Home").hover();
        h.run_steps(2);
        assert!(testing::painted(&h, c.raise));
        assert_eq!(testing::text_colour(&h, "Home"), Some(c.text));
        testing::node(&h, egui::Role::Button, "Doctor").click();
        h.run_steps(2);
        assert_eq!(h.state().nav, ["doctor"]);
    }

    #[test]
    fn a_running_job_shows_a_named_spinner_and_attention_shows_the_dot() {
        let groups = groups();
        let mut h = harness(&groups);
        h.run_steps(2);
        assert_eq!(running("Mods"), "Mods: running");
        let mods = testing::node(&h, egui::Role::Button, "Mods").rect();
        let spinner = testing::node(&h, egui::Role::Image, "Mods: running").rect();
        testing::assert_close(spinner.width(), SPIN);
        testing::assert_close(mods.right() - spinner.right(), ITEM_PX);
        testing::assert_close(spinner.center().y, mods.center().y);
        // After a spinner the dot keeps a little room; alone it sits at the right edge.
        let load = testing::node(&h, egui::Role::Button, "Load").rect();
        let after = testing::node(&h, egui::Role::Image, "After the spinner").rect();
        let turning = testing::node(&h, egui::Role::Image, "Load: running").rect();
        testing::assert_close(load.right() - after.right(), ITEM_PX);
        testing::assert_close(after.width(), dot::SIZE + dot::AFTER_GAP);
        testing::assert_close(turning.right(), after.left());
        let doctor = testing::node(&h, egui::Role::Button, "Doctor").rect();
        let alone = testing::node(&h, egui::Role::Image, "At the edge").rect();
        testing::assert_close(alone.width(), dot::SIZE);
        testing::assert_close(doctor.right() - alone.right(), ITEM_PX);
        assert_eq!(h.query_all_by_role(egui::Role::Image).count(), 4);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
