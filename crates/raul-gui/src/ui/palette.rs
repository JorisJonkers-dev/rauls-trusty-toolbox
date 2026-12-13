// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPalette.vue`: the search-or-go-to box (Ctrl K): a field and the rows that match, each an icon, a
//! name and what it is (Page, Mod, Profile, Action). `cur` is the row Enter takes; the owner moves it with the
//! arrow keys and takes it on Enter. A click on a row reports `go` with its index, a click beside the box or
//! Escape reports `close`. The text is the page's (the `v-model`).
//!
//! The box floats over the whole window on a dimmed layer of its own. The demo hears Escape only while the focus
//! is in the box; here Escape closes it wherever the focus is, since the box covers everything else.

use super::button::Button;
use super::icon::Icon;
use super::search::Search;
use super::state;
use super::tokens;
use super::types::{IconName, PaletteItem};
use eframe::egui::{self, Color32};

crate::texts!(TEXTS {
    NOTHING = "Nothing found.";
});

/// The width of the box.
pub const WIDTH: f32 = 600.0;
/// The least room between the box and the sides of the window.
pub const SIDE: f32 = 16.0;
/// How far down the window the box starts, as a share of its height.
pub const TOP: f32 = 0.12;
/// The padding of the box.
pub const PAD: f32 = 12.0;
/// The height of a row.
pub const ROW_H: f32 = 42.0;
/// The side padding of a row.
pub const ROW_PX: f32 = 12.0;
/// The side of the icon of a row.
pub const ICON: f32 = 16.0;
/// The size of what a row is, in rem.
pub const KIND_REM: f32 = 0.84;
/// How much of the layer behind the box is the sunk colour, in percent.
pub const SCRIM: f32 = 70.0;

/// What the search-or-go-to box reports (`PaletteOutput`).
#[derive(Debug)]
pub struct PaletteOutput {
    /// The response of the box.
    pub response: egui::Response,
    /// `go`: the index of the row that was clicked.
    pub go: Option<usize>,
    /// `close`: a click beside the box, or Escape.
    pub close: bool,
}

