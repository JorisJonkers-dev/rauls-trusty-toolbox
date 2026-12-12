// SPDX-License-Identifier: GPL-3.0-only
//! The widget kit of `docs/redesign/SPEC.md` section 4: the redesign's cards, section headers, rows, buttons,
//! tags, badges and progress bars, in the colour tokens of section 2 and the sizes of [`sizes`].
//!
//! Every colour comes from the tokens of the current display ([`crate::theme::display`]); the one literal colour
//! value in the kit is a tag fill's alpha. The pieces follow the product rules the section 4 table rests on:
//! filled rounded blocks instead of lines (rule 2), blocks that grow to the page width (rule 5), a card's header
//! and rows sharing the card's inset (rule 6), and a whole row as one click target (rule 9). High contrast adds
//! the 1 px `line` border of section 2's last paragraph to every filled shape.

use crate::icons::{self, Icon};
use crate::theme;
use eframe::egui::{self, Color32};
use raul_ui_model::pages::PageId;

/// The sizes of `docs/redesign/SPEC.md` section 4 in egui points (the spec's CSS pixels at window scale 1), one
/// named constant per size the kit draws, so the spec changes in one place.
pub mod sizes {
    /// A row's minimum height (`.r`).
    pub const ROW_MIN_HEIGHT: f32 = crate::layout::ROW_MIN_HEIGHT;
    /// A row's corner radius.
    pub const ROW_RADIUS: u8 = crate::layout::ROW_RADIUS;
    /// A row's horizontal padding.
    pub const ROW_PADDING_X: f32 = crate::layout::ROW_PADDING_X;
    /// A row's vertical padding.
    pub const ROW_PADDING_Y: f32 = crate::layout::ROW_PADDING_Y;
    /// The vertical padding of a [`row_frame`] (`.r` with 10 px above and below its content).
    pub const ROW_FRAME_PADDING_Y: f32 = 10.0;
    /// The gap between a row's title block and its trailing content.
    pub const ROW_GAP: f32 = crate::layout::ROW_PARTS_GAP;
    /// The gap between a page's sibling rows (`.rows`).
    pub const ROWS_GAP: f32 = crate::layout::ROWS_GAP;
    /// A row's sub line, the muted text under the title (`.r .sub`).
    pub const ROW_SUB_SIZE: f32 = 13.8;
    /// The gap between a row's title and its sub line.
    pub const ROW_SUB_GAP: f32 = 2.0;
    /// A card's corner radius (`.card`).
    pub const CARD_RADIUS: u8 = crate::layout::CARD_RADIUS;
    /// The inset a card's header and its rows share from the card edge (product rule 6).
    pub const CARD_INSET: f32 = crate::layout::SECTION_PADDING;
    /// A card's vertical padding.
    pub const CARD_PADDING_Y: f32 = crate::layout::CARD_PADDING_Y;
    /// The gap between a card and the block below it (the card's margin-bottom).
    pub const CARD_BOTTOM_MARGIN: f32 = crate::layout::CARD_GAP;
    /// A section header's minimum height (`.sech`).
    pub const SECTION_MIN_HEIGHT: f32 = crate::layout::HEADER_HEIGHT;
    /// A section header's corner radius.
    pub const SECTION_RADIUS: u8 = 12;
    /// The round fold button of a section header (`.fold`).
    pub const FOLD_SIZE: f32 = 32.0;
    /// A section header's padding at the top, right and bottom.
    pub const SECTION_PADDING: f32 = 8.0;
    /// A section header's padding before the accent bar.
    pub const SECTION_PADDING_LEFT: f32 = 14.0;
    /// The accent bar's width before a section header's title.
    pub const SECTION_BAR_WIDTH: f32 = 6.0;
    /// The accent bar's height.
    pub const SECTION_BAR_HEIGHT: f32 = 16.0;
    /// The accent bar's corner radius.
    pub const SECTION_BAR_RADIUS: u8 = 3;
    /// The gap between the accent bar and a section header's title.
    pub const SECTION_BAR_GAP: f32 = 10.0;
    /// A section header's title size (uppercase semibold; egui has no letter spacing, so the tracking of
    /// section 3 is skipped).
    pub const SECTION_TITLE_SIZE: f32 = 13.1;
    /// A button's height (`.btn`).
    pub const BUTTON_HEIGHT: f32 = 40.0;
    /// A button's horizontal padding.
    pub const BUTTON_PADDING_X: f32 = 18.0;
    /// A small button's height (`.btn.sm`).
    pub const SMALL_BUTTON_HEIGHT: f32 = 32.0;
    /// A small button's horizontal padding.
    pub const SMALL_BUTTON_PADDING_X: f32 = 12.0;
    /// A small button's text size.
    pub const SMALL_BUTTON_TEXT: f32 = 14.0;
    /// An icon button's width and height (`.btn.icon`).
    pub const ICON_BUTTON: f32 = 36.0;
    /// The icon in a button (`.btn svg`, 18 on the grid's scale).
    pub const BUTTON_ICON: f32 = 18.0;
    /// The icon in a small button.
    pub const SMALL_BUTTON_ICON: f32 = 16.0;
    /// The gap between a button's icon and its label.
    pub const BUTTON_ICON_GAP: f32 = 8.0;
    /// The share of its colour a disabled control draws at: the demo's `button:disabled{opacity:.5}`.
    pub const DISABLED_ALPHA: f32 = 0.5;
    /// A tag's height (`.tag`).
    pub const TAG_HEIGHT: f32 = 26.0;
    /// A tag's corner radius: half its height, so a tag is a pill.
    pub const TAG_RADIUS: u8 = 13;
    /// A tag's horizontal padding.
    pub const TAG_PADDING_X: f32 = 11.0;
    /// The icon in a tag (`tag()` draws it at 14).
    pub const TAG_ICON: f32 = 14.0;
    /// The gap between a tag's icon and its words.
    pub const TAG_ICON_GAP: f32 = 6.0;
    /// A tag's text size.
    pub const TAG_TEXT_SIZE: f32 = 12.8;
    /// A tag fill's alpha: its tone colour at 14 % (section 2's "tag fills are the status colour at 14 % alpha").
    pub const TAG_FILL_ALPHA: u8 = 36;
    /// A badge's height (`.bdg`).
    pub const BADGE_HEIGHT: f32 = 22.0;
    /// A badge's minimum width.
    pub const BADGE_MIN_WIDTH: f32 = 22.0;
    /// A badge's corner radius: half its height, so a badge is a pill.
    pub const BADGE_RADIUS: u8 = 11;
    /// A badge's horizontal padding.
    pub const BADGE_PADDING_X: f32 = 6.0;
    /// A badge's text size.
    pub const BADGE_TEXT_SIZE: f32 = 12.0;
    /// A progress bar's height (`.pb`).
    pub const PROGRESS_HEIGHT: f32 = 8.0;
    /// The least share of the track a known fill shows (the demo's `Math.max(2, ...)` percent).
    pub const PROGRESS_MIN_SHARE: f32 = 0.02;
    /// A progress bar's corner radius.
    pub const PROGRESS_RADIUS: u8 = 4;
    /// The indeterminate bar's block width, as a share of the track (section 6's `slide`).
    pub const PROGRESS_SLIDE_WIDTH: f32 = 0.3;
    /// A tick box's side (`.cb`).
    pub const CHECKBOX: f32 = 22.0;
    /// A tick box's corner radius.
    pub const CHECKBOX_RADIUS: u8 = 7;
    /// The mixed switch track's alpha: the accent at 30 %.
    pub const MIXED_TRACK_ALPHA: u8 = 77;
    /// A switch's track width (`.sw`).
    pub const SWITCH_WIDTH: f32 = 44.0;
    /// A switch's track height.
    pub const SWITCH_HEIGHT: f32 = 24.0;
    /// The gap between a switch's knob and its track edge.
    pub const SWITCH_KNOB_GAP: f32 = 3.0;
    /// The action bar's height (`.abar`).
    pub const ACTION_BAR_HEIGHT: f32 = crate::layout::ABAR_HEIGHT;
    /// The horizontal padding of the action bar's buttons.
    pub const ACTION_BAR_BUTTON_PADDING_X: f32 = 16.0;
    /// The action bar's padding.
    pub const ACTION_BAR_PADDING: f32 = crate::layout::ABAR_PADDING;
    /// The gap between the action bar's buttons.
    pub const ACTION_BAR_GAP: f32 = crate::layout::ABAR_GAP;
    /// The height of the action bar's buttons.
    pub const ACTION_BAR_BUTTON: f32 = 36.0;
    /// The stroke high contrast draws around a filled shape (section 2's 1 px `line` border).
    pub const HC_STROKE: f32 = 1.0;
}

/// The semibold Inter face at `size` (section 3's 600-to-750 weights).
fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(theme::SEMIBOLD.into()))
}

/// A whole-point size as the `i8` of an [`egui::Margin`] field; every size in [`sizes`] is whole points.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn pts(points: f32) -> i8 {
    points as i8
}

/// The 1 px `line` border high contrast adds to a filled shape (section 2's last paragraph, product rule 2).
fn hc_border(display: theme::Display, p: &egui::Painter, rect: egui::Rect, radius: f32) {
    if display.high_contrast {
        p.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(sizes::HC_STROKE, display.tokens().line.color()),
            egui::StrokeKind::Inside,
        );
    }
}

/// A card: a filled rounded block that grows to the available width (product rule 5), whose header and rows
/// share a 12 px inset from its edge (product rule 6), with 12 px below it before the next block (`.card`).
///
/// High contrast adds the 1 px `line` border of section 2. The header and rows drawn by `add` line up because
/// they span the width the card's inset leaves them.
pub fn card<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    // The gap to the next block is `CARD_GAP` in all: the parent's item spacing comes on top of the margin.
    let below = (crate::layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0);
    let mut frame = egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(sizes::CARD_RADIUS)
        .inner_margin(egui::Margin {
            left: pts(sizes::CARD_INSET),
            right: pts(sizes::CARD_INSET),
            top: pts(sizes::CARD_PADDING_Y),
            bottom: pts(sizes::CARD_PADDING_Y),
        })
        .outer_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 0,
            bottom: pts(below),
        });
    if display.high_contrast {
        frame = frame.stroke(egui::Stroke::new(sizes::HC_STROKE, t.line.color()));
    }
    frame.show(ui, |ui| {
        // Rule 5: the card takes the full available width, so no maximum width caps it.
        ui.set_width(ui.available_width());
        // The demo's rows sit 6 apart (`.rows` gap), tighter than the toolkit's 8.
        ui.spacing_mut().item_spacing.y = sizes::ROWS_GAP;
        add(ui)
    })
}

/// Plain body text in a card: wrapped, and inset by [`sizes::ROW_PADDING_X`] so it starts where the text of the card's
/// header and rows starts (they pad their content inside their own box), not at the card's edge.
pub fn card_text(ui: &mut egui::Ui, text: egui::RichText) -> egui::Response {
    ui.horizontal_top(|ui| {
        ui.add_space(sizes::ROW_PADDING_X);
        ui.add(egui::Label::new(text).wrap())
    })
    .inner
}

/// A section header (`.sech`): the accent tick and the uppercase title on the card itself, with no fill of its own
/// (the `raise2` fill shows only under the pointer, as the demo's `.sech.click:hover`). This one does not fold: it
/// senses no click, shows no hover fill and reads as a heading. A header that folds is [`section_header_open`].
pub fn section_header(ui: &mut egui::Ui, title: &str) -> egui::Response {
    section_header_open(ui, title, None)
}

/// A [`section_header`] that folds when `open` is given: it also draws its fold button, turned for `open` (the demo's
/// `fold`, which rotates 90 degrees while the section is open), is clickable along its full width so the caller can
/// fold the section on the response, shows the hover fill and reads as a button. With `None` it is plain.
pub fn section_header_open(ui: &mut egui::Ui, title: &str, open: Option<bool>) -> egui::Response {
    section_header_icon(ui, title, open, None)
}

/// A [`section_header_open`] with the section's icon between the accent tick and the title (the demo's `sech` with an
/// icon before its words).
pub fn section_header_icon(
    ui: &mut egui::Ui,
    title: &str,
    open: Option<bool>,
    icon: Option<Icon>,
) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let galley = ui.painter().layout_no_wrap(
        title.to_uppercase(),
        semibold(sizes::SECTION_TITLE_SIZE),
        t.text.color(),
    );
    let width = ui.available_width();
    let foldable = open.is_some();
    // An id of its own, from the section's place and title: the automatic one counts what is drawn before it, so a
    // banner or a notice that appears or goes above (a page that reads again on a change event) would give the header
    // another id between the press and the release, and the click would be lost.
    let (_, rect) = ui.allocate_space(egui::vec2(width, sizes::SECTION_MIN_HEIGHT));
    let response = ui.interact(
        rect,
        ui.make_persistent_id(("section-header", title)),
        if foldable {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let response = hand(response);
    response.widget_info(|| {
        if foldable {
            egui::WidgetInfo::selected(egui::Role::Button, true, false, title)
        } else {
            egui::WidgetInfo::labeled(egui::Role::Heading, true, title)
        }
    });
    let p = ui.painter();
    if foldable && response.hovered() {
        p.rect_filled(rect, sizes::SECTION_RADIUS, t.raise2.color());
    }
    let bar = egui::Rect::from_min_size(
        egui::pos2(
            rect.left() + sizes::SECTION_PADDING_LEFT,
            rect.center().y - sizes::SECTION_BAR_HEIGHT / 2.0,
        ),
        egui::vec2(sizes::SECTION_BAR_WIDTH, sizes::SECTION_BAR_HEIGHT),
    );
    p.rect_filled(bar, sizes::SECTION_BAR_RADIUS, t.accent.color());
    let mut title_x = bar.right() + sizes::SECTION_BAR_GAP;
    if let Some(icon) = icon {
        icons::paint(
            p,
            egui::Rect::from_center_size(
                egui::pos2(title_x + 8.0, rect.center().y),
                egui::vec2(16.0, 16.0),
            ),
            icon,
            t.text.color(),
        );
        title_x += 24.0;
    }
    p.galley(
        egui::pos2(title_x, rect.center().y - galley.size().y / 2.0),
        galley,
        t.text.color(),
    );
    if let Some(open) = open {
        fold_button(ui, &rect, open);
    }
    response
}

/// The demo's round fold button (`.fold`): a 32 point `raise2` disc at the right end of a section header, with a
/// chevron that turns a quarter while the section is `open`. It only draws; the header's response carries the click.
pub fn fold_button(ui: &mut egui::Ui, header: &egui::Rect, open: bool) {
    let t = theme::display(ui.ctx()).tokens();
    let disc = egui::Rect::from_center_size(
        egui::pos2(
            header.right() - sizes::SECTION_PADDING - sizes::FOLD_SIZE / 2.0,
            header.center().y,
        ),
        egui::vec2(sizes::FOLD_SIZE, sizes::FOLD_SIZE),
    );
    let hovered = ui.rect_contains_pointer(*header);
    let fill = if hovered { t.hover } else { t.raise2 };
    ui.painter()
        .circle_filled(disc.center(), sizes::FOLD_SIZE / 2.0, fill.color());
    icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(disc.center(), egui::vec2(16.0, 16.0)),
        Icon::Chev,
        t.text.color(),
        if open {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        },
    );
}

/// The count at the right end of a section header, left of the chevron the caller draws (the demo's `sech` count).
/// The box takes the count's own width, so a three-digit count does not touch the fold button.
pub fn header_count(ui: &mut egui::Ui, header: &egui::Rect, count: usize, t: &theme::Tokens) {
    let galley = ui.painter().layout_no_wrap(
        count.to_string(),
        egui::FontId::proportional(theme::base(ui.ctx())),
        t.muted.color(),
    );
    let width = galley.size().x.max(20.0);
    let area = egui::Rect::from_min_max(
        egui::pos2(header.right() - 44.0 - width, header.center().y - 12.0),
        egui::pos2(header.right() - 44.0, header.center().y + 12.0),
    );
    // A child ui, not `ui.put`: `put` moves the parent's cursor to the label's bottom, which is above the header's
    // own bottom, so the first row of the body would start on the header with no gap.
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    child.add(egui::Label::new(
        egui::RichText::new(count.to_string()).color(t.muted.color()),
    ));
}

/// `text` cut with an ellipsis so it fits in `width` points in `font`, measured with `ui`'s painter (the
/// demo's `text-overflow: ellipsis`). Nothing is cut when the text already fits.
fn elided(ui: &egui::Ui, text: &str, width: f32, font: &egui::FontId) -> String {
    if width <= 0.0 {
        return String::new();
    }
    let fits = |candidate: &str| {
        ui.painter()
            .layout_no_wrap(candidate.to_owned(), font.clone(), egui::Color32::WHITE)
            .size()
            .x
            <= width
    };
    if fits(text) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0_usize, chars.len());
    while low < high {
        let mid = (low + high + 1).div_ceil(2);
        let candidate: String = chars[..mid].iter().copied().collect();
        if fits(&format!("{candidate}…")) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    if low == 0 {
        "…".to_owned()
    } else {
        format!("{}…", chars[..low].iter().collect::<String>())
    }
}

/// A small info icon at the right end of a section header, with `hover` as its hover text (the demo's `sech` hint).
pub fn header_hint(ui: &mut egui::Ui, header: &egui::Rect, hover: &str) -> egui::Response {
    let t = theme::display(ui.ctx()).tokens();
    let area = egui::Rect::from_center_size(
        egui::pos2(header.right() - 22.0, header.center().y),
        egui::vec2(24.0, 24.0),
    );
    let response = ui.interact(
        area,
        ui.scope_id().with("header-hint"),
        egui::Sense::hover(),
    );
    let colour = if response.hovered() {
        t.text.color()
    } else {
        t.muted.color()
    };
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(area.center(), egui::vec2(18.0, 18.0)),
        Icon::Info,
        colour,
    );
    response.on_hover_text(hover)
}

