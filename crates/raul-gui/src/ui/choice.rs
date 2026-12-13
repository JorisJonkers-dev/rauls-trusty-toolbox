// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiChoice.vue`: the choice cards, one radio per option, each a bold line and a muted line under it.
//! The model is the chosen value; [`Choice::multi`] makes the options checkboxes over the list of the ticked
//! values. `marks`: a tag after the title, a note under the text, a lock (the option cannot be changed), an icon
//! before the title, or a meta line at the foot (parts joined by a dot; a part may carry a tone) for an option by
//! its value. `cols`: cards side by side, all the same height. `divided`: a line and room above, for a choice after
//! another in a card. `pick` is reported on every click on a card that can be changed, also on the chosen one.
//!
//! `keys` is the prefix of the demo's `data-k`; here it makes the ids of the cards ([`Choice::id_of`]), so a page
//! can ask one to take focus.

use super::icon::{self, Icon};
use super::tag::{self, Tag};
use super::tokens::{self, Colors};
use super::types::{IconName, Tone};
use eframe::egui::{self, Color32, Stroke};
use std::collections::BTreeMap;
use std::sync::Arc;

/// One option (`opts` in the demo: value, title, text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceOpt {
    /// What the model holds when the option is chosen.
    pub value: String,
    /// The bold line.
    pub title: String,
    /// The muted line under it.
    pub text: String,
}

impl ChoiceOpt {
    /// The option `value` with its two lines.
    pub fn new(
        value: impl Into<String>,
        title: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            value: value.into(),
            title: title.into(),
            text: text.into(),
        }
    }
}

/// What is added to an option (`Mark`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Mark {
    /// A tag after the title.
    pub tag: Option<String>,
    /// A note under the text.
    pub note: Option<String>,
    /// The option cannot be changed.
    pub lock: bool,
    /// An icon before the title.
    pub icon: Option<IconName>,
    /// The parts of the meta line at the foot (`ChoiceMeta`); a part may carry the tone ok, warn or err.
    pub meta: Vec<(String, Option<Tone>)>,
}

impl Mark {
    /// A mark that adds nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// `tag`: a tag after the title.
    #[must_use]
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// `note`: a note under the text.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// `lock`: the option cannot be changed.
    #[must_use]
    pub fn lock(mut self, lock: bool) -> Self {
        self.lock = lock;
        self
    }

    /// `icon`: an icon before the title.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// One more part of the meta line, with a tone or without.
    #[must_use]
    pub fn meta(mut self, text: impl Into<String>, tone: impl Into<Option<Tone>>) -> Self {
        self.meta.push((text.into(), tone.into()));
        self
    }
}

/// What the choice reports (`UiChoice`'s events).
#[derive(Debug)]
pub struct ChoiceOutput {
    /// The response of the group: `changed()` says the model moved.
    pub response: egui::Response,
    /// `pick`: the value of the card that was clicked, also when it was chosen already.
    pub pick: Option<String>,
}

/// The side of the round mark and of the checkbox.
pub const MARK: f32 = 16.0;
/// The width of the border of an empty mark.
pub const MARK_BORDER: f32 = 2.0;
/// How far the mark stands below the top of the words.
pub const MARK_DROP: f32 = 2.0;
/// The size of the check in a ticked checkbox.
pub const CHECK: f32 = 14.0;
/// The size of the lock before a note.
pub const LOCK: f32 = 14.0;
/// The room between the lines of a card.
pub const LINE_GAP: f32 = 2.0;
/// The size of the muted lines in rem.
pub const TEXT_REM: f32 = 0.85;
/// The opacity of a locked card.
pub const LOCK_OPACITY: f32 = 0.7;
/// The width of the focus ring of a card.
pub const FOCUS_RING: f32 = 2.0;
/// The separator between the parts of a meta line.
const DOT: &str = " \u{b7} ";

/// The model of the choice: one value, or the list of the ticked ones.
#[derive(Debug)]
enum Model<'a> {
    One(&'a mut String),
    Many(&'a mut Vec<String>),
}

/// The choice cards (`UiChoice`).
#[derive(Debug)]
#[must_use]
pub struct Choice<'a> {
    model: Model<'a>,
    opts: &'a [ChoiceOpt],
    label: String,
    marks: Option<&'a BTreeMap<String, Mark>>,
    cols: Option<usize>,
    divided: bool,
    keys: Option<String>,
}

