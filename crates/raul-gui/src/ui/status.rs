// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiStatus.vue`: one icon per meaning plus a label. Without a label it is the icon alone (a leading
//! status icon), and the title says it.

use super::context::{self, Place};
use super::icon::Icon;
use super::tokens;
use super::types::{IconName, Tone};
use eframe::egui;

/// `kind`: what the status means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Kind {
    /// Good: a tick in a circle, green.
    Ok,
    /// A warning: a triangle, amber.
    Warn,
    /// Failed: a cross in a circle, red.
    Fail,
    /// An error: the same as failed.
    Err,
    /// Information: neutral.
    Info,
    /// Off: a dash in a circle, quiet. The default.
    #[default]
    Off,
    /// Running: the turning arrows, in the accent.
    Run,
    /// Waiting: drawn as off.
    Wait,
    /// Locked, built in: a lock, quiet.
    Lock,
    /// By hand: a hand, amber.
    Hand,
    /// To download: an arrow, quiet.
    Dl,
    /// Downloading: the arrow moves, in the accent.
    Dling,
    /// Ready, not installed: a box, in the accent.
    Ready,
}

impl Kind {
    /// The demo's key of the kind, which names an icon-only status without a title.
    pub fn key(self) -> &'static str {
        match self {
            Kind::Ok => "ok",
            Kind::Warn => "warn",
            Kind::Fail => "fail",
            Kind::Err => "err",
            Kind::Info => "info",
            Kind::Off => "off",
            Kind::Run => "run",
            Kind::Wait => "wait",
            Kind::Lock => "lock",
            Kind::Hand => "hand",
            Kind::Dl => "dl",
            Kind::Dling => "dling",
            Kind::Ready => "ready",
        }
    }

    /// The icon and the colour of the kind (`ST` in the demo).
    pub fn look(self) -> (IconName, Tone) {
        match self {
            Kind::Ok => (IconName::Ok, Tone::Ok),
            Kind::Warn => (IconName::Warn, Tone::Warn),
            Kind::Fail | Kind::Err => (IconName::Err, Tone::Err),
            Kind::Info => (IconName::Info, Tone::Info),
            Kind::Off | Kind::Wait => (IconName::Off, Tone::Muted),
            Kind::Run => (IconName::Refresh, Tone::Acc),
            Kind::Lock => (IconName::Lock, Tone::Muted),
            Kind::Hand => (IconName::Hand, Tone::Warn),
            Kind::Dl => (IconName::Dl, Tone::Muted),
            Kind::Dling => (IconName::Dl, Tone::Acc),
            Kind::Ready => (IconName::Box, Tone::Acc),
        }
    }
}

/// The size of the status icon when none is given.
pub const SIZE: f32 = 16.0;
/// The room before an inline status, after a label in a line of text.
pub const INLINE_GAP: f32 = 6.0;
/// One pass of the moving download arrow in seconds.
const DL_PERIOD: f64 = 1.0;

/// The status (`UiStatus`).
#[derive(Debug, Clone)]
#[must_use]
pub struct Status {
    kind: Kind,
    label: String,
    title: Option<String>,
    size: f32,
    inline: bool,
    wrap: bool,
}

impl Default for Status {
    fn default() -> Self {
        Self::new()
    }
}

impl Status {
    /// An off status without a label.
    pub fn new() -> Self {
        Self {
            kind: Kind::Off,
            label: String::new(),
            title: None,
            size: SIZE,
            inline: false,
            wrap: false,
        }
    }

    /// `kind`: what the status means.
    pub fn kind(mut self, kind: Kind) -> Self {
        self.kind = kind;
        self
    }

    /// `label`: the words after the icon.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `title`: the tooltip, and the name of an icon-only status.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `size`: the side of the icon in px.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `inline`: after a label in a line of text, with a little room before it.
    pub fn inline(mut self, inline: bool) -> Self {
        self.inline = inline;
        self
    }

