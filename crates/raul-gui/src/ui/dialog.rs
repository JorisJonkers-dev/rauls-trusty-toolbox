// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiDialog.vue`: the scrim over the window, then the box in its middle with its title, its body (the
//! default slot) and its buttons (`actions`), right-aligned. `size` is small (confirm, name, key), wide (a list) or
//! xl (the catalog). A click on the scrim and Escape report `close`; an open menu takes Escape first.
//!
//! Focus: the widget that had focus when the dialog opened gets it back when the dialog reports `close`. The demo
//! also moves focus into the box when it opens (the chosen row, a field, the main action); egui cannot search the
//! box for those, so the page focuses what it wants (`Button::k`, a field's id). The pop of the box (`ui-pop`) is
//! egui's fade of a new area. The buttons are placed a frame after they are first drawn, once their width is known.

use super::button::{Button, Kind};
use super::context::{self, Place};
use super::state;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Stroke};

crate::texts!(TEXTS {
    CLOSE = "Close, resume later";
});

/// `size`: how wide the box is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Size {
    /// The small box of a confirmation, a name or a key (the demo's `''`).
    #[default]
    Small,
    /// `wide`: a list.
    Wide,
    /// `xl`: the catalog.
    Xl,
}

impl Size {
    /// The width of the box in a window with room for it.
    pub fn width(self) -> f32 {
        match self {
            Size::Small => 520.0,
            Size::Wide => 760.0,
            Size::Xl => 820.0,
        }
    }
}

/// The padding of the box at its sides.
pub const PAD_X: f32 = 22.0;
/// The padding of the box above and below.
pub const PAD_Y: f32 = 20.0;
/// The room the box leaves to the sides of a narrow window, both sides together.
pub const WINDOW_MARGIN_X: f32 = 32.0;
/// The room the box leaves above and below in a low window, both together.
pub const WINDOW_MARGIN_Y: f32 = 48.0;
/// The size of the title in rem.
pub const TITLE_REM: f32 = 1.2;
/// The room under a plain title.
pub const TITLE_GAP: f32 = 6.0;
/// The room under a title with a chip or the close button.
pub const HEAD_GAP: f32 = 10.0;

/// What a dialog reports (`UiDialog`'s events).
#[derive(Debug)]
pub struct DialogOutput {
    /// The response of the dialog's area.
    pub response: egui::Response,
    /// `close`: the scrim was clicked, Escape was pressed, or the close button was.
    pub close: bool,
}

/// The widget that had focus when a dialog opened, and the frame the dialog was last drawn in.
#[derive(Debug, Clone, Copy)]
struct Back {
    focus: Option<egui::Id>,
    frame: u64,
}

/// The focus a closed dialog gives back, and the first frame it can be given in.
type Pending = Option<(egui::Id, u64)>;

/// Where the focus a closed dialog gives back waits.
fn pending_key() -> egui::Id {
    egui::Id::unique("ui-dialog-focus-back")
}

/// Gives the focus back after a dialog closed. egui keeps the focus off everything under a modal for one more
/// frame after the modal was last drawn, so the dialog cannot give it back in the frame it closes in.
struct FocusBack;

impl egui::plugin::Plugin for FocusBack {
    fn debug_name(&self) -> &'static str {
        "ui-dialog-focus-back"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if let Some(Some((focus, at))) = state::get::<Pending>(&ctx, pending_key()) {
            if ctx.cumulative_frame_nr() >= at {
                ctx.memory_mut(|m| m.request_focus(focus));
                state::set::<Pending>(&ctx, pending_key(), None);
            } else {
                ctx.request_repaint();
            }
        }
    }
}

/// The dialog (`UiDialog`).
#[must_use]
pub struct Dialog<'a> {
    title: String,
    size: Size,
    chip: Option<String>,
    closable: bool,
    actions: Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>,
}

