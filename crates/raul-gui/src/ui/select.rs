// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSelect.vue`: the one drop-down. It looks like a value with a caret; a click or Enter opens the
//! list, the arrows at its edges (on hover and focus) and Left / Right change the value without opening it. The
//! list is `UiMenu`: as wide as the drop-down at least, the chosen option ticked; a list over 8 items gets a
//! search field. In a filter bar it has no fill and no arrows; on a settings page every drop-down is one width.
//!
//! The demo takes plain strings or `SelectOpt`s in one prop: here [`Select::new`] takes the strings and
//! [`Select::rich`] the options with a chip, a detail line or a group.

use super::context::{self, Place};
use super::icon::Icon;
use super::menu::{Align, Close, Menu};
use super::state;
use super::tokens::{self, Colors};
use super::types::{IconName, MenuItem, SelectOpt};
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    PREVIOUS = "Previous";
    NEXT = "Next";
    SEARCH = "Search";
    ITEMS = "items";
});

/// The least width of a drop-down.
pub const MIN_WIDTH: f32 = 190.0;
/// The width of every drop-down on a settings page.
pub const GSET_WIDTH: f32 = 200.0;
/// The gap between the value and its caret.
pub const GAP: f32 = 6.0;
/// The side of the caret and of the icons of the arrows.
pub const CARET: f32 = 14.0;
/// The width of an arrow at an edge.
pub const ARROW: f32 = 24.0;
/// The opacity of a disabled drop-down.
pub const DISABLED: f32 = 0.6;
/// The width of the focus ring.
pub const FOCUS: f32 = 2.0;
/// A list with more options than this gets a search field.
pub const SEARCH_OVER: usize = 8;

/// How the drop-down is drawn in one place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    /// The least width, and with `fixed` the only one.
    min_width: f32,
    fixed: bool,
    pad_x: f32,
    /// The value stands in the middle; otherwise at the left.
    centred: bool,
    /// The fill is always there; otherwise only under the pointer and while open.
    filled: bool,
    arrows: bool,
    bold: bool,
    /// The settings page: a disabled drop-down is plain text.
    gset: bool,
}

impl Look {
    fn of(place: Option<Place>) -> Look {
        let plain = Look {
            min_width: MIN_WIDTH,
            fixed: false,
            pad_x: tokens::BTN_PXS,
            centred: true,
            filled: true,
            arrows: true,
            bold: true,
            gset: false,
        };
        match place {
            Some(Place::Fbar | Place::FbarCompact) => Look {
                min_width: 0.0,
                pad_x: tokens::GAP_M,
                centred: false,
                filled: false,
                arrows: false,
                bold: false,
                ..plain
            },
            Some(Place::Gset) => Look {
                min_width: GSET_WIDTH,
                fixed: true,
                bold: false,
                gset: true,
                ..plain
            },
            _ => plain,
        }
    }

    /// The fill and the colour of the value: `lit` under the pointer or while open.
    fn paint(self, c: &Colors, lit: bool, enabled: bool) -> (Color32, Color32) {
        if self.filled {
            let fill = if self.gset && !enabled {
                Color32::TRANSPARENT
            } else {
                c.raise2
            };
            (fill, c.text)
        } else if lit {
            (c.hover, c.text)
        } else {
            (Color32::TRANSPARENT, c.muted)
        }
    }
}

/// The option the value steps to from `cur` (the chosen one, if the value is an option), `forward` or back among
/// `len` options; `None` when it stays where it is.
fn step(len: usize, cur: Option<usize>, forward: bool) -> Option<usize> {
    let to = match (cur, forward) {
        (None, _) => 0,
        (Some(n), true) => n + 1,
        (Some(n), false) => n.checked_sub(1)?,
    };
    (to < len).then_some(to)
}

/// The lines of the list: the options, each group under its heading, and for every line the option it stands for.
fn lines(opts: &[SelectOpt], cur: Option<usize>) -> (Vec<MenuItem>, Vec<Option<usize>>) {
    let mut items = Vec::new();
    let mut map = Vec::new();
    for (n, opt) in opts.iter().enumerate() {
        let before = n.checked_sub(1).and_then(|p| opts[p].g.as_ref());
        if let Some(group) = opt.g.as_ref().filter(|g| !g.is_empty())
            && Some(group) != before
        {
            items.push(MenuItem::head(group.clone()));
            map.push(None);
        }
        let mut item = MenuItem::item(opt.t.clone())
            .id(n.to_string())
            .cur(Some(n) == cur);
        item.sub.clone_from(&opt.d);
        item.chip.clone_from(&opt.chip);
        items.push(item);
        map.push(Some(n));
    }
    (items, map)
}

