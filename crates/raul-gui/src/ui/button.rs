// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiButton.vue`: the one button. `kind` is primary, sec or ghost; `danger` is the one delete button;
//! `sm` is the compact 28 px; no label draws the icon button (give a `title`); `busy` swaps the icon for the spinner
//! and adds the dots; the default slot holds custom content (a key cap) in place of a label.
//!
//! Not ported: `act`, `arg` (hooks of the demo's legacy script; a page reads `clicked()` from the response).
//! Added: [`Button::last`], because egui has no `:last-child` for the split button and Setup's Next.

use super::context::{self, Place};
use super::icon::{self, Icon};
use super::state;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

crate::texts!(TEXTS {
    INSTALL = "Install";
    INSTALLING = "Installing";
    REBUILD = "Rebuild";
    REBUILDING = "Rebuilding";
    DOWNLOAD = "Download";
    DOWNLOADING = "Downloading";
    UPDATE = "Update";
    UPDATING = "Updating";
    DELETE = "Delete";
    DELETING = "Deleting";
    OPEN = "Open";
    OPENING = "Opening";
    RUN = "Run";
    RUNNING = "Running";
    CANCEL = "Cancel";
    CANCELLING = "Cancelling";
    STOP = "Stop";
    STOPPING = "Stopping";
    BROWSE = "Browse";
    BROWSING = "Browsing";
    EDIT = "Edit";
    SAVING = "Saving";
    FIND = "Find";
    FINDING = "Finding";
    COPY = "Copy";
    COPYING = "Copying";
    UNDO = "Undo";
    UNDOING = "Undoing";
    ADD = "Add";
    ADDING = "Adding";
    RETRY = "Retry";
    RETRYING = "Retrying";
    RESTORE = "Restore";
    RESTORING = "Restoring";
});

/// The action buttons (`actions.ts`): every verb has one icon, its label and its busy label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Verb {
    /// Install.
    Install,
    /// Rebuild.
    Rebuild,
    /// Download.
    Download,
    /// Update.
    Update,
    /// Delete.
    Delete,
    /// Open.
    Open,
    /// Run.
    Run,
    /// Cancel.
    Cancel,
    /// Stop.
    Stop,
    /// Browse.
    Browse,
    /// Edit.
    Edit,
    /// Find.
    Find,
    /// Copy.
    Copy,
    /// Undo.
    Undo,
    /// Add.
    Add,
    /// Retry.
    Retry,
    /// Restore.
    Restore,
}

impl Verb {
    /// Every verb, in the demo's order.
    pub const ALL: [Verb; 17] = [
        Verb::Install,
        Verb::Rebuild,
        Verb::Download,
        Verb::Update,
        Verb::Delete,
        Verb::Open,
        Verb::Run,
        Verb::Cancel,
        Verb::Stop,
        Verb::Browse,
        Verb::Edit,
        Verb::Find,
        Verb::Copy,
        Verb::Undo,
        Verb::Add,
        Verb::Retry,
        Verb::Restore,
    ];

    /// The verb's icon, label and busy label (`ACTIONS[verb]`).
    pub fn action(self) -> (IconName, &'static str, &'static str) {
        match self {
            Verb::Install => (IconName::Box, INSTALL, INSTALLING),
            Verb::Rebuild => (IconName::Refresh, REBUILD, REBUILDING),
            Verb::Download => (IconName::Dl, DOWNLOAD, DOWNLOADING),
            Verb::Update => (IconName::Up, UPDATE, UPDATING),
            Verb::Delete => (IconName::Trash, DELETE, DELETING),
            Verb::Open => (IconName::Ext, OPEN, OPENING),
            Verb::Run => (IconName::Play, RUN, RUNNING),
            Verb::Cancel => (IconName::X, CANCEL, CANCELLING),
            Verb::Stop => (IconName::Stop, STOP, STOPPING),
            Verb::Browse => (IconName::Folder, BROWSE, BROWSING),
            Verb::Edit => (IconName::Edit, EDIT, SAVING),
            Verb::Find => (IconName::Search, FIND, FINDING),
            Verb::Copy => (IconName::Copy, COPY, COPYING),
            Verb::Undo => (IconName::Undo, UNDO, UNDOING),
            Verb::Add => (IconName::Plus, ADD, ADDING),
            Verb::Retry => (IconName::Refresh, RETRY, RETRYING),
            Verb::Restore => (IconName::Undo, RESTORE, RESTORING),
        }
    }
}

/// `kind`: how loud the button is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// The one main action: the accent.
    Primary,
    /// A tonal button, the default.
    #[default]
    Sec,
    /// A quiet button without a fill.
    Ghost,
}

/// `pop`: what the button opens (`aria-haspopup`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pop {
    /// A menu.
    Menu,
    /// The list of a drop-down.
    Listbox,
    /// A dialog.
    Dialog,
}

