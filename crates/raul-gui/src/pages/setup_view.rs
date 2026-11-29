// SPDX-License-Identifier: GPL-3.0-only
//! What only the setup wizard draws, as the demo's `art.js` and `wizard.js` draw it: the Welcome art, the bar of the
//! Storage step in its warning colour, a status card with a button, and the starting-profile cards.

use super::home::Mark;
use crate::icons::{self, Icon};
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
    // The brand: the demo's `app` icon scaled 4.4 from (46, 40), at the stroke 1.5 its `welcomeMark` gives it.
    icons::paint_styled(
        &p,
        egui::Rect::from_min_size(at(46.0, 40.0), egui::vec2(24.0 * 4.4 * k, 24.0 * 4.4 * k)),
        Icon::App,
        t.brand.color(),
        0.0,
        Some(1.5),
    );
}

/// The round tile of a banner (`.banner .bi`): 44 across, `raise2`, with the mark's icon at 22 in its colour.
fn banner_tile(ui: &mut egui::Ui, t: &Tokens, m: Mark) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), 22.0, t.raise2.color());
    let (shape, angle) = match m {
        Mark::Ok => (Icon::Ok, 0.0),
        Mark::Warning => (Icon::Warn, 0.0),
        Mark::Problem => (Icon::Err, 0.0),
        Mark::Info => (Icon::Info, 0.0),
        Mark::Working => (Icon::Refresh, crate::widgets::spin_angle(ui)),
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

/// A status card (`.banner`): `raise`, 16 round, `14 16` padding, the round tile, a title and a muted line, and
/// whatever `end` puts at its right end.
pub fn banner_frame<R>(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: Mark,
    title: &str,
    body: &str,
    end: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(16)
        .inner_margin(egui::Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                banner_tile(ui, t, m);
                ui.vertical(|ui| {
                    ui.set_max_width((ui.available_width() - 200.0).max(160.0));
                    ui.add(
                        egui::Label::new(
                            RichText::new(title)
                                .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                        )
                        .wrap(),
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(body)
                                .size(theme::base(ui.ctx()) * REM / 14.0 * 0.92)
                                .color(t.muted.color()),
                        )
                        .wrap(),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), end)
                    .inner
            })
            .inner
        })
        .inner
}

/// A status card with a button at its right end. Returns whether the button was pressed.
pub fn banner_with_button(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: Mark,
    title: &str,
    body: &str,
    button: &str,
    kind: crate::widgets::ButtonKind,
) -> bool {
    banner_frame(ui, t, m, title, body, |ui| {
        crate::widgets::small_button(ui, kind, button).clicked()
    })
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
    /// The mark in front of the name: a plus for the empty profile, a user for the others.
    pub empty: bool,
}

/// The card's padding (`.pcard`: `14px 16px`), the gap between its parts (`gap:6px`) and its radius.
const CARD_PAD: egui::Vec2 = egui::vec2(16.0, 14.0);
const CARD_GAP: f32 = 6.0;
const CARD_RADIUS: u8 = 16;
/// The demo's `rem` (the root font size its `.pd` and `.pt` sizes are in), at the base text size of 14.
const REM: f32 = 16.0;
/// The size of the mark before the name (`ic(..., 18)`) and the gap after it.
const CARD_ICON: f32 = 18.0;
const CARD_ICON_GAP: f32 = 10.0;

/// The laid-out text of a card at `width` outer width.
struct CardText {
    title: std::sync::Arc<egui::Galley>,
    about: std::sync::Arc<egui::Galley>,
}

fn card_text(ui: &egui::Ui, t: &Tokens, card: &Card<'_>, width: f32) -> CardText {
    let base = theme::base(ui.ctx());
    let inner = width - 2.0 * CARD_PAD.x;
    CardText {
        title: ui.painter().layout_no_wrap(
            card.title.to_owned(),
            egui::FontId::new(
                base * REM / 14.0 * 1.05,
                egui::FontFamily::Name(theme::SEMIBOLD.into()),
            ),
            t.text.color(),
        ),
        about: ui.painter().layout(
            card.about.to_owned(),
            egui::FontId::proportional(base * REM / 14.0 * 0.9),
            t.muted.color(),
            inner,
        ),
    }
}

