// SPDX-License-Identifier: GPL-3.0-only
//! What only the setup wizard draws, as the demo's `art.js` and `wizard.js` draw it: the Welcome art, the bar of the
//! Storage step in its warning colour, a status card with a button, and the starting-profile cards.

use super::home::{Mark, icon};
use crate::theme::{self, Tokens};
use eframe::egui::{self, RichText, Stroke};

#[allow(clippy::many_single_char_names)] // one drawing in the demo's own coordinates
/// The Welcome art (`welcomeMark`): a round disc with a wave line and a ridge of mountains, and the brand's wrench
/// across a gear. Drawn in the demo's 200 by 200 box.
pub fn welcome_art(ui: &mut egui::Ui, t: &Tokens, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let k = size / 200.0;
    let p = ui.painter_at(rect);
    let at = |x: f32, y: f32| rect.min + egui::vec2(x * k, y * k);
    p.circle_filled(at(100.0, 100.0), 92.0 * k, t.raise2.color());
    let line = |pts: &[(f32, f32)], stroke: Stroke| {
        let pts: Vec<egui::Pos2> = pts.iter().map(|&(x, y)| at(x, y)).collect();
        p.add(egui::Shape::line(pts, stroke));
    };
    // The wave: M20 132 Q60 112 100 126 T180 120, as short segments.
    let wave: Vec<(f32, f32)> = (0_i16..=20)
        .map(|i| {
            let u = f32::from(i) / 20.0;
            let (x, y) = if u < 0.5 {
                let s = u * 2.0;
                (
                    (1.0 - s).powi(2) * 20.0 + 2.0 * (1.0 - s) * s * 60.0 + s * s * 100.0,
                    (1.0 - s).powi(2) * 132.0 + 2.0 * (1.0 - s) * s * 112.0 + s * s * 126.0,
                )
            } else {
                let s = (u - 0.5) * 2.0;
                (
                    (1.0 - s).powi(2) * 100.0 + 2.0 * (1.0 - s) * s * 140.0 + s * s * 180.0,
                    (1.0 - s).powi(2) * 126.0 + 2.0 * (1.0 - s) * s * 140.0 + s * s * 120.0,
                )
            };
            (x, y)
        })
        .collect();
    line(&wave, Stroke::new(3.0 * k, t.line.color()));
    let ridge = [
        (30.0, 120.0),
        (58.0, 90.0),
        (80.0, 104.0),
        (106.0, 74.0),
        (134.0, 100.0),
        (156.0, 86.0),
        (172.0, 104.0),
    ];
    line(
        &ridge,
        Stroke::new(2.4 * k, t.muted.color().gamma_multiply(0.6)),
    );
    // The brand: the demo scales its 24 box by 4.4 from (46, 40).
    let brand = Stroke::new(1.5 * 4.4 * k, t.brand.color());
    let b = |x: f32, y: f32| at(46.0 + x * 4.4, 40.0 + y * 4.4);
    let gear = b(10.0, 14.0);
    p.circle_stroke(gear, 4.0 * 4.4 * k, brand);
    p.circle_stroke(gear, 1.4 * 4.4 * k, brand);
    for (x1, y1, x2, y2) in [
        (10.0, 8.2, 10.0, 9.8),
        (10.0, 18.2, 10.0, 19.8),
        (4.2, 14.0, 5.8, 14.0),
        (14.2, 14.0, 15.8, 14.0),
        (5.9, 9.9, 7.0, 11.0),
        (13.0, 17.0, 14.1, 18.1),
        (14.1, 9.9, 13.0, 11.0),
        (7.0, 17.0, 5.9, 18.1),
    ] {
        p.line_segment([b(x1, y1), b(x2, y2)], brand);
    }
    p.line_segment([b(12.5, 11.5), b(19.0, 5.0)], brand);
    p.circle_stroke(b(18.6, 5.4), 2.2 * 4.4 * k, brand);
}

