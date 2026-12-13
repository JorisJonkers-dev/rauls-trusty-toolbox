// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiJobCard.vue`: the job card: kind icon, title, state and one action; the bar under it at full
//! width; then the card's own lines (the default slot). The bar is the time bar of the job.
//!
//! The header is laid out from the right, so that the title takes the room that is left: when the `action` slot
//! draws more than one button, the first sits rightmost.

use super::bar::Done;
use super::context::{self, Place};
use super::icon::Icon;
use super::row;
use super::status::{self, Status};
use super::time_bar::TimeBar;
use super::tokens::{self, Colors};
use super::types::{self, IconName};
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    WAITING = "Waiting";
    RUNNING = "Running";
    PAUSED = "Paused";
    FAILED = "Failed";
    DONE = "Done";
});

/// `state`: where the job stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum State {
    /// Waiting to start.
    Idle,
    /// Running, the default.
    #[default]
    Running,
    /// Paused.
    Paused,
    /// Failed.
    Failed,
    /// Done.
    Done,
}

impl State {
    /// The status and the word of the state (`ST` in the demo).
    pub fn status(self) -> (status::Kind, &'static str) {
        match self {
            State::Idle => (status::Kind::Wait, WAITING),
            State::Running => (status::Kind::Run, RUNNING),
            State::Paused => (status::Kind::Off, PAUSED),
            State::Failed => (status::Kind::Err, FAILED),
            State::Done => (status::Kind::Ok, DONE),
        }
    }

    /// The colour of the done part of the bar, when it is not the ok green.
    fn done(self) -> Option<Done> {
        match self {
            State::Failed => Some(Done::Err),
            State::Paused | State::Idle => Some(Done::Muted),
            State::Running | State::Done => None,
        }
    }

    /// The fill and the colour of the kind icon.
    fn kind_look(self, c: &Colors) -> (Color32, Color32) {
        let tint = |colour: Color32| (tokens::mix(colour, KIND_MIX, c.raise2), colour);
        match self {
            State::Running => tint(c.accent),
            State::Failed => tint(c.err),
            State::Done => tint(c.ok),
            State::Paused | State::Idle => (c.raise2, c.muted),
        }
    }
}

/// The padding of the card: above and below, left and right.
pub const PAD: egui::Vec2 = egui::vec2(16.0, 14.0);
/// The gap between the lines of the card, and between the parts of its header.
pub const GAP: f32 = 10.0;
/// The side of the box of the kind icon.
pub const KIND_BOX: f32 = 32.0;
/// The room over the note.
pub const NOTE_TOP: f32 = 6.0;
/// How much of its colour tints the box of the kind icon, in percent.
const KIND_MIX: f32 = 16.0;

/// A slot of the card.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The job card (`UiJobCard`).
#[must_use]
pub struct JobCard<'a> {
    kind: IconName,
    title: String,
    state: State,
    state_text: Option<String>,
    bar: types::TimeBar,
    note: Option<String>,
    action: Option<Slot<'a>>,
}

impl<'a> JobCard<'a> {
    /// The card of the running job called `title`, with the time bar `bar`.
    pub fn new(title: impl Into<String>, bar: types::TimeBar) -> Self {
        Self {
            kind: IconName::Box,
            title: title.into(),
            state: State::Running,
            state_text: None,
            bar,
            note: None,
            action: None,
        }
    }

    /// `kind`: the icon of the kind of job (a box).
    pub fn kind(mut self, kind: IconName) -> Self {
        self.kind = kind;
        self
    }

    /// `state`: where the job stands.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// `stateText`: the word of the state, in place of its own.
    pub fn state_text(mut self, state_text: impl Into<String>) -> Self {
        self.state_text = Some(state_text.into());
        self
    }

    /// `note`: a muted line under the bar.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// The `action` slot: the one action of the job.
    pub fn action(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.action = Some(Box::new(slot));
        self
    }