/// The words of one card, laid out, and what they take.
struct Card {
    title: Arc<egui::Galley>,
    text: Option<Arc<egui::Galley>>,
    note: Option<Arc<egui::Galley>>,
    meta: Option<Arc<egui::Galley>>,
    /// The height of the title's line: the title, its icon or its tag, whichever is highest.
    title_h: f32,
    /// The height of everything in the card.
    content_h: f32,
}

/// The colour of a part of the meta line.
fn meta_colour(tone: Option<Tone>, c: &Colors) -> Color32 {
    match tone {
        Some(Tone::Ok) => c.ok,
        Some(Tone::Warn) => c.warn,
        Some(Tone::Err) => c.err,
        _ => c.muted,
    }
}

/// The value after a click on `value` in a many-of choice: ticked when it was not, and the reverse.
fn toggled(ticked: &[String], value: &str) -> Vec<String> {
    if ticked.iter().any(|v| v == value) {
        ticked.iter().filter(|v| *v != value).cloned().collect()
    } else {
        let mut next = ticked.to_vec();
        next.push(value.to_owned());
        next
    }
}

impl<'a> Choice<'a> {
    /// A one-of choice among `opts`, named `label`; `value` (the `v-model`) is the chosen value.
    pub fn new(value: &'a mut String, opts: &'a [ChoiceOpt], label: impl Into<String>) -> Self {
        Self::with(Model::One(value), opts, label.into())
    }

    /// `multi`: a many-of choice; `ticked` (`v-model:ticked`) is the list of the ticked values.
    pub fn multi(
        ticked: &'a mut Vec<String>,
        opts: &'a [ChoiceOpt],
        label: impl Into<String>,
    ) -> Self {
        Self::with(Model::Many(ticked), opts, label.into())
    }

    fn with(model: Model<'a>, opts: &'a [ChoiceOpt], label: String) -> Self {
        Self {
            model,
            opts,
            label,
            marks: None,
            cols: None,
            divided: false,
            keys: None,
        }
    }

    /// `marks`: what is added to an option, by its value.
    pub fn marks(mut self, marks: &'a BTreeMap<String, Mark>) -> Self {
        self.marks = Some(marks);
        self
    }

    /// `cols`: this many cards side by side, all the same height.
    pub fn cols(mut self, cols: usize) -> Self {
        self.cols = Some(cols.max(1));
        self
    }

    /// `divided`: a line and room above, for a choice after another in a card.
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// `keys`: the prefix of the ids of the cards; see [`Choice::id_of`].
    pub fn keys(mut self, keys: impl Into<String>) -> Self {
        self.keys = Some(keys.into());
        self
    }

    /// The id of the card of `value` in a choice with the prefix `keys`.
    pub fn id_of(keys: &str, value: &str) -> egui::Id {
        egui::Id::unique(("ui-choice", keys, value))
    }

    fn is_on(&self, value: &str) -> bool {
        match &self.model {
            Model::One(chosen) => chosen.as_str() == value,
            Model::Many(ticked) => ticked.iter().any(|v| v == value),
        }
    }

