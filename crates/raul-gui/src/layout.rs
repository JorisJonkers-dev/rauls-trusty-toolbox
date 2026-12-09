// SPDX-License-Identifier: GPL-3.0-only
//! The one set of layout numbers, taken from `docs/design/demo/src/style.css`. A page never sets a margin, a gap, a
//! padding or a radius of its own: the shared widgets apply these, and `tests/layout.rs` measures the real layout of
//! every page fixture against them.
//!
//! Which to use where:
//!
//! * The window's content area is drawn by the shell: [`PAGE_MARGIN_X`] at both sides, [`PAGE_MARGIN_TOP`] above
//!   the header, [`HEADER_GAP`] below it and [`PAGE_END_ROOM`] after the last block, so the last row can be scrolled
//!   clear of the floating action bar. The wizard is a column of [`WIZARD_WIDTH`] at most.
//! * Blocks of the page sit [`CARD_GAP`] apart: `widgets::card` (radius [`CARD_RADIUS`], padding [`CARD_PADDING_X`]
//!   by [`CARD_PADDING_Y`]), the blocks of `blocks`, and a section (`div.sec`, padding [`SECTION_PADDING`]).
//! * Inside a card or section a header is followed by its rows after [`SECTION_HEADER_GAP`], and rows are
//!   [`ROWS_GAP`] apart: `widgets::row_frame` and `widgets::Row` (at least [`ROW_MIN_HEIGHT`] high, radius
//!   [`ROW_RADIUS`], padding [`ROW_PADDING_X`] by [`ROW_PADDING_Y`], parts [`ROW_PARTS_GAP`] apart). Rows inside a
//!   card are inset [`SECTION_PADDING`] from its edge.
//! * The action bar (`widgets::action_bar`) floats [`ABAR_RIGHT`] from the right and [`ABAR_BOTTOM`] from the
//!   bottom, [`ABAR_HEIGHT`] high with [`ABAR_PADDING`] inside and [`ABAR_GAP`] between its buttons.
//! * Content that is not a row or a card (an error, a read on its way, nothing to show, a notice, plain text) goes
//!   in the blocks of `blocks`, which are cards of this set.

/// `.mscroll` padding left and right: the gap between the sidebar or the window edge and the page content.
pub const PAGE_MARGIN_X: f32 = 24.0;
/// `.mscroll` padding above the page header.
pub const PAGE_MARGIN_TOP: f32 = 18.0;
use eframe::egui;

/// Where the room of the page ends, in the coordinates of the page's content as it is drawn now: the bottom of the
/// window's viewport less the room kept after the last block, whatever the page is scrolled to.
pub fn set_page_bottom(ctx: &egui::Context, bottom: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("page-bottom"), bottom));
}

/// The room left from `top` to the end of the page's viewport, when the shell drew the page (`None` in a bare frame).
pub fn page_room_from(ctx: &egui::Context, top: f32) -> Option<f32> {
    ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("page-bottom")))
        .map(|bottom| bottom - top)
}

/// `.mscroll` padding below the last block: room to scroll the last row clear of the action bar.
pub const PAGE_END_ROOM: f32 = 84.0;
/// The wizard's column (`.wiz .inner`), centred.
pub const WIZARD_WIDTH: f32 = 900.0;

/// `.phdr` min-height: the icon tile's size.
pub const HEADER_HEIGHT: f32 = 48.0;
/// `.phdr` margin-bottom: the gap between the page header and the first block.
pub const HEADER_GAP: f32 = 16.0;

/// `.card` margin-bottom: the gap between two blocks of a page.
pub const CARD_GAP: f32 = 12.0;
/// `.card` border radius.
pub const CARD_RADIUS: u8 = 16;
/// `.card` horizontal padding.
pub const CARD_PADDING_X: f32 = 16.0;
/// `.card` vertical padding.
pub const CARD_PADDING_Y: f32 = 14.0;
/// `div.sec` padding: the inset a section's header and rows have from its edge.
pub const SECTION_PADDING: f32 = 12.0;
/// `.sech` margin-bottom: the gap from a section header to its first row.
pub const SECTION_HEADER_GAP: f32 = 6.0;

/// `.rows` gap: the gap between two rows.
pub const ROWS_GAP: f32 = 6.0;
/// `.r` min-height.
pub const ROW_MIN_HEIGHT: f32 = 48.0;
/// `.r` border radius.
pub const ROW_RADIUS: u8 = 12;
/// `.r` horizontal padding.
pub const ROW_PADDING_X: f32 = 14.0;
/// `.r` vertical padding.
pub const ROW_PADDING_Y: f32 = 6.0;
/// `.r` gap: between the parts of a row.
pub const ROW_PARTS_GAP: f32 = 12.0;

