// SPDX-License-Identifier: GPL-3.0-only
//! The tokens of the demo's `tokens.css`: the colours, sizes, radii, gaps, shadows and fonts every component draws
//! from. A component never writes a colour or a size of its own.
//!
//! The eighteen base colours are [`crate::theme::Tokens`], so the display options of Settings (high contrast) reach
//! the components; this module adds the derived colours (`--ui-*`), the sizes and the type scale. The one colour that
//! differs is `info`: the demo's is neutral, the older pages' is blue, so [`Colors::info`] is the demo's and
//! [`crate::theme::DARK`] is left as it is.

use crate::theme;
use eframe::egui::{self, Color32, FontFamily, FontId, Shadow};

/// Every colour of `tokens.css`, ready to paint. Read it with [`colors`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    /// `--bg`: the window and page background.
    pub bg: Color32,
    /// `--raise`: cards, bars and dialogs.
    pub raise: Color32,
    /// `--raise2`: rows in cards, tonal buttons, menus.
    pub raise2: Color32,
    /// `--sel`: the selected or focused fill.
    pub sel: Color32,
    /// `--hover`: the fill under the pointer.
    pub hover: Color32,
    /// `--line`: borders and separators.
    pub line: Color32,
    /// `--ctl`: control borders.
    pub ctl: Color32,
    /// `--text`: main text.
    pub text: Color32,
    /// `--muted`: secondary text and quiet icons.
    pub muted: Color32,
    /// `--accent`: the primary button, progress, focus.
    pub accent: Color32,
    /// `--on-accent`: text on the accent.
    pub on_accent: Color32,
    /// `--brand`: the brand mark only.
    pub brand: Color32,
    /// `--ok`: success.
    pub ok: Color32,
    /// `--warn`: warnings.
    pub warn: Color32,
    /// `--err`: errors and danger.
    pub err: Color32,
    /// `--info`: neutral information (not blue).
    pub info: Color32,
    /// `--sunk`: fields, tracks and log boxes.
    pub sunk: Color32,
    /// `--choice`: the choice marker.
    pub choice: Color32,
    /// `--ui-desk`: the desk behind the window.
    pub desk: Color32,
    /// `--ui-win-bar`: the window's title bar.
    pub win_bar: Color32,
    /// `--ui-desk-lit`: the lit part of the desk.
    pub desk_lit: Color32,
    /// `--ui-win-close`: the window's close button under the pointer.
    pub win_close: Color32,
    /// `--ui-focus`: the keyboard focus ring.
    pub focus: Color32,
    /// `--ui-mark`: the fill of a search hit.
    pub mark: Color32,
    /// `--ui-tint-ok`: the fill of a success tag.
    pub tint_ok: Color32,
    /// `--ui-tint-warn`: the fill of a warning tag.
    pub tint_warn: Color32,
    /// `--ui-tint-err`: the fill of an error tag.
    pub tint_err: Color32,
    /// `--ui-tint-spark`: the fill under a spark line.
    pub tint_spark: Color32,
    /// `--ui-tint-choice`: the fill of a chosen card.
    pub tint_choice: Color32,
    /// `--ui-tint-acc`: the fill of an accent tag.
    pub tint_acc: Color32,
    /// `--ui-tint-acc-strong`: the track of a mixed switch.
    pub tint_acc_strong: Color32,
    /// `--ui-accent-hover`: the primary button under the pointer.
    pub accent_hover: Color32,
    /// `--ui-underline`: the line under a page bar's search.
    pub underline: Color32,
    /// `--ui-scrim`: the veil behind a dialog.
    pub scrim: Color32,
    /// `--ui-tint`: a light accent wash.
    pub tint: Color32,
    /// `--ui-tint-line`: the border of an accent wash.
    pub tint_line: Color32,
    /// `--ui-on-danger`: text on the danger button.
    pub on_danger: Color32,
    /// Whether the display is high contrast (`data-hc="1"`): filled shapes get a 1 px [`Colors::line`] border.
    pub high_contrast: bool,
}

/// The demo's neutral `--info` of the dark theme.
const INFO_DARK: Color32 = Color32::from_rgb(0xA3, 0xAD, 0xB8);

