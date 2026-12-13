// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiTabs.vue`: the one tab strip: tabs with an optional count and the shared attention dot; Left,
//! Right, Home and End move between them. The `v-model` is the current tab id. Two ways to sit: a row of its own
//! with the tab's action on the right (`action`, a button and a menu button at most), or in the page bar (`bar`),
//! which draws the strip into its own line. It is the `tabs` place.
//!
//! On an app page the demo's row sticks under the page bar while the page scrolls; egui has no sticky position,
//! so the row scrolls with the body it is in. The demo lets the Tab key reach only the current tab; here it
//! reaches every tab, as it does every control in egui.

use super::chip::Chip;
use super::context::{self, Area, Place};
use super::dot::Dot;
use super::tokens::{self, Colors};
use super::toolbar::{self, Slot};
use super::types::{NavDot, Sev};
use eframe::egui::{self, Stroke};

/// The gap between two tabs.
pub const TAB_GAP: f32 = 2.0;
/// The height of the line under the current tab.
pub const UNDERLINE: f32 = 2.0;

/// One tab (`Tab`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    /// What the page maps the current tab back to.
    pub id: String,
    /// Its words.
    pub label: String,
    /// The count after the words.
    pub n: Option<u64>,
    /// The attention dot after the words.
    pub dot: Option<NavDot>,
}

impl Tab {
    /// A tab without a count or a dot.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            n: None,
            dot: None,
        }
    }

    /// `n`: the count after the words.
    #[must_use]
    pub fn n(mut self, n: u64) -> Self {
        self.n = Some(n);
        self
    }

    /// `dot`: the attention dot after the words, and why it is there.
    #[must_use]
    pub fn dot(mut self, sev: Sev, why: impl Into<String>) -> Self {
        self.dot = Some(NavDot {
            sev,
            why: why.into(),
        });
        self
    }
}

/// The one tab strip (`UiTabs`).
#[must_use]
pub struct Tabs<'a> {
    list: &'a [Tab],
    cur: &'a mut Option<String>,
    bar: bool,
    action: Option<Slot<'a>>,
}

/// `key`: the tab a key moves to from the tab `at` of `count`: Right and Left go round, Home and End go to the
/// ends.
fn key_target(key: egui::Key, at: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    match key {
        egui::Key::ArrowRight => Some(if at >= last { 0 } else { at + 1 }),
        egui::Key::ArrowLeft => Some(if at == 0 { last } else { at - 1 }),
        egui::Key::Home => Some(0),
        egui::Key::End => Some(last),
        _ => None,
    }
}

impl<'a> Tabs<'a> {
    /// A row of `tabs`, of which `cur` is the current one (the `v-model`).
    pub fn new(tabs: &'a [Tab], cur: &'a mut Option<String>) -> Self {
        Self {
            list: tabs,
            cur,
            bar: false,
            action: None,
        }
    }

    /// `bar`: the strip sits in the page bar, on the bar's line.
    pub fn bar(mut self, bar: bool) -> Self {
        self.bar = bar;
        self
    }