    fn mark(&self, value: &str) -> Option<&'a Mark> {
        self.marks.and_then(|marks| marks.get(value))
    }

    /// Lays out the words of `opt` in a card `width` wide.
    fn card(&self, ui: &egui::Ui, c: &Colors, opt: &ChoiceOpt, width: f32) -> Card {
        let mark = self.mark(&opt.value);
        let inner = (width - 2.0 * (tokens::PAD_CARD + 1.0) - MARK - tokens::GAP_L).max(0.0);
        let small = tokens::regular(ui, tokens::rem(TEXT_REM));
        let mut title_w = inner;
        let mut title_h: f32 = 0.0;
        if mark.is_some_and(|m| m.icon.is_some()) {
            title_w -= icon::SIZE + tokens::GAP_M;
            title_h = icon::SIZE;
        }
        if let Some(label) = mark.and_then(|m| m.tag.as_ref()) {
            let words = ui.painter().layout_no_wrap(
                label.clone(),
                tokens::semibold(ui, tokens::rem(tag::FONT_REM)),
                c.accent,
            );
            title_w -= words.size().x + 2.0 * tag::PAD_X + tokens::GAP_M;
            title_h = title_h.max(tag::HEIGHT);
        }
        let title = ui.painter().layout(
            opt.title.clone(),
            tokens::semibold(ui, tokens::FS),
            c.text,
            title_w.max(0.0),
        );
        let title_h = title_h.max(title.size().y);
        let text = (!opt.text.is_empty()).then(|| {
            ui.painter()
                .layout(opt.text.clone(), small.clone(), c.muted, inner)
        });
        let note = mark.and_then(|m| m.note.as_ref()).map(|note| {
            let lock = if mark.is_some_and(|m| m.lock) {
                LOCK + tokens::GAP_S
            } else {
                0.0
            };
            ui.painter().layout(
                note.clone(),
                small.clone(),
                c.muted,
                (inner - lock).max(0.0),
            )
        });
        let meta = mark.filter(|m| !m.meta.is_empty()).map(|m| {
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = inner;
            for (i, (part, tone)) in m.meta.iter().enumerate() {
                if i > 0 {
                    job.append(DOT, 0.0, egui::TextFormat::simple(small.clone(), c.muted));
                }
                let colour = meta_colour(*tone, c);
                job.append(part, 0.0, egui::TextFormat::simple(small.clone(), colour));
            }
            ui.painter().layout_job(job)
        });
        let mut content_h = title_h;
        for line in [&text, &note].into_iter().flatten() {
            content_h += LINE_GAP + line.size().y;
        }
        if let Some(meta) = &meta {
            content_h += LINE_GAP + tokens::GAP_S + meta.size().y;
        }
        Card {
            title,
            text,
            note,
            meta,
            title_h,
            content_h,
        }
    }

    /// Draws the cards and returns what happened in them.
    pub fn show(mut self, ui: &mut egui::Ui) -> ChoiceOutput {
        let c = tokens::colors(ui);
        let many = matches!(self.model, Model::Many(_));
        let role = if many {
            egui::Role::Group
        } else {
            egui::Role::RadioGroup
        };
        let builder = egui::UiBuilder::new()
            .accessibility_role(role)
            .accessibility_label(self.label.clone());
        let mut pick = None;
        let inner = ui.scope_builder(builder, |ui| self.cards(ui, &c, many, &mut pick));
        let mut response = inner.response;
        if let Some(value) = &pick {
            let moved = match &mut self.model {
                Model::One(chosen) => {
                    let moved = chosen.as_str() != value;
                    value.clone_into(chosen);
                    moved
                }
                Model::Many(ticked) => {
                    **ticked = toggled(ticked, value);
                    true
                }
            };
            if moved {
                response.mark_changed();
            }
        }
        ChoiceOutput { response, pick }
    }

    fn cards(&self, ui: &mut egui::Ui, c: &Colors, many: bool, pick: &mut Option<String>) {
        let cols = self.cols.unwrap_or(1);
        let width = ui.available_width();
        let card_w = ((width - tokens::GAP_M * (cols - 1) as f32) / cols as f32).max(0.0);
        let laid: Vec<Card> = self
            .opts
            .iter()
            .map(|opt| self.card(ui, c, opt, card_w))
            .collect();
        let pad_y = tokens::GAP_L + 1.0;
        let heights: Vec<f32> = laid
            .iter()
            .map(|card| card.content_h + 2.0 * pad_y)
            .collect();
        // Side by side every card is as high as the highest; one under the other each keeps its own height.
        let even = self
            .cols
            .map(|_| heights.iter().copied().fold(0.0, f32::max));
        let rows = self.opts.len().div_ceil(cols);
        let row_h = |row: usize| even.unwrap_or_else(|| heights.get(row).copied().unwrap_or(0.0));
        let cards_h: f32 =
            (0..rows).map(&row_h).sum::<f32>() + tokens::GAP_M * rows.saturating_sub(1) as f32;
        let above = if self.divided {
            tokens::GAP_S + 1.0 + tokens::PAD_CARD
        } else {
            tokens::GAP_S
        };
        let (_, block) = ui.allocate_space(egui::vec2(width, above + cards_h + tokens::GAP_M));
        if self.divided && ui.is_rect_visible(block) {
            ui.painter().hline(
                block.x_range(),
                block.top() + tokens::GAP_S + 0.5,
                Stroke::new(1.0, c.line),
            );
        }
        // Sibling choices share the scope of their parent: the label tells their cards apart.
        let group = ui.scope_id().with(("ui-choice", &self.label));
        let mut top = block.top() + above;
        for (i, (opt, card)) in self.opts.iter().zip(laid).enumerate() {
            let (row, col) = (i / cols, i % cols);
            let rect = egui::Rect::from_min_size(
                egui::pos2(block.left() + col as f32 * (card_w + tokens::GAP_M), top),
                egui::vec2(card_w, row_h(row)),
            );
            if col + 1 == cols {
                top += row_h(row) + tokens::GAP_M;
            }
            let id = match &self.keys {
                Some(keys) => Self::id_of(keys, &opt.value),
                None => group.with(&opt.value),
            };
            if self.draw_card(ui, c, opt, card, rect, id, many) {
                *pick = Some(opt.value.clone());
            }
        }
    }

    /// Draws one card in `rect` and returns whether it was picked.
    #[allow(clippy::too_many_arguments)]
    fn draw_card(
        &self,
        ui: &mut egui::Ui,
        c: &Colors,
        opt: &ChoiceOpt,
        card: Card,
        rect: egui::Rect,
        id: egui::Id,
        many: bool,
    ) -> bool {
        let mark = self.mark(&opt.value);
        let lock = mark.is_some_and(|m| m.lock);
        let on = self.is_on(&opt.value);
        let response = ui.interact(rect, id, egui::Sense::click());
        let role = if many {
            egui::Role::CheckBox
        } else {
            egui::Role::RadioButton
        };
        response.widget_info(|| egui::WidgetInfo::selected(role, !lock, on, &opt.title));
        let more: Vec<&str> = [Some(&opt.text), mark.and_then(|m| m.note.as_ref())]
            .into_iter()
            .flatten()
            .filter(|line| !line.is_empty())
            .map(String::as_str)
            .collect();
        if !more.is_empty() {
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_description(more.join(" ")));
        }
        if ui.is_rect_visible(rect) {
            if response.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(tokens::FOCUS_OFFSET),
                    tokens::R_CARD,
                    Stroke::new(FOCUS_RING, c.accent),
                    egui::StrokeKind::Outside,
                );
            }
            // A locked card is the whole card at 70 %: everything in it is drawn through one faded painter.
            let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(rect));
            if lock {
                inside.multiply_opacity(LOCK_OPACITY);
            }
            let (fill, edge) = if on {
                (c.tint, Stroke::new(2.0, c.accent))
            } else if response.hovered() {
                (c.hover, Stroke::new(1.0, c.line))
            } else {
                (c.raise2, Stroke::new(1.0, c.line))
            };
            inside
                .painter()
                .rect(rect, tokens::R_CARD, fill, edge, egui::StrokeKind::Inside);
            let left = rect.left() + 1.0 + tokens::PAD_CARD;
            let top = rect.top() + 1.0 + tokens::GAP_L;
            let centre = egui::pos2(left + MARK / 2.0, top + MARK_DROP + MARK / 2.0);
            paint_mark(&inside, c, centre, many, on);
            let mut x = left + MARK + tokens::GAP_L;
            let words_left = x;
            let mid = top + card.title_h / 2.0;
            if let Some(name) = mark.and_then(|m| m.icon) {
                let colour = if on { c.accent } else { c.text };
                Icon::new(name).color(colour).paint(
                    &inside,
                    egui::Rect::from_min_size(
                        egui::pos2(x, mid - icon::SIZE / 2.0),
                        egui::Vec2::splat(icon::SIZE),
                    ),
                );
                x += icon::SIZE + tokens::GAP_M;
            }
            let title_w = card.title.size().x;
            inside.painter().galley(
                egui::pos2(x, mid - card.title.size().y / 2.0),
                card.title,
                c.text,
            );
            if let Some(label) = mark.and_then(|m| m.tag.as_ref()) {
                let room = egui::Rect::from_min_max(
                    egui::pos2(x + title_w + tokens::GAP_M, top),
                    egui::pos2(rect.right(), top + card.title_h),
                );
                let mut child = inside.new_child(
                    egui::UiBuilder::new()
                        .max_rect(room)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                Tag::new(label.clone()).tone(Tone::Acc).show(&mut child);
            }
            let mut y = top + card.title_h;
            if let Some(text) = card.text {
                y += LINE_GAP;
                let h = text.size().y;
                inside
                    .painter()
                    .galley(egui::pos2(words_left, y), text, c.muted);
                y += h;
            }
            if let Some(note) = card.note {
                y += LINE_GAP;
                let h = note.size().y;
                let mut at = words_left;
                if lock {
                    Icon::new(IconName::Lock).color(c.muted).paint(
                        &inside,
                        egui::Rect::from_min_size(
                            egui::pos2(at, y + (h - LOCK) / 2.0),
                            egui::Vec2::splat(LOCK),
                        ),
                    );
                    at += LOCK + tokens::GAP_S;
                }
                inside.painter().galley(egui::pos2(at, y), note, c.muted);
            }
            if let Some(meta) = card.meta {
                // The meta line stands at the foot of the card, however high the card is.
                let at = rect.bottom() - 1.0 - tokens::GAP_L - meta.size().y;
                inside
                    .painter()
                    .galley(egui::pos2(words_left, at), meta, c.muted);
            }
        }
        let clicked = response.clicked();
        if !lock {
            response.on_hover_cursor(egui::CursorIcon::PointingHand);
        }
        clicked && !lock
    }
}

