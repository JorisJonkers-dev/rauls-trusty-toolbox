// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiNotice.vue`: an icon, one short sentence, a Details link when there is more, and at most one
//! action on the line (`action`). Details opens the shared dialog with the text (`details_with`, or `details`) and
//! any more buttons (`more`). `inline`: the text sits under the sentence (in a dialog, or where a title and a line
//! belong together) and there is no Details link; `action` may hold several buttons, kept at the end.
//!
//! The demo has a prop and a slot both named `details`; here the prop is [`Notice::details`] and the slot is
//! [`Notice::details_with`]. The link and the action are placed a frame after they are first drawn, once their
//! width is known; the same holds for the height of a `details_with` slot of an inline notice.

use super::button::{Button, Kind as ButtonKind};
use super::context::{self, Place};
use super::dialog::Dialog;
use super::icon::{self, Icon};
use super::link::Link;
use super::state;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32};
use std::sync::Arc;

crate::texts!(TEXTS {
    DETAILS = "Details";
    CLOSE = "Close";
});

/// `kind`: what the notice says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Neutral information.
    Info,
    /// Something went well.
    Ok,
    /// A warning.
    Warn,
    /// An error.
    Err,
    /// Work that is going on: the accent.
    Acc,
}

impl Kind {
    /// Every kind, in the demo's order.
    pub const ALL: [Kind; 5] = [Kind::Info, Kind::Ok, Kind::Warn, Kind::Err, Kind::Acc];

    /// The icon of the kind (`ICON` in the demo).
    pub fn icon(self) -> IconName {
        match self {
            Kind::Info => IconName::Info,
            Kind::Ok => IconName::Ok,
            Kind::Warn => IconName::Warn,
            Kind::Err => IconName::Err,
            Kind::Acc => IconName::Refresh,
        }
    }

    /// The colour of the edge and of the icon.
    pub fn color(self, c: &Colors) -> Color32 {
        match self {
            Kind::Info => c.info,
            Kind::Ok => c.ok,
            Kind::Warn => c.warn,
            Kind::Err => c.err,
            Kind::Acc => c.accent,
        }
    }

    /// What assistive technology takes the notice for: a warning and an error interrupt, the rest is read politely.
    pub fn role(self) -> egui::Role {
        match self {
            Kind::Warn | Kind::Err => egui::Role::Alert,
            Kind::Info | Kind::Ok | Kind::Acc => egui::Role::Status,
        }
    }
}

/// The least height of a notice.
pub const MIN_H: f32 = 44.0;
/// The gap between the parts of a notice.
pub const GAP: f32 = 10.0;
/// The width of the coloured edge.
pub const EDGE: f32 = 3.0;
/// The padding above and below the line.
pub const PAD_Y: f32 = 6.0;
/// The padding above and below an inline notice with text under its sentence.
pub const PAD_Y_INLINE: f32 = 10.0;
/// The room between the sentence and the text under it.
pub const DETAILS_GAP: f32 = 2.0;
/// How far the icon of an inline notice with text under its sentence stands below the padding.
pub const ICON_DROP: f32 = 2.0;
/// The size of the text under the sentence in rem.
pub const DETAILS_REM: f32 = 0.9;

/// A slot of the notice.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The notice (`UiNotice`).
#[must_use]
pub struct Notice<'a> {
    kind: Kind,
    text: String,
    details: Option<String>,
    title: Option<String>,
    icon: Option<IconName>,
    inline: bool,
    spin: bool,
    details_slot: Option<Slot<'a>>,
    more: Option<Slot<'a>>,
    action: Option<Slot<'a>>,
}

