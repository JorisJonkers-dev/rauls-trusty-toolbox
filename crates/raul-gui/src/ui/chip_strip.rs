// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiChipStrip.vue`: a strip of choices in one line (the locations of Side by side): chips as tabs
//! with the chosen one underlined, a chevron at each end that scrolls the strip, and the wheel scrolls it
//! sideways. The chosen chip is kept in view. `items` are `(id, label)`; the `v-model` is the chosen id. It is
//! the `strip` place.
//!
//! The demo turns the first chevron around with a transform; here it is the left chevron of the icon set. The
//! demo fades the strip out at its right end with a mask; here the page's background is drawn over that end.

use super::button::{Button, Kind};
use super::context::{self, Place};
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    EARLIER = "Earlier items";
    LATER = "Later items";
});

/// The side padding of a chip.
pub const CHIP_PX: f32 = 12.0;
/// The text size of a chip.
pub const CHIP_FONT: f32 = 13.0;
/// The height of the line under the chosen chip.
pub const UNDERLINE: f32 = 2.0;
/// The width of the fade at the right end of the strip.
pub const FADE: f32 = 28.0;
/// The least distance a chevron scrolls the strip.
pub const STEP_MIN: f32 = 200.0;
/// The share of the strip's width a chevron scrolls it.
pub const STEP_SHARE: f32 = 0.7;

/// How far a chevron scrolls a strip `width` wide.
fn step(width: f32) -> f32 {
    (width * STEP_SHARE).max(STEP_MIN)
}

/// A strip of choices in one line (`UiChipStrip`).
#[must_use]
pub struct ChipStrip<'a> {
    items: &'a [(String, String)],
    label: String,
    cur: &'a mut String,
}

impl<'a> ChipStrip<'a> {
    /// A strip of `items` (`(id, label)`) that assistive technology calls `label`; `cur` is the chosen id (the
    /// `v-model`).
    pub fn new(
        items: &'a [(String, String)],
        label: impl Into<String>,
        cur: &'a mut String,
    ) -> Self {
        Self {
            items,
            label: label.into(),
            cur,
        }
    }

    /// Draws the strip and returns its response: `changed()` says that another chip was chosen.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let Self { items, label, cur } = self;
        let mut picked: Option<String> = None;
        let mut response = context::in_place(ui, Place::Strip, |ui| {
            let avail = ui.available_rect_before_wrap();
            let room = egui::Rect::from_min_size(avail.min, egui::vec2(avail.width(), tokens::H));
            let builder = egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::left_to_right(egui::Align::Center));
            ui.scope_builder(builder, |ui| {
                ui.spacing_mut().item_spacing.x = tokens::GAP_S;
                let key = ui.unique_id();
                let (go_key, seen_key) = (key.with("go"), key.with("seen"));
                let width = (room.width() - 2.0 * (tokens::BTN_HS + tokens::GAP_S)).max(0.0);
                // What the right chevron asked for in the frame before, and what the left one asks for now.
                let mut go = state::get::<f32>(ui.ctx(), go_key).unwrap_or(0.0);
                let chevron = |ui: &mut egui::Ui, icon: IconName, title: &str| {
                    Button::new()
                        .kind(Kind::Ghost)
                        .sm(true)
                        .icon(icon)
                        .title(title)
                        .show(ui)
                        .clicked()
                };
                if chevron(ui, IconName::Back, EARLIER) {
                    go -= step(width);
                }
                // `watch`: another chosen chip, or another number of chips, brings the chosen one into view.
                let watched = (cur.clone(), items.len());
                let moved = state::get::<(String, usize)>(ui.ctx(), seen_key)
                    .is_some_and(|seen| seen != watched);
                state::set(ui.ctx(), seen_key, watched);
                let list = egui::UiBuilder::new()
                    .accessibility_role(egui::Role::TabList)
                    .accessibility_label(label);
                ui.scope_builder(list, |ui| {
                    // The wheel scrolls the strip sideways.
                    ui.style_mut().always_scroll_the_only_direction = true;
                    let out = egui::ScrollArea::horizontal()
                        .id_salt("items")
                        .max_width(width)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                            if go != 0.0 {
                                ui.scroll_with_delta(egui::vec2(-go, 0.0));
                            }
                            ui.horizontal(|ui| {
                                for (id, text) in items {
                                    let chosen = *id == **cur;
                                    if chip(ui, &c, text, chosen, moved) && !chosen {
                                        picked = Some(id.clone());
                                    }
                                }
                            });
                        });
                    let end = out.inner_rect;
                    let fade = egui::Rect::from_min_max(
                        egui::pos2(end.right() - FADE, end.top()),
                        end.right_bottom(),
                    );
                    let mut mesh = egui::Mesh::default();
                    mesh.colored_vertex(fade.left_top(), Color32::TRANSPARENT);
                    mesh.colored_vertex(fade.right_top(), c.bg);
                    mesh.colored_vertex(fade.left_bottom(), Color32::TRANSPARENT);
                    mesh.colored_vertex(fade.right_bottom(), c.bg);
                    mesh.add_triangle(0, 1, 2);
                    mesh.add_triangle(2, 1, 3);
                    ui.painter().add(egui::Shape::mesh(mesh));
                });
                let later = if chevron(ui, IconName::Chev, LATER) {
                    step(width)
                } else {
                    0.0
                };
                state::set(ui.ctx(), go_key, later);
                if later != 0.0 {
                    ui.ctx().request_repaint();
                }
            })
            .response
        });
        if let Some(id) = picked {
            *cur = id;
            response.mark_changed();
        }
        response
    }
}

