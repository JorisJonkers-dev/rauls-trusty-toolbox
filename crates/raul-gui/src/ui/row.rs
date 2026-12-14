// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiRow.vue`: THE list row. The grid comes from the group the row is in (`Group::parts`), so every
//! row of a list and its header line up; outside a group the row's own props make the grid. Parts left to right,
//! each a slot or a prop: grip, num, lead, name + note + sub + extra, tags, meta, bar, acts, sw, menu, chev.
//! `click`: the row opens on a click or Enter and reports `open`; `open` shows the `detail` slot.
//!
//! A prop and a slot of the demo often share a name (`lead`, `name`, `sub`, `tags`, `bar`, `acts`, `sw`, `menu`):
//! the prop keeps the name and the slot is `lead_slot`, `name_slot` and so on; `extra`, `detail` and
//! `meta_slot` have no prop to clash with.
//!
//! Not ported as written: `cls` is [`Cls`], the three classes the row styles itself (a class of a page's own sheet
//! has no meaning here); `reorder` takes only the focus key, because the page that draws the row knows what
//! moves: it reads [`RowOutput::moved`] (Alt+Up, Alt+Down on the name) and [`RowOutput::grip`] (the drag of the
//! handle). Added: [`Row::last`], because egui has no `:last-child` for the last row of a group.
//!
//! What a slot draws is measured once it is drawn, so a row with slots finds its height and its `max-content`
//! columns on its second frame.

use super::context::{self, Area, Place};
use super::grid::{self, Part, RowParts, Track};
use super::icon::Icon;
use super::state;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32, CornerRadius, Stroke};
use std::sync::Arc;

crate::texts!(TEXTS {
    GRIP_MOVE = "Drag to move. Keyboard: Alt+Up or Alt+Down.";
    MOVE_NAMED = "Move {name}";
    GRIP_FIXED = "Fixed position";
    DETAILS_FOR = "Details for";
    THIS_ROW = "this row";
});

/// `grip`: the drag handle of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Grip {
    /// No handle and no column for it (`false`).
    #[default]
    No,
    /// A handle (`true`).
    Yes,
    /// A handle that cannot be dragged: muted (`'fixed'`).
    Fixed,
    /// No handle, but the column is kept (`'off'`).
    Off,
}

/// `chev`: the fold chevron of the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Chev {
    /// No chevron and no column for it (`false`).
    #[default]
    No,
    /// The chevron (`true`).
    Yes,
    /// No chevron, but the column is kept (`'off'`).
    Off,
}

/// `cls`: the classes the row draws itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cls {
    /// `dragsrc`: the row that is being dragged: faint.
    Dragsrc,
    /// `moved`: a row that moved in the load order: an accent edge on its left.
    Moved,
    /// `ui-jnow`: the running item of the job card's list.
    Jnow,
}

/// Where Alt+Up or Alt+Down on the name moves the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    /// One place up.
    Up,
    /// One place down.
    Down,
}

/// The line height of the demo's text (`line-height` in `base.css`), as a factor of the font size.
pub const LINE_HEIGHT: f32 = 1.35;
/// The width a meta column has when `mw` names none.
pub const META_W: f32 = 120.0;
/// The side of the handle and of the chevron.
pub const GRIP_ICON: f32 = 16.0;
/// The width of the handle's own box, wider than its column.
pub const GRIP_W: f32 = 22.0;
/// The width of the number's own box: the number ends here.
pub const NUM_W: f32 = 26.0;
/// The side of the icon in front of the name.
pub const NAME_ICON: f32 = 18.0;
/// The gap between tags, and between the buttons of the actions column.
pub const CELL_GAP: f32 = 6.0;
/// The least height of the switch cell.
pub const SW_MIN_H: f32 = 44.0;
/// The least height of a row of the job card's list.
pub const JOBS_MIN_H: f32 = 44.0;
/// The vertical padding of the grid line.
pub const PAD_Y: f32 = 2.0;
/// The vertical padding of a boxed row (in a panel).
pub const BOX_PAD_Y: f32 = 6.0;
/// The width of the accent edge of a row that moved.
pub const MOVED_EDGE: f32 = 3.0;
/// The opacity of the row that is being dragged.
pub const DRAGSRC_OPACITY: f32 = 0.35;
/// The opacity of a handle at rest, and of a fixed one.
const GRIP_OPACITY: (f32, f32) = (0.5, 0.35);
/// The text size of the line under the name, and of a meta column, in rem.
const SUB_REM: f32 = 0.86;
const META_REM: f32 = 0.84;
/// The name in the code font is this much of the text size.
const MONO_EM: f32 = 0.9;

/// A slot: what the caller draws in one part of the row.
pub(super) type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// What [`Row::show`] reports.
#[derive(Debug)]
pub struct RowOutput {
    /// The response of the grid line: the control of a `click` row.
    pub response: egui::Response,
    /// `@open`: the row was clicked, Enter or Space was pressed on it, or its chevron was clicked.
    pub open: bool,
    /// Alt+Up or Alt+Down was pressed on the name of a row that can be reordered.
    pub moved: Option<Move>,
    /// The handle of a row that can be reordered: the page reads its drag (`drag_started`, `dragged`,
    /// `drag_stopped`).
    pub grip: Option<egui::Response>,
}

/// What a row remembers between frames: the sizes of what it drew, known only once it is drawn.
#[derive(Debug, Clone, Default, PartialEq)]
struct Measured {
    /// The height of the highest cell.
    content: f32,
    /// The height of the name, the line under it and the extra slot together.
    name: f32,
    /// The width of what each column holds.
    widths: Vec<f32>,
}

impl Measured {
    fn differs(&self, other: &Measured) -> bool {
        let far = |a: f32, b: f32| (a - b).abs() > 0.5;
        far(self.content, other.content)
            || far(self.name, other.name)
            || self.widths.len() != other.widths.len()
            || self
                .widths
                .iter()
                .zip(&other.widths)
                .any(|(a, b)| far(*a, *b))
    }
}

/// The box of the grid line: what the row's place makes of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    pad_x: f32,
    pad_y: f32,
    min_height: f32,
    /// A box with a border and a fill of its own (a panel, a download run).
    boxed: bool,
    /// The line under the row.
    divider: bool,
}

/// Where a slot's content sits in its column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    Start,
    Centre,
    End,
}

/// One column of the row and how a slot is laid out in it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cell {
    pub(super) rect: egui::Rect,
    /// The width of what the slot drew last frame.
    pub(super) was: f32,
    pub(super) hold: Hold,
    pub(super) spacing: egui::Vec2,
    pub(super) place: Place,
    pub(super) colour: Option<Color32>,
}