/// The round mark of a one-of option, or the checkbox of a many-of one.
fn paint_mark(ui: &egui::Ui, c: &Colors, centre: egui::Pos2, many: bool, on: bool) {
    let painter = ui.painter();
    if many {
        let square = egui::Rect::from_center_size(centre, egui::Vec2::splat(MARK));
        if on {
            painter.rect_filled(square, tokens::R_ROW, c.accent);
            Icon::new(IconName::Check).color(c.raise2).paint(
                ui,
                egui::Rect::from_center_size(centre, egui::Vec2::splat(CHECK)),
            );
        } else {
            painter.rect_stroke(
                square,
                tokens::R_ROW,
                Stroke::new(MARK_BORDER, c.muted),
                egui::StrokeKind::Inside,
            );
        }
    } else if on {
        // The accent border, the 3 px ring in the colour of a chosen card inside it, and the accent in the middle.
        painter.circle_filled(centre, MARK / 2.0, c.accent);
        painter.circle_filled(centre, MARK / 2.0 - MARK_BORDER, c.tint_choice);
        painter.circle_filled(centre, MARK / 2.0 - MARK_BORDER - 3.0, c.accent);
    } else {
        painter.circle_stroke(
            centre,
            (MARK - MARK_BORDER) / 2.0,
            Stroke::new(MARK_BORDER, c.muted),
        );
    }
}

