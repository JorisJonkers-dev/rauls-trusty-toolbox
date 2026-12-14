// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPageBar.vue`: the one page bar: icon, title, chips, status, actions on the right; then the tabs;
//! then the list tools, search on the left and filters on the right. The status is a text, or the `status` slot
//! (`UiStatus`), and an optional muted note after it. `back` shows the Back button in place of the icon. It is the
//! `pbar` place.
//!
//! The demo passes the tabs as tuples and the current tab as `v-model:tab`; here [`PageBar::tabs`] takes the
//! [`Tab`]s of the tab strip and the current tab together. The demo has a prop and a slot called `status`; here
//! the slot is [`PageBar::status_slot`]. On an app page the demo's bar sticks to the top of the scrolling page;
//! here the page draws it over its scrolling body (`UiPage`). The wider padding the demo gives the count of
//! the list tools is not ported: the count is the chip as it is.

use super::button::{Button, Kind};
use super::chip::Chip;
use super::context::{self, Area, Place};
use super::icon::Icon;
use super::tabs::{Tab, Tabs};
use super::tokens;
use super::toolbar::{self, Slot};
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    BACK = "Back";
});

/// The height of the first line: icon, title, chips, status and actions.
pub const LINE_H: f32 = 52.0;
/// The gap between the parts of the first line.
pub const LINE_GAP: f32 = 10.0;
/// The side of the square the icon sits in.
pub const ICON_BOX: f32 = 30.0;
/// The side of the icon.
pub const ICON: f32 = 18.0;
/// The text size of the title.
pub const TITLE_FONT: f32 = tokens::rem(1.2);
/// The level of the title (`h1`).
pub const TITLE_LEVEL: usize = 1;
/// The room over the list tools when no tabs stand over them.
pub const LIST_PT: f32 = 6.0;
/// The width of the line under the bar, and of the line between the tabs and the list tools.
pub const BORDER: f32 = 1.0;

/// What a page bar reports back (`UiPageBar`).
#[derive(Debug, Clone)]
pub struct PageBarOutput {
    /// The response of the whole bar: `changed()` says that another tab became the current one.
    pub response: egui::Response,
    /// `@back`: the Back button was pressed.
    pub back: bool,
}

/// The one page bar (`UiPageBar`).
#[must_use]
pub struct PageBar<'a> {
    icon: Option<IconName>,
    title: String,
    status: Option<String>,
    note: Option<String>,
    back: bool,
    tabs: Option<(&'a [Tab], &'a mut Option<String>)>,
    count: Option<String>,
    chips: Option<Slot<'a>>,
    status_slot: Option<Slot<'a>>,
    actions: Option<Slot<'a>>,
    search: Option<Slot<'a>>,
    filters: Option<Slot<'a>>,
}

/// `text` on one line, cut short with an ellipsis at `max_width`.
fn one_line(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        ..Default::default()
    };
    ui.painter().layout_job(job)
}

