// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSetSection.vue`: one section of settings, a card with its heading and then its rows
//! ([`super::set_row::SetRow`]); [`super::set_gap::SetGap`] splits it into groups. `id` is the anchor the search
//! and the sidebar jump to. `foldable` makes the heading a button with a chevron that opens and closes the rows
//! (`open`, closed by default).
//!
//! The room between two sections (`& + &`) is set by [`super::settings::Settings`], which holds them. The card's
//! corners do not clip its rows: egui clips to rectangles only.

use super::icon::Icon;
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Stroke};

/// The height of the heading.
pub const HEAD_H: f32 = 44.0;
/// The side padding of the heading.
pub const HEAD_PX: f32 = 16.0;
/// The size of the heading's words in px.
pub const HEAD_FONT: f32 = 15.0;
/// The size of the chevron of a foldable heading.
pub const CHEV: f32 = 16.0;
/// The width of the focus ring of a foldable heading.
pub const FOCUS_RING: f32 = 2.0;

/// One section of settings (`UiSetSection`).
#[derive(Debug)]
#[must_use]
pub struct SetSection<'a> {
    title: String,
    id: Option<egui::Id>,
    foldable: bool,
    open: Option<&'a mut bool>,
}

impl<'a> SetSection<'a> {
    /// A section under the heading `title`.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            id: None,
            foldable: false,
            open: None,
        }
    }

    /// `id`: the anchor of the section: the id of its heading, which a page can scroll to.
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// `foldable`: the heading is a button that opens and closes the rows.
    pub fn foldable(mut self, foldable: bool) -> Self {
        self.foldable = foldable;
        self
    }

    /// `v-model:open`: whether a foldable section is open. Without it the section remembers that itself, closed
    /// at first.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Draws the card with the rows of `slot` and returns the response of the heading: `changed()` says a
    /// foldable section was opened or closed.
    pub fn show(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        let c = tokens::colors(ui);
        let mut frame = egui::Frame::new()
            .fill(c.raise)
            .corner_radius(tokens::R_CARD);
        if c.high_contrast {
            frame = frame.stroke(Stroke::new(1.0, c.line));
        }
        let Self {
            title,
            id,
            foldable,
            open,
        } = self;
        frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let size = egui::vec2(ui.available_width(), HEAD_H);
                let sense = if foldable {
                    egui::Sense::click()
                } else {
                    egui::Sense::hover()
                };
                let (rect, mut response) = match id {
                    Some(id) => {
                        let (_, rect) = ui.allocate_space(size);
                        (rect, ui.interact(rect, id, sense))
                    }
                    None => ui.allocate_exact_size(size, sense),
                };
                let key = response.id.with("open");
                let mut is_open = match &open {
                    Some(open) => **open,
                    None => state::get::<bool>(ui.ctx(), key).unwrap_or(false),
                };
                if foldable && response.clicked() {
                    is_open = !is_open;
                    match open {
                        Some(open) => *open = is_open,
                        None => state::set(ui.ctx(), key, is_open),
                    }
                    response.mark_changed();
                }
                if foldable {
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, &title)
                    });
                    ui.ctx()
                        .accesskit_node_builder(response.id, |node| node.set_expanded(is_open));
                } else {
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Heading, true, &title)
                    });
                    ui.ctx()
                        .accesskit_node_builder(response.id, |node| node.set_level(3));
                }
                if ui.is_rect_visible(rect) {
                    let painter = ui.painter();
                    let words = painter.layout_no_wrap(
                        title.clone(),
                        tokens::semibold(ui, HEAD_FONT),
                        c.text,
                    );
                    painter.galley(
                        egui::pos2(
                            rect.left() + HEAD_PX,
                            rect.center().y - words.size().y / 2.0,
                        ),
                        words,
                        c.text,
                    );
                    painter.hline(
                        rect.x_range(),
                        rect.bottom() - 0.5,
                        Stroke::new(1.0, c.line),
                    );
                    if foldable {
                        // The demo turns the chevron a quarter when the section is open: that is the one pointing down.
                        let name = if is_open {
                            IconName::Chevd
                        } else {
                            IconName::Chev
                        };
                        let square = egui::Rect::from_center_size(
                            egui::pos2(rect.right() - HEAD_PX - CHEV / 2.0, rect.center().y),
                            egui::Vec2::splat(CHEV),
                        );
                        Icon::new(name).color(c.text).paint(ui, square);
                        if response.has_focus() {
                            ui.painter().rect_stroke(
                                rect,
                                0.0,
                                Stroke::new(FOCUS_RING, c.accent),
                                egui::StrokeKind::Outside,
                            );
                        }
                    }
                }
                if !foldable || is_open {
                    slot(ui);
                }
                if foldable {
                    response.on_hover_cursor(egui::CursorIcon::PointingHand)
                } else {
                    response
                }
            })
            .inner
    }
}