/// Tells assistive technology where a part is: a `Ui` that takes no focus has no bounds of its own.
fn bounds(ctx: &egui::Context, response: &egui::Response) {
    let rect = response.rect;
    ctx.accesskit_node_builder(response.id, |node| {
        node.set_bounds(egui::accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

/// Where the box starts and how wide it is in a window of `content`.
fn frame(content: egui::Rect) -> (egui::Pos2, f32) {
    let width = WIDTH.min(content.width() - 2.0 * SIDE).max(0.0);
    let left = content.center().x - width / 2.0;
    (
        egui::pos2(left, content.top() + TOP * content.height()),
        width,
    )
}

/// The search-or-go-to box (`UiPalette`).
#[derive(Debug)]
#[must_use]
pub struct Palette<'a> {
    q: &'a mut String,
    label: String,
    ph: String,
    items: &'a [PaletteItem],
    cur: usize,
    k: Option<egui::Id>,
}

impl<'a> Palette<'a> {
    /// A box over the page's text `q` (the `v-model`), named `label` for assistive technology, with the
    /// placeholder `ph`, the rows `items` and `cur`, the row Enter takes.
    pub fn new(
        q: &'a mut String,
        label: impl Into<String>,
        ph: impl Into<String>,
        items: &'a [PaletteItem],
        cur: usize,
    ) -> Self {
        Self {
            q,
            label: label.into(),
            ph: ph.into(),
            items,
            cur,
            k: None,
        }
    }

    /// `k`: the id of the input, which a page can ask to focus.
    pub fn k(mut self, k: egui::Id) -> Self {
        self.k = Some(k);
        self
    }

    /// One row; `on` when it is the one Enter takes.
    fn row(ui: &mut egui::Ui, item: &PaletteItem, on: bool) -> egui::Response {
        let c = tokens::colors(ui);
        let size = egui::vec2(ui.available_width(), ROW_H);
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
        let name = format!("{} {}", item.label, item.kind);
        let enabled = ui.is_enabled();
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::ListBoxOption, enabled, &name));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_selected(on);
        });
        if ui.is_rect_visible(rect) {
            if on || response.has_focus() {
                ui.painter().rect_filled(rect, tokens::R_CARD, c.sel);
            }
            let mid = rect.center().y;
            let square = egui::Rect::from_min_size(
                egui::pos2(rect.left() + ROW_PX, mid - ICON / 2.0),
                egui::Vec2::splat(ICON),
            );
            Icon::new(item.icon)
                .size(ICON)
                .color(c.text)
                .paint(ui, square);
            let painter = ui.painter();
            let kind = painter.layout_no_wrap(
                item.kind.clone(),
                tokens::regular(ui, tokens::rem(KIND_REM)),
                Color32::PLACEHOLDER,
            );
            let kind_left = rect.right() - ROW_PX - kind.size().x;
            let label = painter.layout_no_wrap(
                item.label.clone(),
                tokens::regular(ui, tokens::FS),
                Color32::PLACEHOLDER,
            );
            let left = square.right() + tokens::GAP_L;
            // The name is cut where what the row is begins.
            let room = egui::Rect::from_min_max(
                egui::pos2(left, rect.top()),
                egui::pos2((kind_left - tokens::GAP_L).max(left), rect.bottom()),
            );
            painter.with_clip_rect(room).galley(
                egui::pos2(left, mid - label.size().y / 2.0),
                label,
                c.text,
            );
            painter.galley(
                egui::pos2(kind_left, mid - kind.size().y / 2.0),
                kind,
                c.muted,
            );
        }
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }

    /// The field and the rows; returns the row that was clicked.
    fn body(self, ui: &mut egui::Ui) -> Option<usize> {
        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
        let mut field = Search::new(self.q, self.label.clone())
            .ph(self.ph.clone())
            .wide(true);
        if let Some(k) = self.k {
            field = field.k(k);
        }
        field.show(ui);
        let list = egui::UiBuilder::new().accessibility_role(egui::Role::ListBox);
        let (items, cur) = (self.items, self.cur);
        ui.scope_builder(list, |ui| {
            let mut go = None;
            for (n, item) in items.iter().enumerate() {
                if Self::row(ui, item, n == cur).clicked() {
                    go = Some(n);
                }
            }
            if items.is_empty() {
                let muted = tokens::colors(ui).muted;
                let words = egui::RichText::new(NOTHING)
                    .font(tokens::regular(ui, tokens::FS))
                    .color(muted);
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| ui.add(egui::Label::new(words).selectable(false)));
            }
            go
        })
        .inner
    }

    /// Draws the box over the window and returns what it reports.
    pub fn show(self, ui: &mut egui::Ui) -> PaletteOutput {
        let ctx = ui.ctx().clone();
        let c = tokens::colors(ui);
        let id = ui.scope_id().with(("palette", &self.label));
        let content = ctx.content_rect();
        let (at, width) = frame(content);
        let dialog = egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(at, egui::vec2(width, 0.0)))
            .accessibility_role(egui::Role::Dialog)
            .accessibility_label(self.label.clone());
        let area = egui::Area::new(id)
            .order(egui::Order::Foreground)
            .fixed_pos(content.min)
            .constrain(false);
        let (scrim, boxed) = area
            .show(&ctx, |ui| {
                // The dimmed layer takes every press that does not land on the box.
                let scrim = ui.allocate_rect(content, egui::Sense::click());
                ui.painter()
                    .rect_filled(content, 0.0, tokens::alpha(c.sunk, SCRIM));
                let boxed = ui.scope_builder(dialog, |ui| {
                    egui::Frame::new()
                        .fill(c.raise)
                        .corner_radius(tokens::R_HERO)
                        .inner_margin(egui::Margin::same(PAD as i8))
                        .shadow(tokens::shadow_float(&c))
                        .show(ui, |ui| {
                            ui.set_width(width - 2.0 * PAD);
                            self.body(ui)
                        })
                        .inner
                });
                (scrim, boxed)
            })
            .inner;
        ctx.accesskit_node_builder(boxed.response.id, egui::accesskit::Node::set_modal);
        bounds(&ctx, &boxed.response);
        let beside = scrim.clicked()
            && scrim
                .interact_pointer_pos()
                .is_none_or(|pos| !boxed.response.rect.contains(pos));
        let close = beside || ctx.input(|i| i.key_pressed(egui::Key::Escape));
        PaletteOutput {
            response: boxed.response,
            go: boxed.inner,
            close,
        }
    }
}

