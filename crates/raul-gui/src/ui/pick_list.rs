// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiPickList.vue`: THE pick list, to choose one of a few places or things in a dialog (a folder, a
//! drive, a file). Each option is one whole clickable row: its icon, its name with a line under it (a path is cut in
//! the middle, so drive and folder name stay), a value on the right, and a check when chosen. Arrow keys move, Enter
//! or a double click confirms (`choose`). No lines between rows; the chosen row is tinted with the accent.
//!
//! Every row that can be chosen is a tab stop: egui has no `tabindex`, so the list is not one stop as in the demo.

use super::icon::{self, Icon};
use super::path::{self, Path};
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};

/// The width of the icon's column.
pub const ICON_COL: f32 = 24.0;
/// The width of the check's column.
pub const CHECK_COL: f32 = 20.0;
/// The size of the check of the chosen row.
pub const CHECK: f32 = 16.0;
/// The size of the line under the name and of the value in rem.
pub const SUB_REM: f32 = 0.86;
/// The room between the name and the line under it.
pub const SUB_GAP: f32 = 2.0;
/// The height a scrolling list stops growing at.
pub const SCROLL_H: f32 = 300.0;
/// The width of the focus ring of a row.
pub const FOCUS_RING: f32 = 2.0;

/// One option of the pick list (`PickItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickItem {
    /// What the list's `v-model` holds when this option is chosen.
    pub id: String,
    /// The icon before the name.
    pub icon: IconName,
    /// The name.
    pub title: String,
    /// The line under the name.
    pub sub: Option<String>,
    /// The line under the name is a path: it is cut in the middle.
    pub path: bool,
    /// The value on the right.
    pub meta: Option<String>,
    /// The option cannot be chosen.
    pub dis: bool,
}

impl PickItem {
    /// The option `id` with its `icon` and its name.
    pub fn new(id: impl Into<String>, icon: IconName, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            icon,
            title: title.into(),
            sub: None,
            path: false,
            meta: None,
            dis: false,
        }
    }

    /// `sub`: the line under the name.
    #[must_use]
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// `path`: the line under the name is a path.
    #[must_use]
    pub fn path(mut self, path: bool) -> Self {
        self.path = path;
        self
    }

    /// `meta`: the value on the right.
    #[must_use]
    pub fn meta(mut self, meta: impl Into<String>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// `dis`: the option cannot be chosen.
    #[must_use]
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }
}

/// What the pick list reports (`UiPickList`'s events).
#[derive(Debug)]
pub struct PickListOutput {
    /// The response of the list: `changed()` says another row was chosen.
    pub response: egui::Response,
    /// `choose`: the id of the row that was confirmed with Enter or a double click.
    pub choose: Option<String>,
}

/// THE pick list (`UiPickList`).
#[derive(Debug)]
#[must_use]
pub struct PickList<'a> {
    sel: &'a mut Option<String>,
    items: &'a [PickItem],
    label: String,
    scroll: bool,
}

impl<'a> PickList<'a> {
    /// A list of `items` named `label`; `sel` (the `v-model`) is the id of the chosen one.
    pub fn new(
        sel: &'a mut Option<String>,
        items: &'a [PickItem],
        label: impl Into<String>,
    ) -> Self {
        Self {
            sel,
            items,
            label: label.into(),
            scroll: false,
        }
    }

    /// `scroll`: a long list stops growing at 300 px and scrolls.
    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    /// Draws the list and returns what happened in it.
    pub fn show(self, ui: &mut egui::Ui) -> PickListOutput {
        let Self {
            sel,
            items,
            label,
            scroll,
        } = self;
        let before = sel.clone();
        let mut choose = None;
        // Sibling lists share the scope of their parent: the label tells their rows apart.
        let group = ui.scope_id().with(("ui-pick-list", &label));
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::RadioGroup)
            .accessibility_label(label);
        let inner = ui.scope_builder(builder, |ui| {
            if scroll {
                egui::ScrollArea::vertical()
                    .id_salt(group)
                    .max_height(SCROLL_H)
                    .show(ui, |ui| rows(ui, group, sel, items, &mut choose));
            } else {
                rows(ui, group, sel, items, &mut choose);
            }
        });
        let mut response = inner.response;
        if *sel != before {
            response.mark_changed();
        }
        PickListOutput { response, choose }
    }
}