    /// Draws the card without lines of its own; returns the response of the card.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.draw(ui, None)
    }

    /// [`JobCard::show`] with the default slot: the card's own lines, under the bar and the note.
    pub fn show_with(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui)) -> egui::Response {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(self, ui: &mut egui::Ui, slot: Option<Slot<'_>>) -> egui::Response {
        let c = tokens::colors(ui);
        let (kind, word) = self.state.status();
        let spacing = ui.ctx().global_style().spacing.item_spacing;
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Status)
            .accessibility_label(format!("{}: {word}", self.title));
        let mut frame = egui::Frame::new()
            .fill(c.raise2)
            .corner_radius(tokens::R_ROW)
            .inner_margin(egui::Margin::symmetric(PAD.x as i8, PAD.y as i8));
        if c.high_contrast {
            frame = frame.stroke(Stroke::new(1.0, c.line));
        }
        ui.scope_builder(builder, |ui| {
            let node = ui.unique_id();
            let response = frame
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = GAP;
                    context::in_place(ui, Place::Sunk, |ui| {
                        // The header: the kind icon, the title, the state and the action.
                        let size = egui::vec2(ui.available_width(), KIND_BOX);
                        let (head, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        {
                            let mut head_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .id_salt("head")
                                    .max_rect(head)
                                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                            );
                            let ui = &mut head_ui;
                            ui.spacing_mut().item_spacing = egui::vec2(GAP, spacing.y);
                            if let Some(action) = self.action {
                                ui.scope(|ui| {
                                    ui.spacing_mut().item_spacing.x = tokens::GAP_M;
                                    action(ui);
                                });
                            }
                            let text = self
                                .state_text
                                .filter(|t| !t.is_empty())
                                .unwrap_or_else(|| word.to_owned());
                            Status::new().kind(kind).label(text).fixed(true).show(ui);
                            let room = ui.available_rect_before_wrap();
                            let square = egui::Rect::from_min_size(
                                egui::pos2(room.left(), room.center().y - KIND_BOX / 2.0),
                                egui::Vec2::splat(KIND_BOX),
                            );
                            let (fill, colour) = self.state.kind_look(&c);
                            ui.painter().rect_filled(square, tokens::R_JCARD_ICON, fill);
                            let icon = egui::Rect::from_center_size(
                                square.center(),
                                egui::Vec2::splat(super::icon::SIZE),
                            );
                            Icon::new(self.kind).color(colour).paint(ui, icon);
                            let left = square.right() + GAP;
                            let galley = row::one_line(
                                ui,
                                &[(
                                    self.title.as_str(),
                                    row::text_format(tokens::semibold(ui, tokens::REM), c.text),
                                )],
                                room.right() - left,
                            );
                            let at = egui::pos2(left, room.center().y - galley.size().y / 2.0);
                            let title = row::text_node(
                                ui,
                                egui::Rect::from_min_size(at, galley.size()),
                                ui.scope_id().with("title"),
                                &self.title,
                            );
                            ui.painter().galley(at, galley, c.text);
                            title.on_hover_text(self.title.clone());
                        }
                        TimeBar::of(self.bar).done(self.state.done()).show(ui);
                        if let Some(note) = self.note.filter(|n| !n.is_empty()) {
                            ui.add_space(NOTE_TOP);
                            let galley = row::wrapped(
                                ui,
                                &note,
                                tokens::regular(ui, tokens::FS),
                                c.muted,
                                ui.available_width(),
                            );
                            let (rect, line) =
                                ui.allocate_exact_size(galley.size(), egui::Sense::hover());
                            line.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::Role::Label, true, &note)
                            });
                            ui.painter().galley(rect.min, galley, c.muted);
                        }
                        if let Some(slot) = slot {
                            ui.spacing_mut().item_spacing = egui::vec2(spacing.x, GAP);
                            slot(ui);
                        }
                    });
                })
                .response;
            // The status covers the card, so that a screen reader can point at it.
            let rect = response.rect;
            ui.ctx().accesskit_node_builder(node, |status| {
                status.set_bounds(egui::accesskit::Rect {
                    x0: rect.min.x.into(),
                    y0: rect.min.y.into(),
                    x1: rect.max.x.into(),
                    y1: rect.max.y.into(),
                });
            });
            response
        })
        .inner
    }
}