/// Names `text`, painted by hand over `area`, as a label for assistive technology.
fn name_painted_text(ui: &mut egui::Ui, area: egui::Rect, text: &str) {
    let mut named = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(area)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    let (_, response) = named.allocate_exact_size(area.size(), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
}

/// A row of a card: a title, an optional muted sub line under it, and trailing content at the right end, over
/// a `raise2` fill (`.r`).
///
/// The whole row is one click target (product rule 9): the returned response covers the row's full rect, so a
/// click anywhere folds the row, while a nested control in `trailing` keeps its own action.
pub struct Row<'a> {
    /// The title, in the base text size.
    pub title: &'a str,
    /// The sub line under the title, in muted 13.8 text.
    pub sub: Option<&'a str>,
    /// Whether the row is selected: filled with `sel` instead of `raise2`.
    pub selected: bool,
}

/// The space an icon takes before a row's title: the icon's 20 points, its 10 points inset and a gap.
const ROW_ICON_INSET: f32 = 34.0;

/// The space between a part's title and its sub line on the same line.
const ROW_PART_GAP: f32 = 10.0;

/// The space kept between a row's text and its trailing content.
const ROW_TRAILING_GAP: f32 = 12.0;

/// The least room a row's text is cut to, so trailing content that takes the whole row does not erase the title.
const ROW_TEXT_FLOOR: f32 = 80.0;

impl Row<'_> {
    /// Draws the row with `trailing` right-aligned inside it, laid out right to left, and returns the row's
    /// click response.
    pub fn show(self, ui: &mut egui::Ui, trailing: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        self.draw(ui, None, false, trailing)
    }

    /// [`Row::show`] with the sub line named as a label for assistive technology (B24, B26): for a row whose sub
    /// line says something no other label on the page says, such as why a control is off.
    pub fn show_named_sub(
        self,
        ui: &mut egui::Ui,
        trailing: impl FnOnce(&mut egui::Ui),
    ) -> egui::Response {
        self.draw(ui, None, true, trailing)
    }

    /// [`Row::show`] for a part of the page: the icon before the title, and the sub line after the title on the same
    /// line, as the demo's part rows read ("Raul's Toolbox  This app").
    pub fn show_part(
        self,
        ui: &mut egui::Ui,
        icon: Icon,
        trailing: impl FnOnce(&mut egui::Ui),
    ) -> egui::Response {
        self.draw(ui, Some(icon), false, trailing)
    }

    // One row, measured and painted in one place: the steps share the rect and the fonts.
    #[allow(clippy::too_many_lines)]
    fn draw(
        self,
        ui: &mut egui::Ui,
        icon: Option<Icon>,
        name_sub: bool,
        trailing: impl FnOnce(&mut egui::Ui),
    ) -> egui::Response {
        // The icon's width and the gap after it push the title and the sub line in.
        let inset = if icon.is_some() { ROW_ICON_INSET } else { 0.0 };
        let display = theme::display(ui.ctx());
        let t = display.tokens();
        let base = theme::base(ui.ctx());
        let width = ui.available_width();
        let title_font = egui::FontId::proportional(base);
        let sub_font = egui::FontId::proportional(sizes::ROW_SUB_SIZE);
        // The lines' heights do not depend on where they are cut, so the row is sized before the trailing content
        // says how much room the text has.
        let line_height = |text: &str, font: &egui::FontId| {
            ui.painter()
                .layout_no_wrap(text.to_owned(), font.clone(), t.text.color())
                .size()
                .y
        };
        let title_h = line_height(self.title, &title_font);
        let sub_h = self.sub.map(|s| line_height(s, &sub_font));
        let block_h = title_h + sub_h.map_or(0.0, |h| sizes::ROW_SUB_GAP + h);
        let height = (block_h + 2.0 * sizes::ROW_PADDING_Y).max(sizes::ROW_MIN_HEIGHT);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
        let response = hand(response);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, true, self.selected, self.title)
        });
        let fill = if self.selected {
            t.sel.color()
        } else if response.hovered() {
            t.hover.color()
        } else {
            t.raise2.color()
        };
        let p = ui.painter();
        p.rect_filled(rect, sizes::ROW_RADIUS, fill);
        hc_border(display, p, rect, f32::from(sizes::ROW_RADIUS));
        if let Some(icon) = icon {
            icons::paint(
                p,
                egui::Rect::from_center_size(
                    egui::pos2(rect.left() + sizes::ROW_PADDING_X + 10.0, rect.center().y),
                    egui::vec2(20.0, 20.0),
                ),
                icon,
                t.muted.color(),
            );
        }
        // The trailing content runs in a child ui over the row's right end, laid out right to left. It is drawn
        // before the text, so the text is cut where the trailing content begins.
        let inner = egui::Rect::from_min_max(
            egui::pos2(rect.left() + sizes::ROW_PADDING_X, rect.top()),
            egui::pos2(rect.right() - sizes::ROW_PADDING_X, rect.bottom()),
        );
        let mut trailing_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(inner)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        trailing(&mut trailing_ui);
        let used = (inner.right() - trailing_ui.min_rect().left()).clamp(0.0, inner.width());
        let taken = if used > 0.5 {
            used + ROW_TRAILING_GAP
        } else {
            0.0
        };
        // A longer title or sub line is cut with an ellipsis (the demo's `text-overflow`).
        let text_span = (inner.width() - inset).max(0.0);
        let room = (text_span - taken).max(text_span.min(ROW_TEXT_FLOOR));
        let title = ui.painter().layout_no_wrap(
            elided(ui, self.title, room, &title_font),
            title_font.clone(),
            t.text.color(),
        );
        let title_w = title.size().x;
        let sub = self.sub.map(|s| {
            let sub_room = if icon.is_some() {
                // A part's sub line sits after its title on the same line, in the room that is left.
                (room - title_w - ROW_PART_GAP).max(0.0)
            } else {
                room
            };
            ui.painter().layout_no_wrap(
                elided(ui, s, sub_room, &sub_font),
                sub_font.clone(),
                t.muted.color(),
            )
        });
        let y = rect.center().y - block_h / 2.0;
        ui.painter().galley(
            egui::pos2(rect.left() + sizes::ROW_PADDING_X + inset, y),
            title,
            t.text.color(),
        );
        if let Some(sub) = sub {
            let pos = if icon.is_some() {
                // A part's sub line sits after its title, on the title's line.
                egui::pos2(
                    rect.left() + sizes::ROW_PADDING_X + inset + title_w + ROW_PART_GAP,
                    rect.center().y - sub.size().y / 2.0,
                )
            } else {
                egui::pos2(
                    rect.left() + sizes::ROW_PADDING_X + inset,
                    y + title_h + sizes::ROW_SUB_GAP,
                )
            };
            // The sub line is painted by hand, so a row that asks for it names it for assistive technology
            // (B24, B26): the whole text is named, also where it is cut with an ellipsis.
            if name_sub {
                let area = egui::Rect::from_min_size(pos, sub.size());
                name_painted_text(ui, area, self.sub.unwrap_or_default());
            }
            ui.painter().galley(pos, sub, t.muted.color());
        }
        response
    }
}

/// A row frame (`.r`): the `raise2` rounded block of a [`Row`], for rows whose content is more than a title, a
/// sub line and trailing content, such as a number, a checkbox and several lines of text. `selected` fills it
/// with `sel`. It spans the available width, is at least [`sizes::ROW_MIN_HEIGHT`] high, and leaves
/// [`sizes::ROWS_GAP`] below it before the next row.
pub fn row_frame<R>(
    ui: &mut egui::Ui,
    selected: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    // The gap to the next row is `ROWS_GAP` in all: the parent's item spacing comes on top of the margin.
    let below = (sizes::ROWS_GAP - ui.spacing().item_spacing.y).max(0.0);
    let mut frame = egui::Frame::new()
        .fill(if selected {
            t.sel.color()
        } else {
            t.raise2.color()
        })
        .corner_radius(sizes::ROW_RADIUS)
        .inner_margin(egui::Margin {
            left: pts(sizes::ROW_PADDING_X),
            right: pts(sizes::ROW_PADDING_X),
            top: pts(sizes::ROW_FRAME_PADDING_Y),
            bottom: pts(sizes::ROW_FRAME_PADDING_Y),
        })
        .outer_margin(egui::Margin {
            left: 0,
            right: 0,
            top: 0,
            bottom: pts(below),
        });
    if display.high_contrast {
        frame = frame.stroke(egui::Stroke::new(sizes::HC_STROKE, t.line.color()));
    }
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(sizes::ROW_MIN_HEIGHT - 2.0 * sizes::ROW_FRAME_PADDING_Y);
        add(ui)
    })
}

/// The kinds of [`button`] and [`small_button`]: the fills and text colours of section 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// The accent fill with `on_accent` text: a page's primary action.
    Primary,
    /// A quiet button: a `raise2` fill, `text` text, and the `hover` fill when hovered.
    Ghost,
    /// The error fill with `on_accent` text: a destructive action.
    Danger,
    /// No fill at rest and `muted` text, the `raise2` fill on hover (`.btn.ghost`): the dismissing choice beside
    /// a primary one, such as "Not now".
    Quiet,
    /// A secondary button with `err` text: the `raise2` fill of [`ButtonKind::Ghost`] and the `hover` fill when
    /// hovered (`.btn.sec.danger`): a destructive action that is not the page's main one.
    GhostDanger,
    /// A secondary button in a row, card or action bar: the `sel` fill and the `hover` fill when hovered (the demo's
    /// `.btn.sec`, and a `.btn` inside a `.r`). Unlike [`ButtonKind::Ghost`] it stays visible on a raised row.
    Secondary,
}

/// The one cursor rule for things that can be clicked: a pointing hand while the pointer is over `response`, unless
/// it is disabled or does not sense clicks. Every clickable widget draws through this, so a page gets it for free;
/// a page that makes its own click target passes the response through it.
pub fn hand(response: egui::Response) -> egui::Response {
    if response.enabled() && response.sense.senses_click() {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

/// Text worth copying (error details, paths, versions, commit ids, log lines, mod and file names, result
/// numbers): drag-selectable, Cmd/Ctrl+C copies it, and the pointer is an I-beam over it. Everything else in the app
/// is chrome and not selectable (see [`crate::theme::apply`]).
pub fn copyable(ui: &mut egui::Ui, text: impl Into<egui::RichText>) -> egui::Response {
    ui.add(egui::Label::new(text.into()).selectable(true))
}

/// A button (`.btn`): 40 high, 18 px horizontal padding, a pill of the kind's fill with the semibold label
/// centred in it.
pub fn button(ui: &mut egui::Ui, kind: ButtonKind, label: &str) -> egui::Response {
    button_icon(ui, kind, None, label)
}

/// A [`button`] with an icon before its label (the demo's `btn(label, {icon})`). The label stays the button's
/// accessible name; the icon is only drawn.
pub fn button_icon(
    ui: &mut egui::Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    label: &str,
) -> egui::Response {
    text_button(
        ui,
        kind,
        icon,
        label,
        sizes::BUTTON_HEIGHT,
        sizes::BUTTON_PADDING_X,
        theme::base(ui.ctx()),
    )
}

/// The footer of a dialog (`.dlg .foot`): one button high, as wide as the dialog, its buttons packed against the
/// right edge. The first button added is the rightmost, so it is the primary one. A bare
/// `ui.with_layout(right_to_left, ..)` takes all the height left, which stretches the dialog and leaves its buttons
/// floating mid-way; this allocates the footer at the button's own height instead.
pub fn dialog_footer<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), sizes::BUTTON_HEIGHT),
        egui::Layout::right_to_left(egui::Align::Center),
        add,
    )
    .inner
}

/// A button of the floating action bar (`.abar .btn`): 36 high with 16 px of padding, the kit's pill with an
/// optional icon. `enabled` false draws it dimmed and inert, as a disabled ui would.
pub fn bar_button(
    ui: &mut egui::Ui,
    enabled: bool,
    kind: ButtonKind,
    icon: Option<Icon>,
    label: &str,
) -> egui::Response {
    wrap_before(ui, bar_button_width(ui, icon, label));
    ui.add_enabled_ui(enabled, |ui| {
        text_button(
            ui,
            kind,
            icon,
            label,
            sizes::ACTION_BAR_BUTTON,
            sizes::ACTION_BAR_BUTTON_PADDING_X,
            theme::base(ui.ctx()),
        )
    })
    .inner
}

/// How wide [`bar_button`] draws `label` with `icon`.
fn bar_button_width(ui: &egui::Ui, icon: Option<Icon>, label: &str) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            semibold(theme::base(ui.ctx())),
            egui::Color32::PLACEHOLDER,
        )
        .size()
        .x;
    let lead = icon.map_or(0.0, |_| sizes::BUTTON_ICON + sizes::BUTTON_ICON_GAP);
    lead + text + 2.0 * sizes::ACTION_BAR_BUTTON_PADDING_X
}

/// Starts a new row in a wrapping layout when something `width` wide no longer fits the current one. A button drawn
/// in a scope of its own (as a disabled one is) does not wrap by itself.
fn wrap_before(ui: &mut egui::Ui, width: f32) {
    if ui.layout().main_wrap()
        && ui.cursor().right() < ui.max_rect().right() - 0.5
        && ui.available_size_before_wrap().x < width
    {
        ui.end_row();
    }
}

/// A small button (`.btn.sm`): 32 high, 12 px padding, 14 px text.
pub fn small_button(ui: &mut egui::Ui, kind: ButtonKind, label: &str) -> egui::Response {
    small_button_icon(ui, kind, None, label)
}

/// A [`small_button`] with an icon before its label.
pub fn small_button_icon(
    ui: &mut egui::Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    label: &str,
) -> egui::Response {
    text_button(
        ui,
        kind,
        icon,
        label,
        sizes::SMALL_BUTTON_HEIGHT,
        sizes::SMALL_BUTTON_PADDING_X,
        sizes::SMALL_BUTTON_TEXT,
    )
}

/// The painter of `ui` at full opacity. A disabled `ui` already draws everything at half opacity, each shape over what
/// is behind it, so a label would fade into its own faded fill; the controls that dim themselves with [`dimmed`] draw
/// with this one instead, once.
fn full_opacity(ui: &egui::Ui) -> egui::Painter {
    let mut painter = ui.painter().clone();
    painter.set_opacity(1.0);
    painter
}

/// What a disabled control's colour `c` looks like: the demo dims the whole control with `opacity: .5`, so every
/// part, the label too, is half of itself over what is behind the control (`under`), not half of itself over the
/// control's own fill. That keeps a disabled primary button's dark label dark against its faded fill.
pub fn dimmed(under: Color32, c: Color32, enabled: bool) -> Color32 {
    if enabled || c.a() == 0 {
        return c;
    }
    let opaque = Color32::from_rgb(c.r(), c.g(), c.b());
    let mixed = under.lerp_to_gamma(opaque, sizes::DISABLED_ALPHA);
    Color32::from_rgba_unmultiplied(mixed.r(), mixed.g(), mixed.b(), c.a())
}

/// The pill behind [`button`] and [`small_button`]: the label centred in a fully rounded rect whose radius is
/// half the height. A disabled ui draws the button at 45 % of its colours.
fn text_button(
    ui: &mut egui::Ui,
    kind: ButtonKind,
    icon: Option<Icon>,
    label: &str,
    height: f32,
    padding_x: f32,
    text_size: f32,
) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let enabled = ui.is_enabled();
    // The action bar's buttons are semibold; a quiet button in a row or a card reads lighter, in the regular face.
    let font = if kind == ButtonKind::Quiet && height != sizes::ACTION_BAR_BUTTON {
        egui::FontId::proportional(text_size)
    } else {
        semibold(text_size)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER);
    let icon_size = if height > sizes::SMALL_BUTTON_HEIGHT {
        sizes::BUTTON_ICON
    } else {
        sizes::SMALL_BUTTON_ICON
    };
    let lead = icon.map_or(0.0, |_| icon_size + sizes::BUTTON_ICON_GAP);
    let size = egui::vec2(lead + galley.size().x + 2.0 * padding_x, height);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let response = hand(response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, false, label));
    let (fill, text) = match kind {
        ButtonKind::Primary => (t.accent.color(), t.on_accent.color()),
        ButtonKind::Ghost => (
            if response.hovered() {
                t.hover.color()
            } else {
                t.raise2.color()
            },
            t.text.color(),
        ),
        ButtonKind::GhostDanger => (
            if response.hovered() {
                t.hover.color()
            } else {
                t.raise2.color()
            },
            t.err.color(),
        ),
        ButtonKind::Secondary => (
            if response.hovered() {
                t.hover.color()
            } else {
                t.sel.color()
            },
            t.text.color(),
        ),
        ButtonKind::Danger => (t.err.color(), t.on_accent.color()),
        ButtonKind::Quiet => (
            if response.hovered() {
                t.raise2.color()
            } else {
                Color32::TRANSPARENT
            },
            if response.hovered() {
                t.text.color()
            } else {
                t.muted.color()
            },
        ),
    };
    let p = full_opacity(ui);
    let under = t.raise.color();
    let dim = |c: egui::Color32| dimmed(under, c, enabled);
    let radius = height / 2.0;
    p.rect_filled(rect, radius, dim(fill));
    if kind != ButtonKind::Quiet {
        hc_border(display, &p, rect, radius);
    }
    let left = rect.center().x - f32::midpoint(lead, galley.size().x);
    if let Some(icon) = icon {
        icons::paint(
            &p,
            egui::Rect::from_center_size(
                egui::pos2(left + icon_size / 2.0, rect.center().y),
                egui::vec2(icon_size, icon_size),
            ),
            icon,
            dim(text),
        );
    }
    p.galley(
        egui::pos2(left + lead, rect.center().y - galley.size().y / 2.0),
        galley,
        dim(text),
    );
    response
}

/// An icon button (`.btn.icon`): a round 36x36 `raise2` disc with the `icon` glyph centred in `muted`.
pub fn icon_button(ui: &mut egui::Ui, icon: &str) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let enabled = ui.is_enabled();
    let galley = ui.painter().layout_no_wrap(
        icon.to_owned(),
        egui::FontId::proportional(theme::base(ui.ctx())),
        egui::Color32::PLACEHOLDER,
    );
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(sizes::ICON_BUTTON, sizes::ICON_BUTTON),
        egui::Sense::click(),
    );
    let response = hand(response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, false, icon));
    let p = full_opacity(ui);
    let under = t.raise.color();
    let dim = |c: egui::Color32| dimmed(under, c, enabled);
    p.rect_filled(rect, sizes::ICON_BUTTON / 2.0, dim(t.raise2.color()));
    hc_border(display, &p, rect, sizes::ICON_BUTTON / 2.0);
    p.galley(
        egui::pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        dim(t.muted.color()),
    );
    response
}