crate::texts!(DEMO {
    DEMO_HOW = "How to download";
    DEMO_AUTO = "Automatic";
    DEMO_AUTO_TEXT = "With a Premium key the Toolbox downloads every file itself.";
    DEMO_MANUAL = "Manual";
    DEMO_MANUAL_TEXT = "A guide takes you through each mod page, one at a time.";
    DEMO_PROFILES = "Profiles";
    DEMO_BEAUTIFUL = "Beautiful";
    DEMO_BEAUTIFUL_TEXT = "The best looks a strong computer can run.";
    DEMO_BALANCED = "Balanced";
    DEMO_BALANCED_TEXT = "Good looks at a steady frame rate.";
    DEMO_FAST = "Fast";
    DEMO_FAST_TEXT = "For older computers and laptops.";
    DEMO_RECOMMENDED = "Recommended";
    DEMO_MODS = "86 mods";
    DEMO_STABLE = "Tested stable";
    DEMO_UNTESTED = "Not tested yet";
    DEMO_COMPAT = "Compatibility";
    DEMO_WMX = "Weapon Mods Expanded patch";
    DEMO_WMX_TEXT = "Scopes on WMX weapons.";
    DEMO_HAVE = "You have this mod";
    DEMO_WRP = "Weapon Retexture Project patch";
    DEMO_WRP_TEXT = "Scopes on the retextured weapons.";
    DEMO_LOCKED = "Locked by the collection: needs WRP";
});