impl<'a> PageBar<'a> {
    /// The bar of the page called `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            icon: None,
            title: title.into(),
            status: None,
            note: None,
            back: false,
            tabs: None,
            count: None,
            chips: None,
            status_slot: None,
            actions: None,
            search: None,
            filters: None,
        }
    }

    /// `icon`: the icon of the page, before the title.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `status`: a muted text after the title.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// `note`: a muted line after the status (checked two minutes ago).
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// `back`: the Back button in place of the icon.
    pub fn back(mut self, back: bool) -> Self {
        self.back = back;
        self
    }

    /// `tabs` and `v-model:tab`: the tabs of the page under the first line, and the current one.
    pub fn tabs(mut self, tabs: &'a [Tab], tab: &'a mut Option<String>) -> Self {
        self.tabs = Some((tabs, tab));
        self
    }

    /// `count`: the result count of the list tools, after the filters (3 versions, 2 of 5).
    pub fn count(mut self, count: impl Into<String>) -> Self {
        self.count = Some(count.into());
        self
    }

    /// `#chips`: the chips after the title.
    pub fn chips(mut self, chips: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.chips = Some(Box::new(chips));
        self
    }

    /// `#status`: the status after the title, in place of the text.
    pub fn status_slot(mut self, status: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.status_slot = Some(Box::new(status));
        self
    }

    /// `#actions`: the actions of the page, at the right of the first line.
    pub fn actions(mut self, actions: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// `#search`: the search of the list tools, on the left.
    pub fn search(mut self, search: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.search = Some(Box::new(search));
        self
    }

    /// `#filters`: the filters of the list tools, on the right.
    pub fn filters(mut self, filters: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.filters = Some(Box::new(filters));
        self
    }

    /// Draws the bar and reports a press on Back; the response says whether the current tab changed.
    pub fn show(self, ui: &mut egui::Ui) -> PageBarOutput {
        let c = tokens::colors(ui);
        // On an app page the bar runs to the edges of the page.
        let gut = if context::area(ui) == Some(Area::Page) {
            tokens::PAD
        } else {
            0.0
        };
        let mut back = false;
        let mut changed = false;
        let mut response = context::in_place(ui, Place::Pbar, |ui| {
            let builder = egui::UiBuilder::new().layout(egui::Layout::top_down(egui::Align::Min));
            ui.scope_builder(builder, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let ground = ui.painter().add(egui::Shape::Noop);
                let under = ui.painter().add(egui::Shape::Noop);
                let avail = ui.available_rect_before_wrap();
                let (left, width) = (avail.left(), avail.width());
                let wide = egui::Rangef::new(left - gut, avail.right() + gut);

                let line = egui::Rect::from_min_size(avail.min, egui::vec2(width, LINE_H));
                let parts = FirstLine {
                    icon: self.icon,
                    title: self.title,
                    status: self.status,
                    note: self.note,
                    back: self.back,
                    chips: self.chips,
                    status_slot: self.status_slot,
                    actions: self.actions,
                };
                back = first_line(ui, &c, line, parts);
                ui.allocate_rect(line, egui::Sense::hover());

                let tabs = self.tabs.filter(|(tabs, _)| !tabs.is_empty());
                let has_tabs = tabs.is_some();
                if let Some((tabs, tab)) = tabs {
                    changed = Tabs::new(tabs, tab).bar(true).show(ui).changed();
                }

                if self.search.is_some() || self.filters.is_some() {
                    let top = ui.available_rect_before_wrap().top();
                    let over = if has_tabs {
                        ui.painter()
                            .hline(wide, top + BORDER / 2.0, Stroke::new(BORDER, c.line));
                        BORDER + tokens::GAP_M
                    } else {
                        LIST_PT
                    };
                    let tools = egui::Rect::from_min_size(
                        egui::pos2(left, top + over),
                        egui::vec2(width, tokens::H),
                    );
                    let mut row = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt("tools")
                            .max_rect(tools)
                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                    );
                    row.spacing_mut().item_spacing.x = tokens::GAP_L;
                    if let Some(search) = self.search {
                        search(&mut row);
                    }
                    drop(row);
                    let id = ui.unique_id().with("filters");
                    let end = egui::UiBuilder::new().id_salt("filters");
                    let (filters, count) = (self.filters, self.count);
                    toolbar::end_aligned(ui, id, tools, end, |ui| {
                        ui.spacing_mut().item_spacing.x = tokens::GAP_L;
                        if let Some(filters) = filters {
                            filters(ui);
                        }
                        if let Some(count) = count.filter(|count| !count.is_empty()) {
                            ui.add_space(tokens::GAP_M);
                            let chip = Chip::n(&count).show(ui);
                            ui.ctx().accesskit_node_builder(chip.id, |node| {
                                node.set_role(egui::Role::Status);
                                node.set_label(count);
                            });
                        }
                    });
                    // The tools' lower padding lies a pixel over the line under the bar (`margin-bottom: -1px`).
                    let whole = egui::Rect::from_min_size(
                        egui::pos2(left, top),
                        egui::vec2(width, over + tokens::H + tokens::GAP_M - BORDER),
                    );
                    ui.allocate_rect(whole, egui::Sense::hover());
                }

                let bottom = ui.min_rect().bottom();
                ui.allocate_rect(
                    egui::Rect::from_min_size(egui::pos2(left, bottom), egui::vec2(width, BORDER)),
                    egui::Sense::hover(),
                );
                let whole = egui::Rect::from_x_y_ranges(
                    wide,
                    egui::Rangef::new(avail.top(), bottom + BORDER),
                );
                ui.painter()
                    .set(ground, egui::epaint::RectShape::filled(whole, 0.0, c.bg));
                ui.painter().set(
                    under,
                    egui::Shape::hline(wide, bottom + BORDER / 2.0, Stroke::new(BORDER, c.line)),
                );
            })
            .response
        });
        if changed {
            response.mark_changed();
        }
        PageBarOutput { response, back }
    }
}

/// The parts of the first line, which [`PageBar::show`] hands to [`first_line`].
struct FirstLine<'a> {
    icon: Option<IconName>,
    title: String,
    status: Option<String>,
    note: Option<String>,
    back: bool,
    chips: Option<Slot<'a>>,
    status_slot: Option<Slot<'a>>,
    actions: Option<Slot<'a>>,
}