/// An icon button with a drawn icon: the round 36 point `raise2` disc of [`icon_button`] with the demo's `icon`
/// centred in it, named `name` for assistive technology.
pub fn icon_button_drawn(ui: &mut egui::Ui, icon: Icon, name: &str) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(sizes::ICON_BUTTON, sizes::ICON_BUTTON),
        egui::Sense::click(),
    );
    let response = hand(response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, false, name));
    let fill = if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    let p = full_opacity(ui);
    let under = t.raise.color();
    let dim = |c: egui::Color32| dimmed(under, c, enabled);
    p.rect_filled(rect, sizes::ICON_BUTTON / 2.0, dim(fill.color()));
    hc_border(display, &p, rect, sizes::ICON_BUTTON / 2.0);
    icons::paint(
        &p,
        egui::Rect::from_center_size(rect.center(), egui::vec2(18.0, 18.0)),
        icon,
        dim(t.muted.color()),
    );
    response
}

/// The close X of a snackbar: a 32 x 32 point hit target with the demo's `x` icon drawn in it, a disc under the
/// pointer, named "×" for assistive technology and "Dismiss" on hover.
pub fn snack_close_button(ui: &mut egui::Ui) -> egui::Response {
    let t = theme::display(ui.ctx()).tokens();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, false, "\u{d7}"));
    let p = full_opacity(ui);
    if response.hovered() {
        p.rect_filled(rect, 16.0, t.hover.color());
    }
    icons::paint(
        &p,
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        Icon::X,
        t.text.color(),
    );
    response.on_hover_text("Dismiss")
}

/// The tone a status piece draws in: one of section 2's status colours, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Success.
    Ok,
    /// A warning.
    Warn,
    /// An error.
    Err,
    /// Information, and update badges.
    Info,
    /// The accent.
    Accent,
    /// No colour of its own: `muted` text, and the plain `raise2` fill on a tag.
    Neutral,
}

/// The token a tone paints in: `Neutral` has no colour of its own and reads as `muted`.
fn tone_colour(t: theme::Tokens, tone: Tone) -> theme::Rgb {
    match tone {
        Tone::Ok => t.ok,
        Tone::Warn => t.warn,
        Tone::Err => t.err,
        Tone::Info => t.info,
        Tone::Accent => t.accent,
        Tone::Neutral => t.muted,
    }
}

/// A status tag (`.tag`): a 26 px pill of the tone colour at 14 % alpha with the tone-coloured semibold text
/// centred in it; `Neutral` keeps the plain `bg` fill with `muted` text, as the demo's `.tag` does.
pub fn tag(ui: &mut egui::Ui, tone: Tone, text: &str) -> egui::Response {
    tag_icon(ui, tone, None, text)
}

/// A [`tag`] with the demo's icon before the words (`tag(text, kind, icon)`): 14 points, in the tag's colour, with
/// a gap of 6.
pub fn tag_icon(ui: &mut egui::Ui, tone: Tone, icon: Option<Icon>, text: &str) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let colour = tone_colour(t, tone);
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        semibold(sizes::TAG_TEXT_SIZE),
        colour.color(),
    );
    let lead = icon.map_or(0.0, |_| sizes::TAG_ICON + sizes::TAG_ICON_GAP);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(
            lead + galley.size().x + 2.0 * sizes::TAG_PADDING_X,
            sizes::TAG_HEIGHT,
        ),
        egui::Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    // The kit's one literal colour value (section 2: a tag fill is its status colour at 14 % alpha).
    let fill = if tone == Tone::Neutral {
        t.bg.color()
    } else {
        Color32::from_rgba_unmultiplied(colour.0, colour.1, colour.2, sizes::TAG_FILL_ALPHA)
    };
    ui.painter().rect_filled(rect, sizes::TAG_RADIUS, fill);
    hc_border(display, ui.painter(), rect, f32::from(sizes::TAG_RADIUS));
    let left = rect.center().x - f32::midpoint(lead, galley.size().x);
    if let Some(icon) = icon {
        icons::paint(
            ui.painter(),
            egui::Rect::from_center_size(
                egui::pos2(left + sizes::TAG_ICON / 2.0, rect.center().y),
                egui::vec2(sizes::TAG_ICON, sizes::TAG_ICON),
            ),
            icon,
            colour.color(),
        );
    }
    ui.painter().galley(
        egui::pos2(left + lead, rect.center().y - galley.size().y / 2.0),
        galley,
        colour.color(),
    );
    response
}

/// A count badge (`.bdg`): a 22 px pill, at least 22 wide, of the tone colour with the count in `bg` text
/// centred in it.
pub fn badge(ui: &mut egui::Ui, tone: Tone, count: usize) -> egui::Response {
    let t = theme::display(ui.ctx()).tokens();
    let colour = tone_colour(t, tone);
    let galley = ui.painter().layout_no_wrap(
        count.to_string(),
        semibold(sizes::BADGE_TEXT_SIZE),
        t.bg.color(),
    );
    let width = (galley.size().x + 2.0 * sizes::BADGE_PADDING_X).max(sizes::BADGE_MIN_WIDTH);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, sizes::BADGE_HEIGHT), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, count.to_string()));
    ui.painter()
        .rect_filled(rect, sizes::BADGE_RADIUS, colour.color());
    ui.painter().galley(
        egui::pos2(
            rect.center().x - galley.size().x / 2.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        t.bg.color(),
    );
    response
}

/// The one progress bar (`.pb`) every page and the wizard use: a track as wide as its container and 8 high, in
/// `sel` with a `line` edge so it shows on a card and, in high contrast, as a light outline, and a fill of `tone`
/// (`accent` unless it is a warning or an error) rounded to the track.
///
/// `Some(fraction)` fills `fraction` of the track, clamped to 0..1 and at least 2 % once above zero, so a started job shows
/// (`pbar`'s `Math.max(2, ...)`). `None` is indeterminate: a 30 % block travels across the track once per slide
/// period (section 6's `slide`), and asks for the repaints that move it; with reduced motion the block sits still,
/// starting at its parking spot of the width. The track is drawn in both cases.
pub fn progress(ui: &mut egui::Ui, fraction: Option<f32>) -> egui::Response {
    progress_toned(ui, fraction, Tone::Accent)
}

/// Where the indeterminate block's left edge is at `phase` (0..1) of a pass: from one block width before the track's
/// left edge to the track's right edge, so the block slides in from the left and out to the right.
fn slide_left(track_left: f32, track_width: f32, block: f32, phase: f32) -> f32 {
    track_left - block + phase.clamp(0.0, 1.0) * (track_width + block)
}

/// [`progress`] with a fill of another tone: the Storage step's low-space bar is a warning (`.pb.warn`).
pub fn progress_toned(ui: &mut egui::Ui, fraction: Option<f32>, tone: Tone) -> egui::Response {
    progress_sized(ui, ui.available_width(), fraction, tone)
}

/// [`progress_toned`] with a track `width` wide instead of the container's, for a bar in a table cell.
pub fn progress_sized(
    ui: &mut egui::Ui,
    width: f32,
    fraction: Option<f32>,
    tone: Tone,
) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let motion = display.motion();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, sizes::PROGRESS_HEIGHT),
        egui::Sense::hover(),
    );
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ProgressIndicator);
        info.value = fraction.map(|f| f64::from(f.clamp(0.0, 1.0)));
        info
    });
    ui.painter()
        .rect_filled(rect, sizes::PROGRESS_RADIUS, t.sel.color());
    // `.pb`: an inset 1 px line around the track.
    ui.painter().rect_stroke(
        rect,
        sizes::PROGRESS_RADIUS,
        egui::Stroke::new(1.0, t.line.color()),
        egui::StrokeKind::Inside,
    );
    let (left, filled) = if let Some(fraction) = fraction {
        (
            rect.left(),
            if fraction > 0.0 {
                rect.width() * fraction.clamp(sizes::PROGRESS_MIN_SHARE, 1.0)
            } else {
                0.0
            },
        )
    } else {
        let block = rect.width() * sizes::PROGRESS_SLIDE_WIDTH;
        let left = if let Some(park) = motion.indeterminate_park {
            // Reduced motion: the block sits still, starting at its parking spot of the width.
            rect.left() + rect.width() * park
        } else {
            // One pass of the slide per period, as the demo's `slide` (`left: -30%` to `100%`): the block enters from
            // the left edge and leaves past the right one, clipped to the track, so the next pass follows on smoothly
            // instead of jumping back. The repaints keep the block moving.
            let time = ui.input(|i| i.time);
            ui.ctx().request_repaint();
            #[allow(clippy::cast_possible_truncation)]
            let phase = (time / f64::from(motion.slide_period)).fract() as f32;
            slide_left(rect.left(), rect.width(), block, phase)
        };
        (left, block)
    };
    let fill = match tone {
        Tone::Warn => t.warn,
        Tone::Err => t.err,
        _ => t.accent,
    };
    // The fill stays inside the track: the sliding block is cut where it runs past either end.
    ui.painter().with_clip_rect(rect).rect_filled(
        egui::Rect::from_min_size(
            egui::pos2(left, rect.top()),
            egui::vec2(filled, rect.height()),
        ),
        sizes::PROGRESS_RADIUS,
        fill.color(),
    );
    ui.painter().rect_stroke(
        rect,
        sizes::PROGRESS_RADIUS,
        egui::Stroke::new(1.0, t.line.color()),
        egui::StrokeKind::Inside,
    );
    response
}

/// The parts of a segmented bar's track, from its left end: the failed items in `err`, the skipped in `warn`, the
/// done in `accent`, each as wide as its share of the track. A part with no items is left out; what is left of the
/// total stays empty track.
fn segment_rects(
    track: egui::Rect,
    counts: &raul_ui_model::progress::Counts,
) -> Vec<(egui::Rect, Tone)> {
    let Some(shares) = counts.shares() else {
        return Vec::new();
    };
    let tones = [Tone::Err, Tone::Info, Tone::Accent];
    let mut left = track.left();
    let mut parts = Vec::new();
    for (share, tone) in shares.into_iter().zip(tones) {
        let width = track.width() * share;
        if share > 0.0 {
            parts.push((
                egui::Rect::from_min_max(
                    egui::pos2(left, track.top()),
                    egui::pos2((left + width).min(track.right()), track.bottom()),
                ),
                tone,
            ));
        }
        left += width;
    }
    parts
}

/// [`progress_sized`] as a segmented bar for a run that counts its items: see [`segment_rects`]. The track and its
/// edge are the plain bar's.
pub fn progress_segmented(
    ui: &mut egui::Ui,
    width: f32,
    fraction: Option<f32>,
    counts: &raul_ui_model::progress::Counts,
) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, sizes::PROGRESS_HEIGHT),
        egui::Sense::hover(),
    );
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ProgressIndicator);
        info.value = fraction.map(|f| f64::from(f.clamp(0.0, 1.0)));
        info
    });
    let painter = ui.painter();
    painter.rect_filled(rect, sizes::PROGRESS_RADIUS, t.sel.color());
    let parts = segment_rects(rect, counts);
    let last = parts.len().saturating_sub(1);
    for (i, (part, tone)) in parts.into_iter().enumerate() {
        let colour = match tone {
            Tone::Err => t.err,
            Tone::Info => t.info,
            _ => t.accent,
        };
        let r = sizes::PROGRESS_RADIUS;
        let corners = egui::CornerRadius {
            nw: if i == 0 { r } else { 0 },
            sw: if i == 0 { r } else { 0 },
            ne: if i == last && part.right() >= rect.right() - 0.5 {
                r
            } else {
                0
            },
            se: if i == last && part.right() >= rect.right() - 0.5 {
                r
            } else {
                0
            },
        };
        painter
            .with_clip_rect(rect)
            .rect_filled(part, corners, colour.color());
    }
    painter.rect_stroke(
        rect,
        sizes::PROGRESS_RADIUS,
        egui::Stroke::new(1.0, t.line.color()),
        egui::StrokeKind::Inside,
    );
    response
}

/// The space between the step line and the bar, and between the bar and the row of times under it.
const JOB_GAP: f32 = 4.0;

/// The one progress widget of every long job: the step line centred just above a bar as wide as the widget, then one
/// row under the bar with the time taken at its left end, the percentage centred and the time left (`-9:12`) at its
/// right end. The times and the percentage are set in the monospace face, and each keeps to its own anchor (left,
/// centre, right), so nothing moves while the numbers tick. A job without a fraction shows the indeterminate bar. The
/// title of the job does not carry the percentage. The widget adds no padding of its own: its card gives the same
/// space above and below.
///
/// Returns the response of the bar.
#[allow(clippy::too_many_lines)] // the step, the bar and the row of three, laid out in one pass
pub fn job_progress(ui: &mut egui::Ui, p: &raul_ui_model::progress::JobProgress) -> egui::Response {
    use raul_ui_model::progress::{Left, clock};
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let muted = t.muted.color();
    let mono = egui::FontId::monospace(12.0);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = JOB_GAP;
        let width = ui.available_width();
        let mut line = p.step.clone();
        if p.left == Left::Over {
            if !line.is_empty() {
                line.push_str(" · ");
            }
            line.push_str(raul_ui_model::progress::OVER_ESTIMATE);
        }
        if !line.is_empty() {
            // The step in the semibold face and the main text colour; a count in brackets after it stays muted.
            let body = egui::TextStyle::Body.resolve(ui.style());
            let semibold =
                egui::FontId::new(body.size, egui::FontFamily::Name(theme::SEMIBOLD.into()));
            let mut job = egui::text::LayoutJob::default();
            let (head, tail) = line
                .rfind(" (")
                .filter(|_| line.ends_with(')'))
                .map_or((line.as_str(), ""), |at| line.split_at(at));
            job.append(
                head,
                0.0,
                egui::TextFormat::simple(semibold, t.text.color()),
            );
            if !tail.is_empty() {
                job.append(tail, 0.0, egui::TextFormat::simple(body, muted));
            }
            ui.allocate_ui_with_layout(
                egui::vec2(width, 0.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.set_width(width);
                    ui.label(job);
                },
            );
        }
        let bar = match &p.counts {
            Some(counts) if counts.shares().is_some() => {
                progress_segmented(ui, width, p.fraction, counts)
            }
            _ => progress_sized(ui, width, p.fraction, Tone::Accent),
        };
        let row_height = ui
            .painter()
            .layout_no_wrap("0".to_owned(), mono.clone(), muted)
            .size()
            .y;
        let (row, _) = ui.allocate_exact_size(egui::vec2(width, row_height), egui::Sense::hover());
        let put = |ui: &mut egui::Ui, layout: egui::Layout, text: String, font: egui::FontId| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(row).layout(layout), |ui| {
                ui.add(egui::Label::new(
                    egui::RichText::new(text).font(font).color(muted),
                ));
            });
        };
        put(
            ui,
            egui::Layout::left_to_right(egui::Align::Center),
            p.elapsed.map_or_else(String::new, clock),
            mono.clone(),
        );
        // The middle: the percentage in the accent colour and semibold, then the failed and skipped counts that are not
        // zero in `err` and `warn`, all centred on the bar as one line.
        let mut middle = egui::text::LayoutJob::default();
        let small = egui::FontId::monospace(11.0);
        if let Some(percent) = p.percent_words() {
            middle.append(
                &percent,
                0.0,
                egui::TextFormat::simple(
                    egui::FontId::new(11.0, egui::FontFamily::Name(theme::SEMIBOLD.into())),
                    t.accent.color(),
                ),
            );
        }
        if let Some(counts) = &p.counts {
            for (n, word, colour) in [
                (counts.failed, "failed", t.err),
                (counts.skipped, "already there", t.info),
            ] {
                if n > 0 {
                    let gap = if middle.text.is_empty() { 0.0 } else { 8.0 };
                    middle.append(
                        &format!("{n} {word}"),
                        gap,
                        egui::TextFormat::simple(small.clone(), colour.color()),
                    );
                }
            }
        }
        if !middle.text.is_empty() {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .max_rect(row)
                    .layout(egui::Layout::top_down(egui::Align::Center)),
                |ui| {
                    ui.add(egui::Label::new(middle));
                },
            );
        }
        // With nothing left to do there is nothing to estimate.
        let words = match p.left {
            Left::Over => "over".to_owned(),
            Left::Estimating if p.fraction.is_some_and(|f| f >= 1.0) => String::new(),
            other => other.words(),
        };
        put(
            ui,
            egui::Layout::right_to_left(egui::Align::Center),
            words,
            mono,
        );
        bar
    })
    .inner
}

/// [`job_progress`] for a job whose time the service reckons: the time spent and the time left come from the one
/// estimate (`started_ms` and `finish_ms`, Unix milliseconds) every part of the window shows, so the widget keeps no
/// clock and no smoother of its own and two widgets of one job say the same figures. A repaint is asked each quarter
/// second so the times tick.
pub fn job_progress_at(
    ui: &mut egui::Ui,
    fraction: Option<f32>,
    step: &str,
    estimate: Option<raul_ui_service::stability::Estimate>,
) -> egui::Response {
    use raul_ui_model::progress::{JobProgress, Left};
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(250));
    let (elapsed, left) = match estimate.map(|e| e.at(now_ms)) {
        Some((spent, Some(left))) => (Some(spent), Left::Seconds(left)),
        Some((spent, None)) => (Some(spent), Left::Over),
        None => (None, Left::Estimating),
    };
    job_progress(
        ui,
        &JobProgress {
            fraction,
            elapsed,
            left,
            step: step.to_owned(),
            counts: None,
        },
    )
}

/// What a job's widget remembers between frames: when it was first drawn, when it was last drawn and its smoothed
/// estimate.
#[derive(Clone, Copy)]
struct JobClock {
    start: f64,
    seen: f64,
    eta: raul_ui_model::progress::Smoother,
}