crate::texts!(DEMO {
    DEMO_DISPLAY = "Display";
    DEMO_ADVANCED = "Advanced";
    DEMO_ROW = "The rows of the section stand here";
    DEMO_HIDDEN = "These rows show when the section is open";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = tokens::GAP_L;
    SetSection::new(DEMO_DISPLAY).show(ui, |ui| {
        ui.label(DEMO_ROW);
    });
    SetSection::new(DEMO_ADVANCED)
        .foldable(true)
        .show(ui, |ui| {
            ui.label(DEMO_HIDDEN);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    #[test]
    fn the_heading_names_the_section_and_its_rows_follow() {
        let h = testing::harness(|ui| {
            SetSection::new("Display").show(ui, |ui| {
                assert_eq!(ui.spacing().item_spacing.y, 0.0);
                ui.label("A row");
            });
        });
        let head = testing::node(&h, egui::Role::Heading, "Display");
        assert_eq!(head.accesskit_node().data().level(), Some(3));
        testing::assert_close(head.rect().height(), HEAD_H);
        let row = h.get_by_label("A row").rect();
        testing::assert_close(row.top(), head.rect().bottom());
        assert!(h.query_by_role(egui::Role::Button).is_none());
    }

    #[test]
    fn the_section_is_a_card_as_wide_as_the_room() {
        let c = tokens::Colors::of(theme::Display::default());
        let room = testing::probe(|ui| ui.available_width());
        let h = testing::harness(|ui| {
            SetSection::new("Display").show(ui, |ui| {
                ui.label("A row");
            });
        });
        let card = testing::rects(&h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_CARD)
            })
            .expect("the card");
        assert_eq!(card.corner_radius, egui::CornerRadius::from(tokens::R_CARD));
        testing::assert_close(card.rect.width(), room);
        assert!(card.rect.height() > HEAD_H);
        assert_eq!(testing::text_colour(&h, "Display"), Some(c.text));
    }

    #[test]
    fn a_foldable_section_is_closed_until_its_heading_is_pressed() {
        let mut h = testing::harness_state(0_u32, |ui, changes| {
            let response = SetSection::new("Advanced").foldable(true).show(ui, |ui| {
                ui.label("Hidden row");
            });
            if response.changed() {
                *changes += 1;
            }
        });
        let head = testing::node(&h, egui::Role::Button, "Advanced");
        assert_eq!(head.accesskit_node().data().is_expanded(), Some(false));
        assert!(h.query_by_label("Hidden row").is_none());
        head.click();
        h.run_steps(3);
        assert_eq!(*h.state(), 1);
        assert!(h.query_by_label("Hidden row").is_some());
        let head = testing::node(&h, egui::Role::Button, "Advanced");
        assert_eq!(head.accesskit_node().data().is_expanded(), Some(true));
        head.click();
        h.run_steps(3);
        assert_eq!(*h.state(), 2);
        assert!(h.query_by_label("Hidden row").is_none());
    }

    #[test]
    fn the_page_owns_open_when_it_passes_it_and_the_id_is_the_headings() {
        let id = egui::Id::unique("gs-advanced");
        let mut h = testing::harness_state(true, move |ui, open| {
            let response = SetSection::new("Advanced")
                .id(id)
                .foldable(true)
                .open(open)
                .show(ui, |ui| {
                    ui.label("Shown row");
                });
            assert_eq!(response.id, id);
        });
        assert!(h.query_by_label("Shown row").is_some());
        testing::node(&h, egui::Role::Button, "Advanced").click();
        h.run_steps(3);
        assert!(!*h.state());
        assert!(h.query_by_label("Shown row").is_none());
    }

    #[test]
    fn a_focused_heading_shows_the_accent_ring_and_high_contrast_borders_the_card() {
        let c = tokens::Colors::of(theme::Display::default());
        let mut h = testing::harness(|ui| {
            SetSection::new("Advanced").foldable(true).show(ui, |_| {});
        });
        h.get_by_label("Advanced").focus();
        h.run_steps(2);
        assert!(
            testing::rects(&h).iter().any(|r| r.stroke.color == c.accent
                && (r.stroke.width - FOCUS_RING).abs() < f32::EPSILON)
        );
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let line = tokens::Colors::of(hc).line;
        let h = testing::harness_in(hc, |ui| {
            SetSection::new("Display").show(ui, |_| {});
        });
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(h.query_by_label(DEMO_ROW).is_some());
        assert!(h.query_by_label(DEMO_HIDDEN).is_none());
    }
}