/// The height of the large button (`lg`).
pub const LG_H: f32 = 44.0;
/// The side padding of the large button.
pub const LG_PX: f32 = 34.0;
/// The least width of the large button.
pub const LG_MIN_W: f32 = 180.0;
/// The side padding of a button in the action bar or in a split button.
pub const BAR_PX: f32 = 12.0;
/// The least width of a button in a task card.
pub const TASK_MIN_W: f32 = 84.0;
/// The height of Setup's Next.
pub const NEXT_H: f32 = 42.0;
/// The side padding of Setup's Next.
pub const NEXT_PX: f32 = 26.0;
/// The opacity of a history button that has nowhere to go.
pub const NAV_DISABLED: f32 = 0.35;
/// The width of the nudge ring and how far it stands off the button.
pub const NUDGE_RING: f32 = 2.0;
/// How far the nudge pulse spreads.
const NUDGE_SPREAD: f32 = 10.0;
/// One pulse of the nudge in seconds, and how many there are.
const NUDGE_PULSE: (f64, f64) = (1.2, 3.0);
/// The room the slot is laid out in: its own width is known once it is drawn.
const SLOT_ROOM: f32 = 4096.0;
/// One cycle of the busy dots in seconds.
const DOTS_PERIOD: f64 = 1.2;

/// The one button (`UiButton`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Button {
    verb: Option<Verb>,
    label: Option<String>,
    kind: Kind,
    icon: Option<IconName>,
    k: Option<egui::Id>,
    dis: bool,
    sm: bool,
    lg: bool,
    danger: bool,
    title: Option<String>,
    pop: Option<Pop>,
    exp: bool,
    busy: bool,
    trail: Option<IconName>,
    nudge: bool,
    pressed: Option<bool>,
    place: Option<Place>,
    last: bool,
}

/// The sizes of a button: what its variant and its place make of it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Shape {
    height: f32,
    /// The width of an icon button; a button with words is as wide as they are.
    width: Option<f32>,
    pad_x: f32,
    min_width: f32,
    /// As wide as the room it gets (a catalog card's action).
    fill: bool,
    font: f32,
    radius: CornerRadius,
}

/// The colours of a button in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Paint {
    bg: Color32,
    fg: Color32,
    /// The darker lower edge of the primary button.
    edge: bool,
}

impl Button {
    /// A tonal button without content; give it a `label`, a `verb` or an `icon`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `verb`: gives the icon, the label and the busy label.
    pub fn verb(mut self, verb: Verb) -> Self {
        self.verb = Some(verb);
        self
    }

    /// `label`: the words. Without them (and without a verb) the button is an icon button.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `kind`: primary, sec (the default) or ghost.
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// `icon`: the icon before the words.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `k`: the id of the button, which a page can ask to focus.
    pub fn k(mut self, id: egui::Id) -> Self {
        self.k = Some(id);
        self
    }

    /// `dis`: disabled.
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// `sm`: the compact 28 px button.
    pub fn sm(mut self, sm: bool) -> Self {
        self.sm = sm;
        self
    }

    /// `lg`: the large 44 px button.
    pub fn lg(mut self, lg: bool) -> Self {
        self.lg = lg;
        self
    }

    /// `danger`: the one delete button.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// `title`: the tooltip, and the name of an icon button.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `pop`: what the button opens.
    pub fn pop(mut self, pop: Pop) -> Self {
        self.pop = Some(pop);
        self
    }

    /// `exp`: what the button opens is open.
    pub fn exp(mut self, exp: bool) -> Self {
        self.exp = exp;
        self
    }

    /// `busy`: the work goes on: the spinner, the dots, and no presses.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// `trail`: an icon after the words, as the chevron on Next.
    pub fn trail(mut self, trail: IconName) -> Self {
        self.trail = Some(trail);
        self
    }

    /// `nudge`: an accent ring that pulses three times, on the control that unblocks a step.
    pub fn nudge(mut self, nudge: bool) -> Self {
        self.nudge = nudge;
        self
    }