/// Draws the first line in `line` and returns whether Back was pressed.
fn first_line(
    ui: &mut egui::Ui,
    c: &tokens::Colors,
    line: egui::Rect,
    parts: FirstLine<'_>,
) -> bool {
    let actions_id = ui.unique_id().with("actions");
    let taken = parts.actions.as_ref().map_or(0.0, |_| {
        toolbar::end_size(ui.ctx(), actions_id).map_or(0.0, |size| size.x + LINE_GAP)
    });
    let mut row = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("line")
            .max_rect(line)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    row.spacing_mut().item_spacing.x = LINE_GAP;
    let mut pressed = false;
    if parts.back {
        pressed = Button::new()
            .kind(Kind::Ghost)
            .icon(IconName::Back)
            .title(BACK)
            .show(&mut row)
            .clicked();
    } else if let Some(icon) = parts.icon {
        let (square, _) =
            row.allocate_exact_size(egui::Vec2::splat(ICON_BOX), egui::Sense::hover());
        row.painter().rect_filled(square, tokens::R_PBI, c.raise2);
        Icon::new(icon).size(ICON).color(c.accent).paint(
            &row,
            egui::Rect::from_center_size(square.center(), egui::Vec2::splat(ICON)),
        );
    }
    let galley = one_line(
        &row,
        &parts.title,
        tokens::semibold(&row, TITLE_FONT),
        c.text,
        row.available_width() - taken,
    );
    let (place, heading) = row.allocate_exact_size(galley.size(), egui::Sense::hover());
    heading.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, &parts.title));
    row.ctx()
        .accesskit_node_builder(heading.id, |node| node.set_level(TITLE_LEVEL));
    row.painter().galley(place.min, galley, c.text);
    if let Some(chips) = parts.chips {
        chips(&mut row);
    }
    let status = parts.status.filter(|status| !status.is_empty());
    let note = parts.note.filter(|note| !note.is_empty());
    if status.is_some() || parts.status_slot.is_some() || note.is_some() {
        row.scope(|ui| {
            ui.spacing_mut().item_spacing.x = tokens::GAP_M;
            ui.visuals_mut().override_text_color = Some(c.muted);
            if let Some(slot) = parts.status_slot {
                slot(ui);
            } else if let Some(status) = status {
                ui.label(status);
            }
            if let Some(note) = note {
                ui.label(note);
            }
        });
    }
    drop(row);
    if let Some(actions) = parts.actions {
        let end = egui::UiBuilder::new().id_salt("actions");
        toolbar::end_aligned(ui, actions_id, line, end, |ui| {
            ui.spacing_mut().item_spacing.x = LINE_GAP;
            actions(ui);
        });
    }
    pressed
}