/// A bar of the Storage step: the track and a fill in `fill`, so the low-space bar is orange (`.pb.warn`).
pub fn bar(ui: &mut egui::Ui, t: &Tokens, fraction: f32, fill: egui::Color32) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 8.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 4.0, t.sunk.color());
    let mut done = rect;
    done.set_width(rect.width() * fraction.clamp(0.0, 1.0));
    ui.painter().rect_filled(done, 4.0, fill);
}

/// A status card (`.banner`) with a mark, a title, a muted line and a button at its right end. Returns whether the
/// button was pressed.
pub fn banner_with_button(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: Mark,
    title: &str,
    body: &str,
    button: &str,
    kind: crate::widgets::ButtonKind,
) -> bool {
    let mut pressed = false;
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(t.raise2.color())
        .corner_radius(12)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                icon(ui, t, m);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 200.0).max(160.0));
                    ui.add(egui::Label::new(RichText::new(title).strong()).wrap());
                    ui.add(egui::Label::new(RichText::new(body).color(t.muted.color())).wrap());
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    pressed = crate::widgets::small_button(ui, kind, button).clicked();
                });
            });
        });
    pressed
}

/// What one starting-profile card shows.
pub struct Card<'a> {
    /// The name.
    pub title: &'a str,
    /// What the profile is.
    pub about: &'a str,
    /// The line of truth under it: what is in and what is still to download.
    pub facts: &'a str,
    /// Whether a real test result says it is stable.
    pub stable: bool,
    /// Whether it is the one chosen.
    pub chosen: bool,
    /// The mark in front of the name.
    pub empty: bool,
}

/// A starting-profile card (`.pcard`): a radio button the width of its column. Returns whether it was pressed.
pub fn profile_card(ui: &mut egui::Ui, t: &Tokens, card: &Card<'_>, width: f32) -> bool {
    let inner = egui::Margin::symmetric(16, 14);
    let fill = if card.chosen { t.sel } else { t.raise2 };
    let frame = egui::Frame::new()
        .fill(fill.color())
        .stroke(if card.chosen {
            Stroke::new(2.0, t.accent.color())
        } else {
            Stroke::NONE
        })
        .corner_radius(16)
        .inner_margin(inner);
    let shown = frame.show(ui, |ui| {
        ui.set_width(width - 32.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                let c = rect.center();
                let stroke = Stroke::new(1.6, t.text.color());
                if card.empty {
                    ui.painter()
                        .line_segment([c - egui::vec2(6.0, 0.0), c + egui::vec2(6.0, 0.0)], stroke);
                    ui.painter()
                        .line_segment([c - egui::vec2(0.0, 6.0), c + egui::vec2(0.0, 6.0)], stroke);
                } else {
                    ui.painter()
                        .circle_stroke(c - egui::vec2(0.0, 3.5), 3.5, stroke);
                    ui.painter()
                        .circle_stroke(c + egui::vec2(0.0, 8.0), 6.5, stroke);
                }
                ui.label(
                    RichText::new(card.title)
                        .size(theme::base(ui.ctx()) * 1.05)
                        .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                );
                if card.stable {
                    let _ = crate::widgets::tag(ui, crate::widgets::Tone::Ok, "Tested stable");
                }
            });
            ui.add(egui::Label::new(RichText::new(card.about).color(t.muted.color())).wrap());
            ui.add_space(2.0);
            ui.add(egui::Label::new(RichText::new(card.facts).color(t.muted.color())).wrap());
        });
    });
    let response = shown.response.interact(egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, true, card.chosen, card.title)
    });
    response.clicked()
}

/// The large tick of the last step (`.okc`): a round mark in the colour of success.
pub fn big_tick(ui: &mut egui::Ui, t: &Tokens, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let c = rect.center();
    let stroke = Stroke::new(size / 18.0, t.ok.color());
    ui.painter().circle_stroke(c, size * 0.44, stroke);
    let k = size / 56.0;
    ui.painter().add(egui::Shape::line(
        vec![
            c + egui::vec2(-12.0, 1.0) * k,
            c + egui::vec2(-4.0, 9.0) * k,
            c + egui::vec2(13.0, -9.0) * k,
        ],
        stroke,
    ));
}