impl Cell {
    /// Draws `slot` in the column, centred on the row's line; returns the size of what it drew.
    pub(super) fn show(self, ui: &mut egui::Ui, salt: &str, slot: Slot<'_>) -> egui::Vec2 {
        let left = match self.hold {
            Hold::Start => self.rect.left(),
            Hold::Centre => self.rect.center().x - self.was / 2.0,
            Hold::End => self.rect.right() - self.was,
        };
        let room = egui::Rect::from_min_max(
            egui::pos2(left, self.rect.top()),
            egui::pos2(self.rect.right().max(left), self.rect.bottom()),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(salt)
                .max_rect(room)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.spacing_mut().item_spacing = self.spacing;
        if let Some(colour) = self.colour {
            child.visuals_mut().override_text_color = Some(colour);
        }
        context::in_place(&mut child, self.place, slot);
        let drawn = child.min_rect();
        if drawn.width() > 0.0 {
            // The content is centred on the line, so its height is twice what lies under the middle.
            let height = 2.0 * (drawn.bottom() - self.rect.center().y);
            egui::vec2(drawn.width(), height.max(0.0))
        } else {
            egui::Vec2::ZERO
        }
    }
}

/// The format of a run of text with the demo's line height.
pub fn text_format(font: egui::FontId, colour: Color32) -> egui::text::TextFormat {
    let line_height = Some(font.size * LINE_HEIGHT);
    egui::text::TextFormat {
        line_height,
        ..egui::text::TextFormat::simple(font, colour)
    }
}

/// One line of text, cut with an ellipsis at `width` (the demo's `text-overflow: ellipsis`). Each run has its
/// own format.
pub fn one_line(
    ui: &egui::Ui,
    runs: &[(&str, egui::text::TextFormat)],
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    for (text, format) in runs {
        job.append(text, 0.0, format.clone());
    }
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// Text that wraps at `width` with the demo's line height.
pub fn wrapped(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.append(text, 0.0, text_format(font, colour));
    job.wrap = egui::text::TextWrapping::wrap_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// Reports `rect` as a line of text to assistive technology, under `id`.
pub fn text_node(ui: &egui::Ui, rect: egui::Rect, id: egui::Id, text: &str) -> egui::Response {
    let response = ui.interact(rect, id, egui::Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text));
    response
}

/// Alt+Up or Alt+Down pressed while `id` has the keyboard: the arrows then move what is focused, not the focus.
pub fn alt_arrows(ui: &egui::Ui, id: egui::Id) -> Option<Move> {
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            egui::EventFilter {
                vertical_arrows: true,
                ..egui::EventFilter::default()
            },
        );
    });
    ui.input_mut(|i| {
        if i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp) {
            Some(Move::Up)
        } else if i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown) {
            Some(Move::Down)
        } else {
            None
        }
    })
}

/// The keyboard focus ring of `base.css` around `rect`.
pub fn focus_ring(ui: &egui::Ui, rect: egui::Rect) {
    ui.painter().rect_stroke(
        rect.expand(tokens::FOCUS_OFFSET),
        CornerRadius::ZERO,
        Stroke::new(tokens::FOCUS_WIDTH, tokens::colors(ui).focus),
        egui::StrokeKind::Outside,
    );
}

/// THE list row (`UiRow`).
#[must_use]
pub struct Row<'a> {
    parts: Option<RowParts>,
    grip: Grip,
    num: Option<String>,
    lead: bool,
    lead_text: bool,
    lw: Track,
    name: Option<String>,
    note: Option<String>,
    sub: Option<String>,
    tags: bool,
    tw: Track,
    meta: Vec<String>,
    mw: Vec<Track>,
    bar: bool,
    bw: Track,
    acts: bool,
    aw: Track,
    sw: bool,
    menu: bool,
    chev: Chev,
    bar_end: bool,
    click: bool,
    open: bool,
    dim: bool,
    dragsrc: bool,
    moved: bool,
    jnow: bool,
    mono: bool,
    reorder: Option<egui::Id>,
    icon: Option<IconName>,
    tall: bool,
    last: bool,
    lead_slot: Option<Slot<'a>>,
    name_slot: Option<Slot<'a>>,
    sub_slot: Option<Slot<'a>>,
    extra: Option<Slot<'a>>,
    tags_slot: Option<Slot<'a>>,
    meta_slots: Vec<(usize, Slot<'a>)>,
    bar_slot: Option<Slot<'a>>,
    acts_slot: Option<Slot<'a>>,
    sw_slot: Option<Slot<'a>>,
    menu_slot: Option<Slot<'a>>,
    detail: Option<Slot<'a>>,
}