/// What the gallery demo keeps between frames.
#[derive(Debug, Clone, Default)]
struct DemoState {
    how: String,
    profile: String,
    patches: Vec<String>,
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let how = [
        ChoiceOpt::new("auto", DEMO_AUTO, DEMO_AUTO_TEXT),
        ChoiceOpt::new("man", DEMO_MANUAL, DEMO_MANUAL_TEXT),
    ];
    let profiles = [
        ChoiceOpt::new("b", DEMO_BEAUTIFUL, DEMO_BEAUTIFUL_TEXT),
        ChoiceOpt::new("m", DEMO_BALANCED, DEMO_BALANCED_TEXT),
        ChoiceOpt::new("f", DEMO_FAST, DEMO_FAST_TEXT),
    ];
    let profile_marks = BTreeMap::from([
        (
            "b".to_owned(),
            Mark::new()
                .icon(IconName::Star)
                .meta(DEMO_MODS, None)
                .meta(DEMO_UNTESTED, Tone::Warn),
        ),
        (
            "m".to_owned(),
            Mark::new()
                .tag(DEMO_RECOMMENDED)
                .meta(DEMO_MODS, None)
                .meta(DEMO_STABLE, Tone::Ok),
        ),
        ("f".to_owned(), Mark::new().icon(IconName::Bolt)),
    ]);
    let patches = [
        ChoiceOpt::new("wmx", DEMO_WMX, DEMO_WMX_TEXT),
        ChoiceOpt::new("wrp", DEMO_WRP, DEMO_WRP_TEXT),
    ];
    let patch_marks = BTreeMap::from([
        ("wmx".to_owned(), Mark::new().tag(DEMO_HAVE)),
        ("wrp".to_owned(), Mark::new().note(DEMO_LOCKED).lock(true)),
    ]);
    let key = ui.scope_id().with("choice-demo");
    super::state::with(
        ui,
        key,
        || DemoState {
            how: "auto".to_owned(),
            profile: "m".to_owned(),
            patches: vec!["wmx".to_owned()],
        },
        |ui, state| {
            Choice::new(&mut state.how, &how, DEMO_HOW).show(ui);
            Choice::new(&mut state.profile, &profiles, DEMO_PROFILES)
                .marks(&profile_marks)
                .cols(3)
                .divided(true)
                .show(ui);
            Choice::multi(&mut state.patches, &patches, DEMO_COMPAT)
                .marks(&patch_marks)
                .cols(2)
                .show(ui);
        },
    );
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

    fn opts() -> Vec<ChoiceOpt> {
        vec![
            ChoiceOpt::new(
                "auto",
                "Automatic",
                "The Toolbox downloads every file itself.",
            ),
            ChoiceOpt::new("man", "Manual", "A guide takes you through each page."),
            ChoiceOpt::new("off", "Later", ""),
        ]
    }

    fn marks() -> BTreeMap<String, Mark> {
        BTreeMap::from([
            (
                "auto".to_owned(),
                Mark::new()
                    .tag("Recommended")
                    .icon(IconName::Bolt)
                    .meta("86 mods", None)
                    .meta("Tested stable", Tone::Ok),
            ),
            (
                "off".to_owned(),
                Mark::new().note("Locked by the collection").lock(true),
            ),
        ])
    }

    /// The page: the model and what was picked.
    #[derive(Default)]
    struct Page {
        value: String,
        ticked: Vec<String>,
        picks: Vec<String>,
        changes: u32,
    }

    fn one(ui: &mut egui::Ui, page: &mut Page) {
        let (opts, marks) = (opts(), marks());
        let out = Choice::new(&mut page.value, &opts, "How to download")
            .marks(&marks)
            .show(ui);
        page.picks.extend(out.pick);
        page.changes += u32::from(out.response.changed());
    }

    fn many(ui: &mut egui::Ui, page: &mut Page) {
        let (opts, marks) = (opts(), marks());
        let out = Choice::multi(&mut page.ticked, &opts, "Patches")
            .marks(&marks)
            .show(ui);
        page.picks.extend(out.pick);
        page.changes += u32::from(out.response.changed());
    }