impl Colors {
    /// The colours of `display`.
    pub fn of(display: theme::Display) -> Colors {
        let t = display.tokens();
        let accent = t.accent.color();
        let raise2 = t.raise2.color();
        Colors {
            bg: t.bg.color(),
            raise: t.raise.color(),
            raise2,
            sel: t.sel.color(),
            hover: t.hover.color(),
            line: t.line.color(),
            ctl: t.ctl.color(),
            text: t.text.color(),
            muted: t.muted.color(),
            accent,
            on_accent: t.on_accent.color(),
            brand: t.brand.color(),
            ok: t.ok.color(),
            warn: t.warn.color(),
            err: t.err.color(),
            info: if display.high_contrast {
                t.info.color()
            } else {
                INFO_DARK
            },
            sunk: t.sunk.color(),
            choice: t.choice.color(),
            desk: Color32::from_rgb(0x07, 0x08, 0x0A),
            win_bar: Color32::from_rgb(0x0B, 0x0D, 0x10),
            desk_lit: Color32::from_rgb(0x1A, 0x1F, 0x27),
            win_close: Color32::from_rgb(0xC4, 0x40, 0x3A),
            focus: alpha(accent, 75.0),
            mark: alpha(accent, 30.0),
            tint_ok: alpha(t.ok.color(), 14.0),
            tint_warn: alpha(t.warn.color(), 14.0),
            tint_err: alpha(t.err.color(), 14.0),
            tint_spark: alpha(accent, 12.0),
            tint_choice: mix(accent, 8.0, raise2),
            tint_acc: alpha(accent, 14.0),
            tint_acc_strong: alpha(accent, 30.0),
            accent_hover: Color32::from_rgb(0x5D, 0xE3, 0xD5),
            underline: alpha(Color32::WHITE, 22.0),
            scrim: alpha(Color32::BLACK, 55.0),
            tint: alpha(accent, 10.0),
            tint_line: alpha(accent, 45.0),
            on_danger: Color32::WHITE,
            high_contrast: display.high_contrast,
        }
    }
}

/// The colours of the display `ui` draws in.
pub fn colors(ui: &egui::Ui) -> Colors {
    Colors::of(theme::display(ui.ctx()))
}

/// The motion timings of the display `ui` draws in (reduced motion makes them instant).
pub fn motion(ui: &egui::Ui) -> theme::Motion {
    theme::display(ui.ctx()).motion()
}

/// CSS `color-mix(in srgb, a percent%, b)` of two opaque colours.
pub fn mix(a: Color32, percent: f32, b: Color32) -> Color32 {
    b.lerp_to_gamma(a, (percent / 100.0).clamp(0.0, 1.0))
}

