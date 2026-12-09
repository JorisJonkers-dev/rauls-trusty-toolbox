// SPDX-License-Identifier: GPL-3.0-only
//! The blocks for content that is easily left loose on a page, all drawn as the demo's rounded cards with the
//! padding and gaps of [`crate::layout`]: a notice (`.banner`), an error, a read or job on its way, nothing to show
//! (`.empty`) and plain text. A page uses these instead of drawing its own frame; text in them stays selectable
//! and every control keeps its accessible name.
//!
//! * [`notice_card`]: a round icon tile, a title, a muted line and, at the right end, whatever `end` draws.
//! * [`error_card`]: what was being done, what went wrong, what the command said, and Copy details.
//! * [`working_card`]: the turning refresh mark and what is read, with an optional progress bar.
//! * [`empty_state`]: the dashed box that says there is nothing to show yet.
//! * [`text_card`] and [`text_lines`]: a card for plain text or settings.

// Margins are whole points: the layout constants are small whole numbers.
#![allow(clippy::cast_possible_truncation)]

use crate::icons::{self, Icon};
use crate::layout;
use crate::pages::home::Mark;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind};
use eframe::egui::{self, RichText};

/// A `.card` frame: `raise`, radius [`layout::CARD_RADIUS`], padding [`layout::CARD_PADDING_X`] by
/// [`layout::CARD_PADDING_Y`], and [`layout::CARD_GAP`] below it. `fill` is the card's colour.
fn frame(ui: &egui::Ui, t: &Tokens, high_contrast: bool, fill: egui::Color32) -> egui::Frame {
    // The gap to the next block is `CARD_GAP` in all: the parent's item spacing comes on top of the margin.
    let below = (layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0) as i8;
    let mut frame = egui::Frame::new()
        .fill(fill)
        .corner_radius(layout::CARD_RADIUS)
        .inner_margin(egui::Margin::symmetric(
            layout::CARD_PADDING_X as i8,
            layout::CARD_PADDING_Y as i8,
        ))
        .outer_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 0,
            bottom: below,
        });
    if high_contrast {
        frame = frame.stroke(egui::Stroke::new(widgets::sizes::HC_STROKE, t.line.color()));
    }
    frame
}

/// The round tile of a notice (`.banner .bi`): [`layout::TILE`] across, `raise2`, with the mark's icon at 22 in its
/// colour.
pub(crate) fn tile(ui: &mut egui::Ui, t: &Tokens, m: Mark) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(layout::TILE, layout::TILE), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), layout::TILE / 2.0, t.raise2.color());
    let (shape, angle) = match m {
        Mark::Ok => (Icon::Ok, 0.0),
        Mark::Warning => (Icon::Warn, 0.0),
        Mark::Problem => (Icon::Err, 0.0),
        Mark::Info => (Icon::Info, 0.0),
        Mark::Working => (Icon::Refresh, widgets::spin_angle(ui)),
        Mark::Unset => (Icon::Off, 0.0),
    };
    icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0)),
        shape,
        m.colour(t),
        angle,
    );
}

/// A notice (`.banner`): the round tile of `m`, a semibold `title`, a muted `body` and, at the right end, what
/// `end` draws (a button). Returns what `end` returned.
pub fn notice_card<R>(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: Mark,
    title: &str,
    body: &str,
    end: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let display = theme::display(ui.ctx());
    frame(ui, t, display.high_contrast, t.raise.color())
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                tile(ui, t, m);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 200.0).max(160.0));
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                        )
                        .wrap()
                        .selectable(true),
                    );
                    if !body.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(body)
                                    .size(theme::base(ui.ctx()) * 16.0 / 14.0 * 0.92)
                                    .color(t.muted.color()),
                            )
                            .wrap()
                            .selectable(true),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), end)
                    .inner
            })
            .inner
        })
        .inner
}

/// An error where it occurred: a notice card with the failure's tile, `doing` (what was being done) in muted
/// text, `title` in the error colour, each line of `detail` muted, and Copy details, which puts `copied` on the
/// clipboard.
pub fn error_card(
    ui: &mut egui::Ui,
    t: &Tokens,
    doing: &str,
    title: &str,
    detail: &str,
    copied: &str,
) {
    let display = theme::display(ui.ctx());
    frame(ui, t, display.high_contrast, t.raise.color()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            tile(ui, t, Mark::Problem);
            ui.vertical(|ui| {
                ui.label(RichText::new(doing).color(t.muted.color()));
                ui.add(
                    egui::Label::new(RichText::new(title).color(t.err.color()))
                        .wrap()
                        .selectable(true),
                );
                for line in detail.lines() {
                    ui.add(
                        egui::Label::new(
                            RichText::new(crate::shell::without_command(line))
                                .color(t.muted.color()),
                        )
                        .wrap()
                        .selectable(true),
                    );
                }
                ui.add_space(4.0);
                // The actions of the card sit side by side on one row.
                ui.horizontal(|ui| {
                    if widgets::small_button_icon(
                        ui,
                        ButtonKind::Ghost,
                        Some(Icon::Copy),
                        crate::catalogue::COPY_DETAILS,
                    )
                    .clicked()
                    {
                        ui.ctx()
                            .copy_text(crate::shell::copy_text(doing, title, copied));
                    }
                    // The failure log holds the whole of what failed; it is offered once there is one to open.
                    if let Some(log) = raul_ui_service::failure_log::path().filter(|p| p.is_file())
                    {
                        if widgets::small_button_icon(
                            ui,
                            ButtonKind::Ghost,
                            Some(Icon::Folder),
                            crate::catalogue::OPEN_LOG,
                        )
                        .clicked()
                        {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(format!(
                                "file://{}",
                                log.display()
                            )));
                        }
                    }
                });
            });
        });
    });
}