/// `text` on one line, cut with an ellipsis where it is wider than `width`.
fn elided(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// The title of the Details dialog: the given one, or the sentence up to its colon.
fn dialog_title(title: Option<&str>, text: &str) -> String {
    title
        .unwrap_or_else(|| text.split(':').next().unwrap_or(text))
        .to_owned()
}

impl<'a> Notice<'a> {
    /// A notice of `kind` that says `text`.
    pub fn new(kind: Kind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            details: None,
            title: None,
            icon: None,
            inline: false,
            spin: false,
            details_slot: None,
            more: None,
            action: None,
        }
    }

    /// `details`: the text behind the Details link, or under the sentence of an inline notice.
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// `title`: the title of the Details dialog, when it is not the sentence up to its colon.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `icon`: an icon other than the kind's.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `inline`: the text sits under the sentence and there is no Details link.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// `spin`: the icon turns, for a notice about work that is going on.
    pub fn spin(mut self, spin: bool) -> Self {
        self.spin = spin;
        self
    }

    /// The slot `details`: what stands behind the Details link, or under the sentence of an inline notice, in
    /// place of the `details` text.
    pub fn details_with(mut self, details: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.details_slot = Some(Box::new(details));
        self
    }

    /// The slot `more`: more buttons of the Details dialog, before Close.
    pub fn more(mut self, more: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.more = Some(Box::new(more));
        self
    }

    /// The slot `action`: the one action on the line (several buttons in an inline notice).
    pub fn action(mut self, action: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    /// Draws the notice over the width of the room and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        // In a panel the notice brings no margin of its own: the panel's gap is its room.
        let in_panel = context::place(ui) == Some(Place::Panel);
        let Self {
            kind,
            text,
            details,
            title,
            icon: own_icon,
            inline,
            spin,
            details_slot,
            more,
            action,
        } = self;
        let details = details.filter(|d| !d.is_empty());
        let colour = kind.color(&c);
        let id = ui.next_auto_id();
        let (end_key, details_key, open_key) =
            (id.with("end"), id.with("details"), id.with("open"));
        let link = !inline && (details.is_some() || details_slot.is_some() || more.is_some());
        let has_end = link || action.is_some();
        let known_end = state::get::<f32>(ui.ctx(), end_key).filter(|_| has_end);
        let end_w = known_end.unwrap_or(0.0);
        let width = ui.available_width();
        let text_off = tokens::PAD_CARD + icon::SIZE + GAP;
        let mut text_w = width - text_off - tokens::GAP_M;
        if has_end {
            text_w -= end_w + GAP;
        }
        let text_w = text_w.max(0.0);
        let font = tokens::semibold(ui, tokens::FS);
        let words = if inline {
            ui.painter().layout(text.clone(), font, c.text, text_w)
        } else {
            elided(ui, &text, font, c.text, text_w)
        };
        let under = details.as_ref().filter(|_| inline).map(|d| {
            ui.painter().layout(
                d.clone(),
                tokens::regular(ui, tokens::rem(DETAILS_REM)),
                c.muted,
                text_w,
            )
        });
        let slot_under = inline && details_slot.is_some();
        let known_under = state::get::<f32>(ui.ctx(), details_key).filter(|_| slot_under);
        let under_h = if slot_under {
            Some(known_under.unwrap_or(0.0))
        } else {
            under.as_ref().map(|g| g.size().y)
        };
        let pad_y = if under_h.is_some() {
            PAD_Y_INLINE
        } else {
            PAD_Y
        };
        let body_h = words.size().y + under_h.map_or(0.0, |h| DETAILS_GAP + h);
        let height = (body_h + 2.0 * pad_y).max(MIN_H);
        let below = if in_panel { 0.0 } else { tokens::GAP_L };
        let (_, outer) = ui.allocate_space(egui::vec2(width, height + below));
        let rect = egui::Rect::from_min_size(outer.min, egui::vec2(width, height));
        let response = ui.interact(rect, id, egui::Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(kind.role(), true, &text));
        if let Some(d) = details.as_ref().filter(|_| inline) {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(d.clone()));
        }
        let text_left = rect.left() + text_off;
        // With text under the sentence the parts start at the top; else the line is centred.
        let (body_top, icon_top) = if under_h.is_some() {
            (rect.top() + pad_y, rect.top() + pad_y + ICON_DROP)
        } else {
            (
                rect.center().y - body_h / 2.0,
                rect.center().y - icon::SIZE / 2.0,
            )
        };
        let under_top = body_top + words.size().y + DETAILS_GAP;
        if ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, tokens::R_CARD, c.raise);
            let strip =
                egui::Rect::from_min_max(rect.min, egui::pos2(rect.left() + EDGE, rect.bottom()));
            ui.painter()
                .with_clip_rect(strip)
                .rect_filled(rect, tokens::R_CARD, colour);
            Icon::new(own_icon.unwrap_or(kind.icon()))
                .color(colour)
                .spin(spin)
                .paint(
                    ui,
                    egui::Rect::from_min_size(
                        egui::pos2(rect.left() + tokens::PAD_CARD, icon_top),
                        egui::Vec2::splat(icon::SIZE),
                    ),
                );
            ui.painter()
                .galley(egui::pos2(text_left, body_top), words, c.text);
            if let Some(under) = under {
                ui.painter()
                    .galley(egui::pos2(text_left, under_top), under, c.muted);
            }
        }
        let mut details_slot = details_slot;
        if slot_under && let Some(slot) = details_slot.take() {
            let room = egui::Rect::from_min_size(
                egui::pos2(text_left, under_top),
                egui::vec2(text_w, under_h.unwrap_or(0.0)),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::top_down(egui::Align::Min))
                    .accessibility_parent(response.id),
            );
            if known_under.is_none() {
                child.set_invisible();
            }
            child.visuals_mut().override_text_color = Some(c.muted);
            slot(&mut child);
            let drawn = child.min_rect().height();
            if known_under.is_none_or(|known| (drawn - known).abs() > 0.5) {
                state::set(ui.ctx(), details_key, drawn);
                ui.ctx().request_repaint();
            }
        }
        let mut open = state::get::<bool>(ui.ctx(), open_key).unwrap_or(false);
        if has_end {
            let right = rect.right() - tokens::GAP_M;
            let room = egui::Rect::from_min_max(
                egui::pos2(right - end_w, rect.top()),
                egui::pos2(right, rect.bottom()),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::left_to_right(egui::Align::Center))
                    .accessibility_parent(response.id),
            );
            if known_end.is_none() {
                child.set_invisible();
            }
            child.spacing_mut().item_spacing.x = GAP;
            context::in_place(&mut child, Place::Notice, |ui| {
                if link && Link::new(DETAILS).in_notice(true).show(ui).clicked() {
                    open = true;
                }
                if let Some(action) = action {
                    ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                    action(ui);
                }
            });
            let drawn = child.min_rect().width();
            if known_end.is_none_or(|known| (drawn - known).abs() > 0.5) {
                state::set(ui.ctx(), end_key, drawn);
                ui.ctx().request_repaint();
            }
        }
        if open && link {
            let mut done = false;
            let quiet = more.is_some();
            let out = Dialog::new(dialog_title(title.as_deref(), &text))
                .actions(|ui| {
                    if let Some(more) = more {
                        more(ui);
                    }
                    let kind = if quiet {
                        ButtonKind::Ghost
                    } else {
                        ButtonKind::Primary
                    };
                    done = Button::new().label(CLOSE).kind(kind).show(ui).clicked();
                })
                .show(ui, |ui| {
                    ui.visuals_mut().override_text_color = Some(c.muted);
                    match details_slot {
                        Some(slot) => slot(ui),
                        None => {
                            ui.label(details.unwrap_or_default());
                        }
                    }
                });
            if out.close || done {
                open = false;
            }
        }
        state::set(ui.ctx(), open_key, open && link);
        if inline {
            response
        } else {
            response.on_hover_text(text)
        }
    }
}