impl<'a> Dialog<'a> {
    /// A small dialog under `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            size: Size::Small,
            chip: None,
            closable: false,
            actions: None,
        }
    }

    /// `size`: small (the default), wide or xl.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// `chip`: a quiet note after the title.
    pub fn chip(mut self, chip: impl Into<String>) -> Self {
        self.chip = Some(chip.into());
        self
    }

    /// `closable`: the close button at the end of the title's line.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// The slot `actions`: the buttons of the dialog, at the right under its body.
    pub fn actions(mut self, actions: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// The id of the area of the dialog under `title`.
    pub fn id_of(title: &str) -> egui::Id {
        egui::Id::unique(("ui-dialog", title))
    }

    /// The width of the box of a dialog of `size` in a window `window` wide.
    fn width(size: Size, window: f32) -> f32 {
        size.width().min(window - WINDOW_MARGIN_X).max(0.0)
    }

    /// Draws the dialog over the window, with `slot` as its body, and returns what happened in it.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> DialogOutput {
        let ctx = ui.ctx().clone();
        let c = tokens::colors(ui);
        let Self {
            title,
            size,
            chip,
            closable,
            actions,
        } = self;
        let id = Self::id_of(&title);
        let window = ctx.content_rect();
        let border = if c.high_contrast { 1.0 } else { 0.0 };
        let mut frame = egui::Frame::new()
            .fill(c.raise)
            .corner_radius(tokens::R_HERO)
            .inner_margin(egui::Margin::symmetric(PAD_X as i8, PAD_Y as i8))
            .shadow(tokens::shadow_dlg());
        if c.high_contrast {
            frame = frame.stroke(Stroke::new(border, c.line));
        }
        let inner_w = (Self::width(size, window.width()) - 2.0 * (PAD_X + border)).max(0.0);
        let inner_h = (window.height() - WINDOW_MARGIN_Y - 2.0 * (PAD_Y + border)).max(0.0);

        let back_key = id.with("back");
        let now = ctx.cumulative_frame_nr();
        let back = match state::get::<Back>(&ctx, back_key) {
            Some(back) if back.frame + 1 >= now => back,
            _ => Back {
                focus: ctx.memory(egui::Memory::focused),
                frame: now,
            },
        };
        state::set(&ctx, back_key, Back { frame: now, ..back });

        let mut pressed = false;
        let modal = egui::Modal::new(id)
            .area(
                egui::Modal::default_area(id)
                    .accessible_name(title.clone())
                    // Without it an area is no higher than egui's default of 400 px.
                    .default_height(window.height()),
            )
            .backdrop_color(c.scrim)
            .frame(frame)
            .show(&ctx, |ui| {
                ui.set_width(inner_w);
                // The area offers its content the height it had in the last frame, so a box that grows would stay as
                // it was and cut its buttons off, where a click on them lands on the scrim. Offer the room there is.
                ui.set_max_height(inner_h);
                // The buttons stay under what scrolls, in view whatever the height of the body: their room is taken off
                // the body's.
                let below = if actions.is_some() {
                    tokens::GAP_L + tokens::BTN_H
                } else {
                    0.0
                };
                context::in_place(ui, Place::Dialog, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, true])
                        .max_height((inner_h - below).max(0.0))
                        .show(ui, |ui| {
                            pressed = head(ui, &c, &title, chip.as_deref(), closable);
                            slot(ui);
                        });
                    if let Some(actions) = actions {
                        ui.add_space(tokens::GAP_L);
                        buttons(ui, id.with("actions"), actions);
                    }
                });
            });
        let close = modal.should_close() || pressed;
        if close && let Some(focus) = back.focus {
            ctx.add_plugin(FocusBack);
            state::set::<Pending>(&ctx, pending_key(), Some((focus, now + 2)));
            ctx.request_repaint();
        }
        DialogOutput {
            response: modal.response,
            close,
        }
    }
}