impl Default for Row<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Row<'a> {
    /// A row without parts; give it a `name`.
    pub fn new() -> Self {
        Self {
            parts: None,
            grip: Grip::No,
            num: None,
            lead: false,
            lead_text: false,
            lw: Track::Px(24.0),
            name: None,
            note: None,
            sub: None,
            tags: false,
            tw: Track::Px(200.0),
            meta: Vec::new(),
            mw: Vec::new(),
            bar: false,
            bw: Track::Px(220.0),
            acts: false,
            aw: Track::MaxContent,
            sw: false,
            menu: false,
            chev: Chev::No,
            bar_end: false,
            click: false,
            open: false,
            dim: false,
            dragsrc: false,
            moved: false,
            jnow: false,
            mono: false,
            reorder: None,
            icon: None,
            tall: false,
            last: false,
            lead_slot: None,
            name_slot: None,
            sub_slot: None,
            extra: None,
            tags_slot: None,
            meta_slots: Vec::new(),
            bar_slot: None,
            acts_slot: None,
            sw_slot: None,
            menu_slot: None,
            detail: None,
        }
    }

    /// `parts`: this row's own grid; it wins over the group's.
    pub fn parts(mut self, parts: RowParts) -> Self {
        self.parts = Some(parts);
        self
    }

    /// `grip`: the drag handle.
    pub fn grip(mut self, grip: Grip) -> Self {
        self.grip = grip;
        self
    }

    /// `num`: the row number (a number or a text; empty keeps the column).
    #[allow(clippy::needless_pass_by_value)]
    pub fn num(mut self, num: impl ToString) -> Self {
        self.num = Some(num.to_string());
        self
    }

    /// `lead`: the row has a leading icon column, also without the slot.
    pub fn lead(mut self, lead: bool) -> Self {
        self.lead = lead;
        self
    }

    /// `leadText`: the lead is a muted text (a date), written from the start of its column like its header.
    pub fn lead_text(mut self, lead_text: bool) -> Self {
        self.lead_text = lead_text;
        self
    }

    /// `lw`: the width of the leading icon column (24 px).
    pub fn lw(mut self, lw: Track) -> Self {
        self.lw = lw;
        self
    }

    /// `name`: the name of the row.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// `note`: a quiet word after the name.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// `sub`: a muted line under the name.
    #[allow(clippy::should_implement_trait)]
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// `tags`: the row has a tags column, also without the slot.
    pub fn tags(mut self, tags: bool) -> Self {
        self.tags = tags;
        self
    }

    /// `tw`: the width of the tags column (200 px).
    pub fn tw(mut self, tw: Track) -> Self {
        self.tw = tw;
        self
    }

    /// `meta`: the text of each meta column.
    pub fn meta<S: Into<String>>(mut self, meta: impl IntoIterator<Item = S>) -> Self {
        self.meta = meta.into_iter().map(Into::into).collect();
        self
    }

    /// `mw`: the width of each meta column (120 px where none is given).
    pub fn mw(mut self, mw: impl IntoIterator<Item = Track>) -> Self {
        self.mw = mw.into_iter().collect();
        self
    }

    /// `bar`: the row has a bar column, also without the slot.
    pub fn bar(mut self, bar: bool) -> Self {
        self.bar = bar;
        self
    }

    /// `bw`: the width of the bar column (220 px).
    pub fn bw(mut self, bw: Track) -> Self {
        self.bw = bw;
        self
    }

    /// `acts`: the row has an actions column, also without the slot.
    pub fn acts(mut self, acts: bool) -> Self {
        self.acts = acts;
        self
    }

    /// `aw`: the width of the actions column (as wide as its buttons).
    pub fn aw(mut self, aw: Track) -> Self {
        self.aw = aw;
        self
    }

    /// `sw`: the row has a switch column, also without the slot.
    pub fn sw(mut self, sw: bool) -> Self {
        self.sw = sw;
        self
    }

    /// `menu`: the row has a menu column, also without the slot.
    pub fn menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }

    /// `chev`: the fold chevron.
    pub fn chev(mut self, chev: Chev) -> Self {
        self.chev = chev;
        self
    }

    /// `barEnd`: the bar column holds buttons: they sit at its end.
    pub fn bar_end(mut self, bar_end: bool) -> Self {
        self.bar_end = bar_end;
        self
    }

    /// `click`: the row opens on a click or Enter.
    pub fn click(mut self, click: bool) -> Self {
        self.click = click;
        self
    }

    /// `open`: the row is open: the selected fill, and the `detail` slot under it.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `dim`: the name is muted (a mod that is off).
    pub fn dim(mut self, dim: bool) -> Self {
        self.dim = dim;
        self
    }

    /// `cls`: one of the classes the row draws itself; call it once for each.
    pub fn cls(mut self, cls: Cls) -> Self {
        match cls {
            Cls::Dragsrc => self.dragsrc = true,
            Cls::Moved => self.moved = true,
            Cls::Jnow => self.jnow = true,
        }
        self
    }

    /// `mono`: the name in the code font (a file name).
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// `reorder`: the row can be moved by dragging its handle or with Alt+Up and Alt+Down on its name; `k` is the
    /// focus key the name gets.
    pub fn reorder(mut self, k: egui::Id) -> Self {
        self.reorder = Some(k);
        self
    }

    /// `icon`: a small icon in front of the name (the engine, a bundle).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `tall`: a higher row whose line under the name may wrap (an account, a key).
    pub fn tall(mut self, tall: bool) -> Self {
        self.tall = tall;
        self
    }

    /// The row is the last of its list (CSS `:last-child`): in a group it has no line under it.
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    /// The `lead` slot: the leading icon.
    pub fn lead_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.lead_slot = Some(Box::new(slot));
        self
    }

    /// The `name` slot: in place of the name.
    pub fn name_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.name_slot = Some(Box::new(slot));
        self
    }

    /// The `sub` slot: in place of the line under the name.
    pub fn sub_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.sub_slot = Some(Box::new(slot));
        self
    }

    /// The `extra` slot: under the name and its line.
    pub fn extra(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.extra = Some(Box::new(slot));
        self
    }

    /// The `tags` slot.
    pub fn tags_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.tags_slot = Some(Box::new(slot));
        self
    }

    /// The `meta<index>` slot: in place of the text of that meta column.
    pub fn meta_slot(mut self, index: usize, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.meta_slots.push((index, Box::new(slot)));
        self
    }

    /// The `bar` slot.
    pub fn bar_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.bar_slot = Some(Box::new(slot));
        self
    }

    /// The `acts` slot: the buttons of the row.
    pub fn acts_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.acts_slot = Some(Box::new(slot));
        self
    }

    /// The `sw` slot: the switch.
    pub fn sw_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.sw_slot = Some(Box::new(slot));
        self
    }

    /// The `menu` slot: the menu button.
    pub fn menu_slot(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.menu_slot = Some(Box::new(slot));
        self
    }

    /// The `detail` slot: shown under the row while it is open.
    pub fn detail(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.detail = Some(Box::new(slot));
        self
    }

    /// The grid the row's own props and slots make.
    fn own_parts(&self) -> RowParts {
        RowParts {
            grip: self.grip != Grip::No,
            num: self.num.is_some(),
            lead: (self.lead || self.lead_slot.is_some()).then_some(self.lw),
            tags: (self.tags || self.tags_slot.is_some()).then_some(self.tw),
            meta: (0..self.meta.len())
                .map(|i| self.mw.get(i).copied().unwrap_or(Track::Px(META_W)))
                .collect(),
            bar: (self.bar || self.bar_slot.is_some()).then_some(self.bw),
            acts: (self.acts || self.acts_slot.is_some()).then_some(self.aw),
            sw: self.sw || self.sw_slot.is_some(),
            menu: self.menu || self.menu_slot.is_some(),
            chev: self.chev != Chev::No,
        }
    }

    /// Whether the row has a line under its name.
    fn has_sub(&self) -> bool {
        self.sub.as_ref().is_some_and(|s| !s.is_empty()) || self.sub_slot.is_some()
    }

    /// The name and the note as one line: what a screen reader calls the row.
    fn label(&self) -> String {
        let name = self.name.clone().unwrap_or_default();
        match self.note.as_ref().filter(|n| !n.is_empty()) {
            Some(note) => format!("{name} \u{b7} {note}"),
            None => name,
        }
    }

    fn look(&self, place: Option<Place>, area: Option<Area>) -> Look {
        let mut look = Look {
            pad_x: tokens::GAP_M,
            pad_y: if self.has_sub() { tokens::GAP_M } else { PAD_Y },
            min_height: if self.tall {
                tokens::ROW_H_TALL
            } else {
                tokens::H
            },
            boxed: false,
            divider: area != Some(Area::Setup),
        };
        match place {
            Some(Place::Panel) => {
                look.boxed = true;
                look.pad_x = tokens::PAD_CARD;
                look.pad_y = BOX_PAD_Y;
            }
            Some(Place::Run) => {
                look.boxed = true;
                look.pad_x = tokens::PAD_CARD;
                look.pad_y = PAD_Y;
                look.min_height = tokens::ROW_H_COMPACT;
            }
            Some(Place::Jobs) => look.min_height = JOBS_MIN_H,
            Some(Place::Grouped) if self.last => look.divider = false,
            _ => {}
        }
        look
    }

    /// The fill of the whole row (the grid line and the detail), in the order the demo's rules win.
    fn fill(&self, c: &Colors, place: Option<Place>, area: Option<Area>, hovered: bool) -> Color32 {
        if place == Some(Place::Grouped) {
            if hovered {
                c.hover
            } else if area == Some(Area::Page) {
                Color32::TRANSPARENT
            } else {
                c.bg
            }
        } else if self.open {
            c.sel
        } else if hovered {
            c.hover
        } else {
            Color32::TRANSPARENT
        }
    }

    /// The fill of the grid line over the row's own.
    fn line_fill(&self, c: &Colors, boxed: bool, hovered: bool, focused: bool) -> Color32 {
        if self.click && hovered {
            if self.open {
                Color32::TRANSPARENT
            } else {
                c.hover
            }
        } else if boxed {
            c.raise2
        } else if focused {
            c.sel
        } else {
            Color32::TRANSPARENT
        }
    }

    /// The colour of the name.
    fn name_colour(&self, c: &Colors, place: Option<Place>) -> Color32 {
        if self.jnow && place == Some(Place::Jobs) {
            c.text
        } else if self.dim {
            c.muted
        } else {
            c.text
        }
    }

    /// Draws the row and returns what happened to it.
    pub fn show(self, ui: &mut egui::Ui) -> RowOutput {
        ui.scope(|ui| self.draw(ui)).inner
    }

    fn draw(mut self, ui: &mut egui::Ui) -> RowOutput {
        let c = tokens::colors(ui);
        let place = context::place(ui);
        let area = context::area(ui);
        let parts = match self.parts.take().or_else(|| grid::row_parts(ui)) {
            Some(parts) => parts,
            None => self.own_parts(),
        };
        let grid = grid::row_grid(&parts);
        let look = self.look(place, area);
        let inside = if self.open {
            Place::RowOpen
        } else {
            Place::Row
        };
        // What a slot draws keeps the app's own spacing, whatever gap the list around the row has.
        let spacing = ui.ctx().global_style().spacing.item_spacing;
        ui.spacing_mut().item_spacing.y = 0.0;
        if self.dragsrc {
            ui.multiply_opacity(DRAGSRC_OPACITY);
        }
        let back = ui.painter().add(egui::Shape::Noop);

        let id = ui.next_auto_id();
        let key = id.with("row");
        let known = state::get::<Measured>(ui.ctx(), key);
        let name_font = if self.mono {
            tokens::mono(ui, MONO_EM * tokens::FS)
        } else {
            tokens::regular(ui, tokens::FS)
        };
        let sub_font = tokens::regular(ui, tokens::rem(SUB_REM));
        let first = known.is_none();
        let was = known.unwrap_or_else(|| {
            let mut name = name_font.size * LINE_HEIGHT;
            if self.has_sub() {
                name += sub_font.size * LINE_HEIGHT;
            }
            Measured {
                content: name,
                name,
                widths: Vec::new(),
            }
        });
        let edge = if look.boxed { 1.0 } else { 0.0 };
        let height = (was.content + 2.0 * (look.pad_y + edge)).max(look.min_height);
        let sense = if self.click {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (line, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), height), sense);
        let label = self.label();
        if self.click {
            let open = self.open;
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_expanded(open));
        }
        let over_line = ui.rect_contains_pointer(line);
        let line_fill = self.line_fill(&c, look.boxed, over_line, response.has_focus());
        let radius = if look.boxed {
            CornerRadius::from(tokens::R_ROW)
        } else {
            CornerRadius::ZERO
        };
        if line_fill != Color32::TRANSPARENT {
            ui.painter().rect_filled(line, radius, line_fill);
        }
        if look.boxed {
            ui.painter().rect_stroke(
                line,
                radius,
                Stroke::new(1.0, c.line),
                egui::StrokeKind::Inside,
            );
        }

        let inner = line.shrink2(egui::vec2(look.pad_x + edge, look.pad_y + edge));
        let columns = grid.columns(inner.width(), tokens::GAP_M, |i| {
            was.widths.get(i).copied().unwrap_or(0.0)
        });
        let column = |n: usize| {
            let range = columns[n - 1];
            egui::Rect::from_x_y_ranges(
                egui::Rangef::new(inner.left() + range.min, inner.left() + range.max),
                inner.y_range(),
            )
        };
        let mid = inner.center().y;
        let mut now = Measured {
            content: 0.0,
            name: 0.0,
            widths: vec![0.0; grid.count],
        };
        let cell = |n: usize, hold: Hold, gap: f32| Cell {
            rect: column(n),
            was: was.widths.get(n - 1).copied().unwrap_or(0.0),
            hold,
            spacing: egui::vec2(gap, spacing.y),
            place: inside,
            colour: None,
        };
        let note = |now: &mut Measured, n: usize, drawn: egui::Vec2| {
            now.widths[n - 1] = drawn.x;
            now.content = now.content.max(drawn.y);
        };

        // The handle.
        let mut handle_response = None;
        if let Some(n) = grid.col(Part::Grip) {
            let rect = column(n);
            let hit = egui::Rect::from_min_size(rect.min, egui::vec2(GRIP_W, rect.height()));
            if matches!(self.grip, Grip::Yes | Grip::Fixed) {
                let fixed = self.grip == Grip::Fixed;
                let drags = self.reorder.is_some() && !fixed;
                let handle = ui.interact(
                    hit,
                    id.with("grip"),
                    if drags {
                        egui::Sense::drag()
                    } else {
                        egui::Sense::hover()
                    },
                );
                let over = handle.hovered() || handle.dragged();
                let opacity = if fixed {
                    GRIP_OPACITY.1
                } else if over_line || over {
                    1.0
                } else {
                    GRIP_OPACITY.0
                };
                let square =
                    egui::Rect::from_center_size(hit.center(), egui::Vec2::splat(GRIP_ICON));
                Icon::new(IconName::Grip)
                    .color(if over { c.text } else { c.ctl })
                    .opacity(opacity)
                    .paint(ui, square);
                let handle = if fixed {
                    handle
                        .on_hover_cursor(egui::CursorIcon::NotAllowed)
                        .on_hover_text(GRIP_FIXED)
                } else if drags {
                    // The handle is a thing a screen reader finds and names; the keyboard moves the row with
                    // Alt+Up and Alt+Down on its name.
                    let named = MOVE_NAMED.replace("{name}", self.name.as_deref().unwrap_or_default());
                    handle.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, &named)
                    });
                    handle
                        .on_hover_cursor(egui::CursorIcon::Grab)
                        .on_hover_text(GRIP_MOVE)
                } else {
                    handle.on_hover_cursor(egui::CursorIcon::Grab)
                };
                if drags {
                    handle_response = Some(handle);
                }
            }
        }

        // The number.
        if let (Some(n), Some(num)) = (grid.col(Part::Num), self.num.as_ref()) {
            let rect = column(n);
            let galley =
                ui.painter()
                    .layout_no_wrap(num.clone(), tokens::regular(ui, tokens::FS), c.muted);
            let at = egui::pos2(
                rect.left() + NUM_W - galley.size().x,
                mid - galley.size().y / 2.0,
            );
            ui.painter().galley(at, galley, c.muted);
        }

        // The leading icon.
        if let Some(n) = grid.col(Part::Lead)
            && let Some(slot) = self.lead_slot.take()
        {
            let mut lead = cell(n, Hold::Centre, spacing.x);
            if self.lead_text {
                lead.hold = Hold::Start;
                lead.colour = Some(c.muted);
            }
            let drawn = lead.show(ui, "lead", slot);
            note(&mut now, n, drawn);
        }

        // The name, the line under it and the extra slot.
        let mut moved = None;
        if let Some(n) = grid.col(Part::Name) {
            let rect = column(n);
            let left = if grid.col(Part::Lead).is_some() {
                rect.left()
            } else {
                rect.left() + tokens::GAP_L
            };
            let top = mid - was.name / 2.0;
            let room = egui::Rect::from_min_max(
                egui::pos2(left, top),
                egui::pos2(rect.right().max(left), top + was.name.max(1.0)),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("name")
                    .max_rect(room)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.spacing_mut().item_spacing = egui::vec2(spacing.x, 0.0);
            let colour = self.name_colour(&c, place);
            let name_rect = if let Some(slot) = self.name_slot.take() {
                let icon = self.icon;
                child
                    .horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                        ui.visuals_mut().override_text_color = Some(colour);
                        if let Some(icon) = icon {
                            Icon::new(icon).size(NAME_ICON).color(colour).show(ui);
                        }
                        context::in_place(ui, inside, slot);
                    })
                    .response
                    .rect
            } else {
                let lead = self.icon.map_or(0.0, |_| NAME_ICON + tokens::GAP_M);
                let width = child.available_width();
                let name = self.name.clone().unwrap_or_default();
                let tail = self
                    .note
                    .as_ref()
                    .filter(|n| !n.is_empty())
                    .map_or_else(String::new, |n| format!(" \u{b7} {n}"));
                let galley = one_line(
                    ui,
                    &[
                        (name.as_str(), text_format(name_font.clone(), colour)),
                        (
                            tail.as_str(),
                            text_format(tokens::regular(ui, tokens::FS), c.muted),
                        ),
                    ],
                    width - lead,
                );
                let height = galley.size().y.max(self.icon.map_or(0.0, |_| NAME_ICON));
                let (strip, _) =
                    child.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
                if let Some(icon) = self.icon {
                    let square = egui::Rect::from_min_size(
                        egui::pos2(strip.left(), strip.center().y - NAME_ICON / 2.0),
                        egui::Vec2::splat(NAME_ICON),
                    );
                    Icon::new(icon).color(colour).paint(ui, square);
                }
                let at = egui::pos2(
                    strip.left() + lead,
                    strip.center().y - galley.size().y / 2.0,
                );
                let drawn = egui::Rect::from_min_max(
                    strip.min,
                    egui::pos2(at.x + galley.size().x, strip.bottom()),
                );
                ui.painter().galley(at, galley, colour);
                drawn
            };
            // A row that opens is named by its own control; any other row, and a name that takes the keyboard,
            // is a line of text.
            if let Some(k) = self.reorder {
                let name = ui.interact(name_rect, k, egui::Sense::focusable_noninteractive());
                name.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
                if name.has_focus() {
                    moved = alt_arrows(ui, k);
                    focus_ring(ui, name_rect);
                }
            } else if !self.click && !label.is_empty() {
                text_node(ui, name_rect, id.with("name"), &label);
            }
            if let Some(slot) = self.sub_slot.take() {
                child.visuals_mut().override_text_color = Some(c.muted);
                context::in_place(&mut child, inside, slot);
            } else if let Some(sub) = self.sub.as_ref().filter(|s| !s.is_empty()) {
                let width = child.available_width();
                let galley = if self.tall {
                    wrapped(ui, sub, sub_font.clone(), c.muted, width)
                } else {
                    one_line(
                        ui,
                        &[(sub.as_str(), text_format(sub_font.clone(), c.muted))],
                        width,
                    )
                };
                let (at, line) = child.allocate_exact_size(galley.size(), egui::Sense::hover());
                line.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, sub));
                ui.painter().galley(at.min, galley, c.muted);
            }
            if let Some(slot) = self.extra.take() {
                child.visuals_mut().override_text_color = None;
                child.spacing_mut().item_spacing = spacing;
                context::in_place(&mut child, inside, slot);
            }
            now.name = child.min_rect().height();
            now.content = now.content.max(now.name);
        }

        // The tags.
        if let Some(n) = grid.col(Part::Tags)
            && let Some(slot) = self.tags_slot.take()
        {
            let drawn = cell(n, Hold::Start, CELL_GAP).show(ui, "tags", slot);
            note(&mut now, n, drawn);
        }

        // The meta columns.
        let meta_font = tokens::regular(ui, tokens::rem(META_REM));
        let mut meta_slots = std::mem::take(&mut self.meta_slots);
        for (i, n) in grid.meta.iter().copied().enumerate() {
            let rect = column(n);
            if let Some(at) = meta_slots.iter().position(|(index, _)| *index == i) {
                let (_, slot) = meta_slots.swap_remove(at);
                let mut meta = cell(n, Hold::Start, spacing.x);
                meta.colour = Some(c.muted);
                let drawn = meta.show(ui, &format!("meta{i}"), slot);
                note(&mut now, n, drawn);
            } else if let Some(text) = self.meta.get(i).filter(|t| !t.is_empty()) {
                let width = if grid.template[n - 1] == Track::MaxContent {
                    f32::INFINITY
                } else {
                    rect.width()
                };
                let galley = one_line(
                    ui,
                    &[(text.as_str(), text_format(meta_font.clone(), c.muted))],
                    width,
                );
                let size = galley.size();
                let at = egui::pos2(rect.left(), mid - size.y / 2.0);
                text_node(
                    ui,
                    egui::Rect::from_min_size(at, size),
                    id.with(("meta", i)),
                    text,
                );
                ui.painter().galley(at, galley, c.muted);
                note(&mut now, n, size);
            }
        }

        // The bar, the actions, the switch and the menu.
        if let Some(n) = grid.col(Part::Bar)
            && let Some(slot) = self.bar_slot.take()
        {
            let bar = if self.bar_end {
                cell(n, Hold::End, tokens::GAP_M)
            } else {
                cell(n, Hold::Start, spacing.x)
            };
            let drawn = bar.show(ui, "bar", slot);
            note(&mut now, n, drawn);
        }
        if let Some(n) = grid.col(Part::Acts)
            && let Some(slot) = self.acts_slot.take()
        {
            let drawn = cell(n, Hold::End, CELL_GAP).show(ui, "acts", slot);
            note(&mut now, n, drawn);
        }
        if let Some(n) = grid.col(Part::Sw) {
            now.content = now.content.max(SW_MIN_H - 2.0 * look.pad_y);
            if let Some(slot) = self.sw_slot.take() {
                let drawn = cell(n, Hold::Centre, spacing.x).show(ui, "sw", slot);
                note(&mut now, n, drawn);
            }
        }
        if let Some(n) = grid.col(Part::Menu)
            && let Some(slot) = self.menu_slot.take()
        {
            let drawn = cell(n, Hold::Centre, spacing.x).show(ui, "menu", slot);
            note(&mut now, n, drawn);
        }

        // The chevron.
        let mut open = response.clicked();
        if let Some(n) = grid.col(Part::Chev)
            && self.chev == Chev::Yes
        {
            let square =
                egui::Rect::from_center_size(column(n).center(), egui::Vec2::splat(GRIP_ICON));
            // The demo keeps the chevron out of the tab order: the row itself opens with the keyboard.
            let chev = ui.interact(square, id.with("chev"), egui::Sense::CLICK);
            let name = self.name.clone().filter(|n| !n.is_empty());
            let details = format!("{DETAILS_FOR} {}", name.as_deref().unwrap_or(THIS_ROW));
            chev.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &details));
            let turn = ui.ctx().animate_bool_with_time(
                id.with("turn"),
                self.open,
                tokens::motion(ui).chevron,
            );
            crate::icons::paint_turned(
                ui.painter(),
                square,
                IconName::Chev,
                c.muted,
                turn * std::f32::consts::FRAC_PI_2,
            );
            open |= chev.clicked();
        }

        // The detail, the line under the row, and the fill behind all of it.
        if self.open
            && let Some(slot) = self.detail.take()
        {
            context::in_place(ui, inside, |ui| {
                ui.spacing_mut().item_spacing = spacing;
                slot(ui);
            });
        }
        if look.divider {
            let (under, _) =
                ui.allocate_exact_size(egui::vec2(line.width(), 1.0), egui::Sense::hover());
            if !c.high_contrast {
                ui.painter().rect_filled(under, CornerRadius::ZERO, c.line);
            }
        }
        let whole = egui::Rect::from_min_max(
            line.min,
            egui::pos2(line.right(), ui.min_rect().bottom().max(line.bottom())),
        );
        let fill = self.fill(&c, place, area, ui.rect_contains_pointer(whole));
        if fill != Color32::TRANSPARENT {
            let round = if place == Some(Place::Grouped) && self.last {
                let r = tokens::R_CARD as u8;
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: r,
                    se: r,
                }
            } else {
                CornerRadius::ZERO
            };
            ui.painter()
                .set(back, egui::epaint::RectShape::filled(whole, round, fill));
        }
        if self.moved {
            let edge = egui::Rect::from_min_size(whole.min, egui::vec2(MOVED_EDGE, whole.height()));
            ui.painter().rect_filled(edge, CornerRadius::ZERO, c.accent);
        }
        if c.high_contrast {
            ui.painter().rect_stroke(
                whole,
                CornerRadius::ZERO,
                Stroke::new(1.0, c.line),
                egui::StrokeKind::Inside,
            );
        }
        if first || now.differs(&was) {
            // The sizes are known once the row is drawn: the next frame lays it out with them.
            state::set(ui.ctx(), key, now);
            ui.ctx().request_repaint();
        }
        let response = if self.click {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response
        };
        RowOutput {
            response,
            open,
            moved,
            grip: handle_response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_PLAIN = "A plain row";
    DEMO_NOTE = "built in";
    DEMO_MOD = "Wasteland Flora Overhaul";
    DEMO_SUB = "Installed on 6 December";
    DEMO_VERSION = "2.4";
    DEMO_SIZE = "1.2 GB";
    DEMO_FILE = "FloraOverhaul.esp";
    DEMO_FIXED = "Fallout: New Vegas";
    DEMO_ACCOUNT = "Account";
    DEMO_ACCOUNT_SUB = "The key is kept in the keyring of this computer and never leaves it, also when you \
                        export a profile.";
    DEMO_OPEN = "A row that opens";
    DEMO_DETAIL = "The detail of the open row";
    DEMO_DRAGGED = "The row that is dragged";
    DEMO_MOVED = "A row that moved";
    DEMO_BOXED = "A row in a panel";
    DEMO_RUN = "A row in a download run";
    DEMO_JOB = "The running item of a job";
    DEMO_GROUPED = "The last row of a group";
    DEMO_MOVED_UP = "Moved up";
    DEMO_MOVED_DOWN = "Moved down";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    let key = ui.scope_id().with("row-demo");
    state::with(
        ui,
        key,
        || (false, String::new()),
        |ui, (open, said)| {
            Row::new().name(DEMO_PLAIN).note(DEMO_NOTE).show(ui);
            let out = Row::new()
                .grip(Grip::Yes)
                .num(1)
                .name(DEMO_MOD)
                .sub(DEMO_SUB)
                .meta([DEMO_VERSION, DEMO_SIZE])
                .mw([Track::Px(60.0), Track::MaxContent])
                .reorder(key.with("move"))
                .acts_slot(|ui| {
                    Button::new().verb(Verb::Update).sm(true).show(ui);
                    Button::new()
                        .verb(Verb::Delete)
                        .kind(Kind::Ghost)
                        .sm(true)
                        .show(ui);
                })
                .show(ui);
            match out.moved {
                Some(Move::Up) => DEMO_MOVED_UP.clone_into(said),
                Some(Move::Down) => DEMO_MOVED_DOWN.clone_into(said),
                None => {}
            }
            Row::new()
                .grip(Grip::Fixed)
                .num(2)
                .icon(IconName::Game)
                .name(DEMO_FIXED)
                .dim(true)
                .meta([said.as_str()])
                .show(ui);
            Row::new()
                .grip(Grip::Off)
                .num("")
                .name(DEMO_FILE)
                .mono(true)
                .lead_slot(|ui| {
                    Icon::new(IconName::Code).size(16.0).show(ui);
                })
                .show(ui);
            Row::new()
                .name(DEMO_ACCOUNT)
                .sub(DEMO_ACCOUNT_SUB)
                .tall(true)
                .show(ui);
            let out = Row::new()
                .name(DEMO_OPEN)
                .click(true)
                .chev(Chev::Yes)
                .open(*open)
                .detail(|ui| {
                    ui.label(DEMO_DETAIL);
                    Button::new().verb(Verb::Open).sm(true).show(ui);
                })
                .show(ui);
            if out.open {
                *open = !*open;
            }
            Row::new().name(DEMO_DRAGGED).cls(Cls::Dragsrc).show(ui);
            Row::new().name(DEMO_MOVED).cls(Cls::Moved).show(ui);
            ui.add_space(tokens::GAP_M);
            context::in_place(ui, Place::Panel, |ui| {
                Row::new().name(DEMO_BOXED).show(ui);
            });
            ui.add_space(tokens::GAP_M);
            context::in_place(ui, Place::Run, |ui| {
                Row::new().name(DEMO_RUN).show(ui);
            });
            context::in_place(ui, Place::Jobs, |ui| {
                Row::new().name(DEMO_JOB).cls(Cls::Jnow).show(ui);
            });
            context::in_place(ui, Place::Grouped, |ui| {
                Row::new().name(DEMO_GROUPED).last(true).show(ui);
            });
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn the_props_and_the_slots_make_the_rows_own_grid() {
        let css = |row: &Row<'_>| grid::row_grid(&row.own_parts()).template_css();
        assert_eq!(css(&Row::new().name("x")), "minmax(0,1fr)");
        let full = Row::new()
            .grip(Grip::Off)
            .num(3)
            .lead(true)
            .tags(true)
            .meta(["a", "b"])
            .mw([Track::Px(90.0)])
            .bar(true)
            .acts(true)
            .sw(true)
            .menu(true)
            .chev(Chev::Off);
        assert_eq!(
            css(&full),
            "16px 30px 24px minmax(0,1fr) 200px 90px 120px 220px max-content 48px 32px 28px"
        );
        let slots = Row::new()
            .lw(Track::Px(40.0))
            .tw(Track::Px(100.0))
            .bw(Track::Px(260.0))
            .aw(Track::Px(344.0))
            .lead_slot(|_| {})
            .tags_slot(|_| {})
            .bar_slot(|_| {})
            .acts_slot(|_| {})
            .sw_slot(|_| {})
            .menu_slot(|_| {});
        assert_eq!(
            css(&slots),
            "40px minmax(0,1fr) 100px 260px 344px 48px 32px"
        );
        assert_eq!(
            css(&Row::new().grip(Grip::Fixed).chev(Chev::Yes)),
            "16px minmax(0,1fr) 28px"
        );
        assert_eq!(css(&Row::default()), "minmax(0,1fr)");
    }

    #[test]
    fn the_place_makes_the_box_of_the_grid_line() {
        let row = Row::new().name("x");
        let plain = row.look(None, None);
        assert_eq!(
            (plain.pad_x, plain.pad_y, plain.min_height),
            (tokens::GAP_M, PAD_Y, tokens::H)
        );
        assert!(!plain.boxed && plain.divider);
        assert!(!row.look(None, Some(Area::Setup)).divider);
        assert!(row.look(Some(Place::Grouped), Some(Area::Page)).divider);
        let panel = row.look(Some(Place::Panel), None);
        assert_eq!((panel.pad_x, panel.pad_y), (tokens::PAD_CARD, BOX_PAD_Y));
        assert!(panel.boxed);
        let run = row.look(Some(Place::Run), None);
        assert_eq!(
            (run.pad_y, run.min_height, run.boxed),
            (PAD_Y, tokens::ROW_H_COMPACT, true)
        );
        assert_eq!(row.look(Some(Place::Jobs), None).min_height, JOBS_MIN_H);
        let with_sub = Row::new().name("x").sub("y");
        assert_eq!(with_sub.look(None, None).pad_y, tokens::GAP_M);
        assert_eq!(with_sub.look(Some(Place::Panel), None).pad_y, BOX_PAD_Y);
        assert_eq!(Row::new().sub("").look(None, None).pad_y, PAD_Y);
        assert_eq!(
            Row::new().sub_slot(|_| {}).look(None, None).pad_y,
            tokens::GAP_M
        );
        let tall = Row::new().tall(true).look(None, None);
        assert_eq!(tall.min_height, tokens::ROW_H_TALL);
        let last = Row::new().last(true);
        assert!(!last.look(Some(Place::Grouped), None).divider);
        assert!(last.look(None, None).divider);
    }

    #[test]
    fn the_fills_follow_the_demos_rules() {
        let c = colours();
        let row = Row::new;
        assert_eq!(row().fill(&c, None, None, false), Color32::TRANSPARENT);
        assert_eq!(row().fill(&c, None, None, true), c.hover);
        assert_eq!(row().open(true).fill(&c, None, None, true), c.sel);
        let grouped = Some(Place::Grouped);
        assert_eq!(row().fill(&c, grouped, None, false), c.bg);
        assert_eq!(
            row().fill(&c, grouped, Some(Area::Page), false),
            Color32::TRANSPARENT
        );
        assert_eq!(row().open(true).fill(&c, grouped, None, true), c.hover);
        assert_eq!(
            row().line_fill(&c, false, true, false),
            Color32::TRANSPARENT
        );
        assert_eq!(row().line_fill(&c, false, false, true), c.sel);
        assert_eq!(row().line_fill(&c, true, false, true), c.raise2);
        assert_eq!(row().click(true).line_fill(&c, true, true, false), c.hover);
        assert_eq!(
            row()
                .click(true)
                .open(true)
                .line_fill(&c, true, true, false),
            Color32::TRANSPARENT
        );
        assert_eq!(row().name_colour(&c, None), c.text);
        assert_eq!(row().dim(true).name_colour(&c, None), c.muted);
        let now = row().dim(true).cls(Cls::Jnow);
        assert_eq!(now.name_colour(&c, Some(Place::Jobs)), c.text);
        assert_eq!(now.name_colour(&c, None), c.muted);
    }

    #[test]
    fn the_label_is_the_name_and_the_note() {
        assert_eq!(Row::new().label(), "");
        assert_eq!(Row::new().name("Flora").label(), "Flora");
        assert_eq!(Row::new().name("Flora").note("").label(), "Flora");
        assert_eq!(
            Row::new().name("Flora").note("built in").label(),
            "Flora \u{b7} built in"
        );
    }

    #[test]
    fn a_plain_row_is_a_line_of_text_as_high_as_a_control_with_a_line_under_it() {
        let mut heights = Vec::new();
        let mut h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let top = ui.cursor().top();
            let out = Row::new()
                .name("Flora")
                .note("built in")
                .num(7)
                .meta(["2.4"])
                .show(ui);
            heights.push((out.response.rect.height(), ui.cursor().top() - top));
            assert!(!out.open && out.moved.is_none() && out.grip.is_none());
        });
        h.run_steps(2);
        let c = colours();
        assert!(
            h.query_by_role_and_label(egui::Role::Label, "Flora \u{b7} built in")
                .is_some()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Label, "2.4")
                .is_some()
        );
        assert_eq!(h.query_all_by_role(egui::Role::Button).count(), 0);
        assert_eq!(testing::text_colour(&h, "2.4"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "7"), Some(c.muted));
        assert!(testing::painted(&h, c.line), "the line under the row");
        drop(h);
        let (line, whole) = *heights.last().expect("drawn");
        testing::assert_close(line, tokens::H);
        testing::assert_close(whole, tokens::H + 1.0);
    }

    #[test]
    fn the_height_follows_the_line_under_the_name_the_variant_and_the_place() {
        let mut seen = Vec::new();
        let mut h = testing::harness(|ui| {
            let height = |ui: &mut egui::Ui, row: Row<'_>| row.show(ui).response.rect.height();
            let sub = height(ui, Row::new().name("a").sub("b"));
            let tall = height(ui, Row::new().name("a").tall(true));
            let sw = height(ui, Row::new().name("a").sw(true));
            let run = context::in_place(ui, Place::Run, |ui| height(ui, Row::new().name("a")));
            let jobs = context::in_place(ui, Place::Jobs, |ui| height(ui, Row::new().name("a")));
            let panel = context::in_place(ui, Place::Panel, |ui| height(ui, Row::new().name("a")));
            seen = vec![sub, tall, sw, run, jobs, panel];
        });
        h.run_steps(2);
        drop(h);
        assert!(
            (tokens::ROW_H - 2.0..=tokens::ROW_H + 3.0).contains(&seen[0]),
            "a row with a line under its name is a list row high: {}",
            seen[0]
        );
        testing::assert_close(seen[1], tokens::ROW_H_TALL);
        testing::assert_close(seen[2], SW_MIN_H);
        testing::assert_close(seen[3], tokens::ROW_H_COMPACT);
        testing::assert_close(seen[4], JOBS_MIN_H);
        testing::assert_close(seen[5], tokens::H);
    }

    #[test]
    fn a_click_or_enter_opens_the_row_and_the_tree_says_whether_it_is_open() {
        let mut h = testing::harness_state((false, 0_u32), |ui, (open, acts)| {
            let out = Row::new()
                .name("Flora")
                .click(true)
                .open(*open)
                .acts_slot(|ui| {
                    if Button::new().label("Update").sm(true).show(ui).clicked() {
                        *acts += 1;
                    }
                })
                .detail(|ui| {
                    ui.label("The detail");
                })
                .show(ui);
            if out.open {
                *open = !*open;
            }
        });
        h.run_steps(2);
        let row = h.get_by_role_and_label(egui::Role::Button, "Flora");
        assert_eq!(row.accesskit_node().data().is_expanded(), Some(false));
        assert!(h.query_by_label("The detail").is_none());
        row.click();
        h.run_steps(3);
        assert!(h.state().0, "the click opened the row");
        let row = h.get_by_role_and_label(egui::Role::Button, "Flora");
        assert_eq!(row.accesskit_node().data().is_expanded(), Some(true));
        assert!(h.query_by_label("The detail").is_some());
        assert!(
            testing::painted(&h, colours().sel),
            "the open row is selected"
        );
        // A button in the row does what it does, and does not open the row.
        h.get_by_role_and_label(egui::Role::Button, "Update")
            .click();
        h.run_steps(3);
        assert_eq!(*h.state(), (true, 1));
        // Enter on the row folds it again.
        h.get_by_role_and_label(egui::Role::Button, "Flora").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert!(!h.state().0);
    }

    #[test]
    fn a_row_that_does_not_open_ignores_a_click() {
        let mut h = testing::harness_state(0_u32, |ui, opened| {
            if Row::new().name("Flora").show(ui).open {
                *opened += 1;
            }
        });
        h.get_by_role_and_label(egui::Role::Label, "Flora").click();
        h.run_steps(3);
        assert_eq!(*h.state(), 0);
    }

    #[test]
    fn the_chevron_opens_the_row_and_is_named_after_it() {
        let mut h = testing::harness_state(0_u32, |ui, opened| {
            for name in ["Flora", ""] {
                let out = Row::new().name(name).chev(Chev::Yes).open(true).show(ui);
                if out.open {
                    *opened += 1;
                }
            }
            Row::new().name("Kept").chev(Chev::Off).show(ui);
        });
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Details for this row")
                .is_some()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Details for Kept")
                .is_none()
        );
        let chev = h.get_by_role_and_label(egui::Role::Button, "Details for Flora");
        testing::assert_close(chev.rect().width(), GRIP_ICON);
        chev.click();
        h.run_steps(3);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn a_row_that_can_be_reordered_moves_with_alt_and_the_arrows_and_has_a_handle() {
        let k = egui::Id::unique("flora");
        let mut h =
            testing::harness_state((Vec::<Move>::new(), false), move |ui, (moves, has_grip)| {
                let out = Row::new().name("Flora").grip(Grip::Yes).reorder(k).show(ui);
                moves.extend(out.moved);
                *has_grip = out.grip.is_some();
                let fixed = Row::new()
                    .name("Fixed")
                    .grip(Grip::Fixed)
                    .reorder(k.with("fixed"))
                    .show(ui);
                assert!(fixed.grip.is_none(), "a fixed handle does not drag");
            });
        h.run_steps(2);
        assert!(h.state().1);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
        h.run_steps(2);
        assert!(h.state().0.is_empty(), "only the focused name moves");
        h.get_by_role_and_label(egui::Role::Label, "Flora").focus();
        h.run_steps(2);
        assert!(
            h.get_by_role_and_label(egui::Role::Label, "Flora")
                .is_focused()
        );
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowDown);
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::ALT, egui::Key::ArrowUp);
        h.run_steps(2);
        assert_eq!(h.state().0, [Move::Down, Move::Up]);
        assert!(
            h.get_by_role_and_label(egui::Role::Label, "Flora")
                .is_focused(),
            "the arrows did not move the focus"
        );
    }

    #[test]
    fn the_handle_of_a_row_that_moves_is_a_named_thing_and_a_fixed_one_is_not() {
        let mut h = testing::harness(|ui| {
            Row::new()
                .name("Flora")
                .grip(Grip::Yes)
                .reorder(egui::Id::unique("flora"))
                .show(ui);
            Row::new().name("Base").grip(Grip::Fixed).show(ui);
        });
        h.run_steps(2);
        let handle = h.get_by_role_and_label(egui::Role::Button, "Move Flora");
        testing::assert_close(handle.rect().width(), GRIP_W);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Move Base")
                .is_none(),
            "a row that cannot move has no handle to name"
        );
    }

    #[test]
    fn the_handle_reports_its_drag() {
        let mut h = testing::harness_state((0_u32, None::<egui::Rect>), |ui, (drags, at)| {
            let out = Row::new()
                .name("Flora")
                .grip(Grip::Yes)
                .reorder(egui::Id::unique("flora"))
                .show(ui);
            let grip = out.grip.expect("a handle");
            *at = Some(grip.rect);
            if grip.dragged() {
                *drags += 1;
            }
        });
        h.run_steps(2);
        let at = h.state().1.expect("drawn");
        testing::assert_close(at.width(), GRIP_W);
        h.hover_at(at.center());
        h.run_steps(1);
        h.drag_at(at.center());
        h.run_steps(1);
        h.hover_at(at.center() + egui::vec2(0.0, 40.0));
        h.run_steps(2);
        assert!(h.state().0 > 0, "the handle was dragged");
        h.drop_at(at.center() + egui::vec2(0.0, 40.0));
        h.run_steps(2);
    }

    #[test]
    fn the_slots_sit_in_their_columns_and_know_their_place() {
        let mut places = Vec::new();
        let mut h = testing::harness(|ui| {
            let seen = std::cell::RefCell::new(Vec::new());
            Row::new()
                .name("Flora")
                .sub("A line")
                .tw(Track::Px(60.0))
                .mw([Track::Px(60.0), Track::Px(60.0)])
                .bw(Track::Px(60.0))
                .lead_slot(|ui| {
                    seen.borrow_mut().push(context::place(ui));
                    ui.label("L");
                })
                .tags_slot(|ui| {
                    ui.label("T");
                })
                .meta(["", "text"])
                .meta_slot(0, |ui| {
                    ui.label("M");
                })
                .bar_slot(|ui| {
                    ui.label("B");
                })
                .acts_slot(|ui| {
                    ui.label("A");
                })
                .sw_slot(|ui| {
                    ui.label("S");
                })
                .menu_slot(|ui| {
                    ui.label("N");
                })
                .extra(|ui| {
                    ui.label("E");
                })
                .open(true)
                .detail(|ui| {
                    seen.borrow_mut().push(context::place(ui));
                    ui.label("D");
                })
                .show(ui);
            Row::new()
                .lead_text(true)
                .bar_end(true)
                .lead_slot(|ui| {
                    ui.label("6 Dec");
                })
                .name_slot(|ui| {
                    ui.label("Own name");
                })
                .sub_slot(|ui| {
                    ui.label("Own sub");
                })
                .icon(IconName::Box)
                .bar_slot(|ui| {
                    seen.borrow_mut().push(context::place(ui));
                    ui.label("End");
                })
                .show(ui);
            places = seen.into_inner();
        });
        h.run_steps(3);
        let x = |label: &str| h.get_by_label(label).rect().center().x;
        let order = ["L", "A line", "T", "M", "text", "B", "A", "S", "N"];
        let centres: Vec<f32> = order.iter().map(|label| x(label)).collect();
        assert!(
            centres.windows(2).all(|w| w[0] < w[1]),
            "left to right: {centres:?}"
        );
        let detail = h.get_by_label("D").rect();
        let extra = h.get_by_label("E").rect();
        assert!(extra.top() >= h.get_by_label("A line").rect().bottom() - 0.5);
        assert!(
            detail.top() >= extra.bottom(),
            "the detail is under the row"
        );
        let end = h.get_by_label("End").rect();
        assert!(end.right() > 500.0, "at the end of the bar column: {end:?}");
        assert!(h.get_by_label("6 Dec").rect().left() < 30.0);
        assert!(h.query_by_label("Own name").is_some());
        assert!(h.query_by_label("Own sub").is_some());
        drop(h);
        assert_eq!(
            places,
            [Some(Place::RowOpen), Some(Place::RowOpen), Some(Place::Row)]
        );
    }

    #[test]
    fn the_grid_of_the_group_wins_over_the_rows_own_and_parts_over_both() {
        let mut h = testing::harness(|ui| {
            let list = RowParts {
                meta: vec![Track::Px(300.0)],
                ..RowParts::default()
            };
            grid::with_row_parts(ui, list, |ui| {
                Row::new().name("a").meta(["in the group"]).show(ui);
                Row::new()
                    .name("b")
                    .meta(["own parts"])
                    .parts(RowParts {
                        meta: vec![Track::Px(100.0)],
                        ..RowParts::default()
                    })
                    .show(ui);
            });
            Row::new().name("c").meta(["alone"]).show(ui);
        });
        h.run_steps(2);
        let left = |label: &str| h.get_by_label(label).rect().left();
        let width = testing::SIZE[0];
        assert!((left("in the group") - (width - 300.0)).abs() < 30.0);
        assert!((left("own parts") - (width - 100.0)).abs() < 30.0);
        assert!((left("alone") - (width - META_W)).abs() < 30.0);
    }

    #[test]
    fn a_boxed_row_a_moved_row_and_high_contrast_paint_their_edges() {
        let c = colours();
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::Panel, |ui| {
                Row::new().name("Boxed").show(ui);
            });
        });
        assert!(testing::painted(&h, c.raise2));
        assert!(
            testing::rects(&h).iter().any(|r| r.stroke.color == c.line
                && r.corner_radius == CornerRadius::from(tokens::R_ROW))
        );
        let h = testing::harness(|ui| {
            Row::new().name("Moved").cls(Cls::Moved).show(ui);
            Row::new().name("Dragged").cls(Cls::Dragsrc).show(ui);
        });
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.fill == c.accent && (r.rect.width() - MOVED_EDGE).abs() < 0.1)
        );
        assert!(testing::text_colour(&h, "Dragged").is_some());
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            Row::new().name("Plain").show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
        assert!(!testing::painted(&h, line), "a box, not a line under it");
    }

    #[test]
    fn the_last_row_of_a_group_has_no_line_and_a_setup_row_neither() {
        let c = colours();
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::Grouped, |ui| {
                Row::new().name("Last").last(true).show(ui);
            });
            context::in_place(ui, Place::Setup, |ui| {
                Row::new().name("Step").show(ui);
            });
        });
        assert!(!testing::painted(&h, c.line));
        assert!(
            testing::painted(&h, c.bg),
            "a row of a group sits on the page colour"
        );
    }

    #[test]
    fn a_long_name_is_cut_and_a_tall_rows_line_wraps() {
        let long = "word ".repeat(80);
        let mut heights = Vec::new();
        let mut h = testing::harness(|ui| {
            let cut = Row::new().name(long.clone()).sub(long.clone()).show(ui);
            let tall = Row::new().name("a").sub(long.clone()).tall(true).show(ui);
            heights = vec![cut.response.rect, tall.response.rect];
        });
        h.run_steps(3);
        drop(h);
        assert!(heights[0].height() < tokens::ROW_H + 4.0, "one line each");
        assert!(heights[0].width() <= testing::SIZE[0]);
        assert!(heights[1].height() > tokens::ROW_H_TALL, "the line wrapped");
    }

    #[test]
    fn the_measure_notices_a_change() {
        let a = Measured {
            content: 20.0,
            name: 18.0,
            widths: vec![10.0, 0.0],
        };
        assert!(!a.differs(&a.clone()));
        let mut b = a.clone();
        b.widths[1] = 30.0;
        assert!(a.differs(&b));
        b = a.clone();
        b.content = 21.0;
        assert!(a.differs(&b));
        b = a.clone();
        b.name = 30.0;
        assert!(a.differs(&b));
        b = a.clone();
        b.widths.pop();
        assert!(a.differs(&b));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