crate::texts!(DEMO {
    DEMO_INFO = "LOD is out of date";
    DEMO_INFO_DETAILS = "3 mods changed since the last build.";
    DEMO_OK = "All 86 mods are installed";
    DEMO_WARN = "Storage: 11 GB free on F:";
    DEMO_WARN_DETAILS = "The Toolbox needs about 30 GB for the game copy, the mods and the LOD. Move the storage folder to a larger drive, or free room on this one.";
    DEMO_MOVE = "Move the folder";
    DEMO_ERR = "The download of Frontier Signs failed";
    DEMO_ERR_DETAILS = "The server did not answer. Your other downloads go on.";
    DEMO_ACC = "Looking for the game on your drives";
    DEMO_INLINE = "The guide opens each mod's page and waits for the file.";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Notice::new(Kind::Info, DEMO_INFO)
        .details(DEMO_INFO_DETAILS)
        .action(|ui| {
            Button::new()
                .verb(super::button::Verb::Rebuild)
                .sm(true)
                .show(ui);
        })
        .show(ui);
    Notice::new(Kind::Ok, DEMO_OK).show(ui);
    Notice::new(Kind::Warn, DEMO_WARN)
        .details(DEMO_WARN_DETAILS)
        .more(|ui| {
            Button::new().label(DEMO_MOVE).show(ui);
        })
        .show(ui);
    Notice::new(Kind::Err, DEMO_ERR)
        .details(DEMO_ERR_DETAILS)
        .action(|ui| {
            Button::new()
                .verb(super::button::Verb::Retry)
                .sm(true)
                .show(ui);
        })
        .show(ui);
    Notice::new(Kind::Acc, DEMO_ACC).spin(true).show(ui);
    Notice::new(Kind::Info, DEMO_INLINE).inline(true).show(ui);
    Notice::new(Kind::Info, DEMO_INFO)
        .inline(true)
        .details(DEMO_INFO_DETAILS)
        .action(|ui| {
            Button::new()
                .verb(super::button::Verb::Rebuild)
                .sm(true)
                .show(ui);
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn every_kind_has_its_icon_colour_and_role() {
        let c = colours();
        let looks: Vec<_> = Kind::ALL
            .iter()
            .map(|k| (k.icon(), k.color(&c), k.role()))
            .collect();
        assert_eq!(
            looks,
            [
                (IconName::Info, c.info, egui::Role::Status),
                (IconName::Ok, c.ok, egui::Role::Status),
                (IconName::Warn, c.warn, egui::Role::Alert),
                (IconName::Err, c.err, egui::Role::Alert),
                (IconName::Refresh, c.accent, egui::Role::Status),
            ]
        );
    }

    #[test]
    fn the_details_dialog_is_titled_by_the_sentence_up_to_its_colon() {
        assert_eq!(dialog_title(None, "Storage: 11 GB free"), "Storage");
        assert_eq!(dialog_title(None, "No colon here"), "No colon here");
        assert_eq!(
            dialog_title(Some("Low on room"), "Storage: 11 GB"),
            "Low on room"
        );
        assert_eq!(dialog_title(None, ""), "");
    }

    #[test]
    fn a_notice_is_a_card_with_its_edge_and_room_under_it() {
        let c = colours();
        let (height, room) = testing::probe(|ui| {
            let top = ui.cursor().top();
            let rect = Notice::new(Kind::Ok, "Done").show(ui).rect;
            (
                (
                    rect.height(),
                    ui.cursor().top() - top - ui.spacing().item_spacing.y,
                ),
                (rect.width(), ui.available_width()),
            )
        });
        testing::assert_close(height.0, MIN_H);
        testing::assert_close(height.1, MIN_H + tokens::GAP_L);
        testing::assert_close(room.0, room.1);
        let h = testing::harness(|ui| {
            Notice::new(Kind::Warn, "Careful").spin(true).show(ui);
        });
        let cards: Vec<_> = testing::rects(&h)
            .into_iter()
            .filter(|r| r.corner_radius == egui::CornerRadius::from(tokens::R_CARD))
            .collect();
        assert!(cards.iter().any(|r| r.fill == c.raise), "the card");
        assert!(cards.iter().any(|r| r.fill == c.warn), "the edge");
        assert_eq!(testing::text_colour(&h, "Careful"), Some(c.text));
        assert!(
            h.query_by_role_and_label(egui::Role::Alert, "Careful")
                .is_some()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DETAILS)
                .is_none(),
            "nothing more to show"
        );
    }

    #[test]
    fn in_a_panel_the_notice_brings_no_room_of_its_own() {
        let used = testing::probe(|ui| {
            context::in_place(ui, Place::Panel, |ui| {
                let top = ui.cursor().top();
                Notice::new(Kind::Info, "Note").show(ui);
                ui.cursor().top() - top - ui.spacing().item_spacing.y
            })
        });
        testing::assert_close(used, MIN_H);
    }

    #[test]
    fn the_details_link_opens_the_dialog_and_close_closes_it() {
        let mut h = testing::harness(|ui| {
            Notice::new(Kind::Warn, "Storage: 11 GB free")
                .details("Move the storage folder to a larger drive.")
                .show(ui);
        });
        h.run_steps(2);
        assert!(h.query_by_role(egui::Role::Dialog).is_none());
        let notice = testing::node(&h, egui::Role::Alert, "Storage: 11 GB free");
        let link = testing::node(&h, egui::Role::Button, DETAILS);
        testing::assert_close(notice.rect().right() - link.rect().right(), tokens::GAP_M);
        link.click();
        h.run_steps(4);
        let dialog = testing::node(&h, egui::Role::Dialog, "Storage");
        assert!(
            dialog
                .query_by_label("Move the storage folder to a larger drive.")
                .is_some()
        );
        testing::node(&h, egui::Role::Button, CLOSE).click();
        h.run_steps(3);
        assert!(h.query_by_role(egui::Role::Dialog).is_none());
        testing::node(&h, egui::Role::Button, DETAILS).click();
        h.run_steps(4);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(h.query_by_role(egui::Role::Dialog).is_none());
    }

    #[test]
    fn the_slots_of_the_dialog_hold_its_text_and_more_buttons() {
        let mut h = testing::harness_state(0_u32, |ui, moved| {
            Notice::new(Kind::Err, "Failed")
                .title("What went wrong")
                .details_with(|ui| {
                    ui.label("The whole story");
                })
                .more(|ui| {
                    if Button::new().label("Move the folder").show(ui).clicked() {
                        *moved += 1;
                    }
                })
                .show(ui);
        });
        h.run_steps(2);
        assert!(h.query_by_label("The whole story").is_none());
        testing::node(&h, egui::Role::Button, DETAILS).click();
        h.run_steps(4);
        let dialog = testing::node(&h, egui::Role::Dialog, "What went wrong");
        assert!(dialog.query_by_label("The whole story").is_some());
        let more = testing::node(&h, egui::Role::Button, "Move the folder").rect();
        let close = testing::node(&h, egui::Role::Button, CLOSE).rect();
        assert!(more.right() < close.left(), "more stands before Close");
        testing::node(&h, egui::Role::Button, "Move the folder").click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_action_sits_at_the_end_in_the_notice_place() {
        let mut h = testing::harness_state((0_u32, None), |ui, (clicks, place)| {
            Notice::new(Kind::Info, "LOD is out of date")
                .details("3 mods changed.")
                .action(|ui| {
                    *place = context::place(ui);
                    if Button::new().label("Rebuild").sm(true).show(ui).clicked() {
                        *clicks += 1;
                    }
                })
                .show(ui);
        });
        h.run_steps(2);
        let notice = testing::node(&h, egui::Role::Status, "LOD is out of date");
        assert!(
            notice
                .query_by_role_and_label(egui::Role::Button, "Rebuild")
                .is_some(),
            "the action is a part of the notice"
        );
        let link = testing::node(&h, egui::Role::Button, DETAILS).rect();
        let action = testing::node(&h, egui::Role::Button, "Rebuild").rect();
        testing::assert_close(action.left() - link.right(), GAP);
        testing::assert_close(notice.rect().right() - action.right(), tokens::GAP_M);
        testing::assert_close(action.center().y, notice.rect().center().y);
        testing::node(&h, egui::Role::Button, "Rebuild").click();
        h.run_steps(2);
        assert_eq!(h.state().0, 1);
        assert_eq!(h.state().1, Some(Place::Notice));
    }

    #[test]
    fn a_long_sentence_is_cut_on_the_line_and_wraps_inline() {
        let long = "a long sentence ".repeat(30);
        let (line, inline) = testing::probe(|ui| {
            (
                Notice::new(Kind::Info, long.clone()).show(ui).rect.height(),
                Notice::new(Kind::Info, long.clone())
                    .inline(true)
                    .show(ui)
                    .rect
                    .height(),
            )
        });
        testing::assert_close(line, MIN_H);
        assert!(inline > MIN_H + 10.0, "{inline}");
    }

    #[test]
    fn an_inline_notice_shows_its_text_under_the_sentence_and_no_link() {
        let c = colours();
        let mut h = testing::harness(|ui| {
            Notice::new(Kind::Info, "LOD is out of date")
                .inline(true)
                .details("3 mods changed since the last build.")
                .show(ui);
            Notice::new(Kind::Ok, "Found")
                .inline(true)
                .details_with(|ui| {
                    ui.label("In your Steam library");
                })
                .show(ui);
        });
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DETAILS)
                .is_none()
        );
        let first = testing::node(&h, egui::Role::Status, "LOD is out of date");
        assert_eq!(
            first.accesskit_node().description().as_deref(),
            Some("3 mods changed since the last build.")
        );
        assert!(first.rect().height() > MIN_H);
        assert_eq!(
            testing::text_colour(&h, "3 mods changed since the last build."),
            Some(c.muted)
        );
        let second = testing::node(&h, egui::Role::Status, "Found");
        let under = second.get_by_label("In your Steam library").rect();
        assert!(under.top() > second.rect().top() + PAD_Y_INLINE);
        assert!(under.bottom() <= second.rect().bottom() - PAD_Y_INLINE + 0.5);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Alert, DEMO_ERR)
                .is_some()
        );
    }
}