/// The title of the dialog, with the chip after it and the close button at the end of its line. Returns whether
/// the close button was pressed.
fn head(ui: &mut egui::Ui, c: &Colors, title: &str, chip: Option<&str>, closable: bool) -> bool {
    let width = ui.available_width();
    let chip = chip.filter(|text| !text.is_empty()).map(|text| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), tokens::regular(ui, tokens::FS), c.muted)
    });
    let bar = chip.is_some() || closable;
    let mut room = width;
    let mut height: f32 = 0.0;
    if let Some(chip) = &chip {
        room -= tokens::GAP_L + chip.size().x + 2.0 * tokens::BTN_PXS;
        height = height.max(tokens::BTN_HS);
    }
    if closable {
        room -= tokens::GAP_L + tokens::BTN_H;
        height = height.max(tokens::BTN_H);
    }
    let words = ui.painter().layout(
        title.to_owned(),
        tokens::semibold(ui, tokens::rem(TITLE_REM)),
        c.text,
        room.max(0.0),
    );
    let height = height.max(words.size().y);
    let below = if bar { HEAD_GAP } else { TITLE_GAP };
    let (outer, _) =
        ui.allocate_exact_size(egui::vec2(width, height + below), egui::Sense::hover());
    let row = egui::Rect::from_min_size(outer.min, egui::vec2(width, height));
    let title_rect = egui::Rect::from_min_size(
        egui::pos2(row.left(), row.center().y - words.size().y / 2.0),
        words.size(),
    );
    let response = ui.interact(title_rect, ui.next_auto_id(), egui::Sense::hover());
    ui.skip_ahead_auto_ids(1);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Heading, true, title));
    ui.ctx()
        .accesskit_node_builder(response.id, |node| node.set_level(2));
    if ui.is_rect_visible(row) {
        ui.painter().galley(title_rect.min, words, c.text);
        if let Some(chip) = chip {
            let at = egui::pos2(
                title_rect.right() + tokens::GAP_L + tokens::BTN_PXS,
                row.center().y - chip.size().y / 2.0,
            );
            ui.painter().galley(at, chip, c.muted);
        }
    }
    if !closable {
        return false;
    }
    let room = egui::Rect::from_min_max(
        egui::pos2(row.right() - tokens::BTN_H, row.top()),
        row.right_bottom(),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    Button::new()
        .kind(Kind::Ghost)
        .icon(IconName::X)
        .title(CLOSE)
        .show(&mut child)
        .clicked()
}