    #[test]
    fn a_click_in_a_many_of_choice_ticks_and_unticks() {
        let ticked = vec!["a".to_owned()];
        assert_eq!(toggled(&ticked, "b"), ["a", "b"]);
        assert_eq!(toggled(&ticked, "a"), Vec::<String>::new());
        assert_eq!(toggled(&[], "a"), ["a"]);
    }

    #[test]
    fn the_parts_of_a_meta_line_have_their_tones() {
        let c = colours();
        assert_eq!(meta_colour(None, &c), c.muted);
        assert_eq!(meta_colour(Some(Tone::Ok), &c), c.ok);
        assert_eq!(meta_colour(Some(Tone::Warn), &c), c.warn);
        assert_eq!(meta_colour(Some(Tone::Err), &c), c.err);
        assert_eq!(meta_colour(Some(Tone::Acc), &c), c.muted);
        assert_ne!(Choice::id_of("how", "auto"), Choice::id_of("how", "man"));
    }

    #[test]
    fn the_cards_are_radios_in_a_group_and_a_click_chooses() {
        use egui::accesskit::Toggled;
        let mut h = testing::harness_state(
            Page {
                value: "auto".to_owned(),
                ..Page::default()
            },
            one,
        );
        assert!(
            h.query_by_role_and_label(egui::Role::RadioGroup, "How to download")
                .is_some()
        );
        let auto = testing::node(&h, egui::Role::RadioButton, "Automatic");
        assert_eq!(auto.accesskit_node().toggled(), Some(Toggled::True));
        assert_eq!(
            auto.accesskit_node().description().as_deref(),
            Some("The Toolbox downloads every file itself.")
        );
        let manual = testing::node(&h, egui::Role::RadioButton, "Manual");
        assert_eq!(manual.accesskit_node().toggled(), Some(Toggled::False));
        testing::assert_close(manual.rect().top() - auto.rect().bottom(), tokens::GAP_M);
        testing::assert_close(manual.rect().width(), auto.rect().width());
        assert!(h.query_by_label("Recommended").is_some(), "the tag");
        manual.click();
        h.run_steps(2);
        assert_eq!(h.state().value, "man");
        assert_eq!(h.state().picks, ["man"]);
        assert_eq!(h.state().changes, 1);
        testing::node(&h, egui::Role::RadioButton, "Manual").click();
        h.run_steps(2);
        assert_eq!(
            h.state().picks,
            ["man", "man"],
            "the chosen card reports pick again"
        );
        assert_eq!(h.state().changes, 1);
    }

    #[test]
    fn a_locked_card_cannot_be_changed() {
        let mut h = testing::harness_state(Page::default(), one);
        let later = testing::node(&h, egui::Role::RadioButton, "Later");
        assert!(later.accesskit_node().is_disabled());
        assert_eq!(
            later.accesskit_node().description().as_deref(),
            Some("Locked by the collection")
        );
        later.click();
        h.run_steps(2);
        assert_eq!(h.state().value, "");
        assert!(h.state().picks.is_empty());
    }