    /// `pressed`: a toggle button that is on or off: the selected look when on.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = Some(pressed);
        self
    }

    /// `place`: where the button sits, when the parent cannot provide it.
    pub fn place(mut self, place: Place) -> Self {
        self.place = Some(place);
        self
    }

    /// The button is the last of its row (CSS `:last-child`): the right half of a split button, Setup's Next.
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    /// The icon before the words: the given one, or the verb's.
    fn lead(&self) -> Option<IconName> {
        self.icon.or(self.verb.map(|v| v.action().0))
    }

    /// The words: the verb's busy label while busy, the label, or the verb's label.
    fn text(&self) -> Option<String> {
        let text = match self.verb {
            Some(verb) if self.busy => Some(verb.action().2.to_owned()),
            Some(verb) => Some(
                self.label
                    .clone()
                    .unwrap_or_else(|| verb.action().1.to_owned()),
            ),
            None => self.label.clone(),
        };
        text.filter(|t| !t.is_empty())
    }

    fn shape(&self, place: Option<Place>, icon_only: bool) -> Shape {
        let mut s = Shape {
            height: tokens::BTN_H,
            width: None,
            pad_x: tokens::BTN_PX,
            min_width: 0.0,
            fill: false,
            font: tokens::FS,
            radius: CornerRadius::from(tokens::R_ROW),
        };
        if self.sm {
            s.height = tokens::BTN_HS;
            s.pad_x = tokens::BTN_PXS;
        }
        if icon_only {
            s.width = Some(s.height);
            s.pad_x = 0.0;
        }
        if self.lg {
            s.height = LG_H;
            s.pad_x = LG_PX;
            s.font = tokens::REM;
            s.min_width = LG_MIN_W;
        }
        let wide = |s: &mut Shape, pad: f32| {
            if !icon_only {
                s.pad_x = pad;
            }
        };
        match place {
            Some(Place::Bar) => {
                wide(&mut s, BAR_PX);
                s.radius = CornerRadius::from(tokens::BTN_R);
            }
            Some(Place::Tabs) => {
                s.height = tokens::HSM;
                wide(&mut s, tokens::BTN_PXS);
                s.radius = CornerRadius::from(tokens::BTN_R);
                if icon_only {
                    s.width = Some(tokens::HSM);
                }
            }
            Some(Place::Notice) => s.height = tokens::HSM,
            Some(Place::Split) => {
                wide(&mut s, BAR_PX);
                let r = tokens::BTN_R as u8;
                s.radius = if self.last {
                    CornerRadius {
                        nw: 0,
                        ne: r,
                        sw: 0,
                        se: r,
                    }
                } else {
                    CornerRadius {
                        nw: r,
                        ne: 0,
                        sw: r,
                        se: 0,
                    }
                };
            }
            Some(Place::Task) => s.min_width = TASK_MIN_W,
            Some(Place::Catcard) => s.fill = true,
            Some(Place::Wiznav) if self.kind == Kind::Primary && self.last => {
                s.height = NEXT_H;
                wide(&mut s, NEXT_PX);
                s.font = tokens::rem(0.95);
            }
            Some(Place::Nav) => {
                s.height = tokens::HSM;
                s.width = Some(tokens::HSM);
            }
            _ => {}
        }
        s
    }

    /// The colours of the button, in the order the demo's rules win.
    fn paint(&self, c: &Colors, place: Option<Place>, hovered: bool) -> Paint {
        let tonal = !matches!(self.kind, Kind::Primary | Kind::Ghost);
        let mut p = Paint {
            bg: if hovered || self.exp { c.hover } else { c.raise2 },
            fg: c.text,
            edge: false,
        };
        match self.kind {
            Kind::Primary => {
                p.bg = if hovered { c.accent_hover } else { c.accent };
                p.fg = c.on_accent;
                p.edge = true;
            }
            Kind::Ghost => {
                p.bg = if hovered { c.raise2 } else { Color32::TRANSPARENT };
                p.fg = if hovered { c.text } else { c.muted };
            }
            Kind::Sec => {}
        }
        let danger_hover = tokens::mix(c.err, 18.0, c.raise2);
        if self.danger {
            p.fg = c.err;
            p.bg = if hovered { danger_hover } else { c.raise2 };
        }
        match place {
            Some(Place::Bar) => {
                p.edge = false;
                if self.kind != Kind::Primary {
                    p.bg = match (hovered, self.kind) {
                        (true, _) => c.hover,
                        (false, Kind::Sec) => c.sel,
                        (false, _) => Color32::TRANSPARENT,
                    };
                }
            }
            Some(Place::Tabs) => {
                p.edge = false;
                p.bg = if hovered { c.hover } else { Color32::TRANSPARENT };
                p.fg = match (self.kind, hovered) {
                    (Kind::Primary, _) => c.accent,
                    (_, true) => c.text,
                    (_, false) => c.muted,
                };
            }
            Some(Place::Row) if tonal => p.bg = if hovered { c.hover } else { c.sel },
            Some(Place::RowOpen) if tonal => {
                p.bg = if hovered && self.danger {
                    danger_hover
                } else {
                    c.raise2
                };
            }
            Some(Place::Sunk) if tonal => {
                p.bg = if hovered && self.danger {
                    danger_hover
                } else {
                    c.sel
                };
            }
            Some(Place::Group) if self.kind == Kind::Ghost && !self.danger => {
                p.bg = Color32::TRANSPARENT;
            }
            Some(Place::Split) => p.edge = false,
            Some(Place::Nav) => {
                p.fg = if hovered { c.text } else { c.muted };
                if hovered {
                    p.bg = c.hover;
                }
            }
            _ => {}
        }
        if self.kind == Kind::Primary && self.danger {
            p.bg = c.err;
            p.fg = c.on_danger;
        }
        if self.pressed == Some(true) {
            p.bg = c.sel;
            p.fg = c.text;
            p.edge = false;
        }
        if self.nudge {
            p.fg = c.text;
        }
        p
    }

    /// Draws the button and returns its response: `clicked()` is the demo's `@click`.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.draw(ui, None)
    }

    /// [`Button::show`] with the default slot: custom content (a key cap) in place of a label.
    pub fn show_with(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(
        self,
        ui: &mut egui::Ui,
        slot: Option<Box<dyn FnOnce(&mut egui::Ui) + '_>>,
    ) -> egui::Response {
        let c = tokens::colors(ui);
        let place = self.place.or_else(|| context::place(ui));
        let lead = self.lead();
        let text = self.text();
        let shape = self.shape(place, text.is_none());
        let enabled = ui.is_enabled() && !self.dis && !self.busy;
        // The dots stand for the ellipsis of a busy label, so the words lose theirs.
        let words = text.as_ref().map(|t| {
            if self.busy {
                t.trim_end_matches(['\u{2026}', '.']).to_owned()
            } else {
                t.clone()
            }
        });
        let font = tokens::semibold(ui, shape.font);
        let galley = words.as_ref().map(|w| {
            ui.painter()
                .layout_no_wrap(w.clone(), font.clone(), Color32::PLACEHOLDER)
        });
        let dots_width = if self.busy && words.is_some() {
            1.1 * font.size
        } else {
            0.0
        };
        let id = self.k.unwrap_or_else(|| ui.next_auto_id());
        let slot_key = id.with("slot");
        let slot_width = if slot.is_some() {
            state::get::<f32>(ui.ctx(), slot_key).unwrap_or(0.0)
        } else {
            0.0
        };
        let trail = self.trail.filter(|_| !self.busy);
        let parts = [
            lead.map(|_| icon::SIZE),
            slot.as_ref().map(|_| slot_width),
            galley.as_ref().map(|g| g.size().x + dots_width),
            trail.map(|_| icon::SIZE),
        ];
        let count = parts.iter().flatten().count();
        let content: f32 = parts.iter().flatten().sum::<f32>()
            + tokens::BTN_IG * count.saturating_sub(1) as f32;
        let width = if shape.fill {
            ui.available_width()
        } else {
            shape
                .width
                .unwrap_or((content + 2.0 * shape.pad_x).max(shape.min_width))
        };
        let size = egui::vec2(width, shape.height);
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let (rect, response) = if self.k.is_some() {
            let (_, rect) = ui.allocate_space(size);
            (rect, ui.interact(rect, id, sense))
        } else {
            ui.allocate_exact_size(size, sense)
        };
        let name = words.clone().or_else(|| self.title.clone()).unwrap_or_default();
        let pressed = self.pressed;
        response.widget_info(|| match pressed {
            Some(on) => egui::WidgetInfo::selected(egui::Role::Button, enabled, on, &name),
            None => egui::WidgetInfo::labeled(egui::Role::Button, enabled, &name),
        });
        if let Some(pop) = self.pop {
            let exp = self.exp;
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_has_popup(match pop {
                    Pop::Menu => egui::accesskit::HasPopup::Menu,
                    Pop::Listbox => egui::accesskit::HasPopup::Listbox,
                    Pop::Dialog => egui::accesskit::HasPopup::Dialog,
                });
                node.set_expanded(exp);
            });
        }
        if ui.is_rect_visible(rect) {
            let hovered = enabled && response.hovered();
            let paint = self.paint(&c, place, hovered);
            // A disabled button is the whole control at half opacity; a disabled `Ui` fades its painter itself.
            let opacity = if enabled || !ui.is_enabled() {
                1.0
            } else if place == Some(Place::Nav) {
                NAV_DISABLED
            } else {
                tokens::DISABLED
            };
            let dim = |colour: Color32| tokens::faded(colour, opacity);
            // Pressed down, the button moves a pixel.
            let body = if enabled && response.is_pointer_button_down_on() {
                rect.translate(egui::vec2(0.0, 1.0))
            } else {
                rect
            };
            let painter = ui.painter();
            painter.rect_filled(body, shape.radius, dim(paint.bg));
            if paint.edge {
                let (height, colour) = tokens::shadow_press();
                let band = egui::Rect::from_min_max(
                    egui::pos2(body.left(), body.bottom() - height),
                    body.right_bottom(),
                );
                painter
                    .with_clip_rect(band)
                    .rect_filled(body, shape.radius, dim(colour));
            }
            if c.high_contrast {
                painter.rect_stroke(
                    body,
                    shape.radius,
                    Stroke::new(1.0, dim(c.line)),
                    egui::StrokeKind::Inside,
                );
            }
            if place == Some(Place::Split) && self.last {
                painter.vline(
                    body.left(),
                    body.y_range(),
                    Stroke::new(1.0, dim(tokens::alpha(c.text, 16.0))),
                );
            }
            if self.nudge {
                paint_nudge(ui, body, shape.radius, id, c.accent);
            }
            if response.has_focus() {
                ui.painter().rect_stroke(
                    body.expand(tokens::FOCUS_OFFSET),
                    shape.radius,
                    Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                    egui::StrokeKind::Outside,
                );
            }
            let mut x = body.center().x - content / 2.0;
            let mid = body.center().y;
            let square = |x: f32| {
                egui::Rect::from_min_size(
                    egui::pos2(x, mid - icon::SIZE / 2.0),
                    egui::Vec2::splat(icon::SIZE),
                )
            };
            if let Some(name) = lead {
                let shown = if self.busy { IconName::Refresh } else { name };
                Icon::new(shown)
                    .color(paint.fg)
                    .opacity(opacity)
                    .spin(self.busy)
                    .paint(ui, square(x));
                x += icon::SIZE + tokens::BTN_IG;
            }
            if let Some(slot) = slot {
                let room = egui::Rect::from_min_max(
                    egui::pos2(x, body.top()),
                    egui::pos2(x + SLOT_ROOM, body.bottom()),
                );
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(room)
                        .layout(egui::Layout::left_to_right(egui::Align::Center)),
                );
                child.visuals_mut().override_text_color = Some(dim(paint.fg));
                slot(&mut child);
                let drawn = child.min_rect().width();
                if (drawn - slot_width).abs() > 0.5 {
                    // The slot's width is known once it is drawn: the next frame lays the button out with it.
                    state::set(ui.ctx(), slot_key, drawn);
                    ui.ctx().request_repaint();
                }
                x += slot_width + tokens::BTN_IG;
            }
            if let Some(galley) = galley {
                let top = mid - galley.size().y / 2.0;
                let after = x + galley.size().x;
                ui.painter()
                    .galley(egui::pos2(x, top), galley, dim(paint.fg));
                if self.busy {
                    let dots = ui.painter().layout_no_wrap(
                        busy_dots(ui).to_owned(),
                        font.clone(),
                        dim(paint.fg),
                    );
                    ui.painter()
                        .galley(egui::pos2(after, top), dots, dim(paint.fg));
                }
                x = after + dots_width + tokens::BTN_IG;
            }
            if let Some(name) = trail {
                Icon::new(name)
                    .color(paint.fg)
                    .opacity(opacity)
                    .paint(ui, square(x));
            }
        }
        let response = if enabled {
            response.on_hover_cursor(egui::CursorIcon::PointingHand)
        } else {
            response.on_hover_cursor(egui::CursorIcon::NotAllowed)
        };
        match &self.title {
            // A disabled button keeps its title: it is where the reason stands.
            Some(title) => response
                .on_hover_text(title.clone())
                .on_disabled_hover_text(title.clone()),
            None => response,
        }
    }
}