/// Draws one chip and returns whether it was pressed. `reveal` scrolls the chosen chip into view.
fn chip(ui: &mut egui::Ui, c: &tokens::Colors, text: &str, chosen: bool, reveal: bool) -> bool {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        tokens::regular(ui, CHIP_FONT),
        Color32::PLACEHOLDER,
    );
    let size = egui::vec2(galley.size().x + 2.0 * CHIP_PX, tokens::H);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Tab, true, text));
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_selected(chosen));
    if chosen && reveal {
        response.scroll_to_me(None);
    }
    if ui.is_rect_visible(rect) {
        let colour = if chosen || response.hovered() {
            c.text
        } else {
            c.muted
        };
        let at = rect.center() - galley.size() / 2.0;
        ui.painter().galley(at, galley, colour);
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
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

crate::texts!(DEMO {
    DEMO_LABEL = "Locations";
    DEMO_GOODSPRINGS = "Goodsprings";
    DEMO_PRIMM = "Primm";
    DEMO_NOVAC = "Novac";
    DEMO_STRIP = "The Strip";
    DEMO_FREESIDE = "Freeside";
    DEMO_DAM = "Hoover Dam";
    DEMO_JACOBSTOWN = "Jacobstown";
    DEMO_BOULDER = "Boulder City";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let items: Vec<(String, String)> = [
        DEMO_GOODSPRINGS,
        DEMO_PRIMM,
        DEMO_NOVAC,
        DEMO_STRIP,
        DEMO_FREESIDE,
        DEMO_DAM,
        DEMO_JACOBSTOWN,
        DEMO_BOULDER,
    ]
    .iter()
    .map(|name| ((*name).to_owned(), (*name).to_owned()))
    .collect();
    let id = ui.scope_id().with("chip-strip-demo");
    state::with(
        ui,
        id,
        || DEMO_PRIMM.to_owned(),
        |ui, cur| {
            ChipStrip::new(&items, DEMO_LABEL, cur).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn items(count: usize) -> Vec<(String, String)> {
        (0..count)
            .map(|n| (format!("p{n}"), format!("Place number {n}")))
            .collect()
    }

    #[derive(Default)]
    struct Seen {
        cur: String,
        strip: Option<egui::Rect>,
        room: Option<egui::Rect>,
        changes: u32,
    }

    fn harness<'a>(items: &'a [(String, String)], cur: &str) -> egui_kittest::Harness<'a, Seen> {
        let seen = Seen {
            cur: cur.to_owned(),
            ..Seen::default()
        };
        let mut h = testing::harness_state(seen, move |ui, seen| {
            seen.room = Some(ui.max_rect());
            let response = ChipStrip::new(items, "Locations", &mut seen.cur).show(ui);
            seen.strip = Some(response.rect);
            if response.changed() {
                seen.changes += 1;
            }
        });
        h.run_steps(2);
        h
    }

    fn selected(h: &egui_kittest::Harness<'_, Seen>, label: &str) -> Option<bool> {
        testing::node(h, egui::Role::Tab, label)
            .accesskit_node()
            .is_selected()
    }

    #[test]
    fn a_chevron_scrolls_most_of_the_strip_and_never_less_than_the_least() {
        assert_eq!(step(100.0), STEP_MIN);
        assert_eq!(step(1000.0), 1000.0 * STEP_SHARE);
    }

    #[test]
    fn the_chips_are_tabs_in_a_named_list_and_the_chosen_one_is_selected() {
        let c = tokens::Colors::of(theme::Display::default());
        let items = items(3);
        let h = harness(&items, "p1");
        testing::node(&h, egui::Role::TabList, "Locations");
        assert_eq!(h.query_all_by_role(egui::Role::Tab).count(), 3);
        assert_eq!(selected(&h, "Place number 0"), Some(false));
        assert_eq!(selected(&h, "Place number 1"), Some(true));
        assert_eq!(testing::text_colour(&h, "Place number 1"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Place number 0"), Some(c.muted));
        let chosen = testing::node(&h, egui::Role::Tab, "Place number 1").rect();
        testing::assert_close(chosen.height(), tokens::H);
        let line = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.accent)
            .expect("the chosen chip is underlined");
        testing::assert_close(line.rect.height(), UNDERLINE);
        testing::assert_close(line.rect.width(), chosen.width());
        testing::assert_close(line.rect.bottom(), chosen.bottom());
        let first = testing::node(&h, egui::Role::Tab, "Place number 0").rect();
        testing::assert_close(chosen.left() - first.right(), tokens::GAP_M);
    }

    #[test]
    fn a_press_on_a_chip_chooses_it() {
        let items = items(3);
        let mut h = harness(&items, "p0");
        testing::node(&h, egui::Role::Tab, "Place number 2").click();
        h.run_steps(2);
        assert_eq!(h.state().cur, "p2");
        assert_eq!(h.state().changes, 1);
        assert_eq!(selected(&h, "Place number 2"), Some(true));
        testing::node(&h, egui::Role::Tab, "Place number 2").click();
        h.run_steps(2);
        assert_eq!(h.state().changes, 1, "the chosen chip is chosen already");
    }

    #[test]
    fn a_chevron_stands_at_each_end_of_a_strip_as_wide_as_the_room() {
        let items = items(3);
        let h = harness(&items, "p0");
        let (room, strip) = (
            h.state().room.expect("drawn"),
            h.state().strip.expect("drawn"),
        );
        let earlier = testing::node(&h, egui::Role::Button, EARLIER).rect();
        let later = testing::node(&h, egui::Role::Button, LATER).rect();
        testing::assert_close(earlier.left(), room.left());
        testing::assert_close(earlier.width(), tokens::BTN_HS);
        testing::assert_close(later.right(), room.right());
        testing::assert_close(strip.height(), tokens::H);
        let first = testing::node(&h, egui::Role::Tab, "Place number 0").rect();
        testing::assert_close(first.left() - earlier.right(), tokens::GAP_S);
    }

    #[test]
    fn the_later_chevron_scrolls_the_strip_and_the_earlier_one_scrolls_it_back() {
        let items = items(30);
        let mut h = harness(&items, "p0");
        let left = |h: &egui_kittest::Harness<'_, Seen>| {
            h.query_by_role_and_label(egui::Role::Tab, "Place number 1")
                .map(|node| node.rect().left())
        };
        let start = left(&h).expect("the second chip is in view");
        testing::node(&h, egui::Role::Button, LATER).click();
        h.run_steps(8);
        let scrolled = left(&h);
        assert!(
            scrolled.is_none_or(|x| x < start - 50.0),
            "{scrolled:?} from {start}"
        );
        testing::node(&h, egui::Role::Button, EARLIER).click();
        h.run_steps(8);
        let back = left(&h).expect("the second chip is back in view");
        assert!((back - start).abs() <= 1.0, "{back} from {start}");
    }

    #[test]
    fn choosing_a_chip_out_of_view_brings_it_into_view() {
        let items = items(30);
        let mut h = harness(&items, "p0");
        let strip = h.state().strip.expect("drawn");
        h.state_mut().cur = "p25".to_owned();
        h.run_steps(8);
        let chosen = testing::node(&h, egui::Role::Tab, "Place number 25").rect();
        assert!(
            chosen.left() >= strip.left() && chosen.right() <= strip.right(),
            "{chosen:?} in {strip:?}"
        );
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