/// A frame gap longer than this means the job's widget was away (another page, or a new job under the same key), so
/// its clock starts again.
const JOB_CLOCK_GAP: f64 = 3.0;

/// [`job_progress`] for a job that does not keep its own time: the widget times it from the first frame it is drawn
/// under `key`, smooths the estimate (a `left_hint` in seconds, when the job names one, feeds it too) and asks for a
/// repaint each quarter second so the times tick. `fraction` is `None` for a job of unknown length, which shows the
/// indeterminate bar and "estimating".
pub fn job_progress_timed(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    fraction: Option<f32>,
    step: &str,
    left_hint: Option<f64>,
) -> egui::Response {
    job_progress_timed_counted(ui, key, fraction, step, left_hint, None)
}

/// [`job_progress_timed`] for a run that counts its items: the bar fills from the left with the failed items (`err`),
/// then the files already there (`info`), then the done (`accent`), each in proportion to the total, and the row under the bar
/// names the failed and skipped counts that are not zero. Without `counts` it is the plain bar.
pub fn job_progress_timed_counted(
    ui: &mut egui::Ui,
    key: impl std::hash::Hash + std::fmt::Debug,
    fraction: Option<f32>,
    step: &str,
    left_hint: Option<f64>,
    counts: Option<raul_ui_model::progress::Counts>,
) -> egui::Response {
    let id = ui.scope_id().with(("job-clock", key));
    timed(
        ui,
        id,
        Some(JOB_CLOCK_GAP),
        fraction,
        step,
        left_hint,
        counts,
    )
}

/// [`job_progress_timed`] for a run that has an identity of its own (`run`, unique for each run): its clock belongs to
/// the run, not to where the widget sits in the page, so it counts from the run's first frame to its end however the
/// widgets around it come and go, and however long another page was open meanwhile.
pub fn job_progress_of_run(
    ui: &mut egui::Ui,
    run: u64,
    fraction: Option<f32>,
    step: &str,
    left_hint: Option<f64>,
) -> egui::Response {
    job_progress_of_run_counted(ui, run, fraction, step, left_hint, None)
}

/// [`job_progress_of_run`] for a run that counts its items: see [`job_progress_timed_counted`].
pub fn job_progress_of_run_counted(
    ui: &mut egui::Ui,
    run: u64,
    fraction: Option<f32>,
    step: &str,
    left_hint: Option<f64>,
    counts: Option<raul_ui_model::progress::Counts>,
) -> egui::Response {
    let id = egui::Id::unique(("job-clock-run", run));
    timed(ui, id, None, fraction, step, left_hint, counts)
}

fn timed(
    ui: &mut egui::Ui,
    id: egui::Id,
    gap: Option<f64>,
    fraction: Option<f32>,
    step: &str,
    left_hint: Option<f64>,
    counts: Option<raul_ui_model::progress::Counts>,
) -> egui::Response {
    let now = ui.input(|i| i.time);
    let mut clock = ui
        .data(|d| d.get_temp::<JobClock>(id))
        .filter(|c| gap.is_none_or(|gap| now - c.seen <= gap))
        .unwrap_or(JobClock {
            start: now,
            seen: now,
            eta: raul_ui_model::progress::Smoother::new(),
        });
    let elapsed = (now - clock.start).max(0.0);
    clock.seen = now;
    clock.eta.observe(elapsed, fraction);
    if let Some(left) = left_hint {
        clock.eta.observe_left(elapsed, left);
    }
    ui.data_mut(|d| d.insert_temp(id, clock));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(250));
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    let shown = raul_ui_model::progress::JobProgress {
        fraction,
        elapsed: Some(elapsed as u64),
        left: clock.eta.left(elapsed),
        step: step.to_owned(),
        counts,
    };
    job_progress(ui, &shown)
}

/// A switch (`.sw`): a 44 x 24 pill track, `accent` when on and `ctl` when off, with a round knob at its
/// right end when on and its left when off. A click flips `on`; the returned response reports `changed`.
/// `label` names it for screen readers.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, label: &str) -> egui::Response {
    switch_mixed(ui, on, false, label)
}

/// A [`switch`] with the demo's mixed state (`aria-checked="mixed"`): `mixed` shows a tinted track with the knob
/// in the middle, for a group whose members are some on and some off. A click flips `on` (turning a mixed group
/// all on, as `on` is false then).
pub fn switch_mixed(ui: &mut egui::Ui, on: &mut bool, mixed: bool, label: &str) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(sizes::SWITCH_WIDTH, sizes::SWITCH_HEIGHT),
        egui::Sense::click(),
    );
    let mut response = hand(response);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let value = *on;
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, enabled, value, label));
    let under = t.raise.color();
    let dim = |c: egui::Color32| dimmed(under, c, enabled);
    let radius = sizes::SWITCH_HEIGHT / 2.0;
    let track = if value { t.accent } else { t.ctl };
    if mixed && !value {
        let tint = Color32::from_rgba_unmultiplied(
            t.accent.0,
            t.accent.1,
            t.accent.2,
            sizes::MIXED_TRACK_ALPHA,
        );
        ui.painter().rect_filled(rect, radius, dim(tint));
        ui.painter().rect_stroke(
            rect,
            radius,
            egui::Stroke::new(1.0, dim(t.accent.color())),
            egui::StrokeKind::Inside,
        );
    } else {
        ui.painter().rect_filled(rect, radius, dim(track.color()));
    }
    hc_border(display, ui.painter(), rect, radius);
    let knob_r = radius - sizes::SWITCH_KNOB_GAP;
    let x = if mixed && !value {
        rect.center().x
    } else if value {
        rect.right() - radius
    } else {
        rect.left() + radius
    };
    let knob = if mixed && !value {
        t.accent
    } else if value {
        t.on_accent
    } else {
        t.text
    };
    ui.painter()
        .circle_filled(egui::pos2(x, rect.center().y), knob_r, dim(knob.color()));
    response
}

/// Draws the dashed 1 px outline of `rect` (the demo's `.rec` border, "1px dashed" at 55 % of `colour`), with corners
/// rounded by `radius`. Call it after the block is drawn, so its fill does not cover the dashes; `rect` is the block
/// without its outer margin.
pub fn dashed_outline(ui: &egui::Ui, rect: egui::Rect, radius: f32, colour: Color32) {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let rect = rect.shrink(0.5);
    let mut points = Vec::new();
    for (centre, from) in [
        (egui::pos2(rect.right() - r, rect.top() + r), -90.0_f32),
        (egui::pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (egui::pos2(rect.left() + r, rect.bottom() - r), 90.0),
        (egui::pos2(rect.left() + r, rect.top() + r), 180.0),
    ] {
        for i in 0..=6_u8 {
            let a = (from + 15.0 * f32::from(i)).to_radians();
            points.push(centre + egui::vec2(a.cos(), a.sin()) * r);
        }
    }
    points.push(points[0]);
    let stroke = egui::Stroke::new(1.0, colour.gamma_multiply(0.55));
    let shapes = egui::Shape::dashed_line(&points, stroke, 5.0, 4.0);
    ui.painter().add(egui::Shape::Vec(shapes));
}

/// A tick box (`.cb`): a 22 point square with a 1.5 `ctl` border and radius 7, filled with the accent and ticked
/// while on. A click flips `on`; the response reports `changed`. `label` names it for screen readers.
pub fn checkbox(ui: &mut egui::Ui, on: &mut bool, label: &str) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(sizes::CHECKBOX, sizes::CHECKBOX),
        egui::Sense::click(),
    );
    let mut response = hand(response);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let value = *on;
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, value, label));
    let under = t.raise.color();
    let dim = |c: egui::Color32| dimmed(under, c, enabled);
    if value {
        ui.painter()
            .rect_filled(rect, sizes::CHECKBOX_RADIUS, dim(t.accent.color()));
        icons::paint(
            ui.painter(),
            egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0)),
            Icon::Check,
            dim(t.on_accent.color()),
        );
    } else {
        ui.painter().rect_stroke(
            rect.shrink(0.75),
            sizes::CHECKBOX_RADIUS,
            egui::Stroke::new(1.5, dim(t.ctl.color())),
            egui::StrokeKind::Inside,
        );
    }
    response
}

/// A foldable row (`.mrow`): a 48 px header whose content the caller lays out left to right, over a `raise2` fill
/// that turns `hover` when hovered and `sel` while `open`, and below the header the `body` while `open`, inside
/// the same fill.
///
/// The whole header is one click target (product rule 9): the returned response is the header's, so a click on
/// it folds the row, while a nested control in `header` keeps its own action. The row is named `label` for
/// assistive technology, so the header should paint that text itself instead of adding a second node for it.
pub fn fold_row(
    ui: &mut egui::Ui,
    label: &str,
    open: bool,
    header: impl FnOnce(&mut egui::Ui),
    body: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let width = ui.available_width();
    let background = ui.painter().add(egui::Shape::Noop);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, sizes::ROW_MIN_HEIGHT),
        egui::Sense::click(),
    );
    let response = hand(response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, label));
    let inner = egui::Rect::from_min_max(
        egui::pos2(rect.left() + sizes::ROW_PADDING_X, rect.top()),
        egui::pos2(rect.right() - sizes::ROW_PADDING_X, rect.bottom()),
    );
    let mut header_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    header(&mut header_ui);
    let mut whole = rect;
    if open {
        let framed = egui::Frame::new()
            .inner_margin(egui::Margin {
                left: pts(sizes::ROW_PADDING_X),
                right: pts(sizes::ROW_PADDING_X),
                top: 0,
                bottom: pts(sizes::ROW_PADDING_X),
            })
            .show(ui, |ui| {
                // Content that cannot shrink must not widen the rows after this one.
                let room = ui.available_width();
                ui.set_width(room);
                ui.set_max_width(room);
                body(ui);
            });
        whole = whole.union(framed.response.rect);
    }
    let fill = if open {
        t.sel.color()
    } else if response.hovered() {
        t.hover.color()
    } else {
        t.raise2.color()
    };
    ui.painter().set(
        background,
        egui::epaint::RectShape::filled(whole, sizes::ROW_RADIUS, fill),
    );
    hc_border(display, ui.painter(), whole, f32::from(sizes::ROW_RADIUS));
    response
}

/// A segmented control (`.segc`): the `labels` as one `raise2` pill, the `selected` one filled with the accent.
/// Returns the index clicked this frame.
pub fn segmented(ui: &mut egui::Ui, labels: &[String], selected: usize) -> Option<usize> {
    segmented_with(ui, labels, selected, &[])
}

/// [`segmented`] with some of its choices disabled: `disabled[i]` true greys choice `i` and it cannot be clicked.
pub fn segmented_with(
    ui: &mut egui::Ui,
    labels: &[String],
    selected: usize,
    disabled: &[bool],
) -> Option<usize> {
    const INSET: f32 = 4.0;
    const PADDING_X: f32 = 16.0;
    const MIN_PADDING_X: f32 = 8.0;
    let display = theme::display(ui.ctx());
    let t = display.tokens();
    let galleys: Vec<_> = labels
        .iter()
        .map(|l| {
            ui.painter().layout_no_wrap(
                l.clone(),
                semibold(theme::base(ui.ctx())),
                egui::Color32::PLACEHOLDER,
            )
        })
        .collect();
    let height = sizes::SMALL_BUTTON_HEIGHT + 2.0 * INSET;
    // A narrow window squeezes the padding (down to MIN_PADDING_X) before the pill leaves the window.
    let text: f32 = galleys.iter().map(|g| g.size().x).sum();
    let room = ui.available_width() - 2.0 * INSET - text;
    let count = f32::from(u16::try_from(galleys.len().max(1)).unwrap_or(u16::MAX));
    let padding_x = (room / (2.0 * count)).clamp(MIN_PADDING_X, PADDING_X);
    let total: f32 = text + 2.0 * padding_x * count + 2.0 * INSET;
    let (rect, whole) = ui.allocate_exact_size(egui::vec2(total, height), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, height / 2.0, t.raise2.color());
    hc_border(display, ui.painter(), rect, height / 2.0);
    let mut x = rect.left() + INSET;
    let mut clicked = None;
    for (i, galley) in galleys.into_iter().enumerate() {
        let size = egui::vec2(
            galley.size().x + 2.0 * padding_x,
            sizes::SMALL_BUTTON_HEIGHT,
        );
        let cell = egui::Rect::from_min_size(egui::pos2(x, rect.top() + INSET), size);
        x += size.x;
        let off = disabled.get(i).copied().unwrap_or(false);
        let sense = if off {
            egui::Sense::hover()
        } else {
            egui::Sense::click()
        };
        let response = ui.interact(cell, whole.id.with(i), sense);
        let response = hand(response);
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, !off, i == selected, &labels[i])
        });
        let on = i == selected;
        if on {
            ui.painter()
                .rect_filled(cell, cell.height() / 2.0, t.accent.color());
        }
        let colour = if off {
            t.muted.color().gamma_multiply(0.5)
        } else if on {
            t.on_accent.color()
        } else if response.hovered() {
            t.text.color()
        } else {
            t.muted.color()
        };
        ui.painter().galley(
            egui::pos2(
                cell.center().x - galley.size().x / 2.0,
                cell.center().y - galley.size().y / 2.0,
            ),
            galley,
            colour,
        );
        if response.clicked() && !off {
            clicked = Some(i);
        }
    }
    clicked
}

/// The floating action bar (`.abar`, product rule 7 and 8): a 48 high `raise2` pill anchored 20 from the right
/// and 14 from the bottom of `area` (the content area), with the shadow of section 4. `add` draws its buttons
/// right to left, so the primary button comes first; they are 36 high with a 6 gap. Buttons that do not fit the
/// width go on a row below, and the bar grows upwards. The bar draws only when `add` drew something, and floats over
/// the content: no strip is reserved.
pub fn action_bar(
    ui: &mut egui::Ui,
    area: egui::Rect,
    t: &theme::Tokens,
    add: impl FnOnce(&mut egui::Ui),
) -> Option<egui::Rect> {
    let max_width = (area.width() - 2.0 * crate::layout::ABAR_RIGHT).clamp(0.0, 760.0);
    // The rows grow downwards from the top, so the top is worked out from the height of the last frame and
    // corrected on the next one when the height changes.
    let height_id = egui::Id::unique("action-bar-height");
    let height = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(height_id))
        .unwrap_or(sizes::ACTION_BAR_HEIGHT);
    let rect = egui::Rect::from_min_size(
        egui::pos2(
            area.right() - crate::layout::ABAR_RIGHT - max_width,
            area.bottom() - crate::layout::ABAR_BOTTOM - height,
        ),
        egui::vec2(max_width, sizes::ACTION_BAR_HEIGHT),
    );
    let mut bar = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true)),
    );
    let display = theme::display(ui.ctx());
    let border = if display.high_contrast {
        egui::Stroke::new(sizes::HC_STROKE, t.line.color())
    } else {
        egui::Stroke::NONE
    };
    let frame = egui::Frame::new()
        .fill(t.raise2.color())
        .stroke(border)
        .corner_radius(sizes::ACTION_BAR_HEIGHT / 2.0)
        .inner_margin(egui::Margin::same(pts(sizes::ACTION_BAR_PADDING)))
        .shadow(egui::epaint::Shadow {
            offset: [0, 10],
            blur: 30,
            spread: 0,
            color: Color32::from_black_alpha(128),
        });
    let mut prep = frame.begin(&mut bar);
    {
        let inner = &mut prep.content_ui;
        let style = inner.style_mut();
        style.spacing.item_spacing = egui::Vec2::splat(sizes::ACTION_BAR_GAP);
        // A button or a line keeps its words together and moves to the next row whole.
        style.wrap_mode = Some(egui::TextWrapMode::Extend);
        style.spacing.interact_size.y = sizes::ACTION_BAR_BUTTON;
        style.spacing.button_padding = egui::vec2(16.0, 0.0);
        let radius = egui::CornerRadius::same(pts(sizes::ACTION_BAR_BUTTON / 2.0).cast_unsigned());
        let w = &mut style.visuals.widgets;
        for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            state.corner_radius = radius;
            state.bg_stroke = egui::Stroke::NONE;
        }
        w.inactive.weak_bg_fill = Color32::TRANSPARENT;
        w.hovered.weak_bg_fill = t.hover.color();
        w.active.weak_bg_fill = t.hover.color();
        add(inner);
    }
    if prep.content_ui.min_rect().width() > 1.0 {
        let drawn = prep.end(&mut bar).rect;
        if (drawn.height() - height).abs() > 0.5 {
            ui.ctx()
                .data_mut(|d| d.insert_temp(height_id, drawn.height()));
            ui.ctx().request_repaint();
        }
        return Some(drawn);
    }
    None
}

/// Height of the page header row (`.phdr`): the icon tile's size.
pub const HEADER_HEIGHT: f32 = 48.0;

/// What a page header shows (`.phdr`): the page's icon tile, its title and sub line, and at the right an optional
/// status pill and the profile chip.
#[derive(Debug, Clone, Copy)]
pub struct PageHeader<'a> {
    /// The page whose icon the tile draws.
    pub page: PageId,
    /// An icon for the tile instead of the page's own (the TTW flow has one).
    pub icon: Option<Icon>,
    /// The sub line as parts with a tone of their own (the demo's orange counts); when there are none, `sub` is
    /// the line.
    pub parts: &'a [SubPart<'a>],
    /// The title.
    pub title: &'a str,
    /// The muted sub line after the title.
    pub sub: &'a str,
    /// The tone of the status icon drawn before the sub line, when the page has a state worth a mark.
    pub status: Option<Tone>,
    /// A status pill at the right, such as "Not tested yet".
    pub pill: Option<(Tone, &'a str)>,
    /// The active profile's name, when the header carries the profile chip.
    pub profile: Option<&'a str>,
}

/// The user glyph of the profile chip: the demo's `user` icon, `16` points across, centred in `rect`.
pub(crate) fn user_icon(p: &egui::Painter, rect: egui::Rect, colour: Color32) {
    icons::paint(
        p,
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        Icon::User,
        colour,
    );
}