/// The accent ring of a nudged button, and the pulse that spreads from it three times.
fn paint_nudge(
    ui: &egui::Ui,
    rect: egui::Rect,
    radius: CornerRadius,
    id: egui::Id,
    accent: Color32,
) {
    let ring = rect.expand(NUDGE_RING);
    ui.painter().rect_stroke(
        ring,
        radius,
        Stroke::new(NUDGE_RING, accent),
        egui::StrokeKind::Outside,
    );
    if tokens::motion(ui).spin_pulses {
        return;
    }
    let now = ui.input(|i| i.time);
    let key = id.with("nudge");
    let start = state::get::<f64>(ui.ctx(), key).unwrap_or_else(|| {
        state::set(ui.ctx(), key, now);
        now
    });
    let (period, times) = NUDGE_PULSE;
    let elapsed = now - start;
    if elapsed >= period * times {
        return;
    }
    let phase = (elapsed / period).fract() as f32;
    // Ease-out: the ring spreads fast and slows down as it fades.
    let eased = 1.0 - (1.0 - phase) * (1.0 - phase);
    let spread = NUDGE_SPREAD * eased;
    ui.painter().rect_stroke(
        ring.expand(NUDGE_RING),
        radius,
        Stroke::new(spread.max(0.5), tokens::alpha(accent, 55.0 * (1.0 - eased))),
        egui::StrokeKind::Outside,
    );
    ui.ctx().request_repaint();
}