    /// `#action`: the action of the current tab, at the right end of the row.
    pub fn action(mut self, action: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    /// Draws the strip and returns its response: `changed()` says that another tab became the current one.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let Self {
            list: tabs,
            cur,
            bar,
            action,
        } = self;
        let on_page = !bar && context::area(ui) == Some(Area::Page);
        let mut picked: Option<usize> = None;
        let mut response = context::in_place(ui, Place::Tabs, |ui| {
            let avail = ui.available_rect_before_wrap();
            let row = egui::Rect::from_min_size(avail.min, egui::vec2(avail.width(), tokens::H));
            if !bar {
                // On an app page the row runs to the edges of the page.
                let gut = if on_page { tokens::PAD } else { 0.0 };
                let wide = row.expand2(egui::vec2(gut, 0.0));
                ui.painter().rect_filled(wide, 0.0, c.bg);
                ui.painter()
                    .hline(wide.x_range(), row.bottom() - 0.5, Stroke::new(1.0, c.line));
            }
            let mut strip = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("tabs")
                    .max_rect(row)
                    .layout(egui::Layout::left_to_right(egui::Align::Center))
                    .accessibility_role(egui::Role::TabList),
            );
            strip.spacing_mut().item_spacing.x = TAB_GAP;
            let mut ids = Vec::with_capacity(tabs.len());
            let mut focused = None;
            let pad = tab_pad(&strip, tabs, row.width());
            for (index, tab) in tabs.iter().enumerate() {
                let chosen = cur.as_deref() == Some(tab.id.as_str());
                let pressed = tab_button(&mut strip, &c, tab, chosen, pad);
                if pressed.clicked() {
                    picked = Some(index);
                }
                if pressed.has_focus() {
                    focused = Some(index);
                }
                ids.push(pressed.id);
            }
            if let Some(at) = focused {
                // The arrows move between the tabs, not between the controls of the page.
                let filter = egui::EventFilter {
                    horizontal_arrows: true,
                    ..Default::default()
                };
                ui.memory_mut(|memory| memory.set_focus_lock_filter(ids[at], filter));
                let keys = [
                    egui::Key::ArrowRight,
                    egui::Key::ArrowLeft,
                    egui::Key::Home,
                    egui::Key::End,
                ];
                let to = ui.input_mut(|input| {
                    keys.into_iter()
                        .find(|key| input.consume_key(egui::Modifiers::NONE, *key))
                        .and_then(|key| key_target(key, at, tabs.len()))
                });
                if let Some(to) = to {
                    picked = Some(to);
                    ui.memory_mut(|memory| memory.request_focus(ids[to]));
                }
            }
            drop(strip);
            if let Some(action) = action {
                let id = ui.unique_id().with("action");
                let builder = egui::UiBuilder::new().id_salt("action");
                toolbar::end_aligned(ui, id, row, builder, |ui| {
                    ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                    action(ui);
                });
            }
            // In the page bar the tabs sit on the bar's line: the row is a pixel lower than its room.
            let height = if bar { tokens::H - 1.0 } else { tokens::H };
            let room = egui::Rect::from_min_size(row.min, egui::vec2(row.width(), height));
            ui.allocate_rect(room, egui::Sense::hover())
        });
        let other = picked
            .and_then(|index| tabs.get(index))
            .filter(|tab| cur.as_deref() != Some(tab.id.as_str()));
        if let Some(tab) = other {
            *cur = Some(tab.id.clone());
            response.mark_changed();
        }
        response
    }
}

/// The least room on each side of a tab's label.
const MIN_PAD: f32 = 4.0;

/// The room on each side of a label: `GAP_L`, less when the tabs would run past the end of a row of `width`.
fn tab_pad(ui: &egui::Ui, tabs: &[Tab], width: f32) -> f32 {
    if tabs.is_empty() {
        return tokens::GAP_L;
    }
    let font = tokens::regular(ui, tokens::FS);
    let labels: f32 = tabs
        .iter()
        .map(|t| {
            ui.painter()
                .layout_no_wrap(t.label.clone(), font.clone(), egui::Color32::WHITE)
                .size()
                .x
        })
        .sum();
    let gaps = TAB_GAP * (tabs.len() - 1) as f32;
    let room = (width - labels - gaps) / (2.0 * tabs.len() as f32);
    room.clamp(MIN_PAD, tokens::GAP_L)
}