/// The height one card needs at `width`: its padding, the name row, the sentence and the chip, with the gaps.
pub fn card_height(ui: &egui::Ui, t: &Tokens, card: &Card<'_>, width: f32) -> f32 {
    let text = card_text(ui, t, card, width);
    2.0 * CARD_PAD.y
        + text.title.size().y.max(CARD_ICON)
        + CARD_GAP
        + text.about.size().y
        + CARD_GAP
        + crate::widgets::sizes::TAG_HEIGHT
}

/// A starting-profile card (`.pcard`): a radio button exactly `width` by `height`, so every card of the page has the
/// same size whatever its text. The chosen one has the 2 px accent outline drawn inside its edge (the demo's inset
/// shadow), so choosing it never changes its size. Returns whether it was pressed.
pub fn profile_card(
    ui: &mut egui::Ui,
    t: &Tokens,
    card: &Card<'_>,
    (width, height): (f32, f32),
) -> bool {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    // The card's id comes from its name, not from its place on the page: a card that appears before it (the Keep
    // card, when the profile has been read) must not lose a press or the focus.
    let response = ui.interact(
        rect,
        egui::Id::unique(("setup-profile-card", card.title)),
        egui::Sense::click(),
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, true, card.chosen, card.title)
    });
    let fill = if card.chosen {
        t.sel
    } else if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    let p = ui.painter();
    p.rect_filled(rect, CARD_RADIUS, fill.color());
    if card.chosen {
        p.rect_stroke(
            rect,
            CARD_RADIUS,
            Stroke::new(2.0, t.accent.color()),
            egui::StrokeKind::Inside,
        );
    } else if response.has_focus() {
        p.rect_stroke(
            rect,
            CARD_RADIUS,
            Stroke::new(1.0, t.accent.color().gamma_multiply(0.75)),
            egui::StrokeKind::Outside,
        );
    }
    let text = card_text(ui, t, card, width);
    let mut y = rect.top() + CARD_PAD.y;
    let row = text.title.size().y.max(CARD_ICON);
    let left = rect.left() + CARD_PAD.x;
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(left + CARD_ICON / 2.0, y + row / 2.0),
            egui::vec2(CARD_ICON, CARD_ICON),
        ),
        if card.empty { Icon::Plus } else { Icon::User },
        t.text.color(),
    );
    let name_x = left + CARD_ICON + CARD_ICON_GAP;
    let name_width = text.title.size().x;
    ui.painter().galley(
        egui::pos2(name_x, y + (row - text.title.size().y) / 2.0),
        text.title,
        t.text.color(),
    );
    if card.stable {
        let mut chip = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
            egui::pos2(name_x + name_width + CARD_ICON_GAP, y),
            egui::vec2(160.0, row),
        )));
        let _ = crate::widgets::tag(&mut chip, crate::widgets::Tone::Ok, "Tested stable");
    }
    y += row + CARD_GAP;
    let about_height = text.about.size().y;
    ui.painter()
        .galley(egui::pos2(left, y), text.about, t.muted.color());
    y += about_height + CARD_GAP;
    let mut chip = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(
        egui::pos2(left, y),
        egui::vec2(width - 2.0 * CARD_PAD.x, crate::widgets::sizes::TAG_HEIGHT),
    )));
    let _ = crate::widgets::tag(&mut chip, crate::widgets::Tone::Neutral, card.facts);
    response.clicked()
}

/// The large tick of the last step (`ic('ok', 56)` in `.okc`): the demo's `ok` icon in the colour of success.
pub fn big_tick(ui: &mut egui::Ui, t: &Tokens, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    icons::paint(ui.painter(), rect, Icon::Ok, t.ok.color());
}