/// The one drop-down (`UiSelect`).
#[derive(Debug)]
#[must_use]
pub struct Select<'a> {
    value: &'a mut String,
    opts: Vec<SelectOpt>,
    label: String,
    dis: bool,
}

impl<'a> Select<'a> {
    /// A drop-down over the page's `value` (the `v-model`) with the plain options `opts`, named `label` for
    /// assistive technology.
    pub fn new(
        value: &'a mut String,
        opts: impl IntoIterator<Item = impl Into<String>>,
        label: impl Into<String>,
    ) -> Self {
        let opts = opts.into_iter().map(|t| SelectOpt {
            t: t.into(),
            ..SelectOpt::default()
        });
        Self::rich(value, opts, label)
    }

    /// A drop-down whose options have a chip, a detail line or a group.
    pub fn rich(
        value: &'a mut String,
        opts: impl IntoIterator<Item = SelectOpt>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            value,
            opts: opts.into_iter().collect(),
            label: label.into(),
            dis: false,
        }
    }

    /// `dis`: disabled.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// The font of the value.
    fn font(ui: &egui::Ui, look: Look) -> egui::FontId {
        if look.bold {
            tokens::semibold(ui, tokens::FS)
        } else {
            tokens::regular(ui, tokens::FS)
        }
    }

    /// Draws the drop-down (and its list while it is open) and returns its response: `changed()` is the `v-model`
    /// update.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let look = Look::of(context::place(ui));
        let enabled = ui.is_enabled() && !self.dis;
        let id = ui.next_auto_id();
        let open_key = id.with("open");
        let mut open = enabled && state::get::<bool>(ui.ctx(), open_key).unwrap_or(false);
        let measured = ui.painter().layout_no_wrap(
            self.value.clone(),
            Self::font(ui, look),
            Color32::PLACEHOLDER,
        );
        let content = measured.size().x + GAP + CARET;
        let width = if look.fixed {
            look.min_width
        } else {
            (content + 2.0 * look.pad_x).max(look.min_width)
        };
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, mut response) = ui.allocate_exact_size(egui::vec2(width, tokens::BTN_HS), sense);
        let cur = self.opts.iter().position(|o| o.t == *self.value);
        let len = self.opts.len();
        // The option the value changes to this frame.
        let mut to = None;
        if response.clicked() {
            open = !open;
        }
        if enabled && response.has_focus() {
            // Left and Right change the value: they do not move the focus on. Escape closes an open list.
            let filter = egui::EventFilter {
                horizontal_arrows: true,
                escape: open,
                ..Default::default()
            };
            ui.memory_mut(|m| m.set_focus_lock_filter(response.id, filter));
            let (left, right, escape) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            if right {
                to = step(len, cur, true);
            } else if left {
                to = step(len, cur, false);
            }
            if escape {
                open = false;
            }
        }
        let over = enabled && ui.rect_contains_pointer(rect);
        let lit = over || open;
        // The arrows at the edges: there while the pointer or the focus is on the drop-down.
        let mut arrows = Vec::new();
        if look.arrows && enabled && (lit || response.has_focus()) {
            let sides = [
                (
                    PREVIOUS,
                    IconName::Back,
                    false,
                    rect.left(),
                    cur.is_some_and(|n| n > 0),
                ),
                (
                    NEXT,
                    IconName::Chev,
                    true,
                    rect.right() - ARROW,
                    len > 0 && cur.is_none_or(|n| n + 1 < len),
                ),
            ];
            for (name, icon, forward, left, can) in sides {
                if !can {
                    continue;
                }
                let at = egui::Rect::from_min_size(
                    egui::pos2(left, rect.top()),
                    egui::vec2(ARROW, rect.height()),
                );
                // An arrow is pressed with the pointer only: the keyboard has Left and Right.
                let arrow = ui.interact(at, id.with(name), egui::Sense::CLICK);
                arrow.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
                if arrow.clicked() {
                    to = step(len, cur, forward);
                }
                arrows.push((at, icon, arrow.hovered()));
                arrow.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        }
        if open {
            let (items, map) = lines(&self.opts, cur);
            // The list floats in a layer of its own: it takes no room here.
            let mut child = ui.new_child(egui::UiBuilder::new().id_salt(id).max_rect(rect));
            let mut menu = Menu::new(self.label.clone(), &items)
                .anchor(rect)
                .align(Align::Left)
                .listbox(true);
            if len > SEARCH_OVER {
                menu = menu.search(format!("{SEARCH} {len} {ITEMS}"));
            }
            let out = menu.show(&mut child);
            if let Some(line) = out.pick {
                to = map.get(line).copied().flatten();
                open = false;
                response.request_focus();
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
        state::set(ui.ctx(), open_key, open);
        if let Some(opt) = to.and_then(|n| self.opts.get(n))
            && opt.t != *self.value
        {
            self.value.clone_from(&opt.t);
            response.mark_changed();
        }
        let label = self.label;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, enabled, &label));
        let value = self.value.clone();
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_has_popup(egui::accesskit::HasPopup::Listbox);
            node.set_expanded(open);
            node.set_value(value);
        });
        if ui.is_rect_visible(rect) {
            // A disabled `Ui` fades its painter itself; on a settings page a disabled drop-down is plain text.
            let opacity = if enabled || !ui.is_enabled() || look.gset {
                1.0
            } else {
                DISABLED
            };
            let dim = |colour: Color32| tokens::faded(colour, opacity);
            let (fill, colour) = look.paint(&c, lit, enabled);
            let painter = ui.painter();
            painter.rect_filled(rect, tokens::R_ROW, dim(fill));
            if c.high_contrast && fill != Color32::TRANSPARENT {
                painter.rect_stroke(
                    rect,
                    tokens::R_ROW,
                    Stroke::new(1.0, dim(c.line)),
                    egui::StrokeKind::Inside,
                );
            }
            if response.has_focus() {
                painter.rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::R_ROW,
                    Stroke::new(FOCUS, c.accent),
                    egui::StrokeKind::Outside,
                );
            }
            let mid = rect.center().y;
            let words = painter.layout_no_wrap(
                self.value.clone(),
                Self::font(ui, look),
                Color32::PLACEHOLDER,
            );
            // The room of the value: what the padding and the caret leave.
            let room = egui::Rect::from_min_max(
                egui::pos2(rect.left() + look.pad_x, rect.top()),
                egui::pos2(
                    (rect.right() - look.pad_x - CARET - GAP).max(rect.left() + look.pad_x),
                    rect.bottom(),
                ),
            );
            let left = if look.centred {
                (room.center().x - words.size().x / 2.0).max(room.left())
            } else {
                room.left()
            };
            let caret_left = if look.centred {
                room.right() + GAP
            } else {
                (left + words.size().x).min(room.right()) + GAP
            };
            let top = mid - words.size().y / 2.0;
            // The value is cut where its room ends, as the demo's ellipsis does.
            painter
                .with_clip_rect(room)
                .galley(egui::pos2(left, top), words, dim(colour));
            if enabled || !look.gset {
                let square = egui::Rect::from_min_size(
                    egui::pos2(caret_left, mid - CARET / 2.0),
                    egui::Vec2::splat(CARET),
                );
                Icon::new(IconName::Chevd)
                    .size(CARET)
                    .color(c.muted)
                    .opacity(opacity)
                    .paint(ui, square);
            }
            for (at, icon, hovered) in arrows {
                let (fill, colour) = if hovered {
                    (c.hover, c.text)
                } else {
                    (fill, c.muted)
                };
                // The arrow covers the value under it.
                ui.painter().rect_filled(at, tokens::BTN_R, fill);
                let square = egui::Rect::from_center_size(at.center(), egui::Vec2::splat(CARET));
                Icon::new(icon).size(CARET).color(colour).paint(ui, square);
            }
        }
        if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        }
    }
}