/// `.abar` right offset.
pub const ABAR_RIGHT: f32 = 20.0;
/// `.abar` bottom offset.
pub const ABAR_BOTTOM: f32 = 14.0;
/// `.abar` height.
pub const ABAR_HEIGHT: f32 = 48.0;
/// `.abar` padding.
pub const ABAR_PADDING: f32 = 6.0;
/// `.abar` gap between its buttons.
pub const ABAR_GAP: f32 = 6.0;

/// `.empty` padding.
pub const EMPTY_PADDING: f32 = 22.0;
/// `.banner` icon tile (`.bi`).
pub const TILE: f32 = 44.0;

/// A wizard step's title (`.wiz h2`, the browser's `1.5em`): a multiple of the base text size.
pub const TITLE_SCALE: f32 = 1.5;
/// The gap above a wizard step's title (`margin:4px 0 12px`).
pub const TITLE_MARGIN_TOP: f32 = 4.0;
/// The gap below a wizard step's title, or below its description.
pub const TITLE_MARGIN_BOTTOM: f32 = 8.0;
/// The extra gap between a wizard step's title and its description (the reference pictures).
pub const TITLE_DESC_GAP: f32 = 1.0;
/// The gap below a step's description.
pub const DESC_MARGIN_BOTTOM: f32 = 10.0;

/// The brand mark in the top bar (`ic('app', 22)`).
pub const LOGO_SIZE: f32 = 22.0;

/// `.stp` circle: a step's numbered disc.
pub const STEP_CIRCLE: f32 = 28.0;
/// `.stp .s` gap between a circle and its name.
pub const STEP_GAP: f32 = 10.0;
/// `.stp` gap between a step and the rail next to it.
pub const STEP_RAIL_GAP: f32 = 8.0;
/// `.stp` radius.
pub const STEP_BAR_RADIUS: u8 = 16;
/// `.stp` vertical padding (the reference pictures show the bar 50 high around the 28 circle).
pub const STEP_BAR_PADDING_Y: f32 = 11.0;
/// `.stp` horizontal padding.
pub const STEP_BAR_PADDING_X: f32 = 14.0;
/// `.stp` margin-bottom: the gap between the step bar and the step's title.
pub const STEP_BAR_GAP: f32 = 12.0;

/// `.bar` gap between the parts of a toolbar row (the search field and its filters).
pub const BAR_GAP: f32 = 10.0;
/// `.srch` height.
pub const SEARCH_HEIGHT: f32 = 40.0;
/// `.srch` horizontal padding.
pub const SEARCH_PADDING_X: f32 = 14.0;
/// `.srch` gap between the magnifier and the text.
pub const SEARCH_GAP: f32 = 8.0;
/// `.srch` min-width.
pub const SEARCH_MIN_WIDTH: f32 = 240.0;

/// The demo's `rem` (16 px) over its base text size (14 px): sizes the demo gives in `rem` scale with the base size by
/// this much, sizes it gives in `em` do not.
pub const REM: f32 = 16.0 / 14.0;
/// The welcome title (`.wiz h1`, `1.9rem`).
pub const HERO_TITLE_REM: f32 = 1.9;
/// The welcome lead (`.wiz .lead`, `1.05rem`).
pub const HERO_LEAD_REM: f32 = 1.05;

/// The gap between the top bar and the wizard's step bar (`.wiz` padding, as the reference pictures show it).
pub const WIZARD_MARGIN_TOP: f32 = 24.0;
/// A wizard row (`wrow`): min-height 64.
pub const WIZARD_ROW_HEIGHT: f32 = 64.0;
/// A wizard note under the rows: its indent.
pub const NOTE_INDENT: f32 = 4.0;
/// `.farhero` gap between the picture and the words.
pub const HERO_GAP: f32 = 16.0;
/// The page title (`.phdr h1`, `1.55rem`; the demo's weight 750 is the semibold face here, the nearest bundled).
pub const PAGE_TITLE_REM: f32 = 1.55;

/// A tall row (`.r` with `min-height:64px`), as the demo's Fine-tune rows and list rows.
pub const ROW_TALL_HEIGHT: f32 = 64.0;
/// `dl.kv` padding: how far the rows of a folded card's facts sit in from the section inset.
pub const DETAILS_INSET: f32 = 8.0;
/// `dl.kv dt` width: the label column of a card's facts.
pub const DETAILS_LABEL_WIDTH: f32 = 162.0;