crate::texts!(DEMO {
    DEMO_TITLE = "Installed";
    DEMO_STATUS = "86 mods";
    DEMO_NOTE = "Checked 2 min ago";
    DEMO_RUN = "Run all checks";
    DEMO_VERSIONS = "Versions of Beautiful";
    DEMO_FILES = "Files";
    DEMO_PLUGINS = "Plugins";
    DEMO_LOG = "Log";
    DEMO_WARNING = "1 warning: The log has warnings";
    DEMO_SEARCH = "Search the list";
    DEMO_FILTER = "Only enabled";
    DEMO_COUNT = "2 of 5";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::state;
    use super::types::Sev;
    PageBar::new(DEMO_TITLE)
        .icon(IconName::Mods)
        .status(DEMO_STATUS)
        .note(DEMO_NOTE)
        .actions(|ui| {
            Button::new()
                .kind(Kind::Primary)
                .icon(IconName::Refresh)
                .label(DEMO_RUN)
                .show(ui);
        })
        .show(ui);
    ui.add_space(tokens::GAP);
    let tabs = [
        Tab::new("files", DEMO_FILES).n(12),
        Tab::new("plugins", DEMO_PLUGINS),
        Tab::new("log", DEMO_LOG).dot(Sev::Warn, DEMO_WARNING),
    ];
    let id = ui.scope_id().with("page-bar-demo");
    state::with(
        ui,
        id,
        || Some("files".to_owned()),
        |ui, tab| {
            PageBar::new(DEMO_VERSIONS)
                .back(true)
                .tabs(&tabs, tab)
                .count(DEMO_COUNT)
                .search(|ui| {
                    ui.label(DEMO_SEARCH);
                })
                .filters(|ui| {
                    Button::new().label(DEMO_FILTER).pressed(false).show(ui);
                })
                .show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn tabs() -> Vec<Tab> {
        vec![Tab::new("files", "Files"), Tab::new("log", "Log").n(2)]
    }

    #[derive(Default)]
    struct Seen {
        tab: Option<String>,
        room: Option<egui::Rect>,
        bar: Option<egui::Rect>,
        place: Option<Place>,
        backs: u32,
        changes: u32,
        clicks: u32,
        back: bool,
        tabs: bool,
        tools: bool,
        page: bool,
        slot: bool,
    }

    fn harness(tabs: &[Tab], seen: Seen) -> egui_kittest::Harness<'_, Seen> {
        let mut h = testing::harness_state(seen, move |ui, seen| {
            let draw = |ui: &mut egui::Ui, seen: &mut Seen| {
                seen.room = Some(ui.max_rect());
                let (place, clicks) = (&mut seen.place, &mut seen.clicks);
                let mut bar = PageBar::new("Installed")
                    .icon(IconName::Mods)
                    .back(seen.back)
                    .status("86 mods")
                    .note("Checked now")
                    .chips(|ui| {
                        Button::new().label("Chip").sm(true).show(ui);
                    })
                    .actions(|ui| {
                        *place = context::place(ui);
                        if Button::new().label("Run").show(ui).clicked() {
                            *clicks += 1;
                        }
                    });
                if seen.slot {
                    bar = bar.status_slot(|ui| {
                        ui.label("From the slot");
                    });
                }
                if seen.tabs {
                    bar = bar.tabs(tabs, &mut seen.tab);
                }
                if seen.tools {
                    bar = bar
                        .count("2 of 5")
                        .search(|ui| {
                            Button::new().label("Search").show(ui);
                        })
                        .filters(|ui| {
                            Button::new().label("Filter").show(ui);
                        });
                }
                let out = bar.show(ui);
                seen.bar = Some(out.response.rect);
                seen.backs += u32::from(out.back);
                seen.changes += u32::from(out.response.changed());
            };
            if seen.page {
                context::in_place(ui, Place::Page, |ui| draw(ui, seen));
            } else {
                draw(ui, seen);
            }
        });
        h.run_steps(3);
        h
    }

    fn colours() -> tokens::Colors {
        tokens::Colors::of(theme::Display::default())
    }

    #[test]
    fn the_first_line_holds_the_icon_the_title_the_chips_and_the_status() {
        let c = colours();
        let tabs = tabs();
        let h = harness(&tabs, Seen::default());
        let (room, bar) = (
            h.state().room.expect("drawn"),
            h.state().bar.expect("drawn"),
        );
        testing::assert_close(bar.width(), room.width());
        testing::assert_close(bar.height(), LINE_H + BORDER);
        let badge = testing::rects(&h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise2 && r.corner_radius == egui::CornerRadius::from(tokens::R_PBI)
            })
            .expect("the icon's square is painted");
        testing::assert_close(badge.rect.width(), ICON_BOX);
        testing::assert_close(badge.rect.height(), ICON_BOX);
        testing::assert_close(badge.rect.left(), bar.left());
        testing::assert_close(badge.rect.center().y, bar.top() + LINE_H / 2.0);
        let title = testing::node(&h, egui::Role::Heading, "Installed");
        assert_eq!(title.accesskit_node().level(), Some(TITLE_LEVEL));
        let title = title.rect();
        testing::assert_close(title.left() - badge.rect.right(), LINE_GAP);
        assert_eq!(testing::text_colour(&h, "Installed"), Some(c.text));
        let chip = testing::node(&h, egui::Role::Button, "Chip").rect();
        testing::assert_close(chip.left() - title.right(), LINE_GAP);
        assert_eq!(testing::text_colour(&h, "86 mods"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "Checked now"), Some(c.muted));
        let status = testing::node(&h, egui::Role::Label, "86 mods").rect();
        let note = testing::node(&h, egui::Role::Label, "Checked now").rect();
        testing::assert_close(status.left() - chip.right(), LINE_GAP);
        testing::assert_close(note.left() - status.right(), tokens::GAP_M);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, BACK)
                .is_none()
        );
    }

    #[test]
    fn the_status_slot_stands_in_for_the_status_text() {
        let tabs = tabs();
        let h = harness(
            &tabs,
            Seen {
                slot: true,
                ..Seen::default()
            },
        );
        assert!(h.query_by_label("86 mods").is_none());
        testing::node(&h, egui::Role::Label, "From the slot");
        testing::node(&h, egui::Role::Label, "Checked now");
    }

    #[test]
    fn back_stands_in_for_the_icon_and_reports_a_press() {
        let c = colours();
        let tabs = tabs();
        let mut h = harness(
            &tabs,
            Seen {
                back: true,
                ..Seen::default()
            },
        );
        assert!(!testing::rects(&h).iter().any(|r| r.corner_radius
            == egui::CornerRadius::from(tokens::R_PBI)
            && r.fill == c.raise2));
        testing::node(&h, egui::Role::Button, BACK).click();
        h.run_steps(2);
        assert_eq!(h.state().backs, 1);
    }

    #[test]
    fn the_actions_sit_at_the_right_in_the_page_bar_place() {
        let tabs = tabs();
        let mut h = harness(&tabs, Seen::default());
        let bar = h.state().bar.expect("drawn");
        assert_eq!(h.state().place, Some(Place::Pbar));
        let run = testing::node(&h, egui::Role::Button, "Run").rect();
        assert!((run.right() - bar.right()).abs() <= 1.0, "{run:?}");
        assert!((run.center().y - (bar.top() + LINE_H / 2.0)).abs() <= 1.0);
        testing::node(&h, egui::Role::Button, "Run").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn the_tabs_sit_on_the_bars_line_and_a_press_changes_the_current_one() {
        let tabs = tabs();
        let mut h = harness(
            &tabs,
            Seen {
                tabs: true,
                tab: Some("files".to_owned()),
                ..Seen::default()
            },
        );
        let bar = h.state().bar.expect("drawn");
        testing::assert_close(bar.height(), LINE_H + tokens::H - 1.0 + BORDER);
        let files = testing::node(&h, egui::Role::Tab, "Files").rect();
        testing::assert_close(files.top() - bar.top(), LINE_H);
        testing::assert_close(files.bottom(), bar.bottom());
        testing::node(&h, egui::Role::Tab, "Log").click();
        h.run_steps(2);
        assert_eq!(h.state().tab.as_deref(), Some("log"));
        assert_eq!(h.state().changes, 1);
    }

    #[test]
    fn the_list_tools_hold_the_search_left_and_the_filters_and_the_count_right() {
        let tabs = tabs();
        let h = harness(
            &tabs,
            Seen {
                tools: true,
                ..Seen::default()
            },
        );
        let bar = h.state().bar.expect("drawn");
        testing::assert_close(
            bar.height(),
            LINE_H + LIST_PT + tokens::H + tokens::GAP_M - BORDER + BORDER,
        );
        let search = testing::node(&h, egui::Role::Button, "Search").rect();
        let filter = testing::node(&h, egui::Role::Button, "Filter").rect();
        let count = testing::node(&h, egui::Role::Status, "2 of 5").rect();
        testing::assert_close(search.left(), bar.left());
        testing::assert_close(search.top() - bar.top(), LINE_H + LIST_PT);
        assert!((count.right() - bar.right()).abs() <= 1.0, "{count:?}");
        testing::assert_close(count.left() - filter.right(), tokens::GAP_L + tokens::GAP_M);
        assert!((filter.center().y - search.center().y).abs() <= 1.0);
        let with_tabs = harness(
            &tabs,
            Seen {
                tools: true,
                tabs: true,
                ..Seen::default()
            },
        );
        let bar = with_tabs.state().bar.expect("drawn");
        testing::assert_close(
            bar.height(),
            LINE_H + tokens::H - 1.0 + BORDER + tokens::GAP_M + tokens::H + tokens::GAP_M,
        );
        let plain = harness(&tabs, Seen::default());
        assert!(plain.query_by_label("2 of 5").is_none());
    }

    #[test]
    fn the_bar_lies_on_the_pages_ground_over_a_line_and_runs_to_the_edges_of_a_page() {
        let c = colours();
        let tabs = tabs();
        let ground = |h: &egui_kittest::Harness<'_, Seen>| {
            let bar = h.state().bar.expect("drawn");
            testing::rects(h)
                .into_iter()
                .filter(|r| r.fill == c.bg)
                .map(|r| r.rect)
                .filter(|r| {
                    (r.height() - bar.height()).abs() < 0.1 && (r.top() - bar.top()).abs() < 0.1
                })
                // A second rectangle in the ground colour lies under the content: the bar's ground is the widest.
                .max_by(|a, b| a.width().total_cmp(&b.width()))
                .expect("the ground is painted")
        };
        let h = harness(&tabs, Seen::default());
        let bar = h.state().bar.expect("drawn");
        testing::assert_close(ground(&h).width(), bar.width());
        let h = harness(
            &tabs,
            Seen {
                page: true,
                ..Seen::default()
            },
        );
        let bar = h.state().bar.expect("drawn");
        testing::assert_close(ground(&h).width(), bar.width() + 2.0 * tokens::PAD);
        testing::assert_close(ground(&h).left(), bar.left() - tokens::PAD);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