/// The row the arrow keys move to from the chosen one (`move` in the demo): the next or the one before among the
/// rows that can be chosen, stopping at the ends; the first when none is chosen.
fn moved(items: &[PickItem], sel: Option<&str>, down: bool) -> Option<usize> {
    let live: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| !item.dis)
        .map(|(i, _)| i)
        .collect();
    let last = live.len().checked_sub(1)?;
    let at = live.iter().position(|&i| Some(items[i].id.as_str()) == sel);
    let next = match (at, down) {
        (None, _) => 0,
        (Some(at), true) => (at + 1).min(last),
        (Some(at), false) => at.saturating_sub(1),
    };
    Some(live[next])
}

fn rows(
    ui: &mut egui::Ui,
    group: egui::Id,
    sel: &mut Option<String>,
    items: &[PickItem],
    choose: &mut Option<String>,
) {
    ui.spacing_mut().item_spacing.y = tokens::GAP_S;
    let ids: Vec<egui::Id> = items.iter().map(|item| group.with(&item.id)).collect();
    let focused = ui.ctx().memory(egui::Memory::focused);
    let at = focused.and_then(|focused| ids.iter().position(|id| *id == focused));
    let mut reveal = None;
    if let Some(at) = at {
        // The arrows move the choice, so they must not also move egui's focus to the widget above or below.
        let filter = egui::EventFilter {
            vertical_arrows: true,
            ..Default::default()
        };
        ui.ctx()
            .memory_mut(|m| m.set_focus_lock_filter(ids[at], filter));
        let (down, up) = ui.ctx().input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown),
                i.key_pressed(egui::Key::ArrowUp),
            )
        });
        if down != up
            && let Some(next) = moved(items, sel.as_deref(), down)
        {
            *sel = Some(items[next].id.clone());
            ui.ctx().memory_mut(|m| m.request_focus(ids[next]));
            reveal = Some(next);
        }
    }
    for (i, (item, id)) in items.iter().zip(&ids).enumerate() {
        let on = sel.as_deref() == Some(item.id.as_str());
        let response = row(ui, item, *id, on);
        if reveal == Some(i) {
            response.scroll_to_me(None);
        }
        let enter = response.has_focus() && ui.ctx().input(|i| i.key_pressed(egui::Key::Enter));
        if response.clicked() || enter {
            *sel = Some(item.id.clone());
        }
        if response.double_clicked() || enter {
            *choose = Some(item.id.clone());
        }
    }
}