crate::texts!(DEMO {
    DEMO_QUALITY = "Quality";
    DEMO_LOW = "Low";
    DEMO_MEDIUM = "Medium";
    DEMO_HIGH = "High";
    DEMO_ULTRA = "Ultra";
    DEMO_MOD = "Mod";
    DEMO_MOD_NAME = "Mod number";
    DEMO_OFF = "Off";
    DEMO_VERSION = "Version";
    DEMO_STABLE = "Stable";
    DEMO_TESTING = "Testing";
    DEMO_LATEST = "latest";
    DEMO_STABLE_DETAIL = "Tested with the mod list";
    DEMO_RELEASES = "Releases";
    DEMO_PREVIEWS = "Previews";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let quality = [DEMO_LOW, DEMO_MEDIUM, DEMO_HIGH, DEMO_ULTRA];
    let mods: Vec<String> = (1..=20).map(|n| format!("{DEMO_MOD_NAME} {n}")).collect();
    let versions = || {
        [
            SelectOpt {
                t: DEMO_STABLE.to_owned(),
                chip: Some(DEMO_LATEST.to_owned()),
                d: Some(DEMO_STABLE_DETAIL.to_owned()),
                g: Some(DEMO_RELEASES.to_owned()),
            },
            SelectOpt {
                t: DEMO_TESTING.to_owned(),
                g: Some(DEMO_PREVIEWS.to_owned()),
                ..SelectOpt::default()
            },
        ]
    };
    let id = ui.scope_id().with("select-demo");
    let init = || {
        (
            DEMO_HIGH.to_owned(),
            format!("{DEMO_MOD_NAME} 3"),
            DEMO_STABLE.to_owned(),
        )
    };
    state::with(ui, id, init, |ui, (level, big, version)| {
        ui.horizontal_wrapped(|ui| {
            Select::new(level, quality, DEMO_QUALITY).show(ui);
            Select::new(big, mods.clone(), DEMO_MOD).show(ui);
            Select::rich(version, versions(), DEMO_VERSION).show(ui);
            let mut fixed = DEMO_LOW.to_owned();
            Select::new(&mut fixed, [DEMO_LOW, DEMO_MEDIUM], DEMO_OFF)
                .dis(true)
                .show(ui);
        });
        ui.horizontal_wrapped(|ui| {
            for place in [Place::Fbar, Place::Gset] {
                context::in_place(ui, place, |ui| {
                    Select::new(level, quality, DEMO_QUALITY).show(ui);
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::HasPopup;
    use egui_kittest::kittest::{NodeT, Queryable};

    const LEVELS: [&str; 3] = ["Low", "High", "Ultra"];

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    fn page(ui: &mut egui::Ui, (value, changes): &mut (String, u32)) {
        if Select::new(value, LEVELS, "Quality").show(ui).changed() {
            *changes += 1;
        }
    }

    fn start() -> (String, u32) {
        ("High".to_owned(), 0)
    }

    #[test]
    fn the_value_steps_inside_the_options() {
        assert_eq!(step(3, Some(1), true), Some(2));
        assert_eq!(step(3, Some(1), false), Some(0));
        assert_eq!(step(3, Some(2), true), None, "the last stays");
        assert_eq!(step(3, Some(0), false), None, "the first stays");
        assert_eq!(step(3, None, true), Some(0), "a value that is no option");
        assert_eq!(step(3, None, false), Some(0));
        assert_eq!(step(0, None, true), None);
    }

    #[test]
    fn the_list_has_a_heading_per_group_and_ticks_the_chosen_option() {
        let opt = |t: &str, g: Option<&str>| SelectOpt {
            t: t.to_owned(),
            g: g.map(str::to_owned),
            ..SelectOpt::default()
        };
        let mut opts = vec![
            opt("Plain", None),
            opt("One", Some("Group")),
            opt("Two", Some("Group")),
            opt("Three", Some("Other")),
        ];
        opts[1].chip = Some("new".to_owned());
        opts[1].d = Some("The first".to_owned());
        let (items, map) = lines(&opts, Some(2));
        let heads: Vec<_> = items.iter().filter_map(|i| i.head.as_deref()).collect();
        assert_eq!(heads, ["Group", "Other"]);
        assert_eq!(
            map,
            [Some(0), None, Some(1), Some(2), None, Some(3)],
            "every line knows its option"
        );
        assert_eq!(items[2].chip.as_deref(), Some("new"));
        assert_eq!(items[2].sub.as_deref(), Some("The first"));
        assert_eq!(items[2].id.as_deref(), Some("1"));
        assert_eq!(items[2].cur, Some(false));
        assert_eq!(items[3].cur, Some(true));
    }

    #[test]
    fn a_place_changes_the_look() {
        let c = colours();
        let plain = Look::of(None);
        assert_eq!(
            (plain.min_width, plain.pad_x, plain.fixed),
            (MIN_WIDTH, tokens::BTN_PXS, false)
        );
        assert!(plain.centred && plain.filled && plain.arrows && plain.bold);
        assert_eq!(Look::of(Some(Place::Row)), plain);
        assert_eq!(plain.paint(&c, false, true), (c.raise2, c.text));
        assert_eq!(plain.paint(&c, false, false), (c.raise2, c.text));
        let bar = Look::of(Some(Place::Fbar));
        assert_eq!(Look::of(Some(Place::FbarCompact)), bar);
        assert_eq!((bar.min_width, bar.pad_x), (0.0, tokens::GAP_M));
        assert!(!bar.centred && !bar.filled && !bar.arrows && !bar.bold);
        assert_eq!(bar.paint(&c, false, true), (Color32::TRANSPARENT, c.muted));
        assert_eq!(bar.paint(&c, true, true), (c.hover, c.text));
        let set = Look::of(Some(Place::Gset));
        assert!(set.fixed && set.gset && !set.bold && set.arrows);
        assert_eq!(set.min_width, GSET_WIDTH);
        assert_eq!(set.paint(&c, false, true).0, c.raise2);
        assert_eq!(set.paint(&c, false, false).0, Color32::TRANSPARENT);
    }

    #[test]
    fn the_tree_names_the_drop_down_and_says_its_value_and_what_it_opens() {
        let c = colours();
        let h = testing::harness_state(start(), page);
        let node = testing::node(&h, egui::Role::ComboBox, "Quality");
        let data = node.accesskit_node();
        assert_eq!(data.value().as_deref(), Some("High"));
        assert_eq!(data.data().has_popup(), Some(HasPopup::Listbox));
        assert_eq!(data.data().is_expanded(), Some(false));
        assert!(!data.is_disabled());
        testing::assert_close(node.rect().height(), tokens::BTN_HS);
        testing::assert_close(node.rect().width(), MIN_WIDTH);
        assert!(testing::painted(&h, c.raise2));
        assert_eq!(testing::text_colour(&h, "High"), Some(c.text));
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 0);
    }

    #[test]
    fn a_click_opens_the_list_and_a_pick_sets_the_value_and_closes_it() {
        let mut h = testing::harness_state(start(), page);
        h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
            .click();
        h.run_steps(4);
        let node = testing::node(&h, egui::Role::ComboBox, "Quality");
        assert_eq!(node.accesskit_node().data().is_expanded(), Some(true));
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 1);
        assert_eq!(h.query_all_by_role(egui::Role::ListBoxOption).count(), 3);
        assert_eq!(h.query_all_by_role(egui::Role::SearchInput).count(), 0);
        h.get_by_role_and_label(egui::Role::ListBoxOption, "Ultra")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), ("Ultra".to_owned(), 1));
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 0);
        assert!(
            h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
                .is_focused(),
            "the focus is back on the drop-down"
        );
    }

    #[test]
    fn a_second_click_or_a_press_outside_closes_the_list() {
        let mut h = testing::harness_state(start(), |ui, state| {
            page(ui, state);
            ui.add_space(300.0);
            ui.label("Elsewhere");
        });
        for outside in [false, true] {
            h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
                .click();
            h.run_steps(4);
            assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 1);
            if outside {
                h.get_by_label("Elsewhere").click();
            } else {
                h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
                    .click();
            }
            h.run_steps(3);
            assert_eq!(
                h.query_all_by_role(egui::Role::ListBox).count(),
                0,
                "outside: {outside}"
            );
        }
        assert_eq!(*h.state(), start());
    }

    #[test]
    fn escape_closes_the_list_and_gives_the_focus_back() {
        let mut h = testing::harness_state(start(), page);
        h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
            .click();
        h.run_steps(4);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 0);
        assert!(
            h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
                .is_focused()
        );
        assert_eq!(*h.state(), start());
    }

    #[test]
    fn left_and_right_change_the_value_without_opening_the_list() {
        let mut h = testing::harness_state(start(), page);
        h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
            .focus();
        h.run_steps(3);
        let c = colours();
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == c.accent && r.stroke.width == FOCUS),
            "the focus ring"
        );
        for (key, value) in [
            (egui::Key::ArrowRight, "Ultra"),
            (egui::Key::ArrowRight, "Ultra"),
            (egui::Key::ArrowLeft, "High"),
            (egui::Key::ArrowLeft, "Low"),
            (egui::Key::ArrowLeft, "Low"),
        ] {
            h.key_press(key);
            h.run_steps(2);
            assert_eq!(h.state().0, value, "{key:?}");
        }
        assert_eq!(h.state().1, 3);
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 0);
        // Enter opens the list.
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 1);
    }

    #[test]
    fn the_arrows_show_under_the_pointer_and_step_the_value() {
        let mut h = testing::harness_state(start(), page);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Next")
                .is_none()
        );
        h.get_by_role_and_label(egui::Role::ComboBox, "Quality")
            .hover();
        h.run_steps(2);
        let next = h.get_by_role_and_label(egui::Role::Button, "Next").rect();
        let whole = h
            .get_by_role_and_label(egui::Role::ComboBox, "Quality")
            .rect();
        testing::assert_close(next.width(), ARROW);
        testing::assert_close(next.right(), whole.right());
        testing::assert_close(next.height(), whole.height());
        h.get_by_role_and_label(egui::Role::Button, "Next").click();
        h.run_steps(2);
        assert_eq!(*h.state(), ("Ultra".to_owned(), 1));
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Next")
                .is_none(),
            "no further"
        );
        h.get_by_role_and_label(egui::Role::Button, "Previous")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), ("High".to_owned(), 2));
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 0);
    }

    #[test]
    fn a_disabled_drop_down_does_not_open() {
        let c = colours();
        let mut h = testing::harness_state("High".to_owned(), |ui, value| {
            Select::new(value, LEVELS, "Quality").dis(true).show(ui);
        });
        let node = h.get_by_role_and_label(egui::Role::ComboBox, "Quality");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 0);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Next")
                .is_none()
        );
        assert!(testing::painted(&h, tokens::faded(c.raise2, DISABLED)));
    }

    #[test]
    fn a_long_list_gets_a_search_field() {
        let many: Vec<String> = (1..=12).map(|n| format!("Mod {n}")).collect();
        let mut h = testing::harness_state("Mod 3".to_owned(), move |ui, value| {
            Select::new(value, many.clone(), "Mod").show(ui);
        });
        h.get_by_role_and_label(egui::Role::ComboBox, "Mod").click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::SearchInput).count(), 1);
    }

    #[test]
    fn in_a_filter_bar_the_drop_down_is_as_wide_as_its_value_and_has_no_fill() {
        let c = colours();
        let mut h = testing::harness_state("High".to_owned(), |ui, value| {
            context::in_place(ui, Place::Fbar, |ui| {
                Select::new(value, LEVELS, "Quality").show(ui);
            });
        });
        let node = h.get_by_role_and_label(egui::Role::ComboBox, "Quality");
        assert!(node.rect().width() < 100.0, "{:?}", node.rect());
        assert!(!testing::painted(&h, c.raise2) && !testing::painted(&h, c.hover));
        assert_eq!(testing::text_colour(&h, "High"), Some(c.muted));
        node.hover();
        h.run_steps(2);
        assert!(testing::painted(&h, c.hover));
        assert_eq!(testing::text_colour(&h, "High"), Some(c.text));
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Next")
                .is_none()
        );
    }

    #[test]
    fn on_a_settings_page_every_drop_down_is_one_width() {
        let c = colours();
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::Gset, |ui| {
                let mut value = "A much longer value than the others have".to_owned();
                Select::new(&mut value, LEVELS, "Long").show(ui);
                let mut value = "Low".to_owned();
                Select::new(&mut value, LEVELS, "Off").dis(true).show(ui);
            });
        });
        for label in ["Long", "Off"] {
            let rect = testing::node(&h, egui::Role::ComboBox, label).rect();
            testing::assert_close(rect.width(), GSET_WIDTH);
        }
        assert_eq!(testing::text_colour(&h, "Low"), Some(c.text), "not faded");
    }

    #[test]
    fn high_contrast_borders_the_drop_down() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            let mut value = "Low".to_owned();
            Select::new(&mut value, LEVELS, "Quality").show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::ComboBox).count(), 6);
    }
}