    #[test]
    fn a_many_of_choice_is_a_group_of_checkboxes() {
        use egui::accesskit::Toggled;
        let mut h = testing::harness_state(Page::default(), many);
        assert!(
            h.query_by_role_and_label(egui::Role::Group, "Patches")
                .is_some()
        );
        testing::node(&h, egui::Role::CheckBox, "Automatic").click();
        h.run_steps(2);
        testing::node(&h, egui::Role::CheckBox, "Manual").click();
        h.run_steps(2);
        assert_eq!(h.state().ticked, ["auto", "man"]);
        let auto = testing::node(&h, egui::Role::CheckBox, "Automatic");
        assert_eq!(auto.accesskit_node().toggled(), Some(Toggled::True));
        auto.click();
        h.run_steps(2);
        assert_eq!(h.state().ticked, ["man"]);
        assert_eq!(h.state().changes, 3);
        let c = colours();
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.fill == c.accent && (r.rect.width() - MARK).abs() < 0.1),
            "the ticked box"
        );
    }

    #[test]
    fn a_chosen_card_is_tinted_with_the_accent_edge_and_the_others_are_plain() {
        let c = colours();
        let h = testing::harness_state(
            Page {
                value: "man".to_owned(),
                ..Page::default()
            },
            one,
        );
        let cards: Vec<_> = testing::rects(&h)
            .into_iter()
            .filter(|r| r.corner_radius == egui::CornerRadius::from(tokens::R_CARD))
            .collect();
        let chosen = cards.iter().find(|r| r.fill == c.tint).expect("the chosen");
        assert_eq!(chosen.stroke, Stroke::new(2.0, c.accent));
        let plain = cards.iter().find(|r| r.fill == c.raise2).expect("a plain");
        assert_eq!(plain.stroke, Stroke::new(1.0, c.line));
        assert_eq!(testing::text_colour(&h, "Manual"), Some(c.text));
        assert_eq!(
            testing::text_colour(&h, "A guide takes you through each page."),
            Some(c.muted)
        );
    }

    #[test]
    fn a_card_under_the_pointer_is_lit_and_a_focused_one_is_ringed() {
        let c = colours();
        let mut h = testing::harness_state(Page::default(), one);
        testing::node(&h, egui::Role::RadioButton, "Manual").hover();
        h.run_steps(2);
        assert!(testing::painted(&h, c.hover));
        testing::node(&h, egui::Role::RadioButton, "Manual").focus();
        h.run_steps(2);
        assert!(
            testing::rects(&h).iter().any(|r| r.stroke.color == c.accent
                && (r.stroke.width - FOCUS_RING).abs() < f32::EPSILON)
        );
        h.key_press(egui::Key::Space);
        h.run_steps(2);
        assert_eq!(h.state().value, "man", "Space chooses the focused card");
    }

    #[test]
    fn cards_side_by_side_are_equally_wide_and_high_and_keys_make_their_ids() {
        let mut h = testing::harness_state(String::new(), |ui, value| {
            let (opts, marks) = (opts(), marks());
            Choice::new(value, &opts, "Side by side")
                .marks(&marks)
                .cols(2)
                .divided(true)
                .keys("how")
                .show(ui);
        });
        let auto = testing::node(&h, egui::Role::RadioButton, "Automatic").rect();
        let manual = testing::node(&h, egui::Role::RadioButton, "Manual").rect();
        let later = testing::node(&h, egui::Role::RadioButton, "Later").rect();
        testing::assert_close(auto.top(), manual.top());
        testing::assert_close(auto.height(), manual.height());
        testing::assert_close(auto.height(), later.height());
        testing::assert_close(auto.width(), manual.width());
        testing::assert_close(manual.left() - auto.right(), tokens::GAP_M);
        testing::assert_close(later.left(), auto.left());
        testing::assert_close(later.top() - auto.bottom(), tokens::GAP_M);
        let room = testing::probe(|ui| ui.available_width());
        testing::assert_close(auto.width() * 2.0 + tokens::GAP_M, room);
        h.ctx
            .memory_mut(|m| m.request_focus(Choice::id_of("how", "man")));
        h.run_steps(2);
        assert!(testing::node(&h, egui::Role::RadioButton, "Manual").is_focused());
    }

    #[test]
    fn the_room_around_the_cards_and_the_line_of_a_divided_choice() {
        let opts = opts();
        let (plain, divided, card) = testing::probe(|ui| {
            let mut value = String::new();
            let gap = ui.spacing().item_spacing.y;
            let top = ui.cursor().top();
            Choice::new(&mut value, &opts[..1], "One").show(ui);
            let mid = ui.cursor().top();
            Choice::new(&mut value, &opts[..1], "Two")
                .divided(true)
                .show(ui);
            let low = ui.cursor().top();
            let choice = Choice::new(&mut value, &opts[..1], "Three");
            let card = choice.card(ui, &colours(), &opts[0], ui.available_width());
            (
                mid - top - gap,
                low - mid - gap,
                card.content_h + 2.0 * (tokens::GAP_L + 1.0),
            )
        });
        testing::assert_close(plain, tokens::GAP_S + card + tokens::GAP_M);
        testing::assert_close(divided - plain, 1.0 + tokens::PAD_CARD);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Group, DEMO_COMPAT)
                .is_some()
        );
    }
}