/// The dots after a busy label: one, two, three, over and over; the ellipsis with reduced motion.
fn busy_dots(ui: &egui::Ui) -> &'static str {
    if tokens::motion(ui).spin_pulses {
        return "\u{2026}";
    }
    ui.ctx().request_repaint();
    let phase = (ui.input(|i| i.time) / DOTS_PERIOD).fract();
    if phase < 0.34 {
        "."
    } else if phase < 0.67 {
        ".."
    } else {
        "..."
    }
}

crate::texts!(DEMO {
    DEMO_DOWNLOAD_COUNT = "Download (86)";
    DEMO_SECONDARY = "Secondary";
    DEMO_GHOST = "Ghost";
    DEMO_PRIMARY = "Primary";
    DEMO_NEXT = "Next";
    DEMO_HELP = "Help";
    DEMO_ADVANCED = "Show advanced settings";
    DEMO_LARGE = "Start";
    DEMO_KEY = "Esc";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        for verb in Verb::ALL {
            let kind = if matches!(verb, Verb::Install | Verb::Run) {
                Kind::Primary
            } else {
                Kind::Ghost
            };
            Button::new()
                .verb(verb)
                .kind(kind)
                .danger(verb == Verb::Delete)
                .show(ui);
        }
    });
    ui.horizontal_wrapped(|ui| {
        let install = || Button::new().verb(Verb::Install).kind(Kind::Primary);
        install().show(ui);
        install().busy(true).show(ui);
        install().dis(true).show(ui);
        Button::new().verb(Verb::Rebuild).show(ui);
        Button::new().verb(Verb::Rebuild).busy(true).show(ui);
        Button::new()
            .verb(Verb::Download)
            .label(DEMO_DOWNLOAD_COUNT)
            .sm(true)
            .show(ui);
        Button::new().verb(Verb::Download).busy(true).show(ui);
    });
    ui.horizontal_wrapped(|ui| {
        Button::new().label(DEMO_PRIMARY).kind(Kind::Primary).show(ui);
        Button::new().label(DEMO_SECONDARY).show(ui);
        Button::new().label(DEMO_GHOST).kind(Kind::Ghost).show(ui);
        Button::new().verb(Verb::Delete).danger(true).show(ui);
        Button::new()
            .label(DEMO_NEXT)
            .kind(Kind::Primary)
            .trail(IconName::Chev)
            .show(ui);
        Button::new()
            .kind(Kind::Ghost)
            .icon(IconName::Info)
            .title(DEMO_HELP)
            .show(ui);
        Button::new()
            .kind(Kind::Ghost)
            .sm(true)
            .icon(IconName::X)
            .title(CANCEL)
            .show(ui);
        Button::new().label(DEMO_ADVANCED).pressed(true).show(ui);
        Button::new().label(DEMO_ADVANCED).pressed(false).show(ui);
        Button::new().label(DEMO_SECONDARY).nudge(true).show(ui);
        Button::new()
            .kind(Kind::Ghost)
            .title(CANCEL)
            .show_with(ui, |ui| {
                ui.label(DEMO_KEY);
            });
    });
    ui.horizontal_wrapped(|ui| {
        Button::new()
            .label(DEMO_LARGE)
            .kind(Kind::Primary)
            .lg(true)
            .show(ui);
        for place in [Place::Bar, Place::Tabs, Place::Row, Place::Sunk] {
            context::in_place(ui, place, |ui| {
                Button::new().label(DEMO_SECONDARY).show(ui);
                Button::new().label(DEMO_PRIMARY).kind(Kind::Primary).show(ui);
            });
        }
        context::in_place(ui, Place::Split, |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            Button::new().verb(Verb::Run).kind(Kind::Primary).show(ui);
            Button::new()
                .kind(Kind::Primary)
                .icon(IconName::Chevd)
                .title(DEMO_ADVANCED)
                .pop(Pop::Menu)
                .last(true)
                .show(ui);
        });
    });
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

    #[test]
    fn every_verb_has_its_icon_label_and_busy_label() {
        assert_eq!(Verb::ALL.len(), 17);
        assert_eq!(TEXTS.len(), 34);
        for verb in Verb::ALL {
            let (_, label, busy) = verb.action();
            assert!(!label.is_empty() && !busy.is_empty() && label != busy);
        }
        assert_eq!(
            Verb::Install.action(),
            (IconName::Box, "Install", "Installing")
        );
        assert_eq!(Verb::Edit.action(), (IconName::Edit, "Edit", "Saving"));
        assert_eq!(Verb::Retry.action().0, IconName::Refresh);
    }

    #[test]
    fn a_verb_gives_the_label_and_the_busy_label_and_a_label_wins() {
        assert_eq!(Button::new().text(), None);
        assert_eq!(Button::new().label("").text(), None);
        assert_eq!(
            Button::new().verb(Verb::Install).text().as_deref(),
            Some("Install")
        );
        assert_eq!(
            Button::new()
                .verb(Verb::Download)
                .label("Download (86)")
                .text()
                .as_deref(),
            Some("Download (86)")
        );
        assert_eq!(
            Button::new()
                .verb(Verb::Download)
                .label("Download (86)")
                .busy(true)
                .text()
                .as_deref(),
            Some("Downloading")
        );
        assert_eq!(Button::new().verb(Verb::Run).lead(), Some(IconName::Play));
        assert_eq!(
            Button::new().verb(Verb::Run).icon(IconName::Bolt).lead(),
            Some(IconName::Bolt)
        );
    }

    #[test]
    fn the_sizes_come_from_the_tokens() {
        let plain = Button::new().shape(None, false);
        assert_eq!(
            (plain.height, plain.pad_x, plain.font),
            (tokens::BTN_H, tokens::BTN_PX, tokens::FS)
        );
        assert_eq!(plain.radius, CornerRadius::from(tokens::R_ROW));
        let small = Button::new().sm(true).shape(None, false);
        assert_eq!(
            (small.height, small.pad_x),
            (tokens::BTN_HS, tokens::BTN_PXS)
        );
        let icon = Button::new().shape(None, true);
        assert_eq!((icon.width, icon.pad_x), (Some(tokens::BTN_H), 0.0));
        let small_icon = Button::new().sm(true).shape(None, true);
        assert_eq!(small_icon.width, Some(tokens::BTN_HS));
        let large = Button::new().lg(true).shape(None, false);
        assert_eq!(
            (large.height, large.pad_x, large.min_width, large.font),
            (LG_H, LG_PX, LG_MIN_W, 16.0)
        );
    }

    #[test]
    fn a_place_changes_the_size() {
        let b = Button::new();
        let bar = b.shape(Some(Place::Bar), false);
        assert_eq!(
            (bar.pad_x, bar.radius),
            (BAR_PX, CornerRadius::from(tokens::BTN_R))
        );
        assert_eq!(b.shape(Some(Place::Bar), true).pad_x, 0.0);
        let tabs = b.shape(Some(Place::Tabs), false);
        assert_eq!((tabs.height, tabs.pad_x), (tokens::HSM, tokens::BTN_PXS));
        assert_eq!(b.shape(Some(Place::Tabs), true).width, Some(tokens::HSM));
        assert_eq!(b.shape(Some(Place::Notice), false).height, tokens::HSM);
        let left = b.shape(Some(Place::Split), false);
        assert_eq!((left.radius.nw, left.radius.ne), (8, 0));
        let right = b.clone().last(true).shape(Some(Place::Split), true);
        assert_eq!((right.radius.nw, right.radius.se, right.pad_x), (0, 8, 0.0));
        assert_eq!(b.shape(Some(Place::Task), false).min_width, TASK_MIN_W);
        assert!(b.shape(Some(Place::Catcard), false).fill);
        let nav = b.shape(Some(Place::Nav), true);
        assert_eq!((nav.width, nav.height), (Some(tokens::HSM), tokens::HSM));
        let next = Button::new().kind(Kind::Primary).last(true);
        let next = next.shape(Some(Place::Wiznav), false);
        assert_eq!((next.height, next.pad_x), (NEXT_H, NEXT_PX));
        let back = Button::new().kind(Kind::Ghost).shape(Some(Place::Wiznav), false);
        assert_eq!(back.height, tokens::BTN_H);
        assert_eq!(b.shape(Some(Place::Dialog), false), b.shape(None, false));
    }

    #[test]
    fn the_kinds_have_their_colours_at_rest_and_under_the_pointer() {
        let c = colours();
        let look = |b: Button, hovered| {
            let p = b.paint(&c, None, hovered);
            (p.bg, p.fg, p.edge)
        };
        assert_eq!(look(Button::new(), false), (c.raise2, c.text, false));
        assert_eq!(look(Button::new(), true), (c.hover, c.text, false));
        assert_eq!(look(Button::new().exp(true), false).0, c.hover);
        let primary = || Button::new().kind(Kind::Primary);
        assert_eq!(look(primary(), false), (c.accent, c.on_accent, true));
        assert_eq!(look(primary(), true).0, c.accent_hover);
        let ghost = || Button::new().kind(Kind::Ghost);
        assert_eq!(
            look(ghost(), false),
            (Color32::TRANSPARENT, c.muted, false)
        );
        assert_eq!(look(ghost(), true), (c.raise2, c.text, false));
        let danger = || Button::new().kind(Kind::Ghost).danger(true);
        assert_eq!(look(danger(), false), (c.raise2, c.err, false));
        assert_eq!(look(danger(), true).0, tokens::mix(c.err, 18.0, c.raise2));
        assert_eq!(
            look(primary().danger(true), false),
            (c.err, c.on_danger, true)
        );
        assert_eq!(
            look(primary().pressed(true), true),
            (c.sel, c.text, false)
        );
        assert_eq!(look(Button::new().pressed(false), false).0, c.raise2);
        assert_eq!(look(primary().nudge(true), false).1, c.text);
    }

    #[test]
    fn a_place_changes_the_colours() {
        let c = colours();
        let bg = |b: Button, place, hovered| b.paint(&c, Some(place), hovered).bg;
        let sec = Button::new;
        let primary = || Button::new().kind(Kind::Primary);
        let ghost = || Button::new().kind(Kind::Ghost);
        assert_eq!(bg(sec(), Place::Bar, false), c.sel);
        assert_eq!(bg(sec(), Place::Bar, true), c.hover);
        assert_eq!(bg(ghost(), Place::Bar, false), Color32::TRANSPARENT);
        assert_eq!(bg(ghost(), Place::Bar, true), c.hover);
        assert_eq!(bg(primary(), Place::Bar, false), c.accent);
        assert!(!primary().paint(&c, Some(Place::Bar), false).edge);
        assert!(!primary().paint(&c, Some(Place::Split), false).edge);
        let tabs = primary().paint(&c, Some(Place::Tabs), true);
        assert_eq!((tabs.bg, tabs.fg, tabs.edge), (c.hover, c.accent, false));
        let quiet = sec().paint(&c, Some(Place::Tabs), false);
        assert_eq!((quiet.bg, quiet.fg), (Color32::TRANSPARENT, c.muted));
        assert_eq!(sec().paint(&c, Some(Place::Tabs), true).fg, c.text);
        assert_eq!(bg(sec(), Place::Row, false), c.sel);
        assert_eq!(bg(sec(), Place::Row, true), c.hover);
        assert_eq!(bg(ghost(), Place::Row, false), Color32::TRANSPARENT);
        assert_eq!(bg(sec(), Place::RowOpen, true), c.raise2);
        assert_eq!(
            bg(sec().danger(true), Place::RowOpen, true),
            tokens::mix(c.err, 18.0, c.raise2)
        );
        assert_eq!(bg(sec(), Place::Sunk, true), c.sel);
        assert_eq!(
            bg(sec().danger(true), Place::Sunk, true),
            tokens::mix(c.err, 18.0, c.raise2)
        );
        assert_eq!(bg(primary(), Place::Sunk, false), c.accent);
        assert_eq!(bg(ghost(), Place::Group, true), Color32::TRANSPARENT);
        let nav = ghost().paint(&c, Some(Place::Nav), true);
        assert_eq!((nav.bg, nav.fg), (c.hover, c.text));
        assert_eq!(ghost().paint(&c, Some(Place::Nav), false).fg, c.muted);
    }

    #[test]
    fn a_click_reaches_the_page_and_the_tree_names_the_button() {
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            if Button::new().verb(Verb::Install).show(ui).clicked() {
                *clicks += 1;
            }
        });
        let node = h.get_by_role_and_label(egui::Role::Button, "Install");
        assert!(!node.accesskit_node().is_disabled());
        assert_eq!(node.accesskit_node().toggled(), None);
        testing::assert_close(node.rect().height(), tokens::BTN_H);
        node.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn a_disabled_or_busy_button_does_not_fire() {
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            if Button::new().label("Off").dis(true).show(ui).clicked() {
                *clicks += 1;
            }
            if Button::new().verb(Verb::Rebuild).busy(true).show(ui).clicked() {
                *clicks += 1;
            }
        });
        for label in ["Off", "Rebuilding"] {
            let node = h.get_by_role_and_label(egui::Role::Button, label);
            assert!(node.accesskit_node().is_disabled(), "{label}");
            node.click();
            h.run_steps(2);
        }
        assert_eq!(*h.state(), 0);
    }

    #[test]
    fn an_icon_button_is_a_square_named_by_its_title() {
        let h = testing::harness(|ui| {
            Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Info)
                .title("Help")
                .show(ui);
            Button::new()
                .sm(true)
                .icon(IconName::X)
                .title("Clear")
                .show(ui);
        });
        let help = testing::node(&h, egui::Role::Button, "Help").rect();
        testing::assert_close(help.width(), tokens::BTN_H);
        testing::assert_close(help.height(), tokens::BTN_H);
        let clear = testing::node(&h, egui::Role::Button, "Clear").rect();
        testing::assert_close(clear.width(), tokens::BTN_HS);
        testing::assert_close(clear.height(), tokens::BTN_HS);
    }

    #[test]
    fn a_toggle_button_says_whether_it_is_on_and_a_popup_button_what_it_opens() {
        use egui::accesskit::{HasPopup, Toggled};
        let h = testing::harness(|ui| {
            Button::new().label("On").pressed(true).show(ui);
            Button::new().label("Off").pressed(false).show(ui);
            Button::new().label("More").pop(Pop::Menu).exp(true).show(ui);
            Button::new().label("Pick").pop(Pop::Listbox).show(ui);
            Button::new().label("Ask").pop(Pop::Dialog).show(ui);
        });
        let on = testing::node(&h, egui::Role::Button, "On").accesskit_node();
        assert_eq!(on.toggled(), Some(Toggled::True));
        let off = testing::node(&h, egui::Role::Button, "Off").accesskit_node();
        assert_eq!(off.toggled(), Some(Toggled::False));
        let more = testing::node(&h, egui::Role::Button, "More").accesskit_node();
        assert_eq!(more.data().has_popup(), Some(HasPopup::Menu));
        assert_eq!(more.data().is_expanded(), Some(true));
        let pick = testing::node(&h, egui::Role::Button, "Pick").accesskit_node();
        assert_eq!(pick.data().has_popup(), Some(HasPopup::Listbox));
        assert_eq!(pick.data().is_expanded(), Some(false));
        let ask = testing::node(&h, egui::Role::Button, "Ask").accesskit_node();
        assert_eq!(ask.data().has_popup(), Some(HasPopup::Dialog));
    }

    #[test]
    fn the_width_follows_the_words_the_least_width_and_the_room() {
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Button::new().label("Go").show(ui);
                Button::new().label("Go").lg(true).show(ui);
                Button::new().label("Go").trail(IconName::Chev).show(ui);
            });
            context::in_place(ui, Place::Task, |ui| {
                Button::new().label("Do").show(ui);
            });
            context::in_place(ui, Place::Catcard, |ui| {
                Button::new().label("Fill").show(ui);
            });
        });
        let go: Vec<f32> = h
            .get_all_by_role_and_label(egui::Role::Button, "Go")
            .map(|n| n.rect().width())
            .collect();
        let (plain, large, with_trail) = (go[0], go[1], go[2]);
        assert!(plain > 2.0 * tokens::BTN_PX && plain < 80.0, "{plain}");
        testing::assert_close(large, LG_MIN_W);
        testing::assert_close(with_trail, plain + icon::SIZE + tokens::BTN_IG);
        let task = testing::node(&h, egui::Role::Button, "Do").rect();
        testing::assert_close(task.width(), TASK_MIN_W);
        let fill = testing::node(&h, egui::Role::Button, "Fill").rect();
        assert!(fill.width() > 400.0, "as wide as the room");
    }

    #[test]
    fn the_fill_is_the_kinds_and_high_contrast_adds_a_border() {
        let c = colours();
        let h = testing::harness(|ui| {
            Button::new().label("Go").kind(Kind::Primary).show(ui);
        });
        assert!(testing::painted(&h, c.accent));
        assert_eq!(testing::text_colour(&h, "Go"), Some(c.on_accent));
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            Button::new().label("Go").show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == line && (r.stroke.width - 1.0).abs() < f32::EPSILON)
        );
    }

    #[test]
    fn a_busy_button_drops_its_ellipsis_and_shows_the_dots() {
        let mut h = testing::harness(|ui| {
            Button::new().label("Checking\u{2026}").busy(true).show(ui);
        });
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Checking")
                .is_some()
        );
        let dots: Vec<String> = testing::texts(&h)
            .into_iter()
            .map(|(text, _)| text)
            .filter(|text| !text.is_empty() && text.chars().all(|ch| ch == '.'))
            .collect();
        assert_eq!(dots.len(), 1, "{dots:?}");
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(reduced, |ui| {
            Button::new().verb(Verb::Install).busy(true).show(ui);
        });
        assert!(testing::text_colour(&h, "\u{2026}").is_some());
    }

    #[test]
    fn the_slot_stands_in_for_the_label_and_the_button_grows_around_it() {
        let mut h = testing::harness(|ui| {
            Button::new()
                .kind(Kind::Ghost)
                .title("Close")
                .show_with(ui, |ui| {
                    ui.label("Esc");
                });
        });
        h.run_steps(3);
        assert!(h.query_by_label("Esc").is_some());
        let button = h.get_by_role_and_label(egui::Role::Button, "Close").rect();
        let cap = h.get_by_label("Esc").rect();
        assert!(button.width() >= cap.width(), "{button:?} {cap:?}");
        assert!(button.left() <= cap.left() && cap.right() <= button.right() + 0.5);
    }

    #[test]
    fn a_nudge_a_key_and_a_title_draw() {
        let id = egui::Id::unique("focus-me");
        let mut h = testing::harness(move |ui| {
            let response = Button::new()
                .label("Build")
                .nudge(true)
                .k(id)
                .title("Build the LOD")
                .show(ui);
            assert_eq!(response.id, id);
            Button::new()
                .label("Last")
                .kind(Kind::Primary)
                .place(Place::Split)
                .last(true)
                .show(ui);
        });
        h.run_steps(4);
        let c = colours();
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == c.accent
                    && (r.stroke.width - NUDGE_RING).abs() < f32::EPSILON),
            "the accent ring"
        );
        h.get_by_label("Build").focus();
        h.run_steps(2);
        assert!(h.get_by_label("Build").is_focused());
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut h = testing::harness_in(reduced, |ui| {
            Button::new().label("Build").nudge(true).show(ui);
        });
        h.run();
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