/// Draws one tab and returns its response.
fn tab_button(ui: &mut egui::Ui, c: &Colors, tab: &Tab, chosen: bool, pad: f32) -> egui::Response {
    let builder = egui::UiBuilder::new()
        .id_salt(("tab", &tab.id))
        .sense(egui::Sense::click())
        .accessibility_role(egui::Role::Tab)
        .accessibility_label(tab.label.clone());
    let response = ui
        .scope_builder(builder, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.set_min_height(tokens::H);
            let colour = if chosen || ui.response().hovered() {
                c.text
            } else {
                c.muted
            };
            let galley = ui.painter().layout_no_wrap(
                tab.label.clone(),
                tokens::regular(ui, tokens::FS),
                colour,
            );
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(pad + galley.size().x, galley.size().y),
                egui::Sense::hover(),
            );
            ui.painter().galley(
                egui::pos2(rect.left() + pad, rect.top()),
                galley,
                colour,
            );
            if let Some(n) = tab.n {
                ui.add_space(tokens::BTN_IG);
                Chip::n(n).show(ui);
            }
            if let Some(dot) = &tab.dot {
                ui.add_space(tokens::BTN_IG);
                Dot::new(dot.sev, dot.why.clone()).show(ui);
            }
            // Room that nothing follows has to be taken, or the tab ends at its last part.
            ui.allocate_space(egui::vec2(pad, 1.0));
        })
        .response;
    // A `Ui` has no bounds in the accessibility tree until its response reports them.
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Tab, true, &tab.label));
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_selected(chosen));
    let rect = response.rect;
    if chosen {
        let line = egui::Rect::from_min_max(
            egui::pos2(rect.left(), rect.bottom() - UNDERLINE),
            rect.right_bottom(),
        );
        ui.painter().rect_filled(line, 0.0, c.accent);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(tokens::FOCUS_WIDTH),
            0.0,
            Stroke::new(tokens::FOCUS_WIDTH, c.focus),
            egui::StrokeKind::Inside,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

crate::texts!(DEMO {
    DEMO_FILES = "Files";
    DEMO_PLUGINS = "Plugins";
    DEMO_LOG = "Log";
    DEMO_WARNING = "1 warning: The log has warnings";
    DEMO_ADD = "Add a file";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Verb};
    use super::state;
    let tabs = [
        Tab::new("files", DEMO_FILES).n(12),
        Tab::new("plugins", DEMO_PLUGINS).n(3),
        Tab::new("log", DEMO_LOG).dot(Sev::Warn, DEMO_WARNING),
    ];
    let id = ui.scope_id().with("tabs-demo");
    state::with(
        ui,
        id,
        || Some("files".to_owned()),
        |ui, cur| {
            Tabs::new(&tabs, cur).show(ui);
            ui.add_space(tokens::GAP);
            Tabs::new(&tabs, cur)
                .action(|ui| {
                    Button::new().verb(Verb::Add).label(DEMO_ADD).show(ui);
                })
                .show(ui);
            ui.add_space(tokens::GAP);
            Tabs::new(&tabs, cur).bar(true).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::chip;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_room_around_a_label_shrinks_to_keep_the_tabs_in_a_narrow_row() {
        let list = tabs();
        let mut h = testing::harness_state(Vec::new(), |ui, pads: &mut Vec<f32>| {
            pads.clear();
            pads.push(tab_pad(ui, &list, 4000.0));
            pads.push(tab_pad(ui, &list, 150.0));
            pads.push(tab_pad(ui, &list, 1.0));
            pads.push(tab_pad(ui, &[], 1.0));
        });
        let got = h.state();
        assert_eq!(got[0], tokens::GAP_L, "a wide row keeps the whole room");
        assert!(got[1] < tokens::GAP_L && got[1] > MIN_PAD, "{got:?}");
        assert_eq!(got[2], MIN_PAD, "never less than the least room");
        assert_eq!(got[3], tokens::GAP_L, "no tabs, no change");
    }

    fn tabs() -> Vec<Tab> {
        vec![
            Tab::new("files", "Files").n(12),
            Tab::new("plugins", "Plugins"),
            Tab::new("log", "Log").dot(Sev::Warn, "1 warning"),
        ]
    }

    #[derive(Default)]
    struct Seen {
        cur: Option<String>,
        row: Option<egui::Rect>,
        room: Option<egui::Rect>,
        place: Option<Place>,
        changes: u32,
        clicks: u32,
        bar: bool,
        page: bool,
    }

    fn harness(tabs: &[Tab], seen: Seen) -> egui_kittest::Harness<'_, Seen> {
        let mut h = testing::harness_state(seen, move |ui, seen| {
            let draw = |ui: &mut egui::Ui, seen: &mut Seen| {
                seen.room = Some(ui.max_rect());
                let (place, clicks) = (&mut seen.place, &mut seen.clicks);
                let response = Tabs::new(tabs, &mut seen.cur)
                    .bar(seen.bar)
                    .action(|ui| {
                        *place = context::place(ui);
                        if Button::new().label("Add").show(ui).clicked() {
                            *clicks += 1;
                        }
                    })
                    .show(ui);
                seen.row = Some(response.rect);
                if response.changed() {
                    seen.changes += 1;
                }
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

    fn start(cur: &str) -> Seen {
        Seen {
            cur: Some(cur.to_owned()),
            ..Seen::default()
        }
    }

    fn selected(h: &egui_kittest::Harness<'_, Seen>, label: &str) -> Option<bool> {
        testing::node(h, egui::Role::Tab, label)
            .accesskit_node()
            .is_selected()
    }

    #[test]
    fn the_keys_go_round_and_to_the_ends() {
        use egui::Key;
        assert_eq!(key_target(Key::ArrowRight, 0, 3), Some(1));
        assert_eq!(key_target(Key::ArrowRight, 2, 3), Some(0));
        assert_eq!(key_target(Key::ArrowLeft, 0, 3), Some(2));
        assert_eq!(key_target(Key::ArrowLeft, 2, 3), Some(1));
        assert_eq!(key_target(Key::Home, 2, 3), Some(0));
        assert_eq!(key_target(Key::End, 0, 3), Some(2));
        assert_eq!(key_target(Key::Enter, 0, 3), None);
        assert_eq!(key_target(Key::End, 0, 0), None);
    }

    #[test]
    fn a_tab_builds_up_with_its_count_and_its_dot() {
        let tab = Tab::new("log", "Log").n(4).dot(Sev::Err, "1 problem");
        assert_eq!(
            (tab.id.as_str(), tab.label.as_str(), tab.n),
            ("log", "Log", Some(4))
        );
        assert_eq!(
            tab.dot,
            Some(NavDot {
                sev: Sev::Err,
                why: "1 problem".to_owned()
            })
        );
    }

    #[test]
    fn the_tabs_are_tabs_in_a_list_and_the_current_one_is_selected_and_underlined() {
        let c = Colors::of(theme::Display::default());
        let tabs = tabs();
        let h = harness(&tabs, start("plugins"));
        assert_eq!(h.query_all_by_role(egui::Role::TabList).count(), 1);
        assert_eq!(h.query_all_by_role(egui::Role::Tab).count(), 3);
        assert_eq!(selected(&h, "Files"), Some(false));
        assert_eq!(selected(&h, "Plugins"), Some(true));
        assert_eq!(testing::text_colour(&h, "Plugins"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Files"), Some(c.muted));
        let files = testing::node(&h, egui::Role::Tab, "Files").rect();
        let plugins = testing::node(&h, egui::Role::Tab, "Plugins").rect();
        testing::assert_close(plugins.height(), tokens::H);
        testing::assert_close(plugins.left() - files.right(), TAB_GAP);
        let line = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.accent)
            .expect("the current tab is underlined");
        testing::assert_close(line.rect.height(), UNDERLINE);
        testing::assert_close(line.rect.width(), plugins.width());
        testing::assert_close(line.rect.bottom(), plugins.bottom());
    }

    #[test]
    fn a_tab_is_padded_and_carries_its_count_and_its_dot() {
        let tabs = tabs();
        let h = harness(&tabs, start("files"));
        let files = testing::node(&h, egui::Role::Tab, "Files").rect();
        let count = testing::node(&h, egui::Role::Label, "12").rect();
        testing::assert_close(count.height(), chip::HEIGHT);
        testing::assert_close(files.right() - count.right(), tokens::GAP_L);
        assert!((count.center().y - files.center().y).abs() <= 1.0);
        let log = testing::node(&h, egui::Role::Tab, "Log").rect();
        let dot = testing::node(&h, egui::Role::Image, "1 warning").rect();
        testing::assert_close(log.right() - dot.right(), tokens::GAP_L);
        let plugins = testing::node(&h, egui::Role::Tab, "Plugins").rect();
        assert!(plugins.width() > 2.0 * tokens::GAP_L && plugins.width() < 120.0);
    }

    #[test]
    fn a_press_makes_a_tab_the_current_one() {
        let tabs = tabs();
        let mut h = harness(&tabs, Seen::default());
        assert_eq!(selected(&h, "Files"), Some(false), "none is current");
        testing::node(&h, egui::Role::Tab, "Log").click();
        h.run_steps(2);
        assert_eq!(h.state().cur.as_deref(), Some("log"));
        assert_eq!(h.state().changes, 1);
        assert_eq!(selected(&h, "Log"), Some(true));
        testing::node(&h, egui::Role::Tab, "Log").click();
        h.run_steps(2);
        assert_eq!(h.state().changes, 1, "the current tab is current already");
    }

    #[test]
    fn the_arrows_home_and_end_move_between_the_tabs() {
        let tabs = tabs();
        let mut h = harness(&tabs, start("files"));
        testing::node(&h, egui::Role::Tab, "Files").focus();
        h.run_steps(2);
        for (key, id, label) in [
            (egui::Key::ArrowRight, "plugins", "Plugins"),
            (egui::Key::End, "log", "Log"),
            (egui::Key::ArrowRight, "files", "Files"),
            (egui::Key::ArrowLeft, "log", "Log"),
            (egui::Key::Home, "files", "Files"),
        ] {
            h.key_press(key);
            h.run_steps(2);
            assert_eq!(h.state().cur.as_deref(), Some(id), "{key:?}");
            assert!(
                testing::node(&h, egui::Role::Tab, label).is_focused(),
                "{key:?}"
            );
        }
        assert_eq!(h.state().changes, 5);
    }

    #[test]
    fn the_action_sits_at_the_right_end_in_the_tabs_place() {
        let tabs = tabs();
        let mut h = harness(&tabs, start("files"));
        let (room, row) = (
            h.state().room.expect("drawn"),
            h.state().row.expect("drawn"),
        );
        assert_eq!(h.state().place, Some(Place::Tabs));
        testing::assert_close(row.height(), tokens::H);
        testing::assert_close(row.width(), room.width());
        let add = testing::node(&h, egui::Role::Button, "Add").rect();
        assert!((add.right() - room.right()).abs() <= 1.0, "{add:?}");
        assert!((add.center().y - row.center().y).abs() <= 1.0);
        testing::node(&h, egui::Role::Button, "Add").click();
        h.run_steps(2);
        assert_eq!(h.state().clicks, 1);
    }

    #[test]
    fn a_row_of_its_own_lies_on_a_line_and_runs_to_the_edges_of_a_page() {
        let c = Colors::of(theme::Display::default());
        let tabs = tabs();
        let ground = |h: &egui_kittest::Harness<'_, Seen>| {
            let row = h.state().row.expect("drawn");
            testing::rects(h)
                .into_iter()
                .filter(|r| r.fill == c.bg)
                .map(|r| r.rect)
                .filter(|r| {
                    (r.height() - tokens::H).abs() < 0.1 && (r.top() - row.top()).abs() < 0.1
                })
                // A second rectangle in the ground colour lies under the content: the row's ground is the widest.
                .max_by(|a, b| a.width().total_cmp(&b.width()))
        };
        let h = harness(&tabs, start("files"));
        let row = h.state().row.expect("drawn");
        testing::assert_close(ground(&h).expect("painted").width(), row.width());
        let h = harness(
            &tabs,
            Seen {
                page: true,
                ..start("files")
            },
        );
        let row = h.state().row.expect("drawn");
        testing::assert_close(
            ground(&h).expect("painted").width(),
            row.width() + 2.0 * tokens::PAD,
        );
    }

    #[test]
    fn in_the_page_bar_the_strip_has_no_ground_and_sits_on_the_bars_line() {
        let tabs = tabs();
        let h = harness(
            &tabs,
            Seen {
                bar: true,
                page: true,
                ..start("files")
            },
        );
        let row = h.state().row.expect("drawn");
        testing::assert_close(row.height(), tokens::H - 1.0);
        let files = testing::node(&h, egui::Role::Tab, "Files").rect();
        testing::assert_close(files.height(), tokens::H);
        testing::assert_close(files.bottom(), row.bottom() + 1.0);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