crate::texts!(DEMO {
    DEMO_OPEN = "Open the box";
    DEMO_LABEL = "Search or go to";
    DEMO_PH = "A page, a mod, a profile or an action";
    DEMO_MODS = "Mods";
    DEMO_DOWNLOADS = "Downloads";
    DEMO_MOD = "Weapon Mods Expanded";
    DEMO_PROFILE = "Viva New Vegas";
    DEMO_ACTION = "Check for updates";
    DEMO_PAGE = "Page";
    DEMO_A_MOD = "Mod";
    DEMO_A_PROFILE = "Profile";
    DEMO_AN_ACTION = "Action";
    DEMO_NONE = "Nothing chosen yet";
    DEMO_WENT = "Went to";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let all = [
        (IconName::Box, DEMO_MODS, DEMO_PAGE),
        (IconName::Dl, DEMO_DOWNLOADS, DEMO_PAGE),
        (IconName::Box, DEMO_MOD, DEMO_A_MOD),
        (IconName::User, DEMO_PROFILE, DEMO_A_PROFILE),
        (IconName::Refresh, DEMO_ACTION, DEMO_AN_ACTION),
    ];
    let id = ui.scope_id().with("palette-demo");
    let field = id.with("field");
    let init = || (false, String::new(), 0_usize, None::<String>);
    state::with(ui, id, init, |ui, (open, q, cur, went)| {
        ui.horizontal(|ui| {
            if Button::new().label(DEMO_OPEN).show(ui).clicked() {
                *open = true;
                // The owner puts the focus in the field when it opens the box.
                ui.memory_mut(|m| m.request_focus(field));
            }
            match went {
                Some(label) => ui.label(format!("{DEMO_WENT}: {label}")),
                None => ui.label(DEMO_NONE),
            };
        });
        if !*open {
            return;
        }
        let word = q.trim().to_lowercase();
        let items: Vec<PaletteItem> = all
            .into_iter()
            .filter(|row| row.1.to_lowercase().contains(&word))
            .map(|(icon, label, kind)| PaletteItem {
                icon,
                label: label.to_owned(),
                kind: kind.to_owned(),
            })
            .collect();
        *cur = (*cur).min(items.len().saturating_sub(1));
        // The owner moves the row Enter takes, and takes it.
        let (down, up, enter) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::Enter),
            )
        });
        if down && *cur + 1 < items.len() {
            *cur += 1;
        }
        if up {
            *cur = cur.saturating_sub(1);
        }
        let out = Palette::new(q, DEMO_LABEL, DEMO_PH, &items, *cur)
            .k(field)
            .show(ui);
        let taken = out.go.or((enter && !items.is_empty()).then_some(*cur));
        if let Some(n) = taken {
            *went = Some(items[n].label.clone());
        }
        if taken.is_some() || out.close {
            *open = false;
            q.clear();
            *cur = 0;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use crate::ui::tokens::Colors;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn items() -> Vec<PaletteItem> {
        [
            (IconName::Box, "Mods", "Page"),
            (IconName::Dl, "Downloads", "Page"),
            (IconName::User, "Vanilla", "Profile"),
        ]
        .into_iter()
        .map(|(icon, label, kind)| PaletteItem {
            icon,
            label: label.to_owned(),
            kind: kind.to_owned(),
        })
        .collect()
    }

    /// The text, the rows that were clicked and how often the box asked to close.
    type Model = (String, Vec<usize>, u32);

    fn page(ui: &mut egui::Ui, (q, went, closes): &mut Model) {
        let items = items();
        let out = Palette::new(q, "Go to", "A page or a mod", &items, 1).show(ui);
        went.extend(out.go);
        if out.close {
            *closes += 1;
        }
    }

    fn open() -> egui_kittest::Harness<'static, Model> {
        let mut h = testing::harness_state(Model::default(), page);
        h.run_steps(2);
        h
    }

    fn click_at(h: &mut egui_kittest::Harness<'_, Model>, pos: egui::Pos2) {
        h.hover_at(pos);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        h.run_steps(3);
    }

    #[test]
    fn the_box_is_600_wide_in_the_middle_and_narrower_in_a_narrow_window() {
        let window = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 500.0));
        let (at, width) = frame(window);
        assert_eq!((at.x, width), (200.0, WIDTH));
        testing::assert_close(at.y, 60.0);
        let narrow = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 500.0));
        let (at, width) = frame(narrow);
        assert_eq!((at.x, width), (SIDE, 400.0 - 2.0 * SIDE));
        let none = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(10.0, 10.0));
        assert_eq!(frame(none).1, 0.0);
    }

    #[test]
    fn the_tree_is_a_modal_dialog_with_a_field_and_a_list() {
        let c = Colors::of(theme::Display::default());
        let h = open();
        let dialog = testing::node(&h, egui::Role::Dialog, "Go to");
        assert!(dialog.accesskit_node().data().is_modal());
        let rect = dialog.rect();
        assert!((rect.width() - WIDTH).abs() <= 1.0, "{rect:?}");
        assert!((rect.center().x - testing::SIZE[0] / 2.0).abs() <= 1.0);
        assert!((rect.top() - TOP * testing::SIZE[1]).abs() <= 1.0);
        assert!(
            h.query_by_role_and_label(egui::Role::SearchInput, "Go to")
                .is_some()
        );
        assert_eq!(h.query_all_by_role(egui::Role::ListBox).count(), 1);
        let chosen: Vec<_> = ["Mods Page", "Downloads Page", "Vanilla Profile"]
            .into_iter()
            .map(|label| {
                let row = testing::node(&h, egui::Role::ListBoxOption, label);
                testing::assert_close(row.rect().height(), ROW_H);
                testing::assert_close(row.rect().width(), rect.width() - 2.0 * PAD);
                row.accesskit_node().is_selected()
            })
            .collect();
        assert_eq!(chosen, [Some(false), Some(true), Some(false)]);
        assert!(testing::painted(&h, tokens::alpha(c.sunk, SCRIM)));
        assert!(testing::painted(&h, c.raise) && testing::painted(&h, c.sel));
        assert_eq!(testing::text_colour(&h, "Profile"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "Vanilla"), Some(c.text));
        assert!(h.query_by_label("Nothing found.").is_none());
    }

    #[test]
    fn a_click_on_a_row_goes_there() {
        let mut h = open();
        h.get_by_role_and_label(egui::Role::ListBoxOption, "Vanilla Profile")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), (String::new(), vec![2], 0));
    }

    #[test]
    fn a_click_beside_the_box_closes_it_and_one_on_its_edge_does_not() {
        let mut h = open();
        let rect = testing::node(&h, egui::Role::Dialog, "Go to").rect();
        click_at(&mut h, rect.left_top() + egui::vec2(4.0, 4.0));
        assert_eq!(h.state().2, 0, "the padding of the box");
        click_at(&mut h, rect.left_bottom() + egui::vec2(-40.0, 60.0));
        assert_eq!(h.state().2, 1);
        assert!(h.state().1.is_empty());
    }

    #[test]
    fn escape_closes_the_box() {
        let mut h = open();
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state().2, 1);
    }

    #[test]
    fn the_field_takes_the_text_and_the_id_it_is_given() {
        let key = egui::Id::unique("the palette field");
        let mut h = testing::harness_state(String::new(), move |ui, q| {
            let items = items();
            Palette::new(q, "Go to", "A page or a mod", &items, 0)
                .k(key)
                .show(ui);
            ui.memory_mut(|m| m.request_focus(key));
        });
        h.run_steps(3);
        let field = h.get_by_role_and_label(egui::Role::SearchInput, "Go to");
        assert!(field.is_focused());
        field.type_text("van");
        h.run_steps(2);
        assert_eq!(*h.state(), "van");
    }

    #[test]
    fn a_box_without_rows_says_so() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            let mut q = "zzz".to_owned();
            Palette::new(&mut q, "Go to", "A page or a mod", &[], 0).show(ui);
        });
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::ListBoxOption).count(), 0);
        assert_eq!(testing::text_colour(&h, "Nothing found."), Some(c.muted));
    }

    #[test]
    fn the_demo_opens_filters_and_goes_to_a_row() {
        let mut h = testing::harness(demo);
        assert_eq!(h.query_all_by_role(egui::Role::Dialog).count(), 0);
        h.get_by_role_and_label(egui::Role::Button, "Open the box")
            .click();
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(egui::Role::ListBoxOption).count(), 5);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Dialog).count(), 0);
        assert!(h.query_by_label("Went to: Downloads").is_some());
        h.get_by_role_and_label(egui::Role::Button, "Open the box")
            .click();
        h.run_steps(4);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(egui::Role::Dialog).count(), 0);
        assert!(h.query_by_label("Went to: Downloads").is_some());
    }
}