/// The demo's icon of a profile-menu action: a plus, two sheets, a pencil, a bin, or the user of a profile.
pub(crate) fn action_icon_of(action: &raul_ui_model::profiles::ProfileAction) -> Icon {
    use raul_ui_model::profiles::ProfileAction as A;
    match action {
        A::New => Icon::Plus,
        A::Duplicate => Icon::Dup,
        A::Rename => Icon::Edit,
        A::Delete => Icon::Trash,
        A::Switch(_) => Icon::User,
    }
}

/// The glyph of a profile-menu action, `16` points across, centred in `rect`.
pub(crate) fn action_icon(
    p: &egui::Painter,
    rect: egui::Rect,
    action: &raul_ui_model::profiles::ProfileAction,
    colour: Color32,
) {
    icons::paint(
        p,
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        action_icon_of(action),
        colour,
    );
}

/// A downward chevron: the demo's `chevd` at 14, centred in `rect`.
fn chevron_down(p: &egui::Painter, rect: egui::Rect, colour: Color32) {
    icons::paint(
        p,
        egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0)),
        Icon::Chevd,
        colour,
    );
}

/// The profile chip (`.tchip` in the top bar, `.ppill` in a page header): a user glyph, the muted word "Profile",
/// the profile's name and a chevron. `filled` draws the header's resting `raise2` fill; the top bar's chip only
/// fills on hover. The caller opens the profile menu from the returned response.
pub fn profile_chip(ui: &mut egui::Ui, label: &str, name: &str, filled: bool) -> egui::Response {
    let t = theme::display(ui.ctx()).tokens();
    let base = theme::base(ui.ctx());
    let mut job = egui::text::LayoutJob::default();
    job.append(
        label,
        0.0,
        egui::TextFormat::simple(egui::FontId::proportional(base), t.muted.color()),
    );
    job.append(
        name,
        7.0,
        egui::TextFormat::simple(semibold(base), t.text.color()),
    );
    let galley = ui.painter().layout_job(job);
    let height = if filled { 32.0 } else { 36.0 };
    let width = 12.0 + 16.0 + 6.0 + galley.size().x + 6.0 + 14.0 + 10.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let response = hand(response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, false, format!("{label} {name}"))
    });
    let p = ui.painter();
    if filled {
        let fill = if response.hovered() {
            t.hover
        } else {
            t.raise2
        };
        p.rect_filled(rect, height / 2.0, fill.color());
    } else if response.hovered() || response.has_focus() {
        p.rect_filled(rect, 10.0, t.raise2.color());
    }
    user_icon(
        p,
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 12.0 + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        t.muted.color(),
    );
    let text_x = rect.left() + 12.0 + 16.0 + 6.0;
    let text_size = galley.size();
    p.galley(
        egui::pos2(text_x, rect.center().y - text_size.y / 2.0),
        galley,
        t.muted.color(),
    );
    chevron_down(
        p,
        egui::Rect::from_center_size(
            egui::pos2(rect.right() - 10.0 - 7.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        ),
        t.muted.color(),
    );
    response
}

/// The small info mark after a title (the demo's `info` glyph, 16 points): a ringed "i" in the muted colour whose
/// hover text says what the title means.
fn info_mark(ui: &mut egui::Ui, hint: &str) -> egui::Response {
    let t = theme::display(ui.ctx()).tokens();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, hint));
    icons::paint(ui.painter(), rect, Icon::Info, t.muted.color());
    response.on_hover_text(hint)
}

/// The turn of a spinner now, in radians: one turn a second, or none with reduced motion (the demo's `.spin`
/// falls back to a pulse there). Asks for the repaints that keep it turning.
pub fn spin_angle(ui: &egui::Ui) -> f32 {
    if theme::display(ui.ctx())
        .motion()
        .indeterminate_park
        .is_some()
    {
        return 0.0;
    }
    ui.ctx().request_repaint();
    #[allow(clippy::cast_possible_truncation)]
    let turns = ui.input(|i| i.time).fract() as f32;
    turns * std::f32::consts::TAU
}

/// The demo's icon for a status tone (`ST` in `core.js`): a tick in a circle for good, a triangle for a warning,
/// a circled cross for a failure, a circled "i" for news, a circle with a dash for off, and the turning arc for
/// work in progress.
pub fn tone_icon(tone: Tone) -> Icon {
    match tone {
        Tone::Ok => Icon::Ok,
        Tone::Warn => Icon::Warn,
        Tone::Err => Icon::Err,
        Tone::Info => Icon::Info,
        Tone::Accent => Icon::Refresh,
        Tone::Neutral => Icon::Off,
    }
}

/// Paints the status icon of `tone` filling `rect`, turning for work in progress.
pub fn paint_tone_icon(ui: &egui::Ui, rect: egui::Rect, tone: Tone) {
    let t = theme::display(ui.ctx()).tokens();
    let angle = if tone == Tone::Accent {
        spin_angle(ui)
    } else {
        0.0
    };
    icons::paint_turned(
        ui.painter(),
        rect,
        tone_icon(tone),
        tone_colour(t, tone).color(),
        angle,
    );
}

/// The status icon before a header's state line (`stt`): the demo's icon for the tone, drawn in the tone.
pub fn status_icon(ui: &mut egui::Ui, tone: Tone) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
    paint_tone_icon(ui, rect, tone);
    response
}

/// Plain status text (`.stt`): the tone's icon at the left of the words in the tone's colour, with no pill.
pub fn status_text(ui: &mut egui::Ui, tone: Tone, text: &str) -> egui::Response {
    let t = theme::display(ui.ctx()).tokens();
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        semibold(theme::base(ui.ctx())),
        tone_colour(t, tone).color(),
    );
    let width = 16.0 + 6.0 + galley.size().x;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, galley.size().y.max(16.0)),
        egui::Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    paint_tone_icon(
        ui,
        egui::Rect::from_center_size(
            egui::pos2(rect.left() + 8.0, rect.center().y),
            egui::vec2(16.0, 16.0),
        ),
        tone,
    );
    ui.painter().galley(
        egui::pos2(rect.left() + 22.0, rect.center().y - galley.size().y / 2.0),
        galley,
        tone_colour(t, tone).color(),
    );
    response
}

/// One part of a header's sub line: its text and, when it is not the plain muted colour, its tone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubPart<'a> {
    /// The words.
    pub text: &'a str,
    /// The tone of the words; `None` is muted.
    pub tone: Option<Tone>,
}

/// A page's header (`.phdr`): the icon tile, the title, the muted sub line, and at the right the status pill and the
/// profile chip. Returns the chip's response when the header carries one, so the caller can open the profile menu.
pub fn page_header(ui: &mut egui::Ui, header: &PageHeader<'_>) -> Option<egui::Response> {
    let t = theme::display(ui.ctx()).tokens();
    let width = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(width, HEADER_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let (tile, _) = ui.allocate_exact_size(
                egui::vec2(HEADER_HEIGHT, HEADER_HEIGHT),
                egui::Sense::hover(),
            );
            ui.painter().rect_filled(tile, 14.0, t.raise2.color());
            let glyph = egui::Rect::from_center_size(tile.center(), egui::vec2(26.0, 26.0));
            match header.icon {
                Some(icon) => icons::paint(ui.painter(), glyph, icon, t.accent.color()),
                None => crate::shell::nav_icon(ui.painter(), glyph, header.page, t.accent.color()),
            }
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let chip = header
                    .profile
                    .map(|name| profile_chip(ui, crate::catalogue::PROFILE, name, true));
                if let Some((tone, text)) = header.pill {
                    // The demo's stable and untested chips carry a shield and a triangle.
                    let icon = match tone {
                        Tone::Ok => Some(Icon::Shield),
                        Tone::Warn => Some(Icon::Warn),
                        _ => None,
                    };
                    tag_icon(ui, tone, icon, text);
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    // A narrow window shortens the title rather than push the page past its edge.
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(header.title)
                                .text_style(theme::title_style())
                                .size(
                                    theme::base(ui.ctx())
                                        * crate::layout::REM
                                        * crate::layout::PAGE_TITLE_REM,
                                ),
                        )
                        .truncate(),
                    );
                    if header.page == PageId::Lod && header.title == crate::catalogue::PAGE_LOD {
                        info_mark(ui, crate::catalogue::LOD_HINT);
                    }
                    if let Some(tone) = header.status {
                        status_icon(ui, tone);
                    }
                    let sub_colour = header.status.map_or(t.muted, |tone| tone_colour(t, tone));
                    if header.parts.is_empty() {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(header.sub).color(sub_colour.color()),
                            )
                            .truncate(),
                        );
                    } else {
                        sub_parts(ui, t, header.parts);
                    }
                });
                chip
            })
            .inner
        },
    )
    .inner
}

/// The parts of a sub line one after the other, each in its tone, joined by a muted dot.
fn sub_parts(ui: &mut egui::Ui, t: theme::Tokens, parts: &[SubPart<'_>]) {
    ui.spacing_mut().item_spacing.x = 4.0;
    let height = ui.text_style_height(&egui::TextStyle::Body);
    for (i, part) in parts.iter().enumerate() {
        // Each part takes the room left beside the ones before it, so none goes past the header: a part that finds
        // less than a few points left is not drawn, as the parts after it are not either.
        if ui.available_width() < 8.0 {
            break;
        }
        if i > 0 {
            ui.label(egui::RichText::new("·").color(t.muted.color()));
        }
        let colour = part.tone.map_or(t.muted, |tone| tone_colour(t, tone));
        // The part takes its own text's width, bounded by the room left: a part that fits is shown whole, and only one
        // wider than the room is cut with an ellipsis.
        let room = ui.available_width().max(0.0);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let wanted = ui
            .painter()
            .layout_no_wrap(part.text.to_owned(), font, colour.color())
            .size()
            .x;
        ui.add_sized(
            egui::vec2(wanted.min(room), height),
            egui::Label::new(egui::RichText::new(part.text).color(colour.color())).truncate(),
        );
    }
}

/// The height of a text field (`.inp`: `height: 40px`).
pub const FIELD_HEIGHT: f32 = 40.0;
/// The corner radius of a text field (`.inp`: `border-radius: 12px`).
pub const FIELD_RADIUS: u8 = 12;
/// The horizontal padding of a text field's text (`.inp`: `padding: 0 12px`).
pub const FIELD_PADDING_X: f32 = 12.0;

/// Where a [`TextField`] was drawn last frame, in screen points: the box and the laid-out text (hint or value). Kept in
/// the context under the field's id, so a test can check that the text sits centred in its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldGeometry {
    /// The box the field fills.
    pub field: egui::Rect,
    /// The text, or the hint when the field is empty.
    pub text: egui::Rect,
}

/// How a [`TextField`] sets its text: the body font, the monospace font, or the monospace font aligned to its end.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Text,
    Monospace,
    Path,
}

/// The one single-line text field of the app, drawn as the demo's `.inp`: a [`FIELD_HEIGHT`] box on the `sunk` fill,
/// [`FIELD_RADIUS`] corners, [`FIELD_PADDING_X`] of padding, and no border or focus ring (the caret is the only focus
/// sign). The text and the hint are centred vertically in the box, so every field in the app sits the same way.
pub struct TextField<'a> {
    text: &'a mut String,
    hint: &'a str,
    width: Option<f32>,
    face: Face,
    password: bool,
    char_limit: usize,
    enabled: bool,
    id: Option<egui::Id>,
}

impl<'a> TextField<'a> {
    /// A field editing `text`, showing `hint` while it is empty. It fills the available width unless [`Self::width`]
    /// says otherwise.
    pub fn new(text: &'a mut String, hint: &'a str) -> Self {
        Self {
            text,
            hint,
            width: None,
            face: Face::Text,
            password: false,
            char_limit: usize::MAX,
            enabled: true,
            id: None,
        }
    }

    /// A fixed width in points, instead of the available width.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The text in the monospace font (paths, keys).
    #[must_use]
    pub fn monospace(mut self) -> Self {
        self.face = Face::Monospace;
        self
    }

    /// A path: monospace, and aligned to its end, so the end of a long path stays visible (the demo's path fields).
    #[must_use]
    pub fn path(mut self) -> Self {
        self.face = Face::Path;
        self
    }

    /// A masked field: the text is typed but never drawn back.
    #[must_use]
    pub fn password(mut self) -> Self {
        self.password = true;
        self
    }

    /// The most characters the field takes.
    #[must_use]
    pub fn char_limit(mut self, limit: usize) -> Self {
        self.char_limit = limit;
        self
    }

    /// Off when `on` is false: the text is shown but cannot be edited.
    #[must_use]
    pub fn enabled(mut self, on: bool) -> Self {
        self.enabled = on;
        self
    }

    /// A fixed id for the field, so a test can find its [`FieldGeometry`]. Without one the id comes from the layout.
    #[must_use]
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Draws the field and returns its response, which carries focus, changes and Enter like any `TextEdit`.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let fill = theme::display(ui.ctx()).tokens().sunk.color();
        let width = self.width.unwrap_or_else(|| ui.available_width());
        let Self {
            text,
            hint,
            face,
            password,
            char_limit,
            enabled,
            id,
            ..
        } = self;
        let shown = egui::Frame::new()
            .fill(fill)
            .corner_radius(FIELD_RADIUS)
            // The padding is the frame's: a `TextEdit` without a frame of its own ignores its margin.
            .inner_margin(egui::Margin::symmetric(pts(FIELD_PADDING_X), 0))
            .show(ui, |ui| {
                ui.add_enabled_ui(enabled, |ui| {
                    let id = id.unwrap_or_else(|| ui.next_auto_id());
                    let font = (face != Face::Text)
                        .then(|| egui::TextStyle::Monospace.resolve(ui.style()));
                    // A path that does not fit shows its end, which is what tells paths apart: the start is
                    // elided while the field is not being edited (the demo's `.pth`, `direction: rtl`).
                    let mut elided = String::new();
                    let tail = face == Face::Path
                        && !ui.memory(|m| m.has_focus(id))
                        && match &font {
                            Some(f) => {
                                elide_start(ui, text, f, width - 2.0 * FIELD_PADDING_X, &mut elided)
                            }
                            None => false,
                        };
                    let mut edit =
                        egui::TextEdit::singleline(if tail { &mut elided } else { &mut *text })
                            .id(id)
                            .hint_text(hint)
                            .char_limit(char_limit)
                            .password(password);
                    if let Some(f) = font {
                        edit = edit.font(f);
                    }
                    centred_edit(edit, FIELD_HEIGHT)
                        .margin(egui::Margin::ZERO)
                        .desired_width((width - 2.0 * FIELD_PADDING_X).max(0.0))
                        .show(ui)
                })
                .inner
            });
        let framed = shown.response.rect;
        let shown = shown.inner;
        let galley_text = shown.galley.rect.translate(shown.galley_pos.to_vec2());
        let response = shown.response.response;
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                response.id,
                FieldGeometry {
                    field: framed,
                    text: galley_text,
                },
            );
        });
        response
    }
}

/// Cuts the start of `text` so that its end fits `room` points in `font` (one monospace character is as wide as
/// any other), leaving an ellipsis in front. Returns whether it cut, with the shown text in `out`.
fn elide_start(
    ui: &egui::Ui,
    text: &str,
    font: &egui::FontId,
    room: f32,
    out: &mut String,
) -> bool {
    let w = ui
        .painter()
        .layout_no_wrap("0".to_owned(), font.clone(), egui::Color32::WHITE)
        .size()
        .x;
    let count = text.chars().count();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let fit = (room.max(0.0) / w.max(1.0)).floor() as usize;
    if w <= 0.0 || count <= fit {
        return false;
    }
    // One column is the ellipsis; one more is spare, as the ellipsis may come from a wider font.
    let keep = fit.saturating_sub(2);
    out.push('\u{2026}');
    out.extend(text.chars().skip(count - keep));
    true
}