    /// A long label wraps in the room it has, under its icon's first line, instead of running past the edge (a
    /// message in a row of a list; the demo's text there is short, the app's comes from the masterlist).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// `fixed`: in a header line it keeps its size. egui never shrinks a control, so this changes nothing.
    pub fn fixed(self, _fixed: bool) -> Self {
        self
    }

    /// Where the arrow of a running download is now, and how visible: it drops and comes back.
    fn dl_move(ui: &egui::Ui) -> (f32, f32) {
        if tokens::motion(ui).spin_pulses {
            return (0.0, 1.0);
        }
        ui.ctx().request_repaint();
        let phase = (ui.input(|i| i.time) / DL_PERIOD).fract() as f32;
        if phase < 0.45 {
            let t = phase / 0.45;
            (-3.0 * (1.0 - t), 0.35 + 0.65 * t)
        } else {
            let t = (phase - 0.45) / 0.55;
            (2.0 * t, 1.0 - 0.65 * t)
        }
    }

    /// Draws the status and returns its response.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let (icon, tone) = self.kind.look();
        let colour = tone.color(&c);
        let in_card = context::place(ui) == Some(Place::Catcard);
        let before = if self.inline { INLINE_GAP } else { 0.0 };
        let galley = (!self.label.is_empty()).then(|| {
            let font = tokens::semibold(ui, tokens::FS);
            if self.wrap {
                let room = ui.available_width() - before - self.size - tokens::BTN_IG;
                let mut job = egui::text::LayoutJob::single_section(
                    self.label.clone(),
                    egui::TextFormat::simple(font, colour),
                );
                job.wrap = egui::text::TextWrapping::wrap_at_width(room.max(0.0));
                ui.painter().layout_job(job)
            } else {
                ui.painter()
                    .layout_no_wrap(self.label.clone(), font, colour)
            }
        });
        let words = galley.as_ref().map_or(0.0, |g| tokens::BTN_IG + g.size().x);
        let content = self.size + words;
        let size = if in_card {
            egui::vec2(ui.available_width(), tokens::H)
        } else {
            let height = galley
                .as_ref()
                .map_or(self.size, |g| g.size().y.max(self.size));
            egui::vec2(before + content, height)
        };
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
        let name = if self.label.is_empty() {
            self.title
                .clone()
                .unwrap_or_else(|| self.kind.key().to_owned())
        } else {
            self.label.clone()
        };
        let role = if self.label.is_empty() {
            egui::Role::Image
        } else {
            egui::Role::Label
        };
        response.widget_info(|| egui::WidgetInfo::labeled(role, true, &name));
        if ui.is_rect_visible(rect) {
            let left = if in_card {
                rect.center().x - content / 2.0
            } else {
                rect.left() + before
            };
            // A wrapped label keeps its icon beside the first line.
            let line = galley
                .as_ref()
                .filter(|_| self.wrap)
                .and_then(|g| g.rows.first().map(|r| r.height()));
            let middle = line.map_or(rect.center().y, |h| rect.top() + h.max(self.size) / 2.0);
            let square = egui::Rect::from_min_size(
                egui::pos2(left, middle - self.size / 2.0),
                egui::Vec2::splat(self.size),
            );
            let mut drawn = Icon::new(icon).color(colour).spin(self.kind == Kind::Run);
            if self.kind == Kind::Dling {
                let (down, opacity) = Self::dl_move(ui);
                drawn = drawn.shift(egui::vec2(0.0, down)).opacity(opacity);
            }
            drawn.paint(ui, square);
            if let Some(galley) = galley {
                let at = egui::pos2(
                    square.right() + tokens::BTN_IG,
                    if line.is_some() {
                        rect.top()
                    } else {
                        rect.center().y - galley.size().y / 2.0
                    },
                );
                ui.painter().galley(at, galley, colour);
            }
        }
        match &self.title {
            Some(title) => response.on_hover_text(title.clone()),
            None => response,
        }
    }
}