/// The buttons of the dialog: in their order, at the right. Their width is known once they are drawn, so the
/// first frame draws them unseen.
fn buttons(ui: &mut egui::Ui, key: egui::Id, actions: Box<dyn FnOnce(&mut egui::Ui) + '_>) {
    let known = state::get::<f32>(ui.ctx(), key);
    let width = known.unwrap_or(0.0);
    let row = ui.available_rect_before_wrap();
    let room = egui::Rect::from_min_max(
        egui::pos2(row.right() - width, row.top()),
        egui::pos2(row.right(), row.top() + tokens::BTN_H),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(room)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    if known.is_none() {
        child.set_invisible();
    }
    child.spacing_mut().item_spacing.x = tokens::GAP_M;
    actions(&mut child);
    let drawn = child.min_rect();
    if known.is_none_or(|known| (drawn.width() - known).abs() > 0.5) {
        state::set(ui.ctx(), key, drawn.width());
        ui.ctx().request_repaint();
    }
    ui.allocate_rect(
        egui::Rect::from_min_max(
            row.left_top(),
            egui::pos2(row.right(), drawn.bottom().max(room.bottom())),
        ),
        egui::Sense::hover(),
    );
}

crate::texts!(DEMO {
    DEMO_OPEN_SMALL = "Open a small dialog";
    DEMO_OPEN_WIDE = "Open a wide dialog";
    DEMO_OPEN_XL = "Open the largest dialog";
    DEMO_SMALL_TITLE = "Delete the profile Beautiful?";
    DEMO_SMALL_BODY = "Its saves and settings go with it. Your installed mods are shared and stay.";
    DEMO_WIDE_TITLE = "Pick a storage folder";
    DEMO_WIDE_BODY = "The list of folders stands here.";
    DEMO_XL_TITLE = "Install Wasteland Survival Guide";
    DEMO_XL_CHIP = "Step 2 of 5";
    DEMO_XL_BODY = "The steps of the guided install stand here.";
    DEMO_CANCEL = "Cancel";
    DEMO_DELETE = "Delete";
    DEMO_USE = "Use this folder";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let key = ui.scope_id().with("dialog-demo");
    state::with(
        ui,
        key,
        || None::<Size>,
        |ui, open| {
            ui.horizontal_wrapped(|ui| {
                for (label, size) in [
                    (DEMO_OPEN_SMALL, Size::Small),
                    (DEMO_OPEN_WIDE, Size::Wide),
                    (DEMO_OPEN_XL, Size::Xl),
                ] {
                    if Button::new().label(label).show(ui).clicked() {
                        *open = Some(size);
                    }
                }
            });
            let mut done = false;
            let out = match *open {
                None => return,
                Some(Size::Small) => Dialog::new(DEMO_SMALL_TITLE)
                    .actions(|ui| {
                        done |= Button::new()
                            .label(DEMO_CANCEL)
                            .kind(Kind::Ghost)
                            .show(ui)
                            .clicked();
                        done |= Button::new()
                            .label(DEMO_DELETE)
                            .kind(Kind::Primary)
                            .danger(true)
                            .show(ui)
                            .clicked();
                    })
                    .show(ui, |ui| {
                        ui.label(DEMO_SMALL_BODY);
                    }),
                Some(Size::Wide) => Dialog::new(DEMO_WIDE_TITLE)
                    .size(Size::Wide)
                    .actions(|ui| {
                        done |= Button::new()
                            .label(DEMO_CANCEL)
                            .kind(Kind::Ghost)
                            .show(ui)
                            .clicked();
                        done |= Button::new()
                            .label(DEMO_USE)
                            .kind(Kind::Primary)
                            .show(ui)
                            .clicked();
                    })
                    .show(ui, |ui| {
                        ui.label(DEMO_WIDE_BODY);
                    }),
                Some(Size::Xl) => Dialog::new(DEMO_XL_TITLE)
                    .size(Size::Xl)
                    .chip(DEMO_XL_CHIP)
                    .closable(true)
                    .show(ui, |ui| {
                        ui.label(DEMO_XL_BODY);
                    }),
            };
            if out.close || done {
                *open = None;
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    /// What the page of a test saw.
    #[derive(Default)]
    struct Page {
        closes: u32,
        body: Option<Place>,
        actions: Option<Place>,
        pressed: Vec<&'static str>,
    }

    fn rename(ui: &mut egui::Ui, page: &mut Page) {
        let Page {
            closes,
            body,
            actions,
            pressed,
        } = page;
        let out = Dialog::new("Rename the group")
            .actions(|ui| {
                *actions = context::place(ui);
                if Button::new()
                    .label("Cancel")
                    .kind(Kind::Ghost)
                    .show(ui)
                    .clicked()
                {
                    pressed.push("cancel");
                }
                if Button::new()
                    .label("Rename")
                    .kind(Kind::Primary)
                    .show(ui)
                    .clicked()
                {
                    pressed.push("rename");
                }
            })
            .show(ui, |ui| {
                *body = context::place(ui);
                ui.label("The body");
            });
        if out.close {
            *closes += 1;
        }
    }

    /// The box of the dialog as it was painted.
    fn painted_box<S>(h: &egui_kittest::Harness<'_, S>) -> egui::epaint::RectShape {
        let c = Colors::of(theme::Display::default());
        testing::rects(h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_HERO)
            })
            .expect("the box of the dialog")
    }

    fn click_at<S>(h: &mut egui_kittest::Harness<'_, S>, pos: egui::Pos2) {
        h.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::default(),
            });
        }
        h.run_steps(2);
    }

    #[test]
    fn the_sizes_are_the_demos_and_a_narrow_window_narrows_the_box() {
        assert_eq!(Size::default(), Size::Small);
        testing::assert_close(Dialog::width(Size::Small, 1280.0), 520.0);
        testing::assert_close(Dialog::width(Size::Wide, 1280.0), 760.0);
        testing::assert_close(Dialog::width(Size::Xl, 1280.0), 820.0);
        testing::assert_close(Dialog::width(Size::Xl, 800.0), 800.0 - WINDOW_MARGIN_X);
        testing::assert_close(Dialog::width(Size::Small, 10.0), 0.0);
        assert_ne!(Dialog::id_of("One"), Dialog::id_of("Another"));
    }

    #[test]
    fn the_dialog_is_named_by_its_title_and_stands_in_the_middle_over_the_scrim() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness_state(Page::default(), rename);
        h.run_steps(3);
        let dialog = testing::node(&h, egui::Role::Dialog, "Rename the group");
        assert!(dialog.query_by_label("The body").is_some());
        let title = testing::node(&h, egui::Role::Heading, "Rename the group");
        assert_eq!(title.accesskit_node().data().level(), Some(2));
        let body = painted_box(&h);
        testing::assert_close(body.rect.width(), Size::Small.width());
        testing::assert_close(body.rect.center().x, testing::SIZE[0] / 2.0);
        testing::assert_close(body.rect.center().y, testing::SIZE[1] / 2.0);
        testing::assert_close(title.rect().left() - body.rect.left(), PAD_X);
        testing::assert_close(title.rect().top() - body.rect.top(), PAD_Y);
        assert!(testing::painted(&h, c.scrim), "the scrim");
        assert_eq!(testing::text_colour(&h, "Rename the group"), Some(c.text));
        assert_eq!(h.state().body, Some(Place::Dialog));
        assert_eq!(h.state().actions, Some(Place::Dialog));
    }

    #[test]
    fn the_buttons_stand_at_the_right_in_their_order_and_reach_the_page() {
        let mut h = testing::harness_state(Page::default(), rename);
        h.run_steps(3);
        let body = painted_box(&h).rect;
        let cancel = testing::node(&h, egui::Role::Button, "Cancel").rect();
        let rename = testing::node(&h, egui::Role::Button, "Rename").rect();
        testing::assert_close(body.right() - rename.right(), PAD_X);
        testing::assert_close(rename.left() - cancel.right(), tokens::GAP_M);
        testing::assert_close(body.bottom() - rename.bottom(), PAD_Y);
        testing::node(&h, egui::Role::Button, "Rename").click();
        h.run_steps(2);
        assert_eq!(h.state().pressed, ["rename"]);
        assert_eq!(h.state().closes, 0, "a button of the page does not close");
    }

    #[test]
    fn escape_and_a_click_on_the_scrim_close_but_a_click_in_the_box_does_not() {
        let mut h = testing::harness_state(Page::default(), rename);
        h.run_steps(3);
        let inside = painted_box(&h).rect.center();
        click_at(&mut h, inside);
        assert_eq!(h.state().closes, 0);
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state().closes, 1);
        click_at(&mut h, egui::pos2(6.0, 6.0));
        assert_eq!(h.state().closes, 2);
    }

    #[test]
    fn a_box_that_grows_while_it_is_open_holds_its_buttons_and_a_click_on_them_is_no_close() {
        #[derive(Default)]
        struct Grow {
            more: bool,
            text: String,
            pressed: u32,
            closes: u32,
        }
        let mut h = testing::harness_state(Grow::default(), |ui, g| {
            let Grow {
                more,
                text,
                pressed,
                closes,
            } = g;
            let out = Dialog::new("Grow")
                .actions(|ui| {
                    if Button::new()
                        .label("Go")
                        .kind(Kind::Primary)
                        .show(ui)
                        .clicked()
                    {
                        *pressed += 1;
                    }
                })
                .show(ui, |ui| {
                    if ui.button("More").clicked() {
                        *more = true;
                    }
                    if *more {
                        crate::ui::field::Field::new(egui::Id::unique("grow-field"), text, "Name")
                            .max(60)
                            .show(ui);
                    }
                });
            if out.close {
                *closes += 1;
            }
        });
        h.run_steps(4);
        testing::node(&h, egui::Role::Button, "More").click();
        h.run_steps(6);
        testing::node(&h, egui::Role::TextInput, "Name").click();
        h.run_steps(2);
        let go = testing::node(&h, egui::Role::Button, "Go").rect();
        let body = painted_box(&h).rect;
        assert!(
            go.bottom() + PAD_Y <= body.bottom() + 0.5,
            "the box {body:?} holds its button {go:?}"
        );
        testing::node(&h, egui::Role::Button, "Go").click();
        h.run_steps(2);
        assert_eq!(h.state().pressed, 1);
        assert_eq!(h.state().closes, 0, "the click was on the button, not on the scrim");
    }

    #[test]
    fn a_chip_follows_the_title_and_the_close_button_closes() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness_state(0_u32, |ui, closes| {
            let out = Dialog::new("Install the guide")
                .size(Size::Wide)
                .chip("Step 2 of 5")
                .closable(true)
                .show(ui, |ui| {
                    ui.label("The steps");
                });
            if out.close {
                *closes += 1;
            }
        });
        h.run_steps(3);
        let body = painted_box(&h).rect;
        testing::assert_close(body.width(), Size::Wide.width());
        assert_eq!(testing::text_colour(&h, "Step 2 of 5"), Some(c.muted));
        let close = testing::node(&h, egui::Role::Button, CLOSE);
        testing::assert_close(body.right() - close.rect().right(), PAD_X);
        testing::assert_close(close.rect().top() - body.top(), PAD_Y);
        close.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_largest_dialog_fits_the_window_and_a_long_body_scrolls_in_it() {
        let mut h = testing::harness(|ui| {
            Dialog::new("The catalog").size(Size::Xl).show(ui, |ui| {
                for n in 0..80 {
                    ui.label(format!("Collection {n}"));
                }
            });
        });
        h.run_steps(3);
        let body = painted_box(&h).rect;
        testing::assert_close(body.width(), testing::SIZE[0] - WINDOW_MARGIN_X);
        assert!(
            body.height() <= testing::SIZE[1] - WINDOW_MARGIN_Y + 0.5,
            "{body:?}"
        );
        assert!(body.height() > 400.0, "{body:?}");
    }

    #[test]
    fn focus_goes_back_to_where_it_was_when_the_dialog_closes() {
        let mut h = testing::harness_state(false, |ui, open| {
            if Button::new().label("Open").show(ui).clicked() {
                *open = true;
            }
            if *open
                && Dialog::new("Sure?")
                    .closable(true)
                    .show(ui, |ui| {
                        ui.label("The body");
                    })
                    .close
            {
                *open = false;
            }
        });
        testing::node(&h, egui::Role::Button, "Open").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        assert!(*h.state(), "Enter opens the dialog");
        testing::node(&h, egui::Role::Button, CLOSE).focus();
        h.run_steps(2);
        assert!(testing::node(&h, egui::Role::Button, CLOSE).is_focused());
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(!*h.state(), "Escape closes it");
        assert!(h.query_by_role(egui::Role::Dialog).is_none());
        assert!(testing::node(&h, egui::Role::Button, "Open").is_focused());
    }

    #[test]
    fn the_buttons_follow_the_last_line_of_the_body_at_the_demos_band() {
        // `UiDialog.vue`: the buttons come `--ui-gap-l` under the body. A bare line leaves 20 points from its box
        // to the buttons; the confirm, name and changes dialogs end in a block `UiText` (20 more), the 40 points
        // the old dialog tests asked for.
        use crate::ui::text::{Spacing, Text};
        for (block, band) in [(false, 20.0), (true, 40.0)] {
            let mut h = testing::harness(move |ui| {
                Dialog::new("Pinned")
                    .actions(|ui| {
                        Button::new().label("Go").kind(Kind::Primary).show(ui);
                    })
                    .show(ui, |ui| {
                        if block {
                            Text::new()
                                .text("The last line of the body")
                                .spacing(Spacing::Block)
                                .show(ui);
                        } else {
                            ui.label("The last line of the body");
                        }
                    });
            });
            h.run_steps(8);
            let line = h
                .get_by_label_contains("The last line of the body")
                .rect();
            let go = testing::node(&h, egui::Role::Button, "Go").rect();
            assert!(
                ((go.top() - line.bottom()) - band).abs() <= 0.5,
                "block {block}: band {}",
                go.top() - line.bottom()
            );
        }
    }

    #[test]
    fn high_contrast_borders_the_box_and_keeps_its_width() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let c = Colors::of(hc);
        let mut h = testing::harness_in(hc, |ui| {
            Dialog::new("Sure?").show(ui, |ui| {
                ui.label("The body");
            });
        });
        h.run_steps(3);
        let body = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise && r.stroke.color == c.line)
            .expect("the bordered box");
        testing::assert_close(body.rect.width(), Size::Small.width());
    }

    #[test]
    fn the_demo_opens_a_dialog_of_each_size_and_closes_it() {
        let mut h = testing::harness(demo);
        for (open, title) in [
            (DEMO_OPEN_SMALL, DEMO_SMALL_TITLE),
            (DEMO_OPEN_WIDE, DEMO_WIDE_TITLE),
            (DEMO_OPEN_XL, DEMO_XL_TITLE),
        ] {
            assert!(h.query_by_role(egui::Role::Dialog).is_none());
            testing::node(&h, egui::Role::Button, open).click();
            h.run_steps(4);
            assert!(
                h.query_by_role_and_label(egui::Role::Dialog, title)
                    .is_some()
            );
            h.key_press(egui::Key::Escape);
            h.run_steps(3);
        }
        assert!(h.query_by_role(egui::Role::Dialog).is_none());
        testing::node(&h, egui::Role::Button, DEMO_OPEN_SMALL).click();
        h.run_steps(4);
        testing::node(&h, egui::Role::Button, DEMO_CANCEL).click();
        h.run_steps(3);
        assert!(h.query_by_role(egui::Role::Dialog).is_none());
    }
}