/// Lays a single-line `edit` out the way the field and the search bars need it: no frame of its own, its text
/// centred vertically in a `height` tall box, and the box as tall as `height`. The caller paints whatever frame the
/// box sits in.
pub fn centred_edit(edit: egui::TextEdit<'_>, height: f32) -> egui::TextEdit<'_> {
    edit.frame(egui::Frame::NONE)
        .align(egui::Align2::LEFT_CENTER)
        .min_size(egui::vec2(0.0, height))
}

#[cfg(test)]
mod tests {

    /// Draws the clock of run 7 for one frame at `time`, with `above` widgets before it so the auto ids shift, and
    /// returns the start of the clock.
    fn clock_frame(ctx: &egui::Context, time: f64, above: usize) -> f64 {
        let input = egui::RawInput {
            time: Some(time),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            for n in 0..above {
                ui.label(format!("above {n}"));
            }
            ui.scope(|ui| {
                let _ = super::job_progress_of_run(ui, 7, None, "", None);
            });
        });
        output.textures_delta.clear();
        let id = egui::Id::unique(("job-clock-run", 7_u64));
        ctx.data(|d| d.get_temp::<super::JobClock>(id))
            .unwrap()
            .start
    }

    #[test]
    fn the_clock_of_a_run_keeps_its_start_when_widgets_above_it_come_and_go_and_when_it_is_away_for_long()
     {
        let ctx = egui::Context::default();
        let start = clock_frame(&ctx, 10.0, 0);
        // A widget above it appears and disappears, which shifts the ids of what follows.
        for (frame, above) in [1, 2, 0, 3, 0, 1].into_iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let now = 10.0 + 0.25 * (frame as f64 + 1.0);
            assert!(
                (clock_frame(&ctx, now, above) - start).abs() < 1e-9,
                "frame {frame}"
            );
        }
        // Another page is open for ten seconds of the clock's time (the card is not drawn), and the run is shown again.
        assert!(
            (clock_frame(&ctx, 22.0, 0) - start).abs() < 1e-9,
            "after the page was away"
        );
        assert!((clock_frame(&ctx, 22.25, 2) - start).abs() < 1e-9);
    }

    #[test]
    fn the_indeterminate_block_slides_in_from_the_left_and_out_past_the_right_without_a_jump() {
        let (left, width, block) = (10.0, 200.0, 60.0);
        // It starts wholly before the track and ends at the right edge, wholly past it once clipped.
        assert!((super::slide_left(left, width, block, 0.0) - (left - block)).abs() < 1e-4);
        assert!((super::slide_left(left, width, block, 1.0) - (left + width)).abs() < 1e-4);
        // The end of one pass and the start of the next are both outside the track, so the wrap is not seen.
        let end_visible = (left + width) - super::slide_left(left, width, block, 1.0);
        let start_visible = super::slide_left(left, width, block, 0.0) + block - left;
        assert!(end_visible <= 0.0 && start_visible <= 0.0);
        // In between it moves steadily to the right.
        let mut last = f32::MIN;
        for step in 0..=20 {
            #[allow(clippy::cast_precision_loss)]
            let x = super::slide_left(left, width, block, step as f32 / 20.0);
            assert!(x > last);
            last = x;
        }
    }
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    #[test]
    fn a_dialog_footer_is_one_button_high_and_packs_right() {
        let mut h = Harness::builder()
            .with_size([600.0, 600.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(|ui| {
                dialog_footer(ui, |ui| {
                    button(ui, ButtonKind::Primary, "Go");
                    button(ui, ButtonKind::Quiet, "Back");
                });
                ui.label("below");
            });
        h.run();
        let go = h.get_by_label("Go").rect();
        let back = h.get_by_label("Back").rect();
        let below = h.get_by_label("below").rect();
        assert!(
            go.left() > back.right() - 0.5,
            "the first button is rightmost"
        );
        assert!(go.right() > 580.0 - 16.0, "packed against the right edge");
        assert!(
            below.top() - go.bottom() < 12.0,
            "the footer takes only a button's height"
        );
    }

    /// Runs `windowed` over 300 rows of 40 px in a 400 px scroll area at `offset`; returns the rows drawn and skipped
    /// in the last frame.
    fn windowed_frame(
        offset: &Arc<Mutex<f32>>,
        drawn: &Arc<Mutex<Vec<usize>>>,
        skipped: &Arc<Mutex<Vec<usize>>>,
        forced: Option<usize>,
    ) -> Harness<'static> {
        let (offset, drawn, skipped) = (offset.clone(), drawn.clone(), skipped.clone());
        let rows: Vec<usize> = (0..300).collect();
        Harness::builder()
            .with_size([400.0, 400.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                drawn.lock().unwrap().clear();
                skipped.lock().unwrap().clear();
                egui::ScrollArea::vertical()
                    .vertical_scroll_offset(*offset.lock().unwrap())
                    .show(ui, |ui| {
                        windowed(
                            ui,
                            "rows",
                            &rows,
                            ToString::to_string,
                            |n| Some(*n) == forced,
                            |ui, i, _| {
                                drawn.lock().unwrap().push(i);
                                ui.allocate_exact_size(
                                    egui::vec2(100.0, 40.0 - ui.spacing().item_spacing.y),
                                    egui::Sense::hover(),
                                );
                            },
                            |i, _, _| skipped.lock().unwrap().push(i),
                        );
                    });
            })
    }

    #[test]
    fn a_long_list_draws_only_the_rows_near_the_view_once_measured() {
        let offset = Arc::new(Mutex::new(0.0));
        let drawn = Arc::new(Mutex::new(Vec::new()));
        let skipped = Arc::new(Mutex::new(Vec::new()));
        let mut h = windowed_frame(&offset, &drawn, &skipped, None);
        h.run_steps(2);
        h.run_steps(2);
        let near = drawn.lock().unwrap().clone();
        assert!(
            near.len() < 30,
            "only the rows near the view: {}",
            near.len()
        );
        assert_eq!(near[0], 0);
        assert_eq!(skipped.lock().unwrap().len(), 300 - near.len());
        // Scrolled far down, the rows there are drawn, the first ones are not, and the gaps keep the height.
        *offset.lock().unwrap() = 6000.0;
        h.run_steps(3);
        let there = drawn.lock().unwrap().clone();
        assert!(there.contains(&150), "row 150 is at 6000 px: {there:?}");
        assert!(!there.contains(&0));
        assert!(there.len() < 30);
    }

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn a_long_list_of_uneven_rows_scrolls_to_its_end_and_no_further() {
        // Rows of 20 to 100 px: the gaps stand in for the rows far from the view, and the content height is the
        // height of all the rows, whether it is drawn at the top or after a scroll to the very end.
        let rows: Vec<usize> = (0..300).collect();
        let height_of = |i: usize| 20.0 + (i % 5) as f32 * 20.0;
        let offset = Arc::new(Mutex::new(0.0_f32));
        let seen = Arc::new(Mutex::new((0.0_f32, 0.0_f32)));
        let (o, sn) = (offset.clone(), seen.clone());
        let mut h = Harness::builder()
            .with_size([400.0, 400.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                let out = egui::ScrollArea::vertical()
                    .vertical_scroll_offset(*o.lock().unwrap())
                    .show(ui, |ui| {
                        windowed(
                            ui,
                            "rows",
                            &rows,
                            ToString::to_string,
                            |_| false,
                            |ui, i, _| {
                                ui.allocate_exact_size(
                                    egui::vec2(100.0, height_of(i) - ui.spacing().item_spacing.y),
                                    egui::Sense::hover(),
                                );
                            },
                            |_, _, _| {},
                        );
                    });
                *sn.lock().unwrap() = (out.content_size.y, out.state.clamped_offset().y);
            });
        h.run_steps(3);
        // The last row has no spacing after it.
        let total: f32 = (0..300).map(height_of).sum::<f32>() - 8.0;
        let (at_top, _) = *seen.lock().unwrap();
        assert!((at_top - total).abs() < 0.5, "{at_top} against {total}");
        *offset.lock().unwrap() = 1.0e6;
        h.run_steps(4);
        let (at_end, _) = *seen.lock().unwrap();
        assert!((at_end - total).abs() < 0.5, "{at_end} against {total}");
    }

    #[test]
    fn a_forced_row_is_drawn_even_far_from_the_view() {
        let offset = Arc::new(Mutex::new(0.0));
        let drawn = Arc::new(Mutex::new(Vec::new()));
        let skipped = Arc::new(Mutex::new(Vec::new()));
        let mut h = windowed_frame(&offset, &drawn, &skipped, Some(250));
        h.run_steps(4);
        assert!(drawn.lock().unwrap().contains(&250));
        assert!(!skipped.lock().unwrap().contains(&250));
    }

    /// Reads back what the drawing closure recorded on its last frame.
    fn drawn<T: Copy>(seen: &Arc<Mutex<Option<T>>>) -> T {
        seen.lock().unwrap().expect("the widget was drawn")
    }

    #[test]
    fn a_row_is_at_least_48_high_and_spans_the_available_width() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, f32)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let width = ui.available_width();
                    let row = Row {
                        title: "Scan the mods",
                        sub: Some("12 mods changed"),
                        selected: false,
                    }
                    .show(ui, |_| ());
                    *seen.lock().unwrap() = Some((row.rect, width));
                })
        };
        h.run();
        let (rect, width) = drawn(&seen);
        assert!(
            rect.height() >= sizes::ROW_MIN_HEIGHT,
            "the row is only {:?} high",
            rect.height()
        );
        assert!(
            (rect.width() - width).abs() < 0.5,
            "the row spans {rect:?}, the available width is {width}"
        );
    }

    #[test]
    fn buttons_small_buttons_and_icon_buttons_measure_to_spec() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, egui::Rect, egui::Rect)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let big = button(ui, ButtonKind::Primary, "Update");
                    let small = small_button(ui, ButtonKind::Ghost, "Check again");
                    let icon = icon_button(ui, "✓");
                    *seen.lock().unwrap() = Some((big.rect, small.rect, icon.rect));
                })
        };
        h.run();
        let (big, small, icon) = drawn(&seen);
        assert!(
            (big.height() - sizes::BUTTON_HEIGHT).abs() < 0.5,
            "a button is {:?} high",
            big.height()
        );
        assert!(
            (small.height() - sizes::SMALL_BUTTON_HEIGHT).abs() < 0.5,
            "a small button is {:?} high",
            small.height()
        );
        assert!(
            (icon.width() - sizes::ICON_BUTTON).abs() < 0.5
                && (icon.height() - sizes::ICON_BUTTON).abs() < 0.5,
            "an icon button is {icon:?}"
        );
    }

    #[test]
    fn a_long_path_shows_its_end_and_a_short_one_stays_whole() {
        let long =
            "/Users/player/Games/Steam Library/steamapps/common/Fallout New Vegas".to_owned();
        let short = "/games/fnv".to_owned();
        let seen = Arc::new(Mutex::new(None::<(FieldGeometry, FieldGeometry)>));
        let mut h = {
            let seen = seen.clone();
            let (mut a, mut b) = (long.clone(), short.clone());
            Harness::builder()
                .with_size([400.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let ida = egui::Id::NULL.with("long");
                    let idb = egui::Id::NULL.with("short");
                    TextField::new(&mut a, "")
                        .path()
                        .id(ida)
                        .width(240.0)
                        .show(ui)
                        .accessible_name("Long");
                    TextField::new(&mut b, "")
                        .path()
                        .id(idb)
                        .width(240.0)
                        .show(ui)
                        .accessible_name("Short");
                    let get = |id| ui.ctx().data(|d| d.get_temp::<FieldGeometry>(id)).unwrap();
                    *seen.lock().unwrap() = Some((get(ida), get(idb)));
                })
        };
        h.run_steps(3);
        let (a, b) = drawn(&seen);
        // Both texts sit inside the box with the field padding on each side.
        for g in [a, b] {
            assert!(
                g.text.min.x >= g.field.min.x + FIELD_PADDING_X - 0.5,
                "{g:?}"
            );
            assert!(
                g.text.max.x <= g.field.max.x - FIELD_PADDING_X + 0.5,
                "{g:?}"
            );
        }
        // The long path is cut at its start: the end is shown, with an ellipsis in front.
        let values: Vec<String> = h
            .query_all_by_role(egui::accesskit::Role::TextInput)
            .filter_map(|n| n.accesskit_node().value())
            .collect();
        let cut = &values[0];
        assert!(
            cut.starts_with('\u{2026}') && cut.ends_with("Fallout New Vegas"),
            "{cut}"
        );
        assert!(cut.chars().count() < long.chars().count());
        assert_eq!(values[1], short, "a short path stays whole");
    }

    /// The page and the snackbar of a run draw the one estimate: two widgets given it show the same figures, and
    /// neither has a clock of its own that could make them differ.
    #[test]
    fn two_widgets_of_one_estimate_show_the_same_times() {
        use raul_ui_service::stability::Estimate;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            * 1000;
        // Started a minute ago, ends in a quarter of an hour.
        let e = Estimate {
            started_ms: now - 60_000,
            finish_ms: now + 900_000,
        };
        let mut h = Harness::builder()
            .with_size([900.0, 300.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                job_progress_at(
                    ui,
                    Some(0.1),
                    "Loading cells · 8 of 80 · crashes 0",
                    Some(e),
                );
                job_progress_at(
                    ui,
                    Some(0.1),
                    "Loading cells · 8 of 80 · crashes 0",
                    Some(e),
                );
            });
        h.run();
        for label in ["1:0", "-15:0", "-14:5"] {
            let n = h.query_all_by_label_contains(label).count();
            assert!(n == 0 || n == 2, "{label}: {n} of the two widgets");
        }
        assert_eq!(
            h.query_all_by_label_contains("1:0").count(),
            2,
            "the time spent"
        );
        assert_eq!(
            h.query_all_by_label_contains("-15:0").count()
                + h.query_all_by_label_contains("-14:5").count(),
            2,
            "the time left"
        );
    }

    #[test]
    fn tags_badges_and_progress_bars_measure_to_spec() {
        let seen = Arc::new(Mutex::new(
            None::<(egui::Rect, egui::Rect, egui::Rect, f32)>,
        ));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let width = ui.available_width();
                    let tag = tag(ui, Tone::Ok, "Up to date");
                    let badge = badge(ui, Tone::Info, 3);
                    let bar = progress(ui, Some(0.5));
                    *seen.lock().unwrap() = Some((tag.rect, badge.rect, bar.rect, width));
                })
        };
        h.run();
        let (tag, badge, bar, width) = drawn(&seen);
        assert!(
            (tag.height() - sizes::TAG_HEIGHT).abs() < 0.5,
            "a tag is {:?} high",
            tag.height()
        );
        assert!(
            (badge.height() - sizes::BADGE_HEIGHT).abs() < 0.5
                && badge.width() >= sizes::BADGE_MIN_WIDTH - 0.5,
            "a badge is {badge:?}"
        );
        assert!(
            (bar.height() - sizes::PROGRESS_HEIGHT).abs() < 0.5,
            "a progress bar is {:?} high",
            bar.height()
        );
        assert!(
            (bar.width() - width).abs() < 0.5,
            "the progress bar spans {bar:?}, the available width is {width}"
        );
    }

    /// A harness drawing the shared job progress from `shown`, which a test changes between frames.
    fn job_harness(
        shown: &Arc<Mutex<raul_ui_model::progress::JobProgress>>,
        bar: &Arc<Mutex<Option<egui::Rect>>>,
    ) -> Harness<'static> {
        let shown = shown.clone();
        let bar = bar.clone();
        Harness::builder()
            .with_size([600.0, 200.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                let p = shown.lock().unwrap().clone();
                *bar.lock().unwrap() = Some(job_progress(ui, &p).rect);
            })
    }

    fn job(
        fraction: f32,
        elapsed: u64,
        left: raul_ui_model::progress::Left,
    ) -> raul_ui_model::progress::JobProgress {
        raul_ui_model::progress::JobProgress {
            fraction: Some(fraction),
            elapsed: Some(elapsed),
            left,
            step: "Building distant land · step 2 of 5".to_owned(),
            counts: None,
        }
    }

    #[test]
    fn the_job_progress_centres_the_step_over_a_full_width_bar_with_the_times_under_its_ends() {
        use raul_ui_model::progress::Left;
        let shown = Arc::new(Mutex::new(job(0.49, 87, Left::Seconds(552))));
        let bar = Arc::new(Mutex::new(None));
        let mut h = job_harness(&shown, &bar);
        h.run();
        let bar = drawn(&bar);
        let step = h
            .get_by_label_contains("Building distant land \u{b7} step 2 of 5")
            .rect();
        let elapsed = h.get_by_label("1:27").rect();
        let left = h.get_by_label("-9:12").rect();
        let percent = h.get_by_label_contains("49 %").rect();
        assert!(
            (step.center().x - bar.center().x).abs() <= 1.0,
            "the step {step:?} is centred over the bar {bar:?}"
        );
        assert!(
            step.bottom() <= bar.top() && bar.top() - step.bottom() <= 6.0,
            "the step {step:?} sits close above the bar {bar:?}"
        );
        assert!(
            (elapsed.left() - bar.left()).abs() <= 1.0 && elapsed.top() >= bar.bottom(),
            "the time taken {elapsed:?} is under the left end of the bar {bar:?}"
        );
        assert!(
            (left.right() - bar.right()).abs() <= 1.0 && left.top() >= bar.bottom(),
            "the time left {left:?} is under the right end of the bar {bar:?}"
        );
        assert!(
            percent.top() >= bar.bottom()
                && (percent.center().x - bar.center().x).abs() <= 1.0
                && (percent.center().y - elapsed.center().y).abs() <= 2.0,
            "the percentage {percent:?} is centred under the bar {bar:?}, in the row of the times"
        );
    }

    #[test]
    fn the_segments_of_a_counted_bar_run_red_blue_accent_each_as_wide_as_its_share() {
        let track = egui::Rect::from_min_size(egui::pos2(10.0, 0.0), egui::vec2(400.0, 8.0));
        let counts = raul_ui_model::progress::Counts {
            done: 10,
            skipped: 4,
            failed: 6,
            total: 40,
        };
        let parts = segment_rects(track, &counts);
        let tones: Vec<Tone> = parts.iter().map(|(_, t)| *t).collect();
        assert_eq!(tones, vec![Tone::Err, Tone::Info, Tone::Accent]);
        let widths: Vec<f32> = parts.iter().map(|(r, _)| r.width()).collect();
        for (got, want) in widths.iter().zip([60.0, 40.0, 100.0]) {
            assert!((got - want).abs() <= 0.5, "{widths:?}");
        }
        assert!(
            (parts[0].0.left() - track.left()).abs() <= 0.5,
            "starts at the left end"
        );
        for pair in parts.windows(2) {
            assert!(
                (pair[0].0.right() - pair[1].0.left()).abs() <= 0.5,
                "the segments follow on from each other"
            );
        }
        assert!(
            parts[2].0.right() < track.right(),
            "what is left stays empty track"
        );
        let none = raul_ui_model::progress::Counts {
            done: 5,
            skipped: 0,
            failed: 0,
            total: 10,
        };
        assert_eq!(
            segment_rects(track, &none).len(),
            1,
            "no failed or skipped, no such segments"
        );
        assert_eq!(
            segment_rects(track, &raul_ui_model::progress::Counts::default()).len(),
            0
        );
    }

    #[test]
    fn the_counts_under_the_bar_show_only_when_not_zero_and_sit_with_the_percentage() {
        use raul_ui_model::progress::{Counts, Left};
        let shown = Arc::new(Mutex::new(job(0.5, 30, Left::Seconds(30))));
        let bar = Arc::new(Mutex::new(None));
        let mut h = job_harness(&shown, &bar);
        h.run();
        assert!(h.query_by_label_contains("failed").is_none());
        assert!(h.query_by_label_contains("already there").is_none());
        let mut p = job(0.5, 30, Left::Seconds(30));
        p.counts = Some(Counts {
            done: 10,
            skipped: 0,
            failed: 3,
            total: 20,
        });
        *shown.lock().unwrap() = p.clone();
        h.run();
        assert!(h.query_by_label_contains("3 failed").is_some());
        assert!(
            h.query_by_label_contains("already there").is_none(),
            "a zero count is not shown"
        );
        p.counts = Some(Counts {
            done: 10,
            skipped: 2,
            failed: 3,
            total: 20,
        });
        *shown.lock().unwrap() = p;
        h.run();
        let bar = drawn(&bar);
        let both = h.get_by_label_contains("50 %").rect();
        assert!(h.query_by_label_contains("3 failed").is_some());
        assert!(h.query_by_label_contains("2 already there").is_some());
        assert!(
            both.top() >= bar.bottom() && (both.center().x - bar.center().x).abs() <= 1.0,
            "the percentage and the counts {both:?} are centred under the bar {bar:?}"
        );
    }

    #[test]
    fn the_job_progress_bar_spans_the_content_width_of_its_card() {
        use raul_ui_model::progress::Left;
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, egui::Rect)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let p = job(0.3, 5, Left::Seconds(20));
                    let inner = egui::Frame::new().inner_margin(20.0).show(ui, |ui| {
                        let content = ui.max_rect();
                        (job_progress(ui, &p).rect, content)
                    });
                    *seen.lock().unwrap() = Some(inner.inner);
                })
        };
        h.run();
        let (bar, content) = drawn(&seen);
        assert!(
            (bar.left() - content.left()).abs() <= 1.0
                && (bar.right() - content.right()).abs() <= 1.0,
            "the bar {bar:?} spans the content {content:?}"
        );
    }

    #[test]
    fn the_job_progress_says_estimating_and_taking_longer_never_a_negative_time() {
        use raul_ui_model::progress::Left;
        let shown = Arc::new(Mutex::new(job(0.0, 1, Left::Estimating)));
        let bar = Arc::new(Mutex::new(None));
        let mut h = job_harness(&shown, &bar);
        h.run();
        assert!(h.query_by_label("estimating").is_some());
        *shown.lock().unwrap() = job(0.9, 900, Left::Over);
        h.run();
        assert!(
            h.query_by_label_contains("taking longer than expected")
                .is_some()
        );
        assert!(h.query_by_label_contains("-").is_none());
    }

    #[test]
    fn the_time_left_is_never_negative_when_the_estimate_runs_out() {
        use raul_ui_model::progress::Left;
        let shown = Arc::new(Mutex::new(job(0.86, 3, Left::Seconds(1))));
        let bar = Arc::new(Mutex::new(None));
        let mut h = job_harness(&shown, &bar);
        h.run();
        assert!(h.query_by_label("almost done").is_some());
        assert!(h.query_by_label_contains("-0:0").is_none());
        // Longer than the estimate: the words, no sign.
        *shown.lock().unwrap() = job(0.86, 900, Left::Over);
        h.run();
        assert!(h.query_by_label_contains("-").is_none());
    }

    #[test]
    fn the_time_left_ends_where_the_bar_ends_also_with_the_percentage_and_in_a_narrow_card() {
        use raul_ui_model::progress::Left;
        for (width, left) in [
            (600.0, Left::Seconds(1)),
            (320.0, Left::Seconds(75)),
            (320.0, Left::Over),
        ] {
            let words = if left == Left::Over {
                "over".to_owned()
            } else {
                left.words()
            };
            let seen = Arc::new(Mutex::new(None::<egui::Rect>));
            let shown = seen.clone();
            let mut h = Harness::builder()
                .with_size([width + 40.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    ui.set_width(width);
                    let p = job(0.86, 3, left);
                    *shown.lock().unwrap() = Some(job_progress(ui, &p).rect);
                });
            h.run();
            let bar = drawn(&seen);
            let at = h.get_by_label(&words).rect();
            assert!(
                h.query_by_label_contains("86 %").is_some(),
                "the percentage is shown"
            );
            assert!(
                (at.right() - bar.right()).abs() <= 1.0 && at.top() >= bar.bottom(),
                "{words}: the time left {at:?} ends where the bar {bar:?} does (width {width})"
            );
        }
    }

    #[test]
    fn the_bar_and_the_labels_stay_put_while_the_times_and_the_percentage_change() {
        use raul_ui_model::progress::Left;
        let shown = Arc::new(Mutex::new(job(0.09, 9, Left::Seconds(81))));
        let bar = Arc::new(Mutex::new(None));
        let mut h = job_harness(&shown, &bar);
        h.run();
        let before = (
            drawn(&bar),
            h.get_by_label("0:09").rect(),
            h.get_by_label("-1:21").rect(),
            h.get_by_label_contains("9 %").rect(),
        );
        *shown.lock().unwrap() = job(1.0, 3_599, Left::Seconds(1_000));
        h.run();
        let after = (
            drawn(&bar),
            h.get_by_label("59:59").rect(),
            h.get_by_label("-16:40").rect(),
            h.get_by_label_contains("100 %").rect(),
        );
        assert_eq!(before.0, after.0, "the bar moved");
        let (e0, e1) = (before.1, after.1);
        assert!(
            (e0.left() - e1.left()).abs() < 0.5 && (e0.center().y - e1.center().y).abs() < 0.5,
            "the time taken moved: {e0:?} then {e1:?}"
        );
        let (l0, l1) = (before.2, after.2);
        assert!(
            (l0.right() - l1.right()).abs() < 0.5 && (l0.center().y - l1.center().y).abs() < 0.5,
            "the time left moved: {l0:?} then {l1:?}"
        );
        let (p0, p1) = (before.3, after.3);
        assert!(
            (p0.center().x - p1.center().x).abs() < 0.5
                && (p0.center().y - p1.center().y).abs() < 0.5,
            "the percentage moved: {p0:?} then {p1:?}"
        );
    }

    #[test]
    fn a_folding_section_header_fills_the_width_and_is_clickable() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, f32)>));
        let clicked = Arc::new(AtomicBool::new(false));
        let mut h = {
            let seen = seen.clone();
            let clicked = clicked.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let width = ui.available_width();
                    let header = section_header_open(ui, "Profiles", Some(false));
                    *seen.lock().unwrap() = Some((header.rect, width));
                    clicked.store(
                        clicked.load(Ordering::Relaxed) || header.clicked(),
                        Ordering::Relaxed,
                    );
                })
        };
        h.run();
        let (rect, width) = drawn(&seen);
        assert!(
            rect.height() >= sizes::SECTION_MIN_HEIGHT,
            "the header is only {:?} high",
            rect.height()
        );
        assert!(
            (rect.width() - width).abs() < 0.5,
            "the header spans {rect:?}, the available width is {width}"
        );
        h.get_by_label("Profiles").click();
        h.run_steps(2);
        assert!(
            clicked.load(Ordering::Relaxed),
            "the header's own response reported the click"
        );
    }

    /// The header of a card with `body` under it: the header's response rect and what the body's first item reports.
    fn header_then(
        body: impl Fn(&mut egui::Ui) -> egui::Rect + 'static,
    ) -> (egui::Rect, egui::Rect) {
        let seen = Arc::new(Mutex::new((egui::Rect::NOTHING, egui::Rect::NOTHING)));
        let out = seen.clone();
        let mut h = Harness::builder()
            .with_size([600.0, 600.0])
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                card(ui, |ui| {
                    let header = section_header_open(ui, "Group", Some(true));
                    let t = theme::display(ui.ctx()).tokens();
                    header_count(ui, &header.rect, 2, &t);
                    let first = body(ui);
                    *out.lock().unwrap() = (header.rect, first);
                });
            });
        h.run();
        *seen.lock().unwrap()
    }

    #[test]
    fn the_fold_header_leaves_a_rows_gap_before_one_row_several_rows_and_a_placeholder() {
        let gap = sizes::ROWS_GAP;
        let row = |ui: &mut egui::Ui| {
            ui.allocate_exact_size(egui::vec2(100.0, 48.0), egui::Sense::click())
                .0
        };
        let (header, first) = header_then(row);
        assert!(
            first.top() - header.bottom() >= gap - 0.5,
            "one row: {header:?} {first:?}"
        );
        let (header, first) = header_then(move |ui| {
            let first = row(ui);
            row(ui);
            row(ui);
            first
        });
        assert!(
            first.top() - header.bottom() >= gap - 0.5,
            "rows: {header:?} {first:?}"
        );
        let (header, first) = header_then(|ui| ui.label("No collections of your own yet.").rect);
        assert!(
            first.top() - header.bottom() >= gap - 0.5,
            "placeholder: {header:?} {first:?}"
        );
    }

    #[test]
    fn a_header_click_survives_a_block_appearing_above_it_between_the_press_and_the_release() {
        let above = Arc::new(AtomicBool::new(false));
        let clicked = Arc::new(AtomicBool::new(false));
        let mut h = {
            let (above, clicked) = (above.clone(), clicked.clone());
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    if above.load(Ordering::Relaxed) {
                        ui.label("Reading the list again");
                    }
                    card(ui, |ui| {
                        if section_header_open(ui, "Group", Some(true)).clicked() {
                            clicked.store(true, Ordering::Relaxed);
                        }
                    });
                })
        };
        h.run();
        let at = h.get_by_label("Group").rect().center();
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        h.hover_at(at);
        h.step();
        h.event(button(true));
        h.step();
        above.store(true, Ordering::Relaxed);
        h.step();
        h.event(button(false));
        h.step();
        assert!(
            clicked.load(Ordering::Relaxed),
            "the click was lost when a block appeared above the header"
        );
    }

    #[test]
    fn a_section_header_that_does_not_fold_is_a_heading_and_senses_no_click() {
        let clicked = Arc::new(AtomicBool::new(false));
        let mut h = {
            let clicked = clicked.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let header = section_header(ui, "Benchmark");
                    assert!(
                        !header.sense.senses_click(),
                        "a plain header senses no click"
                    );
                    clicked.fetch_or(header.clicked(), Ordering::Relaxed);
                })
        };
        h.run();
        assert!(h.query_by_role(egui::accesskit::Role::Button).is_none());
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::Heading, "Benchmark")
                .is_some(),
            "the plain header reads as a heading"
        );
        h.get_by_label("Benchmark").click();
        h.run_steps(2);
        assert!(!clicked.load(Ordering::Relaxed));
    }

    #[test]
    fn a_folding_section_header_is_a_button_and_folds() {
        let open = Arc::new(AtomicBool::new(false));
        let mut h = {
            let open = open.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let now = open.load(Ordering::Relaxed);
                    if section_header_open(ui, "Setup", Some(now)).clicked() {
                        open.store(!now, Ordering::Relaxed);
                    }
                })
        };
        h.run();
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::Button, "Setup")
                .is_some()
        );
        h.get_by_label("Setup").click();
        h.run_steps(2);
        assert!(open.load(Ordering::Relaxed), "a click folds it open");
    }

    #[test]
    fn a_section_header_that_does_not_fold_is_a_heading_and_senses_no_click() {
        let clicked = Arc::new(AtomicBool::new(false));
        let mut h = {
            let clicked = clicked.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let header = section_header(ui, "Benchmark");
                    assert!(
                        !header.sense.senses_click(),
                        "a plain header senses no click"
                    );
                    clicked.fetch_or(header.clicked(), Ordering::Relaxed);
                })
        };
        h.run();
        assert!(h.query_by_role(egui::accesskit::Role::Button).is_none());
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::Heading, "Benchmark")
                .is_some(),
            "the plain header reads as a heading"
        );
        h.get_by_label("Benchmark").click();
        h.run_steps(2);
        assert!(!clicked.load(Ordering::Relaxed));
    }

    #[test]
    fn a_folding_section_header_is_a_button_and_folds() {
        let open = Arc::new(AtomicBool::new(false));
        let mut h = {
            let open = open.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let now = open.load(Ordering::Relaxed);
                    if section_header_open(ui, "Setup", Some(now)).clicked() {
                        open.store(!now, Ordering::Relaxed);
                    }
                })
        };
        h.run();
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::Button, "Setup")
                .is_some()
        );
        h.get_by_label("Setup").click();
        h.run_steps(2);
        assert!(open.load(Ordering::Relaxed), "a click folds it open");
    }

    #[test]
    fn a_cards_first_child_starts_12_px_from_the_cards_left_edge() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, egui::Rect)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let shown = card(ui, |ui| section_header(ui, "Profiles").rect);
                    *seen.lock().unwrap() = Some((shown.response.rect, shown.inner));
                })
        };
        h.run();
        let (card_rect, first) = drawn(&seen);
        assert!(
            (first.left() - card_rect.left() - sizes::CARD_INSET).abs() < 0.5,
            "the first child starts at {}, the card's left edge at {}",
            first.left(),
            card_rect.left()
        );
    }

    #[test]
    fn plain_card_text_starts_where_a_rows_content_starts() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, egui::Rect)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let shown = card(ui, |ui| {
                        card_text(ui, egui::RichText::new("Nothing yet")).rect
                    });
                    *seen.lock().unwrap() = Some((shown.response.rect, shown.inner));
                })
        };
        h.run();
        let (card_rect, text) = drawn(&seen);
        let want = card_rect.left() + sizes::CARD_INSET + sizes::ROW_PADDING_X;
        assert!(
            (text.left() - want).abs() < 0.5,
            "the text starts at {}, a row's content at {want}",
            text.left()
        );
    }

    #[test]
    fn a_click_anywhere_on_a_row_reports_on_the_row() {
        let clicked = Arc::new(AtomicBool::new(false));
        let mut h = {
            let clicked = clicked.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let row = Row {
                        title: "Scan the mods",
                        sub: None,
                        selected: false,
                    }
                    .show(ui, |ui| {
                        tag(ui, Tone::Ok, "Ready");
                    });
                    clicked.store(
                        clicked.load(Ordering::Relaxed) || row.clicked(),
                        Ordering::Relaxed,
                    );
                })
        };
        h.run();
        // The whole row is one click target (rule 9): the row's node covers its full width, so the element's
        // click lands far from the short title at the row's left end, and still reports on the row.
        h.get_by_label("Scan the mods").click();
        h.run_steps(2);
        assert!(
            clicked.load(Ordering::Relaxed),
            "the click reported on the row's response"
        );
    }

    #[test]
    fn a_switch_flips_on_click_and_is_44_by_24() {
        let seen = Arc::new(Mutex::new(None::<(bool, egui::Vec2)>));
        let mut h = {
            let seen = seen.clone();
            let mut on = false;
            Harness::builder()
                .with_size([200.0, 100.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let r = switch(ui, &mut on, "High contrast");
                    *seen.lock().unwrap() = Some((on, r.rect.size()));
                })
        };
        h.run();
        let (on, size) = drawn(&seen);
        assert!(!on);
        assert_eq!(size, egui::vec2(sizes::SWITCH_WIDTH, sizes::SWITCH_HEIGHT));
        h.get_by_label("High contrast").click();
        h.run();
        assert!(drawn(&seen).0, "the click turned the switch on");
    }

    #[test]
    fn a_checkbox_is_22_square_flips_on_click_and_is_named_by_its_label() {
        let seen = Arc::new(Mutex::new(None::<(bool, egui::Vec2)>));
        let mut h = {
            let seen = seen.clone();
            let mut on = false;
            Harness::builder()
                .with_size([200.0, 100.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let r = checkbox(ui, &mut on, "Turn on Sample");
                    *seen.lock().unwrap() = Some((on, r.rect.size()));
                })
        };
        h.run();
        let (on, size) = drawn(&seen);
        assert!(!on);
        assert_eq!(size, egui::vec2(sizes::CHECKBOX, sizes::CHECKBOX));
        h.get_by_label("Turn on Sample").click();
        h.run();
        assert!(drawn(&seen).0, "the click ticked the box");
    }

    #[test]
    fn a_mixed_switch_turns_all_on_with_one_click() {
        let seen = Arc::new(Mutex::new(None::<bool>));
        let mut h = {
            let seen = seen.clone();
            let mut on = false;
            Harness::builder()
                .with_size([200.0, 100.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    switch_mixed(ui, &mut on, true, "Group");
                    *seen.lock().unwrap() = Some(on);
                })
        };
        h.run();
        h.get_by_label("Group").click();
        h.run();
        assert_eq!(*seen.lock().unwrap(), Some(true));
    }

    #[test]
    fn a_button_with_an_icon_keeps_its_text_as_its_accessible_label_and_grows_by_the_icon() {
        let seen = Arc::new(Mutex::new(None::<(f32, f32)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([300.0, 100.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let plain = button(ui, ButtonKind::Primary, "Play");
                    let with = button_icon(ui, ButtonKind::Primary, Some(Icon::Play), "Play now");
                    *seen.lock().unwrap() = Some((plain.rect.width(), with.rect.width()));
                })
        };
        h.run();
        assert!(h.query_by_label("Play now").is_some());
        let (plain, with) = drawn(&seen);
        assert!(
            with > plain + sizes::BUTTON_ICON,
            "the icon adds its width and gap"
        );
    }

    #[test]
    fn status_text_draws_the_icon_left_of_its_words_and_names_them() {
        let seen = Arc::new(Mutex::new(None::<egui::Vec2>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([300.0, 100.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        *seen.lock().unwrap() =
                            Some(status_text(ui, Tone::Err, "Not saved").rect.size());
                    });
                })
        };
        h.run();
        assert!(h.query_by_label("Not saved").is_some());
        assert!(
            drawn(&seen).x > 22.0,
            "the icon's room comes before the words"
        );
    }

    #[test]
    fn a_drawn_icon_button_shows_hover_and_disabled_and_reports_clicks() {
        let clicks = Arc::new(Mutex::new(0_u32));
        let mut h = {
            let clicks = clicks.clone();
            Harness::builder()
                .with_size([200.0, 120.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    if icon_button_drawn(ui, Icon::More, "More").clicked() {
                        *clicks.lock().unwrap() += 1;
                    }
                    ui.add_enabled_ui(false, |ui| icon_button_drawn(ui, Icon::X, "Gone"));
                })
        };
        h.run();
        h.get_by_label("More").hover();
        h.run();
        h.get_by_label("More").click();
        h.run();
        assert_eq!(*clicks.lock().unwrap(), 1);
        assert!(h.get_by_label("Gone").accesskit_node().is_disabled());
    }

    #[test]
    fn a_working_status_is_the_accent_arc_and_a_failure_a_circled_cross() {
        assert_eq!(tone_icon(Tone::Accent), Icon::Refresh);
        assert_eq!(tone_icon(Tone::Err), Icon::Err);
        assert_eq!(tone_icon(Tone::Warn), Icon::Warn);
        assert_eq!(tone_icon(Tone::Ok), Icon::Ok);
    }

    #[test]
    fn the_kit_controls_work_from_the_keyboard_and_have_accessible_names() {
        let seen = Arc::new(Mutex::new((false, false, 0_u32, 0_u32)));
        let mut h = {
            let seen = seen.clone();
            let (mut tick, mut open) = (false, false);
            Harness::builder()
                .with_size([420.0, 300.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    checkbox(ui, &mut tick, "Turn on Sample");
                    if section_header_open(ui, "Setup", Some(open)).clicked() {
                        open = !open;
                    }
                    let mut s = seen.lock().unwrap();
                    s.0 = tick;
                    s.1 = open;
                    if bar_button(ui, true, ButtonKind::Primary, Some(Icon::Play), "Run now")
                        .clicked()
                    {
                        s.2 += 1;
                    }
                    if icon_button_drawn(ui, Icon::More, "Group options").clicked() {
                        s.3 += 1;
                    }
                })
        };
        h.run();
        for name in ["Turn on Sample", "Setup", "Run now", "Group options"] {
            assert!(
                h.query_by_label(name).is_some(),
                "{name} has its accessible name"
            );
        }
        h.get_by_label("Turn on Sample").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        h.get_by_label("Setup").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("Run now").focus();
        h.run();
        h.key_press(egui::Key::Enter);
        h.run();
        h.get_by_label("Group options").focus();
        h.run();
        h.key_press(egui::Key::Space);
        h.run();
        let s = *seen.lock().unwrap();
        assert_eq!(
            s,
            (true, true, 1, 1),
            "tick, fold, bar button and icon button each fired once"
        );
    }

    #[test]
    fn a_turning_spinner_stands_still_with_reduced_motion() {
        let seen = Arc::new(Mutex::new(Vec::<f32>::new()));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([100.0, 100.0])
                .with_context_setup(|ctx| {
                    crate::set_up(ctx);
                    theme::apply(
                        ctx,
                        theme::Display {
                            reduce_motion: true,
                            ..theme::Display::default()
                        },
                    );
                })
                .build_ui(move |ui| seen.lock().unwrap().push(spin_angle(ui)))
        };
        h.run_steps(5);
        assert!(seen.lock().unwrap().iter().all(|a| *a == 0.0), "no turning");
    }

    #[test]
    fn a_section_header_and_a_bar_button_keep_inside_the_smallest_window() {
        let seen = Arc::new(Mutex::new(Vec::<egui::Rect>::new()));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([402.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let mut s = seen.lock().unwrap();
                    s.clear();
                    s.push(section_header_open(ui, "A rather long section title", Some(true)).rect);
                    s.push(button_icon(ui, ButtonKind::Primary, Some(Icon::Dl), "Install").rect);
                })
        };
        h.run();
        for r in seen.lock().unwrap().iter() {
            assert!(r.right() <= 402.0, "{r:?} reaches past the window");
        }
    }

    #[test]
    fn a_fold_row_opens_over_one_fill_and_reports_header_clicks() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, egui::Rect)>));
        let clicked = Arc::new(AtomicBool::new(false));
        let mut h = {
            let seen = seen.clone();
            let clicked = clicked.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let row = fold_row(
                        ui,
                        "Alpha",
                        true,
                        |_| (),
                        |ui| {
                            ui.label("Details");
                        },
                    );
                    clicked.fetch_or(row.clicked(), Ordering::Relaxed);
                    *seen.lock().unwrap() = Some((row.rect, ui.min_rect()));
                })
        };
        h.run();
        let (header, used) = drawn(&seen);
        assert!((header.height() - sizes::ROW_MIN_HEIGHT).abs() < 0.5);
        assert!(
            used.height() > header.height(),
            "the body sits below the header"
        );
        h.get_by_label("Alpha").click();
        h.run_steps(2);
        assert!(clicked.load(Ordering::Relaxed));
    }

    #[test]
    fn a_segmented_control_reports_the_clicked_segment() {
        let clicked = Arc::new(Mutex::new(None::<usize>));
        let mut h = {
            let clicked = clicked.clone();
            Harness::builder()
                .with_size([600.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let labels = ["All 3".to_owned(), "On 2".to_owned(), "Off 1".to_owned()];
                    if let Some(i) = segmented(ui, &labels, 0) {
                        *clicked.lock().unwrap() = Some(i);
                    }
                })
        };
        h.run();
        h.get_by_label("On 2").click();
        h.run_steps(2);
        assert_eq!(*clicked.lock().unwrap(), Some(1));
    }

    #[test]
    fn a_row_frame_is_at_least_48_high_spans_the_width_and_a_tag_is_readable() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, f32)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let width = ui.available_width();
                    let framed = row_frame(ui, false, |ui| {
                        ui.label("Plugin.esp");
                        tag(ui, Tone::Accent, "Up 2");
                    });
                    *seen.lock().unwrap() = Some((framed.response.rect, width));
                })
        };
        h.run();
        let (rect, width) = drawn(&seen);
        assert!(
            rect.height() >= sizes::ROW_MIN_HEIGHT - 0.5,
            "the frame is only {:?} high",
            rect.height()
        );
        assert!(
            (rect.width() - width).abs() < 0.5,
            "the frame spans {rect:?}, the available width is {width}"
        );
        assert!(h.query_by_label("Up 2").is_some(), "a tag names its text");
    }

    /// A row's title and sub line are cut with an ellipsis when they do not fit (B42); a short one is untouched.
    #[test]
    fn a_row_text_that_does_not_fit_is_cut_with_an_ellipsis() {
        let seen = Arc::new(Mutex::new(None::<(String, String)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([300.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let font = egui::FontId::proportional(14.0);
                    let whole = elided(ui, "Short", 500.0, &font);
                    let cut = elided(
                        ui,
                        "A row title far too long for the little room this narrow window leaves",
                        80.0,
                        &font,
                    );
                    *seen.lock().unwrap() = Some((whole, cut));
                })
        };
        h.run();
        let (whole, cut) = seen.lock().unwrap().clone().expect("the texts were taken");
        assert_eq!(whole, "Short");
        let full = "A row title far too long for the little room this narrow window leaves";
        assert!(cut.ends_with('…'), "{cut}");
        assert!(cut.len() < full.len(), "{cut}");
    }

    /// A row's sub line is a label of its own only where the row asks for it, so a text another label already says
    /// is not found twice (B24, B26).
    #[test]
    fn a_row_names_its_sub_line_only_when_asked() {
        let mut h = Harness::builder()
            .with_size([600.0, 200.0])
            .with_context_setup(crate::set_up)
            .build_ui(|ui| {
                let row = |title, sub| Row {
                    title,
                    sub: Some(sub),
                    selected: false,
                };
                row("Plain row", "A quiet sub line").show(ui, |_| {});
                row("Named row", "A named sub line").show_named_sub(ui, |_| {});
            });
        h.run();
        assert!(
            h.query_by_label("A quiet sub line").is_none(),
            "a plain row adds no label for its sub line"
        );
        assert!(
            h.query_by_label("A named sub line").is_some(),
            "a named row says its sub line"
        );
    }

    /// The count at a section header's right end takes the width its digits need (B42).
    #[test]
    fn a_section_count_takes_the_width_its_digits_need() {
        let seen = Arc::new(Mutex::new(None::<(egui::Rect, egui::Vec2)>));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 200.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    let header = section_header_open(ui, "A section", Some(false)).rect;
                    header_count(ui, &header, 1_234_567, &crate::theme::DARK);
                    let digits = ui
                        .painter()
                        .layout_no_wrap(
                            "1234567".to_owned(),
                            egui::TextStyle::Body.resolve(ui.style()),
                            egui::Color32::WHITE,
                        )
                        .size();
                    *seen.lock().unwrap() = Some((header, digits));
                })
        };
        h.run();
        let (header, digits) = drawn(&seen);
        let count = h.get_by_label("1234567").rect();
        assert!(
            count.width() >= digits.x - 0.5,
            "the count {count:?} is narrower than its digits, {digits:?}"
        );
        let title = h
            .output()
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) if text.galley.job.text == "A SECTION" => {
                    Some(clipped.shape.visual_bounding_rect())
                }
                _ => None,
            })
            .expect("the title is drawn");
        assert!(
            title.right() <= count.left(),
            "the count {count:?} runs into the title {title:?}"
        );
        let fold = header.right() - sizes::SECTION_PADDING - sizes::FOLD_SIZE;
        assert!(
            count.right() <= fold,
            "the count {count:?} runs into the fold button at {fold}"
        );
        assert!(
            count.height() < 2.0 * digits.y,
            "the digits stay on one line: {count:?}"
        );
    }

    /// A long sub line stops where the row's trailing content begins, instead of running under it (B42).
    #[test]
    fn a_row_cuts_its_sub_line_before_the_trailing_content() {
        const SUB: &str =
            "/users/player/a/very/long/storage/folder/that/goes/on/and/on/instance/downloads";
        let mut h = Harness::builder()
            .with_size([420.0, 200.0])
            .with_context_setup(crate::set_up)
            .build_ui(|ui| {
                Row {
                    title: "Download cache",
                    sub: Some(SUB),
                    selected: false,
                }
                .show_named_sub(ui, |ui| {
                    small_button(ui, ButtonKind::Ghost, "Open folder");
                });
            });
        h.run();
        let sub = h.get_by_label(SUB).rect();
        let button = h.get_by_role_and_label(egui::accesskit::Role::Button, "Open folder");
        assert!(
            sub.right() <= button.rect().left(),
            "the sub line {sub:?} runs under the button {:?}",
            button.rect()
        );
    }

    /// Buttons that do not fit the action bar go on another row; none is cut off at the left (C2).
    #[test]
    fn the_action_bar_keeps_every_button_inside_a_640_point_window() {
        const LABELS: [&str; 4] = [
            "Install every missing mod",
            "Enable all for the hardcore profile",
            "Open the next ten download pages",
            "Export this profile as a collection",
        ];
        let mut h = Harness::builder()
            .with_size([640.0, 400.0])
            .with_context_setup(crate::set_up)
            .build_ui(|ui| {
                let area = ui.max_rect();
                action_bar(ui, area, &crate::theme::DARK, |ui| {
                    for (i, label) in LABELS.iter().enumerate() {
                        // The second one is disabled: it is drawn in a scope of its own.
                        bar_button(ui, i != 1, ButtonKind::Ghost, None, label);
                    }
                });
            });
        h.run();
        let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 400.0));
        let rects: Vec<egui::Rect> = LABELS.iter().map(|l| h.get_by_label(l).rect()).collect();
        for (i, rect) in rects.iter().enumerate() {
            assert!(
                window.contains_rect(*rect),
                "{} is cut off: {rect:?}",
                LABELS[i]
            );
            for other in &rects[i + 1..] {
                assert!(
                    !rect.shrink(0.5).intersects(*other),
                    "{rect:?} lies over {other:?}"
                );
            }
        }
    }

    /// Answers every command with an empty document.
    struct Empty;

    impl raul_ui_service::Exec for Empty {
        fn run(&self, _: &[String]) -> Result<raul_ui_service::Output, String> {
            Ok(raul_ui_service::Output {
                code: Some(0),
                stdout: "{}".to_owned(),
                stderr: String::new(),
            })
        }
    }

    /// The window of a page's fixture, 640 points wide.
    fn narrow_window(fixture: crate::pages::Fixture) -> Harness<'static, crate::shell::App> {
        let app = crate::shell::App::fixture(
            fixture,
            crate::jobs::Jobs::new(Arc::new(Empty)).scripted(&["config-list", "config-get"]),
        );
        let mut h = Harness::builder()
            .with_size([640.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(8);
        h
    }

    /// The buttons of the action bar's height whose label holds one of `wanted`, each asserted inside the window.
    fn assert_bar_buttons_inside(h: &Harness<'static, crate::shell::App>, wanted: &[&str]) {
        for label in wanted {
            let found: Vec<egui::Rect> = h
                .query_all_by_label_contains(label)
                .filter(|n| n.accesskit_node().role() == egui::accesskit::Role::Button)
                .map(|n| n.rect())
                .filter(|r| (r.height() - sizes::ACTION_BAR_BUTTON).abs() < 0.5)
                .collect();
            assert!(!found.is_empty(), "no action bar button says {label}");
            for rect in found {
                assert!(
                    rect.left() >= 0.0 && rect.right() <= 640.0 && rect.bottom() <= 800.0,
                    "{label} is cut off: {rect:?}"
                );
            }
        }
    }

    #[test]
    fn the_action_bar_of_a_collection_and_of_the_ttw_flow_fits_a_640_point_window() {
        let mut collection = crate::pages::mod_lists::fixtures()
            .into_iter()
            .find(|f| f.name == "plan")
            .expect("the plan of a collection");
        collection.shell.active_profile = "Hardcore survival with every addon".to_owned();
        let h = narrow_window(collection);
        assert_bar_buttons_inside(&h, &["Enable all", "Open next"]);

        let ttw = crate::pages::ttw::fixtures()
            .into_iter()
            .find(|f| f.name == "check-failed")
            .expect("the failed check of the TTW flow");
        let h = narrow_window(ttw);
        assert_bar_buttons_inside(&h, &["Install", "Check again", "Back", "Close"]);
    }

    /// The cursor icon after the pointer rests over the node `label`, in a ui showing one of each kind of text and
    /// control. It is read in the frame that drew them, as the shell hands it to the window.
    fn cursor_over(label: &str) -> egui::CursorIcon {
        let seen = Arc::new(Mutex::new(egui::CursorIcon::Default));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    ui.label("Caption");
                    copyable(ui, "C:/Games/FalloutNV");
                    button(ui, ButtonKind::Primary, "Update");
                    let mut on = false;
                    switch(ui, &mut on, "Notify");
                    let mut tick = false;
                    checkbox(ui, &mut tick, "Tick");
                    ui.add_enabled_ui(false, |ui| button(ui, ButtonKind::Ghost, "Locked"));
                    segmented(ui, &["One".to_owned(), "Two".to_owned()], 0);
                    *seen.lock().unwrap() = ui.ctx().output(|o| o.cursor_icon);
                })
        };
        h.run();
        h.get_by_label(label).hover();
        h.run_steps(3);
        *seen.lock().unwrap()
    }

    #[test]
    fn clickable_widgets_show_the_pointing_hand() {
        for label in ["Update", "Notify", "Tick", "Two"] {
            assert_eq!(
                cursor_over(label),
                egui::CursorIcon::PointingHand,
                "{label}"
            );
        }
    }

    #[test]
    fn a_folding_section_header_shows_the_hand_and_a_plain_one_the_arrow() {
        let seen = Arc::new(Mutex::new(egui::CursorIcon::Default));
        let mut h = {
            let seen = seen.clone();
            Harness::builder()
                .with_size([600.0, 400.0])
                .with_context_setup(crate::set_up)
                .build_ui(move |ui| {
                    section_header_open(ui, "Folding", Some(true));
                    section_header(ui, "Plain");
                    *seen.lock().unwrap() = ui.ctx().output(|o| o.cursor_icon);
                })
        };
        h.run();
        h.get_by_label("Folding").hover();
        h.run_steps(3);
        assert_eq!(*seen.lock().unwrap(), egui::CursorIcon::PointingHand);
        h.get_by_label("Plain").hover();
        h.run_steps(3);
        assert_eq!(*seen.lock().unwrap(), egui::CursorIcon::Default);
    }

    #[test]
    fn a_disabled_button_keeps_the_arrow() {
        assert_eq!(cursor_over("Locked"), egui::CursorIcon::Default);
    }

    #[test]
    fn copyable_text_shows_the_text_cursor_and_chrome_the_arrow() {
        assert_eq!(cursor_over("C:/Games/FalloutNV"), egui::CursorIcon::Text);
        assert_eq!(cursor_over("Caption"), egui::CursorIcon::Default);
    }

    #[test]
    fn labels_are_not_selectable_unless_they_ask_to_be() {
        let h = Harness::builder()
            .with_context_setup(crate::set_up)
            .build_ui(|_| {});
        let style = h.ctx.global_style();
        assert!(!style.interaction.selectable_labels);
        assert_eq!(
            style.visuals.interact_cursor,
            Some(egui::CursorIcon::PointingHand)
        );
    }
}