crate::texts!(DEMO {
    DEMO_DOWNLOADING = "Downloading Beautiful";
    DEMO_FILE = "File 17 of 40";
    DEMO_TIME = "2m 20s left";
    DEMO_ENGINE = "Updating the engine to 0.25.0";
    DEMO_ENGINE_NOTE = "The game keeps running on 0.24.0 until the next start.";
    DEMO_STEP = "Step 2 of 4";
    DEMO_INSTALLING = "Installing Beautiful";
    DEMO_BY_HAND = "18 to download by hand";
    DEMO_COUNT = "310 of 328 installed";
    DEMO_STOPPED = "Stopped at the third mod";
    DEMO_LINE = "The card's own lines stand under the bar.";
    DEMO_ALL = "All 40 files are in";
    DEMO_ON_HOLD = "On hold";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    use super::button::{Button, Kind, Verb};
    use super::types::{BarSeg, SegKind};
    let bar = |done: f32, total: f32, left: &str, right: &str| types::TimeBar {
        segs: Some(vec![BarSeg::new(SegKind::Ok, done)]),
        total: Some(total),
        left: Some(left.to_owned()),
        right: Some(right.to_owned()),
        ..types::TimeBar::default()
    };
    ui.spacing_mut().item_spacing.y = tokens::GAP_L;
    JobCard::new(DEMO_DOWNLOADING, bar(16.0, 40.0, DEMO_FILE, DEMO_TIME))
        .kind(IconName::Dl)
        .action(|ui| {
            Button::new().verb(Verb::Cancel).kind(Kind::Ghost).show(ui);
        })
        .show_with(ui, |ui| {
            ui.label(DEMO_LINE);
        });
    JobCard::new(DEMO_ENGINE, bar(40.0, 100.0, DEMO_STEP, ""))
        .kind(IconName::Refresh)
        .note(DEMO_ENGINE_NOTE)
        .show(ui);
    JobCard::new(DEMO_INSTALLING, bar(310.0, 328.0, DEMO_COUNT, DEMO_BY_HAND))
        .state(State::Idle)
        .show(ui);
    JobCard::new(DEMO_INSTALLING, bar(120.0, 328.0, DEMO_COUNT, ""))
        .state(State::Paused)
        .state_text(DEMO_ON_HOLD)
        .show(ui);
    JobCard::new(DEMO_INSTALLING, bar(3.0, 328.0, DEMO_STOPPED, ""))
        .state(State::Failed)
        .action(|ui| {
            Button::new().verb(Verb::Retry).show(ui);
        })
        .show(ui);
    JobCard::new(DEMO_DOWNLOADING, bar(40.0, 40.0, DEMO_ALL, ""))
        .kind(IconName::Dl)
        .state(State::Done)
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::button::Button;
    use crate::ui::testing;
    use crate::ui::types::{BarSeg, SegKind};
    use egui_kittest::kittest::{NodeT, Queryable};

    fn bar() -> types::TimeBar {
        types::TimeBar {
            segs: Some(vec![BarSeg::new(SegKind::Ok, 16.0)]),
            total: Some(40.0),
            left: Some("File 17 of 40".to_owned()),
            ..types::TimeBar::default()
        }
    }

    #[test]
    fn every_state_has_its_status_its_bar_colour_and_its_icon_colours() {
        let c = Colors::of(theme::Display::default());
        let looks: Vec<_> = [
            State::Idle,
            State::Running,
            State::Paused,
            State::Failed,
            State::Done,
        ]
        .into_iter()
        .map(|s| (s.status(), s.done(), s.kind_look(&c).1))
        .collect();
        assert_eq!(
            looks,
            [
                ((status::Kind::Wait, "Waiting"), Some(Done::Muted), c.muted),
                ((status::Kind::Run, "Running"), None, c.accent),
                ((status::Kind::Off, "Paused"), Some(Done::Muted), c.muted),
                ((status::Kind::Err, "Failed"), Some(Done::Err), c.err),
                ((status::Kind::Ok, "Done"), None, c.ok),
            ]
        );
        assert_eq!(State::default(), State::Running);
        assert_eq!(State::Idle.kind_look(&c).0, c.raise2);
        assert_eq!(
            State::Failed.kind_look(&c).0,
            tokens::mix(c.err, 16.0, c.raise2)
        );
    }

    #[test]
    fn the_card_is_a_status_named_by_its_title_and_state_with_its_parts_in_a_line() {
        let c = Colors::of(theme::Display::default());
        let mut h = testing::harness_state(0_u32, |ui, clicks| {
            JobCard::new("Downloading Beautiful", bar())
                .kind(IconName::Dl)
                .action(|ui| {
                    assert_eq!(context::place(ui), Some(Place::Sunk));
                    if Button::new().label("Cancel").show(ui).clicked() {
                        *clicks += 1;
                    }
                })
                .show_with(ui, |ui| {
                    assert_eq!(context::place(ui), Some(Place::Sunk));
                    ui.label("Own line");
                });
        });
        h.run_steps(2);
        let card = h.get_by_role_and_label(egui::Role::Status, "Downloading Beautiful: Running");
        testing::assert_close(card.rect().width(), testing::SIZE[0] - 16.0);
        let title = h
            .get_by_role_and_label(egui::Role::Label, "Downloading Beautiful")
            .rect();
        let state = h.get_by_role_and_label(egui::Role::Label, "Running").rect();
        let cancel = h.get_by_role_and_label(egui::Role::Button, "Cancel");
        testing::assert_close(title.left(), 8.0 + PAD.x + KIND_BOX + GAP);
        testing::assert_close(cancel.rect().right(), testing::SIZE[0] - 8.0 - PAD.x);
        testing::assert_close(cancel.rect().left() - state.right(), GAP);
        let bar = h.get_by_role(egui::Role::ProgressIndicator);
        assert_eq!(bar.accesskit_node().numeric_value(), Some(16.0));
        assert!(bar.rect().top() >= title.bottom());
        testing::assert_close(bar.rect().left(), 8.0 + PAD.x);
        assert!(h.get_by_label("Own line").rect().top() > bar.rect().bottom());
        assert!(testing::painted(&h, c.raise2));
        assert!(testing::painted(&h, tokens::mix(c.accent, 16.0, c.raise2)));
        assert_eq!(
            testing::text_colour(&h, "Downloading Beautiful"),
            Some(c.text)
        );
        cancel.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_state_text_and_the_note_show_and_a_failed_job_is_red() {
        let c = Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            JobCard::new("Installing", bar())
                .state(State::Failed)
                .state_text("Stopped")
                .note("Nothing was changed.")
                .show(ui);
        });
        assert!(
            h.query_by_role_and_label(egui::Role::Status, "Installing: Failed")
                .is_some()
        );
        assert_eq!(testing::text_colour(&h, "Stopped"), Some(c.err));
        assert!(h.query_by_label("Failed").is_none());
        assert_eq!(
            testing::text_colour(&h, "Nothing was changed."),
            Some(c.muted)
        );
        let note = h.get_by_label("Nothing was changed.").rect();
        let under = h.get_by_label("File 17 of 40").rect();
        let gap = note.top() - under.bottom();
        assert!((gap - (GAP + NOTE_TOP)).abs() < 3.0, "{gap}");
        assert!(testing::painted(&h, c.err), "the done part of the bar");
    }

    #[test]
    fn high_contrast_adds_a_border() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            JobCard::new("Installing", bar())
                .state(State::Done)
                .show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