fn row(ui: &mut egui::Ui, item: &PickItem, id: egui::Id, on: bool) -> egui::Response {
    let c = tokens::colors(ui);
    let enabled = ui.is_enabled() && !item.dis;
    // A disabled row is the whole row at half opacity; a disabled `Ui` fades its painter itself.
    let opacity = if item.dis && ui.is_enabled() {
        tokens::DISABLED
    } else {
        1.0
    };
    let dim = |colour: Color32| tokens::faded(colour, opacity);
    let (pad_x, pad_y) = (tokens::GAP_L, tokens::GAP_M);
    let width = ui.available_width();
    let small = tokens::regular(ui, tokens::rem(SUB_REM));
    let meta = item.meta.as_ref().filter(|m| !m.is_empty()).map(|m| {
        ui.painter()
            .layout_no_wrap(m.clone(), small.clone(), dim(c.muted))
    });
    let meta_w = meta.as_ref().map_or(0.0, |g| g.size().x);
    let text_w =
        (width - 2.0 * pad_x - ICON_COL - CHECK_COL - meta_w - 3.0 * tokens::GAP_L).max(0.0);
    let title = ui.painter().layout(
        item.title.clone(),
        tokens::semibold(ui, tokens::FS),
        dim(c.text),
        text_w,
    );
    let sub = item.sub.as_ref().filter(|s| !s.is_empty());
    let line = sub
        .filter(|_| !item.path)
        .map(|s| ui.painter().layout(s.clone(), small, dim(c.muted), text_w));
    let sub_h = match (&line, sub) {
        (Some(line), _) => SUB_GAP + line.size().y,
        (None, Some(_)) => SUB_GAP + path::line_height(ui),
        (None, None) => 0.0,
    };
    let text_h = title.size().y + sub_h;
    let height = (text_h + 2.0 * pad_y).max(tokens::ROW_H);
    let (_, rect) = ui.allocate_space(egui::vec2(width, height));
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, on, &item.title)
    });
    let more: Vec<&str> = [sub, item.meta.as_ref()]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect();
    if !more.is_empty() {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_description(more.join(", ")));
    }
    if ui.is_rect_visible(rect) {
        if on {
            ui.painter().rect(
                rect,
                tokens::R_ROW,
                dim(c.tint),
                Stroke::new(1.0, dim(c.tint_line)),
                egui::StrokeKind::Inside,
            );
        } else if enabled && response.hovered() {
            ui.painter().rect_filled(rect, tokens::R_ROW, c.hover);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(tokens::FOCUS_OFFSET),
                tokens::R_ROW,
                Stroke::new(FOCUS_RING, c.accent),
                egui::StrokeKind::Outside,
            );
        }
        let mid = rect.center().y;
        let left = rect.left() + pad_x;
        let lead = if on { c.accent } else { c.muted };
        Icon::new(item.icon).color(lead).opacity(opacity).paint(
            ui,
            egui::Rect::from_center_size(
                egui::pos2(left + ICON_COL / 2.0, mid),
                egui::Vec2::splat(icon::SIZE),
            ),
        );
        let text_left = left + ICON_COL + tokens::GAP_L;
        let text_top = mid - text_h / 2.0;
        let under = text_top + title.size().y + SUB_GAP;
        ui.painter()
            .galley(egui::pos2(text_left, text_top), title, dim(c.text));
        match (line, sub) {
            (Some(line), _) => {
                ui.painter()
                    .galley(egui::pos2(text_left, under), line, dim(c.muted));
            }
            (None, Some(sub)) => {
                let room = egui::Rect::from_min_size(
                    egui::pos2(text_left, under),
                    egui::vec2(text_w, path::line_height(ui)),
                );
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(room));
                Path::new(sub.clone()).color(dim(c.muted)).show(&mut child);
            }
            (None, None) => {}
        }
        let check_left = rect.right() - pad_x - CHECK_COL;
        if let Some(meta) = meta {
            let at = egui::pos2(
                check_left - tokens::GAP_L - meta.size().x,
                mid - meta.size().y / 2.0,
            );
            ui.painter().galley(at, meta, dim(c.muted));
        }
        if on {
            Icon::new(IconName::Check)
                .color(c.accent)
                .opacity(opacity)
                .paint(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(check_left, mid - CHECK / 2.0),
                        egui::Vec2::splat(CHECK),
                    ),
                );
        }
    }
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Folders";
    DEMO_FAST = "Fast drive";
    DEMO_FAST_PATH = "E:\\RaulsToolbox";
    DEMO_FAST_FREE = "412 GB free";
    DEMO_GAME = "Game drive";
    DEMO_GAME_PATH = "D:\\SteamLibrary\\steamapps\\common\\Fallout New Vegas\\RaulsToolbox";
    DEMO_GAME_FREE = "142 GB free";
    DEMO_SMALL = "System drive";
    DEMO_SMALL_NOTE = "Too little room for the game and its mods";
    DEMO_SMALL_FREE = "11 GB free";
    DEMO_OTHER = "Another folder";
    DEMO_OTHER_NOTE = "Browse for it";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let items = [
        PickItem::new("e", IconName::Drive, DEMO_FAST)
            .sub(DEMO_FAST_PATH)
            .path(true)
            .meta(DEMO_FAST_FREE),
        PickItem::new("d", IconName::Drive, DEMO_GAME)
            .sub(DEMO_GAME_PATH)
            .path(true)
            .meta(DEMO_GAME_FREE),
        PickItem::new("c", IconName::Drive, DEMO_SMALL)
            .sub(DEMO_SMALL_NOTE)
            .meta(DEMO_SMALL_FREE)
            .dis(true),
        PickItem::new("o", IconName::Folder, DEMO_OTHER).sub(DEMO_OTHER_NOTE),
    ];
    let key = ui.scope_id().with("pick-list-demo");
    super::state::with(
        ui,
        key,
        || Some("d".to_owned()),
        |ui, sel| {
            PickList::new(sel, &items, DEMO_LABEL).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn items() -> Vec<PickItem> {
        vec![
            PickItem::new("a", IconName::Drive, "First")
                .sub("E:\\RaulsToolbox")
                .path(true)
                .meta("412 GB free"),
            PickItem::new("b", IconName::Drive, "Second").sub("A plain line"),
            PickItem::new("c", IconName::Drive, "Third").dis(true),
            PickItem::new("d", IconName::Folder, "Fourth"),
        ]
    }

    /// The page: the chosen id and the confirmed ids.
    #[derive(Default)]
    struct Page {
        sel: Option<String>,
        chosen: Vec<String>,
        changes: u32,
    }

    fn page(ui: &mut egui::Ui, page: &mut Page) {
        let items = items();
        let out = PickList::new(&mut page.sel, &items, "Folders").show(ui);
        page.chosen.extend(out.choose);
        if out.response.changed() {
            page.changes += 1;
        }
    }

    #[test]
    fn the_arrows_move_among_the_rows_that_can_be_chosen() {
        let items = items();
        assert_eq!(moved(&items, None, true), Some(0));
        assert_eq!(moved(&items, None, false), Some(0));
        assert_eq!(moved(&items, Some("a"), true), Some(1));
        assert_eq!(
            moved(&items, Some("b"), true),
            Some(3),
            "over the disabled row"
        );
        assert_eq!(moved(&items, Some("d"), true), Some(3), "stops at the end");
        assert_eq!(moved(&items, Some("d"), false), Some(1));
        assert_eq!(
            moved(&items, Some("a"), false),
            Some(0),
            "stops at the start"
        );
        assert_eq!(
            moved(&items, Some("c"), true),
            Some(0),
            "a disabled choice counts as none"
        );
        let none = [PickItem::new("x", IconName::Drive, "Off").dis(true)];
        assert_eq!(moved(&none, None, true), None);
        assert_eq!(moved(&[], None, true), None);
    }

    #[test]
    fn the_list_is_a_radio_group_and_its_rows_say_which_is_chosen() {
        use egui::accesskit::Toggled;
        let h = testing::harness_state(
            Page {
                sel: Some("b".to_owned()),
                ..Page::default()
            },
            page,
        );
        assert!(
            h.query_by_role_and_label(egui::Role::RadioGroup, "Folders")
                .is_some()
        );
        let first = testing::node(&h, egui::Role::RadioButton, "First");
        assert_eq!(first.accesskit_node().toggled(), Some(Toggled::False));
        assert_eq!(
            first.accesskit_node().description().as_deref(),
            Some("E:\\RaulsToolbox, 412 GB free")
        );
        let second = testing::node(&h, egui::Role::RadioButton, "Second");
        assert_eq!(second.accesskit_node().toggled(), Some(Toggled::True));
        testing::assert_close(second.rect().top() - first.rect().bottom(), tokens::GAP_S);
        let third = testing::node(&h, egui::Role::RadioButton, "Third");
        assert!(third.accesskit_node().is_disabled());
        let fourth = testing::node(&h, egui::Role::RadioButton, "Fourth");
        assert_eq!(fourth.accesskit_node().description(), None);
        testing::assert_close(fourth.rect().height(), tokens::ROW_H);
        assert!(h.query_by_label("E:\\RaulsToolbox").is_some(), "the path");
    }

    #[test]
    fn a_click_chooses_a_row_and_a_disabled_row_does_not_answer() {
        let mut h = testing::harness_state(Page::default(), page);
        testing::node(&h, egui::Role::RadioButton, "Second").click();
        h.run_steps(2);
        assert_eq!(h.state().sel.as_deref(), Some("b"));
        assert_eq!(h.state().changes, 1);
        testing::node(&h, egui::Role::RadioButton, "Third").click();
        h.run_steps(2);
        assert_eq!(h.state().sel.as_deref(), Some("b"));
        testing::node(&h, egui::Role::RadioButton, "Second").click();
        h.run_steps(2);
        assert_eq!(h.state().changes, 1, "the chosen row again changes nothing");
        assert!(h.state().chosen.is_empty());
    }

    #[test]
    fn a_double_click_confirms_the_row() {
        let mut h = testing::harness_state(Page::default(), page);
        let pos = testing::node(&h, egui::Role::RadioButton, "Fourth")
            .rect()
            .center();
        let events = &mut h.input_mut().events;
        events.push(egui::Event::PointerMoved(pos));
        for pressed in [true, false, true, false] {
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            });
        }
        h.run_steps(2);
        assert_eq!(h.state().sel.as_deref(), Some("d"));
        assert_eq!(h.state().chosen, ["d"]);
    }

    #[test]
    fn the_keys_move_the_choice_and_enter_confirms_it() {
        let mut h = testing::harness_state(
            Page {
                sel: Some("a".to_owned()),
                ..Page::default()
            },
            page,
        );
        testing::node(&h, egui::Role::RadioButton, "First").focus();
        h.run_steps(3);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert_eq!(h.state().sel.as_deref(), Some("b"));
        assert!(testing::node(&h, egui::Role::RadioButton, "Second").is_focused());
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert_eq!(h.state().sel.as_deref(), Some("d"), "over the disabled row");
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(3);
        assert_eq!(h.state().sel.as_deref(), Some("b"));
        assert!(h.state().chosen.is_empty());
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().chosen, ["b"]);
        let c = tokens::Colors::of(theme::Display::default());
        assert!(
            testing::rects(&h).iter().any(|r| r.stroke.color == c.accent
                && (r.stroke.width - FOCUS_RING).abs() < f32::EPSILON)
        );
    }

    #[test]
    fn the_chosen_row_is_tinted_and_shows_the_check() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness_state(
            Page {
                sel: Some("a".to_owned()),
                ..Page::default()
            },
            page,
        );
        let chosen = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.tint)
            .expect("the tinted row");
        assert_eq!(chosen.stroke.color, c.tint_line);
        assert_eq!(
            chosen.corner_radius,
            egui::CornerRadius::from(tokens::R_ROW)
        );
        assert_eq!(testing::text_colour(&h, "First"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "412 GB free"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "A plain line"), Some(c.muted));
        assert_eq!(
            testing::text_colour(&h, "Third"),
            Some(tokens::faded(c.text, tokens::DISABLED))
        );
    }

    #[test]
    fn a_row_under_the_pointer_is_lit() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness_state(Page::default(), page);
        testing::node(&h, egui::Role::RadioButton, "Second").hover();
        h.run_steps(2);
        assert!(testing::rects(&h).iter().any(|r| r.fill == c.hover));
    }

    #[test]
    fn a_long_list_scrolls_and_a_long_line_makes_its_row_higher() {
        let many: Vec<PickItem> = (0..12)
            .map(|n| PickItem::new(format!("i{n}"), IconName::Folder, format!("Folder {n}")))
            .collect();
        let long = [PickItem::new("l", IconName::Folder, "Long").sub("many words ".repeat(40))];
        let (scrolled, grown, high) = testing::probe(|ui| {
            let mut sel = None;
            let top = ui.cursor().top();
            PickList::new(&mut sel, &many, "Many").scroll(true).show(ui);
            let mid = ui.cursor().top();
            PickList::new(&mut sel, &many, "All").show(ui);
            let low = ui.cursor().top();
            PickList::new(&mut sel, &long, "Long").show(ui);
            (mid - top, low - mid, ui.cursor().top() - low)
        });
        assert!(scrolled <= SCROLL_H + 10.0, "{scrolled}");
        assert!(grown > 12.0 * tokens::ROW_H, "{grown}");
        assert!(high > tokens::ROW_H + 10.0, "{high}");
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::RadioGroup, DEMO_LABEL)
                .is_some()
        );
    }
}