/// How far above and below the visible part of a scroll area a row is still drawn, so a quick scroll does not show
/// an empty gap before the next frame.
const WINDOW_MARGIN: f32 = 240.0;

/// The measured heights of the rows of one [`windowed`] list, for the width they were measured at.
#[derive(Clone, Default)]
struct RowHeights {
    width: f32,
    by_row: std::collections::HashMap<String, f32>,
}

/// Lays out `items` one under the other, but only the ones in or near the visible part of the scroll area around
/// them. A row that is far off screen and was measured before is not laid out: a gap of its measured height stands
/// in its place, so the scroll bar and the position stay right while a list of hundreds of rows costs a frame of
/// about a screenful. A row never measured, one at this `width`, is laid out once to learn its height, and a row
/// `force` names (the selected one, the one that is to take the focus) is always laid out. `skipped` is told the
/// rectangle of every row that was not laid out.
pub fn windowed<T>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    items: &[T],
    key: impl Fn(&T) -> String,
    force: impl Fn(&T) -> bool,
    mut draw: impl FnMut(&mut egui::Ui, usize, &T),
    mut skipped: impl FnMut(usize, &T, egui::Rect),
) {
    let store = egui::Id::unique(("windowed", ui.scope_id(), id));
    let width = ui.available_width();
    let mut heights = ui
        .data_mut(|d| d.get_temp::<RowHeights>(store))
        .filter(|h| (h.width - width).abs() < 0.5)
        .unwrap_or_else(|| RowHeights {
            width,
            by_row: std::collections::HashMap::new(),
        });
    let clip = ui.clip_rect().expand2(egui::vec2(0.0, WINDOW_MARGIN));
    let gap = ui.spacing().item_spacing.y;
    for (i, item) in items.iter().enumerate() {
        let row = key(item);
        let top = ui.cursor().min.y;
        if let Some(&known) = heights.by_row.get(&row)
            && !force(item)
            && (top + known < clip.top() || top > clip.bottom())
        {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(width, (known - gap).max(0.0)),
                egui::Sense::hover(),
            );
            skipped(i, item, rect);
            continue;
        }
        draw(ui, i, item);
        heights.by_row.insert(row, ui.cursor().min.y - top);
    }
    ui.data_mut(|d| d.insert_temp(store, heights));
}