/// CSS `color-mix(in srgb, c percent%, transparent)`, or `rgb(r g b / percent%)`: `c` at that opacity.
pub fn alpha(c: Color32, percent: f32) -> Color32 {
    let a = ((percent / 100.0).clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// `c` as a disabled control shows it: the demo's `opacity` on the whole control, here on each colour.
pub fn faded(c: Color32, opacity: f32) -> Color32 {
    c.gamma_multiply(opacity.clamp(0.0, 1.0))
}

/// `--fs`: the text size of the app in CSS px.
pub const FS: f32 = 13.0;
/// One `rem` of the demo in CSS px.
pub const REM: f32 = 16.0;
/// `--pad`: the padding of a page.
pub const PAD: f32 = 16.0;
/// `--gap`: the gap between the parts of a page.
pub const GAP: f32 = 12.0;
/// `--cpad`: the padding of a card.
pub const CPAD: f32 = 14.0;
/// `--rgap`: the gap between rows.
pub const RGAP: f32 = 4.0;
/// `--h`: the height of a control.
pub const H: f32 = 32.0;
/// `--hsm`: the height of a small control.
pub const HSM: f32 = 28.0;
/// `--btn-r`: the corner of a button in a bar.
pub const BTN_R: f32 = 8.0;
/// `--btn-h`: the height of a button.
pub const BTN_H: f32 = 32.0;
/// `--btn-hs`: the height of a small button.
pub const BTN_HS: f32 = 28.0;
/// `--btn-px`: the side padding of a button.
pub const BTN_PX: f32 = 14.0;
/// `--btn-pxs`: the side padding of a small button.
pub const BTN_PXS: f32 = 10.0;
/// `--btn-ig`: the gap between an icon and its words.
pub const BTN_IG: f32 = 6.0;
/// `--ui-r-mark`: the corner of a search hit.
pub const R_MARK: f32 = 3.0;
/// `--ui-r-tag`: the corner of a tag.
pub const R_TAG: f32 = 13.0;
/// `--ui-r-check`: the corner of a checkbox.
pub const R_CHECK: f32 = 7.0;
/// `--ui-r-dash`: the corner of a dash.
pub const R_DASH: f32 = 1.0;
/// `--ui-r-row`: the corner of a row, a button and a field.
pub const R_ROW: f32 = 6.0;
/// `--ui-r-top`: the corner of the top bar.
pub const R_TOP: f32 = 14.0;
/// `--ui-r-win`: the corner of the window.
pub const R_WIN: f32 = 12.0;
/// `--ui-r-wbtn`: the corner of a window button.
pub const R_WBTN: f32 = 7.0;
/// `--ui-r-thumb`: the corner of a thumbnail.
pub const R_THUMB: f32 = 5.0;
/// `--ui-r-tile`: the corner of a tile.
pub const R_TILE: f32 = 12.0;
/// `--ui-r-pbi`: the corner of a page bar item.
pub const R_PBI: f32 = 9.0;
/// `--ui-r-card`: the corner of a card and a menu.
pub const R_CARD: f32 = 10.0;
/// `--ui-r-block`: the corner of a larger block (the stepper of Setup, a catalog card).
pub const R_BLOCK: f32 = 16.0;
/// `--ui-r-hero`: the corner of a hero.
pub const R_HERO: f32 = 20.0;
/// `--ui-r-empty`: the corner of an empty picture.
pub const R_EMPTY: f32 = 12.0;
/// `--ui-r-bar`: the corner of a progress bar.
pub const R_BAR: f32 = 4.0;
/// `--ui-r-rail`: the corner of a rail.
pub const R_RAIL: f32 = 2.0;
/// `--ui-r-jcard-icon`: the corner of a job card's icon.
pub const R_JCARD_ICON: f32 = 8.0;
/// `--ui-r-toast`: the corner of a toast.
pub const R_TOAST: f32 = 14.0;
/// A pill: the demo's `border-radius: 999px`, which egui holds as the largest corner it has.
pub const R_PILL: f32 = 255.0;
/// `--ui-pad-card`: the padding of a card.
pub const PAD_CARD: f32 = 14.0;
/// `--ui-gap-l`: the large gap.
pub const GAP_L: f32 = 12.0;
/// `--ui-gap-m`: the medium gap.
pub const GAP_M: f32 = 8.0;
/// `--ui-gap-s`: the small gap.
pub const GAP_S: f32 = 4.0;
/// `--ui-row-h`: the height of a list row.
pub const ROW_H: f32 = 52.0;
/// `--ui-row-h-compact`: the height of a compact list row.
pub const ROW_H_COMPACT: f32 = 34.0;
/// `--ui-row-h-tall`: the height of a tall list row.
pub const ROW_H_TALL: f32 = 68.0;
/// `--ui-head-h`: the height of a group header.
pub const HEAD_H: f32 = 44.0;
/// The opacity of a disabled button (`button:disabled` in `base.css`).
pub const DISABLED: f32 = 0.5;
/// The width of the keyboard focus ring (`:focus-visible` in `base.css`).
pub const FOCUS_WIDTH: f32 = 1.0;
/// How far the focus ring stands off the control (`outline-offset` in `base.css`).
pub const FOCUS_OFFSET: f32 = 1.0;

/// How much larger the text is than the demo's, from Settings > Appearance > Larger text: 1 by default.
pub fn text_scale(ctx: &egui::Context) -> f32 {
    theme::base(ctx) / theme::BASE
}

/// The regular face at `px` CSS px (`font-weight: 400`).
pub fn regular(ui: &egui::Ui, px: f32) -> FontId {
    FontId::new(px * text_scale(ui.ctx()), FontFamily::Proportional)
}

/// The medium face at `px` CSS px (`font-weight: 500`).
pub fn medium(ui: &egui::Ui, px: f32) -> FontId {
    FontId::new(
        px * text_scale(ui.ctx()),
        FontFamily::Name(theme::MEDIUM.into()),
    )
}

/// The semibold face at `px` CSS px (`font-weight: 600`).
pub fn semibold(ui: &egui::Ui, px: f32) -> FontId {
    FontId::new(
        px * text_scale(ui.ctx()),
        FontFamily::Name(theme::SEMIBOLD.into()),
    )
}

/// The bold face at `px` CSS px (`font-weight: 700` and bolder, and `<b>`).
pub fn bold(ui: &egui::Ui, px: f32) -> FontId {
    FontId::new(
        px * text_scale(ui.ctx()),
        FontFamily::Name(theme::BOLD.into()),
    )
}

/// The monospace face at `px` CSS px (`--mono`).
pub fn mono(ui: &egui::Ui, px: f32) -> FontId {
    FontId::new(px * text_scale(ui.ctx()), FontFamily::Monospace)
}

/// `n` rem in CSS px: `rem(0.84)` is the demo's `font-size: 0.84rem`.
pub const fn rem(n: f32) -> f32 {
    n * REM
}

/// A CSS `box-shadow` of `0 y blur colour` as egui holds it.
const fn shadow(y: i8, blur: u8, color: Color32) -> Shadow {
    Shadow {
        offset: [0, y],
        blur,
        spread: 0,
        color,
    }
}

/// `--ui-shadow-dlg`: under a dialog.
pub fn shadow_dlg() -> Shadow {
    shadow(20, 60, alpha(Color32::BLACK, 60.0))
}

/// `--ui-shadow-toast`: under a toast.
pub fn shadow_toast() -> Shadow {
    shadow(10, 30, alpha(Color32::BLACK, 50.0))
}

/// `--ui-shadow-win`: under the window.
pub fn shadow_win() -> Shadow {
    shadow(30, 80, alpha(Color32::BLACK, 65.0))
}

/// `--ui-shadow-bar`: under the floating action bar.
pub fn shadow_bar() -> Shadow {
    shadow(10, 30, alpha(Color32::BLACK, 50.0))
}

/// `--ui-shadow-drag`: under a dragged row.
pub fn shadow_drag() -> Shadow {
    shadow(12, 30, alpha(Color32::BLACK, 60.0))
}

/// `--ui-shadow-tip`: under a tooltip.
pub fn shadow_tip() -> Shadow {
    shadow(4, 14, alpha(Color32::BLACK, 35.0))
}

/// `--ui-shadow-float`: under what floats over the page (menus, lists).
pub fn shadow_float(c: &Colors) -> Shadow {
    shadow(14, 40, alpha(c.sunk, 90.0))
}

/// `--ui-shadow-press`: the darker lower edge of the primary button, as a band of this height and colour.
pub fn shadow_press() -> (f32, Color32) {
    (3.0, alpha(Color32::BLACK, 18.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_base_colours_are_the_themes_and_info_is_neutral() {
        let dark = Colors::of(theme::Display::default());
        assert_eq!(dark.accent, theme::DARK.accent.color());
        assert_eq!(dark.raise2, theme::DARK.raise2.color());
        assert_eq!(dark.info, Color32::from_rgb(0xA3, 0xAD, 0xB8));
        assert!(!dark.high_contrast);
        let hc = Colors::of(theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        });
        assert_eq!(hc.info, theme::HIGH_CONTRAST.info.color());
        assert_eq!(hc.line, theme::HIGH_CONTRAST.line.color());
        assert!(hc.high_contrast);
    }

    #[test]
    fn mixes_and_tints_follow_the_css() {
        let (a, b) = (
            Color32::from_rgb(200, 100, 0),
            Color32::from_rgb(0, 100, 200),
        );
        assert_eq!(mix(a, 100.0, b), a);
        assert_eq!(mix(a, 0.0, b), b);
        let half = mix(a, 50.0, b);
        assert!((i32::from(half.r()) - 100).abs() <= 1 && half.g() == 100);
        assert_eq!(alpha(Color32::WHITE, 100.0), Color32::WHITE);
        assert_eq!(alpha(Color32::WHITE, 0.0).a(), 0);
        let tint = alpha(Color32::from_rgb(76, 195, 138), 14.0);
        assert_eq!(tint.a(), 36, "14 % of 255");
        assert_eq!(faded(Color32::WHITE, 1.0), Color32::WHITE);
        assert!(faded(Color32::WHITE, 0.5).a() < 255);
    }

    #[test]
    fn the_type_scale_follows_the_display() {
        let ctx = egui::Context::default();
        assert!((text_scale(&ctx) - 1.0).abs() < f32::EPSILON);
        assert!((rem(0.5) - 8.0).abs() < f32::EPSILON);
        theme::apply(
            &ctx,
            theme::Display {
                larger_text: true,
                ..theme::Display::default()
            },
        );
        assert!(text_scale(&ctx) > 1.0);
    }

    #[test]
    fn the_shadows_carry_their_css_offsets() {
        let c = Colors::of(theme::Display::default());
        assert_eq!(shadow_dlg().offset, [0, 20]);
        assert_eq!(shadow_toast().blur, 30);
        assert_eq!(shadow_win().blur, 80);
        assert_eq!(shadow_bar().offset, [0, 10]);
        assert_eq!(shadow_drag().offset, [0, 12]);
        assert_eq!(shadow_tip().blur, 14);
        assert_eq!(shadow_float(&c).offset, [0, 14]);
        assert!((shadow_press().0 - 3.0).abs() < f32::EPSILON);
    }
}
