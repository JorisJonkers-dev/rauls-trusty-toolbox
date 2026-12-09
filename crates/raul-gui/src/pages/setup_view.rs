// SPDX-License-Identifier: GPL-3.0-only
//! What only the setup wizard draws, as the demo's `art.js` and `wizard.js` draw it: the Welcome art, the bar of the
//! Storage step in its warning colour, a status card with a button, and the starting-profile cards.

use super::home::Mark;
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};
use eframe::egui::{self, Stroke};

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

/// A status card with a button at its right end. Returns whether the button was pressed.
pub fn banner_with_button(
    ui: &mut egui::Ui,
    t: &Tokens,
    m: Mark,
    title: &str,
    body: &str,
    (button, icon): (&str, Option<Icon>),
    kind: crate::widgets::ButtonKind,
) -> bool {
    // `margin-top:12px` on the demo's step banners: a row's own gap is 6 already.
    ui.add_space(crate::layout::CARD_GAP - crate::layout::ROWS_GAP);
    crate::blocks::notice_card(ui, t, m, title, body, |ui| {
        crate::widgets::button_icon(ui, kind, icon, button).clicked()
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

/// The height one card needs at `width`: its padding, the name row, the sentence and the chip, with the gaps. The
/// chip wraps, so its height is the height its text takes at the width the card leaves it.
pub fn card_height(ui: &egui::Ui, t: &Tokens, card: &Card<'_>, width: f32) -> f32 {
    let text = card_text(ui, t, card, width);
    2.0 * CARD_PAD.y
        + text.title.size().y.max(CARD_ICON)
        + CARD_GAP
        + text.about.size().y
        + CARD_GAP
        + chip_size(&chip_text(ui, t, card, width)).y
}

/// The room between the facts and the top and bottom of their chip.
const CHIP_PAD_Y: f32 = 5.0;

/// The facts of a card as they are laid out in their chip at card width `width`: the tag's face, wrapped to what the
/// card and the chip's padding leave.
fn chip_text(
    ui: &egui::Ui,
    t: &Tokens,
    card: &Card<'_>,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    ui.painter().layout(
        card.facts.to_owned(),
        egui::FontId::new(
            crate::widgets::sizes::TAG_TEXT_SIZE,
            egui::FontFamily::Name(theme::SEMIBOLD.into()),
        ),
        t.muted.color(),
        width - 2.0 * CARD_PAD.x - 2.0 * crate::widgets::sizes::TAG_PADDING_X,
    )
}

/// The chip around `text`: its padding, and at least the tag's own height.
fn chip_size(text: &egui::Galley) -> egui::Vec2 {
    egui::vec2(
        text.size().x + 2.0 * crate::widgets::sizes::TAG_PADDING_X,
        (text.size().y + 2.0 * CHIP_PAD_Y).max(crate::widgets::sizes::TAG_HEIGHT),
    )
}

/// The facts of a card as the demo's neutral `.tag`: the plain `bg` fill with muted text, as wide as its words. A tag
/// of the kit cannot wrap and would run out of the card, so this one is drawn here.
fn facts_chip(ui: &mut egui::Ui, t: &Tokens, card: &Card<'_>, width: f32, at: egui::Pos2) {
    let text = chip_text(ui, t, card, width);
    let chip = egui::Rect::from_min_size(at, chip_size(&text));
    let radius = crate::widgets::sizes::TAG_RADIUS;
    ui.painter().rect_filled(chip, radius, t.bg.color());
    if theme::display(ui.ctx()).high_contrast {
        ui.painter().rect_stroke(
            chip,
            radius,
            Stroke::new(crate::widgets::sizes::HC_STROKE, t.line.color()),
            egui::StrokeKind::Inside,
        );
    }
    let text_at = egui::pos2(
        chip.left() + crate::widgets::sizes::TAG_PADDING_X,
        chip.center().y - text.size().y / 2.0,
    );
    ui.painter().galley(text_at, text, t.muted.color());
    // It only hovers, so a press on the chip is a press on its card.
    ui.interact(
        chip,
        egui::Id::unique(("setup-profile-chip", card.title)),
        egui::Sense::hover(),
    )
    .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, card.facts));
}

/// A starting-profile card (`.pcard`): a radio button exactly `width` by `height`, so every card of the page has the
/// same size whatever its text. The chosen one has the 2 px accent outline drawn inside its edge (the demo's inset
/// shadow), so choosing it never changes its size. `enabled: false` (the Mods step is installing) draws the card
/// without its hover and takes no press. Returns whether it was pressed.
pub fn profile_card(
    ui: &mut egui::Ui,
    t: &Tokens,
    card: &Card<'_>,
    (width, height): (f32, f32),
    enabled: bool,
) -> bool {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    // The card's id comes from its name, not from its place on the page: a card that appears before it (the Keep
    // card, when the profile has been read) must not lose a press or the focus.
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(
        rect,
        egui::Id::unique(("setup-profile-card", card.title)),
        sense,
    );
    let response = crate::widgets::hand(response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::RadioButton, enabled, card.chosen, card.title)
    });
    let fill = if !enabled {
        t.raise2
    } else if card.chosen {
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
    ui.painter().galley(
        egui::pos2(name_x, y + (row - text.title.size().y) / 2.0),
        text.title,
        t.text.color(),
    );
    y += row + CARD_GAP;
    let about_height = text.about.size().y;
    ui.painter()
        .galley(egui::pos2(left, y), text.about, t.muted.color());
    y += about_height + CARD_GAP;
    facts_chip(ui, t, card, width, egui::pos2(left, y));
    enabled && response.clicked()
}

/// The large tick of the last step (`ic('ok', 56)` in `.okc`): the demo's `ok` icon in the colour of success.
pub fn big_tick(ui: &mut egui::Ui, t: &Tokens, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    icons::paint(ui.painter(), rect, Icon::Ok, t.ok.color());
}