/// A read or job on its way: a card with the turning refresh mark and `what`, and under it a progress bar when
/// `progress` is `Some` (`Some(None)` is a bar of unknown length).
pub fn working_card(ui: &mut egui::Ui, t: &Tokens, what: &str, progress: Option<Option<f32>>) {
    working_card_timed(ui, t, what, progress, "", None);
}

/// [`working_card`] with the step line of the shared progress widget and, when the job names one, the seconds it
/// still needs.
pub fn working_card_timed(
    ui: &mut egui::Ui,
    t: &Tokens,
    what: &str,
    progress: Option<Option<f32>>,
    step: &str,
    left_hint: Option<f64>,
) {
    let display = theme::display(ui.ctx());
    frame(ui, t, display.high_contrast, t.raise.color()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            tile(ui, t, Mark::Working);
            ui.add(
                egui::Label::new(RichText::new(what).color(t.muted.color()))
                    .wrap()
                    .selectable(true),
            );
        });
        if let Some(fraction) = progress {
            ui.add_space(8.0);
            widgets::job_progress_timed(ui, "card", fraction, step, left_hint);
        }
    });
}

/// Nothing to show yet (`.empty`): a box with a dashed `line` outline, [`layout::EMPTY_PADDING`] inside, and `text`
/// centred in muted colour.
pub fn empty_state(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    let below_empty = (layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0) as i8;
    let shown = egui::Frame::new()
        .corner_radius(layout::ROW_RADIUS)
        .inner_margin(egui::Margin::same(layout::EMPTY_PADDING as i8))
        .outer_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 0,
            bottom: below_empty,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| {
                ui.add(
                    egui::Label::new(RichText::new(text).color(t.muted.color()))
                        .wrap()
                        .selectable(true),
                );
            });
        });
    // The outline goes round the box without its outer margin.
    let rect = shown.response.rect;
    widgets::dashed_outline(
        ui,
        egui::Rect::from_min_max(
            rect.min,
            egui::pos2(rect.right(), rect.bottom() - f32::from(below_empty)),
        ),
        f32::from(layout::ROW_RADIUS),
        t.line.color(),
    );
}

/// A card for plain text or settings (`.card`): what `add` draws, in the padding of [`layout::CARD_PADDING_X`] by
/// [`layout::CARD_PADDING_Y`].
pub fn text_card<R>(ui: &mut egui::Ui, t: &Tokens, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let display = theme::display(ui.ctx());
    frame(ui, t, display.high_contrast, t.raise.color())
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// A card on the `raise2` fill (`.card.sunk`), for what runs inside a step: [`layout::CARD_PADDING_X`] by
/// [`layout::CARD_PADDING_Y`], [`layout::CARD_GAP`] below.
pub fn sunk_card<R>(ui: &mut egui::Ui, t: &Tokens, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let display = theme::display(ui.ctx());
    frame(ui, t, display.high_contrast, t.raise2.color())
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// A [`text_card`] of plain lines, selectable, the first in the text colour and the rest muted.
pub fn text_lines(ui: &mut egui::Ui, t: &Tokens, lines: &[&str]) {
    text_card(ui, t, |ui| {
        for (i, line) in lines.iter().enumerate() {
            let colour = if i == 0 { t.text } else { t.muted };
            ui.add(
                egui::Label::new(RichText::new(*line).color(colour.color()))
                    .wrap()
                    .selectable(true),
            );
        }
    });
}

/// A toolbar row (`.bar`) with a search field (`.srch`) and, after it, what `filters` draws (the segmented filter):
/// the field is [`layout::SEARCH_HEIGHT`] high, a `raise` pill padded [`layout::SEARCH_PADDING_X`], at least
/// `min_width` wide; the parts are [`layout::BAR_GAP`] apart and [`layout::CARD_GAP`] is left below the row.
/// Returns what `filters` returned.
pub fn search_bar<R>(
    ui: &mut egui::Ui,
    t: &Tokens,
    query: &mut String,
    hint: &str,
    min_width: f32,
    filters: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let out = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(layout::BAR_GAP, layout::BAR_GAP);
            egui::Frame::new()
                .fill(t.raise.color())
                .corner_radius(layout::SEARCH_HEIGHT / 2.0)
                .inner_margin(egui::Margin::symmetric(layout::SEARCH_PADDING_X as i8, 0))
                .show(ui, |ui| {
                    ui.set_height(layout::SEARCH_HEIGHT);
                    ui.set_width(min_width - 2.0 * layout::SEARCH_PADDING_X);
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = layout::SEARCH_GAP;
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        icons::paint(ui.painter(), rect, Icon::Search, t.muted.color());
                        let width = ui.available_width();
                        ui.add(
                            widgets::centred_edit(
                                egui::TextEdit::singleline(query).hint_text(hint),
                                24.0,
                            )
                            .desired_width(width),
                        );
                    });
                });
            filters(ui)
        })
        .inner;
    ui.add_space((layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0));
    out
}

/// A tab strip (`.bar` with one `.segc`): the `labels` as the segmented control, with [`layout::CARD_GAP`] below it.
/// Returns the index clicked this frame.
pub fn tab_strip(ui: &mut egui::Ui, labels: &[String], selected: usize) -> Option<usize> {
    let clicked = widgets::segmented(ui, labels, selected);
    ui.add_space((layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0));
    clicked
}