crate::texts!(DEMO {
    DEMO_FOUND = "Found";
    DEMO_OUT_OF_DATE = "Out of date";
    DEMO_FAILED = "Failed";
    DEMO_UPDATE = "Update available";
    DEMO_OFF = "Off";
    DEMO_RUNNING = "Running";
    DEMO_WAITING = "Waiting";
    DEMO_BUILT_IN = "Built in";
    DEMO_MANUAL = "Manual";
    DEMO_TO_DOWNLOAD = "To download";
    DEMO_DOWNLOADING = "Downloading";
    DEMO_NOT_INSTALLED = "Not installed";
    DEMO_ERROR = "Error";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let all = [
        (Kind::Ok, DEMO_FOUND),
        (Kind::Warn, DEMO_OUT_OF_DATE),
        (Kind::Fail, DEMO_FAILED),
        (Kind::Err, DEMO_ERROR),
        (Kind::Info, DEMO_UPDATE),
        (Kind::Off, DEMO_OFF),
        (Kind::Run, DEMO_RUNNING),
        (Kind::Wait, DEMO_WAITING),
        (Kind::Lock, DEMO_BUILT_IN),
        (Kind::Hand, DEMO_MANUAL),
        (Kind::Dl, DEMO_TO_DOWNLOAD),
        (Kind::Dling, DEMO_DOWNLOADING),
        (Kind::Ready, DEMO_NOT_INSTALLED),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = tokens::GAP_L;
        for (kind, label) in all {
            Status::new().kind(kind).label(label).show(ui);
        }
    });
    ui.horizontal_wrapped(|ui| {
        for (kind, label) in all {
            Status::new().kind(kind).title(label).show(ui);
        }
        Status::new()
            .kind(Kind::Ok)
            .label(DEMO_FOUND)
            .inline(true)
            .fixed(true)
            .size(14.0)
            .show(ui);
    });
    context::in_place(ui, Place::Catcard, |ui| {
        ui.set_max_width(200.0);
        Status::new()
            .kind(Kind::Ready)
            .label(DEMO_NOT_INSTALLED)
            .show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    const KINDS: [Kind; 13] = [
        Kind::Ok,
        Kind::Warn,
        Kind::Fail,
        Kind::Err,
        Kind::Info,
        Kind::Off,
        Kind::Run,
        Kind::Wait,
        Kind::Lock,
        Kind::Hand,
        Kind::Dl,
        Kind::Dling,
        Kind::Ready,
    ];

    #[test]
    fn every_kind_has_the_demos_icon_and_colour() {
        let looks: Vec<(&str, IconName, Tone)> = KINDS
            .iter()
            .map(|k| (k.key(), k.look().0, k.look().1))
            .collect();
        assert_eq!(
            looks,
            [
                ("ok", IconName::Ok, Tone::Ok),
                ("warn", IconName::Warn, Tone::Warn),
                ("fail", IconName::Err, Tone::Err),
                ("err", IconName::Err, Tone::Err),
                ("info", IconName::Info, Tone::Info),
                ("off", IconName::Off, Tone::Muted),
                ("run", IconName::Refresh, Tone::Acc),
                ("wait", IconName::Off, Tone::Muted),
                ("lock", IconName::Lock, Tone::Muted),
                ("hand", IconName::Hand, Tone::Warn),
                ("dl", IconName::Dl, Tone::Muted),
                ("dling", IconName::Dl, Tone::Acc),
                ("ready", IconName::Box, Tone::Acc),
            ]
        );
        assert_eq!(Kind::default(), Kind::Off);
    }

    #[test]
    fn a_status_with_a_label_is_a_label_in_the_kinds_colour() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Status::new().kind(Kind::Warn).label("Out of date").show(ui);
        });
        let node = testing::node(&h, egui::Role::Label, "Out of date");
        assert!(node.rect().width() > SIZE + tokens::BTN_IG);
        assert_eq!(testing::text_colour(&h, "Out of date"), Some(c.warn));
        assert_eq!(h.query_all_by_role(egui::Role::Image).count(), 0);
    }

    #[test]
    fn a_status_without_a_label_is_an_image_named_by_its_title_or_its_kind() {
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Status::new().kind(Kind::Lock).title("Built in").show(ui);
                Status::default().show(ui);
                Status::new().kind(Kind::Ok).size(24.0).show(ui);
            });
        });
        let lock = testing::node(&h, egui::Role::Image, "Built in").rect();
        testing::assert_close(lock.width(), SIZE);
        testing::assert_close(lock.height(), SIZE);
        assert!(
            h.query_by_role_and_label(egui::Role::Image, "off")
                .is_some()
        );
        let big = testing::node(&h, egui::Role::Image, "ok").rect();
        testing::assert_close(big.width(), 24.0);
    }

    #[test]
    fn a_long_label_that_wraps_stays_in_its_room_and_a_plain_one_runs_on() {
        let long = "A message from the masterlist that is a whole sentence long and goes on and on";
        let h = testing::harness(|ui| {
            ui.allocate_ui(egui::vec2(200.0, 400.0), |ui| {
                Status::new().kind(Kind::Warn).label(long).wrap(true).show(ui);
                Status::new().kind(Kind::Info).label(long).show(ui);
            });
        });
        let labels: Vec<egui::Rect> = h
            .query_all_by_role_and_label(egui::Role::Label, long)
            .map(|n| n.rect())
            .collect();
        assert_eq!(labels.len(), 2);
        assert!(labels[0].width() <= 200.0 + 0.5, "{:?}", labels[0]);
        assert!(labels[0].height() > labels[1].height() * 1.5, "it wraps onto more lines");
        assert!(labels[1].width() > 300.0, "a plain status does not wrap");
    }

    #[test]
    fn inline_adds_room_and_a_catalog_card_centres_the_status_in_its_slot() {
        let h = testing::harness(|ui| {
            ui.horizontal(|ui| {
                Status::new().kind(Kind::Ok).title("Plain").show(ui);
                Status::new()
                    .kind(Kind::Ok)
                    .title("Inline")
                    .inline(true)
                    .fixed(true)
                    .show(ui);
            });
            context::in_place(ui, Place::Catcard, |ui| {
                Status::new()
                    .kind(Kind::Ready)
                    .label("Not installed")
                    .show(ui);
            });
        });
        let plain = testing::node(&h, egui::Role::Image, "Plain").rect();
        let inline = testing::node(&h, egui::Role::Image, "Inline").rect();
        testing::assert_close(inline.width(), plain.width() + INLINE_GAP);
        let card = testing::node(&h, egui::Role::Label, "Not installed").rect();
        testing::assert_close(card.height(), tokens::H);
        assert!(card.width() > 400.0, "it fills the slot");
    }

    #[test]
    fn running_and_downloading_move_and_reduced_motion_holds_the_arrow_still() {
        let mut moves = Vec::new();
        let mut h = testing::harness(|ui| {
            moves.push(Status::dl_move(ui));
            Status::new().kind(Kind::Run).label("Running").show(ui);
            Status::new()
                .kind(Kind::Dling)
                .label("Downloading")
                .show(ui);
        });
        h.run_steps(4);
        drop(h);
        assert!(
            moves
                .iter()
                .all(|(y, o)| (-3.0..=2.0).contains(y) && (0.35..=1.0).contains(o))
        );
        assert!(
            moves.windows(2).any(|w| (w[0].0 - w[1].0).abs() > 0.01),
            "{moves:?}"
        );
        let reduced = theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        };
        let mut still = Vec::new();
        let mut h = testing::harness_in(reduced, |ui| {
            still.push(Status::dl_move(ui));
            Status::new()
                .kind(Kind::Dling)
                .label("Downloading")
                .show(ui);
        });
        h.run();
        drop(h);
        assert!(still.iter().all(|m| *m == (0.0, 1.0)));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
