// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiStepper.vue`: a check for a finished step, the number otherwise, the name under each, the current
//! one in bold. Used for Setup's steps and for the stages inside one step. A finished step is a button back to it
//! ([`StepperOutput::go`] is its index); steps after the current one are not, unless `reach` says they may be opened.
//! A step passed without work shows a dash (skipped). The stepper shows where you are, not how far the work is: no
//! counts in it.
//!
//! Inside a panel ([`Place::Panel`]) it is the smaller stepper at the top of a card; in a Setup step
//! ([`Place::Setup`]) the space under it is the large gap.

use super::context::{self, Place};
use super::icon::Icon;
use super::tokens::{self, Colors};
use super::types::IconName;
use eframe::egui::{self, Color32, Stroke};
use std::sync::Arc;

crate::texts!(TEXTS {
    LABEL = "Setup steps";
    GO_TO = "Go to";
});

/// The padding above and under the steps.
pub const PAD_Y: f32 = 14.0;
/// The padding left and right of the steps.
pub const PAD_X: f32 = 18.0;
/// The space under the stepper.
pub const MARGIN: f32 = 14.0;
/// The circle of a step.
pub const DOT: f32 = 28.0;
/// The circle of a step in a panel.
pub const DOT_PANEL: f32 = 24.0;
/// The gap between the circle and the name.
pub const GAP: f32 = 6.0;
/// The height of the rail between two steps.
pub const RAIL_H: f32 = 4.0;
/// How far under the top of a step its rail lies.
pub const RAIL_TOP: f32 = 13.0;
/// How far under the top of a step its rail lies in a panel.
pub const RAIL_TOP_PANEL: f32 = 10.0;
/// The border of the current step's circle.
pub const CUR_BORDER: f32 = 2.0;
/// The ring around the circle of a step under the pointer.
pub const HOVER_RING: f32 = 3.0;
/// The focus ring around a circle, and how far it stands off.
pub const FOCUS_RING: f32 = 2.0;
/// The icon in a circle.
pub const ICON: f32 = 14.0;
/// How much brighter the circle of a step under the pointer is.
const HOVER_BRIGHTNESS: f32 = 1.12;
/// The line height of a name and a note.
const LINE: f32 = 1.2;

/// What a step looks like (`look` in the demo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Cur,
    Skipped,
    Done,
    Todo,
}

/// The sizes of the stepper where it sits.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dims {
    panel: bool,
    dot: f32,
    rail_top: f32,
    pad_x: f32,
    pad_top: f32,
    pad_bottom: f32,
    margin: f32,
    number: f32,
}

impl Dims {
    fn of(place: Option<Place>) -> Self {
        match place {
            Some(Place::Panel) => Self {
                panel: true,
                dot: DOT_PANEL,
                rail_top: RAIL_TOP_PANEL,
                pad_x: 0.0,
                pad_top: 0.0,
                // The line under it is part of the box.
                pad_bottom: tokens::GAP_L + 1.0,
                margin: 0.0,
                number: tokens::rem(0.8),
            },
            other => Self {
                panel: false,
                dot: DOT,
                rail_top: RAIL_TOP,
                pad_x: PAD_X,
                pad_top: PAD_Y,
                pad_bottom: PAD_Y,
                margin: if other == Some(Place::Setup) {
                    tokens::GAP_L
                } else {
                    MARGIN
                },
                number: tokens::rem(0.85),
            },
        }
    }
}

/// What [`Stepper::show`] returns.
#[derive(Debug)]
pub struct StepperOutput {
    /// The response of the whole stepper.
    pub response: egui::Response,
    /// `@go`: the index of the step that was pressed.
    pub go: Option<usize>,
}

/// The stepper (`UiStepper`).
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Stepper {
    steps: Vec<String>,
    cur: usize,
    label: Option<String>,
    skipped: Vec<usize>,
    reach: Option<usize>,
    notes: Vec<String>,
    bad: Vec<usize>,
}

impl Stepper {
    /// A stepper of `steps` with step `cur` (from 0) the current one.
    pub fn new<S: Into<String>>(steps: impl IntoIterator<Item = S>, cur: usize) -> Self {
        Self {
            steps: steps.into_iter().map(Into::into).collect(),
            cur,
            ..Self::default()
        }
    }

    /// `label`: what the stepper is called; "Setup steps" without it.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `skipped`: the steps passed without work: a dash.
    pub fn skipped(mut self, skipped: impl IntoIterator<Item = usize>) -> Self {
        self.skipped = skipped.into_iter().collect();
        self
    }

    /// `reach`: the last step that may be opened; without it only the steps before the current one.
    pub fn reach(mut self, reach: usize) -> Self {
        self.reach = Some(reach);
        self
    }

    /// `notes`: a muted line under each step name.
    pub fn notes<S: Into<String>>(mut self, notes: impl IntoIterator<Item = S>) -> Self {
        self.notes = notes.into_iter().map(Into::into).collect();
        self
    }

    /// `bad`: the steps drawn red (a step that cannot go on).
    pub fn bad(mut self, bad: impl IntoIterator<Item = usize>) -> Self {
        self.bad = bad.into_iter().collect();
        self
    }

    /// Whether step `i` can be opened: a button.
    fn can(&self, i: usize) -> bool {
        i != self.cur && (i < self.cur || self.reach.is_some_and(|reach| i <= reach))
    }

    fn look(&self, i: usize) -> Look {
        if i == self.cur {
            Look::Cur
        } else if self.skipped.contains(&i) {
            Look::Skipped
        } else if i < self.cur {
            Look::Done
        } else {
            Look::Todo
        }
    }

    /// The fill, the text colour and whether the circle of step `i` has the accent border.
    fn dot(&self, i: usize, c: &Colors) -> (Color32, Color32, bool) {
        let look = self.look(i);
        let (fill, fg, border) = match look {
            Look::Done => (c.accent, c.on_accent, false),
            Look::Cur => (c.raise, c.accent, true),
            Look::Skipped | Look::Todo => (c.raise2, c.muted, false),
        };
        if self.bad.contains(&i) && look != Look::Skipped {
            (c.err, c.on_accent, border)
        } else {
            (fill, fg, border)
        }
    }

    /// The note under step `i`, if it has one.
    fn note(&self, i: usize) -> Option<&str> {
        self.notes
            .get(i)
            .map(String::as_str)
            .filter(|n| !n.is_empty())
    }

    /// Draws the stepper; `go` of what it returns is the demo's `@go`.
    pub fn show(self, ui: &mut egui::Ui) -> StepperOutput {
        let dims = Dims::of(context::place(ui));
        let label = self.label.clone().unwrap_or_else(|| LABEL.to_owned());
        let scope = ui.scope(|ui| self.draw(ui, dims));
        let enabled = ui.is_enabled();
        scope
            .response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Group, enabled, &label));
        if dims.margin > 0.0 {
            ui.add_space(dims.margin);
        }
        StepperOutput {
            response: scope.response,
            go: scope.inner,
        }
    }

    fn draw(&self, ui: &mut egui::Ui, dims: Dims) -> Option<usize> {
        let c = tokens::colors(ui);
        let count = self.steps.len();
        let width = ui.available_width();
        let column = if count == 0 {
            0.0
        } else {
            (width - 2.0 * dims.pad_x).max(0.0) / count as f32
        };
        let name_px = tokens::rem(0.8);
        let texts: Vec<(Arc<egui::Galley>, Option<Arc<egui::Galley>>)> = self
            .steps
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let font = if i == self.cur {
                    tokens::semibold(ui, name_px)
                } else {
                    tokens::regular(ui, name_px)
                };
                let note = self
                    .note(i)
                    .map(|n| line(ui, n, tokens::regular(ui, tokens::rem(0.82)), column));
                (line(ui, step, font, column), note)
            })
            .collect();
        let text_height = texts
            .iter()
            .map(|(name, note)| name.size().y + note.as_ref().map_or(0.0, |n| n.size().y))
            .fold(0.0, f32::max);
        let height = dims.pad_top + dims.dot + GAP + text_height + dims.pad_bottom;
        let (rect, whole) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        if dims.panel {
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0, c.line),
            );
        } else {
            ui.painter().rect_filled(rect, tokens::R_BLOCK, c.raise);
            if c.high_contrast {
                ui.painter().rect_stroke(
                    rect,
                    tokens::R_BLOCK,
                    Stroke::new(1.0, c.line),
                    egui::StrokeKind::Inside,
                );
            }
        }
        let left = rect.left() + dims.pad_x;
        let top = rect.top() + dims.pad_top;
        let centre = |i: usize| left + column * (i as f32 + 0.5);
        // The rails lie under the circles.
        for i in 0..count.saturating_sub(1) {
            let rail = egui::Rect::from_min_size(
                egui::pos2(centre(i), top + dims.rail_top),
                egui::vec2(column, RAIL_H),
            );
            let fill = if i < self.cur { c.accent } else { c.raise2 };
            ui.painter().rect_filled(rail, tokens::R_RAIL, fill);
        }
        let mut go = None;
        for (i, (name, note)) in texts.into_iter().enumerate() {
            let step = &self.steps[i];
            let can = self.can(i);
            let radius = dims.dot / 2.0;
            let middle = egui::pos2(centre(i), top + radius);
            let name_at = egui::pos2(centre(i) - name.size().x / 2.0, top + dims.dot + GAP);
            let mut hit = egui::Rect::from_center_size(middle, egui::Vec2::splat(dims.dot))
                .union(egui::Rect::from_min_size(name_at, name.size()));
            let note_at = note.as_ref().map(|n| {
                let at = egui::pos2(centre(i) - n.size().x / 2.0, name_at.y + name.size().y);
                hit = hit.union(egui::Rect::from_min_size(at, n.size()));
                at
            });
            let sense = if can {
                egui::Sense::click()
            } else {
                egui::Sense::hover()
            };
            let response = ui.interact(hit, whole.id.with(i), sense);
            let enabled = ui.is_enabled();
            let role = if can {
                egui::Role::Button
            } else {
                egui::Role::Label
            };
            response.widget_info(|| egui::WidgetInfo::labeled(role, enabled, step));
            let current = i == self.cur;
            let described = self.note(i).map(str::to_owned);
            ui.ctx().accesskit_node_builder(response.id, |node| {
                if current {
                    node.set_aria_current(egui::accesskit::AriaCurrent::Step);
                }
                if let Some(note) = described {
                    node.set_description(note);
                }
            });
            let hovered = can && response.hovered();
            let (fill, fg, border) = self.dot(i, &c);
            let painter = ui.painter();
            if hovered {
                painter.circle_stroke(
                    middle,
                    radius + HOVER_RING / 2.0,
                    Stroke::new(HOVER_RING, tokens::alpha(c.accent, 25.0)),
                );
            }
            let fill = if hovered {
                brighter(fill, HOVER_BRIGHTNESS)
            } else {
                fill
            };
            painter.circle_filled(middle, radius, fill);
            if border {
                painter.circle_stroke(
                    middle,
                    radius - CUR_BORDER / 2.0,
                    Stroke::new(CUR_BORDER, c.accent),
                );
            }
            if response.has_focus() {
                painter.circle_stroke(
                    middle,
                    radius + FOCUS_RING * 1.5,
                    Stroke::new(FOCUS_RING, c.accent),
                );
            }
            let square = egui::Rect::from_center_size(middle, egui::Vec2::splat(ICON));
            match self.look(i) {
                Look::Done => Icon::new(IconName::Check).color(fg).paint(ui, square),
                Look::Skipped => Icon::new(IconName::Off).color(fg).paint(ui, square),
                Look::Cur | Look::Todo => {
                    let number = painter.layout_no_wrap(
                        (i + 1).to_string(),
                        tokens::semibold(ui, dims.number),
                        fg,
                    );
                    let at = middle - number.size() / 2.0;
                    painter.galley(at, number, fg);
                }
            }
            let name_colour = if current || hovered { c.text } else { c.muted };
            painter.galley(name_at, name, name_colour);
            if let (Some(note), Some(at)) = (note, note_at) {
                painter.galley(at, note, c.muted);
            }
            if can {
                if response.clicked() {
                    go = Some(i);
                }
                response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!("{GO_TO} {step}"));
            } else {
                response.on_hover_text(step);
            }
        }
        go
    }
}

/// One line of at most `width`, cut off with an ellipsis; its colour is given when it is painted.
fn line(ui: &egui::Ui, text: &str, font: egui::FontId, width: f32) -> Arc<egui::Galley> {
    let mut format = egui::TextFormat::simple(font, Color32::PLACEHOLDER);
    format.line_height = Some(format.font_id.size * LINE);
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    ui.painter().layout_job(job)
}

/// CSS `filter: brightness(by)` of an opaque colour.
fn brighter(colour: Color32, by: f32) -> Color32 {
    let up = |v: u8| (f32::from(v) * by).round().min(255.0) as u8;
    Color32::from_rgb(up(colour.r()), up(colour.g()), up(colour.b()))
}

crate::texts!(DEMO {
    DEMO_GAME = "Game";
    DEMO_STORAGE = "Storage";
    DEMO_ENGINE = "Engine";
    DEMO_PROFILE = "Profile";
    DEMO_MODS = "Mods";
    DEMO_LOD = "LOD";
    DEMO_FALLOUT = "Fallout 3";
    DEMO_TTW_FILE = "TTW file";
    DEMO_INSTALL = "Install";
    DEMO_DONE = "Done";
    DEMO_NOT_FOUND = "Not found";
    DEMO_FOUND = "Found";
    DEMO_WAITING = "Waiting";
    DEMO_NOTES = "Steps with a note under each";
    DEMO_INSTALLER = "Installer steps";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("ui-stepper-demo");
    super::state::with(
        ui,
        id,
        || (2_usize, 1_usize),
        |ui, (setup, installer)| {
            let steps = [DEMO_GAME, DEMO_ENGINE, DEMO_STORAGE, DEMO_MODS, DEMO_LOD];
            if let Some(i) = Stepper::new(steps, *setup).show(ui).go {
                *setup = i;
            }
            let steps = [DEMO_GAME, DEMO_STORAGE, DEMO_ENGINE, DEMO_PROFILE];
            let out = Stepper::new(steps, *installer)
                .label(DEMO_INSTALLER)
                .reach(steps.len() - 1)
                .skipped([0])
                .show(ui);
            if let Some(i) = out.go {
                *installer = i;
            }
        },
    );
    context::in_place(ui, Place::Panel, |ui| {
        Stepper::new([DEMO_FALLOUT, DEMO_TTW_FILE, DEMO_INSTALL, DEMO_DONE], 0)
            .bad([0])
            .notes([DEMO_NOT_FOUND, DEMO_FOUND, DEMO_WAITING, DEMO_WAITING])
            .label(DEMO_NOTES)
            .show(ui);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::AriaCurrent;
    use egui_kittest::kittest::{NodeT, Queryable};

    const STEPS: [&str; 4] = ["Game", "Storage", "Engine", "Profile"];

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn the_steps_before_the_current_one_can_be_opened_and_reach_opens_more() {
        let plain = Stepper::new(STEPS, 2);
        assert_eq!(
            [plain.can(0), plain.can(1), plain.can(2), plain.can(3)],
            [true, true, false, false]
        );
        let reach = Stepper::new(STEPS, 1).reach(3);
        assert_eq!(
            [reach.can(0), reach.can(1), reach.can(2), reach.can(3)],
            [true, false, true, true]
        );
        let short = Stepper::new(STEPS, 2).reach(0);
        assert_eq!([short.can(1), short.can(3)], [true, false]);
        assert!(!Stepper::new(STEPS, 0).can(0));
    }

    #[test]
    fn a_step_looks_current_skipped_done_or_to_do() {
        let s = Stepper::new(STEPS, 2).skipped([0, 2, 3]);
        assert_eq!(
            [s.look(0), s.look(1), s.look(2), s.look(3)],
            [Look::Skipped, Look::Done, Look::Cur, Look::Skipped]
        );
        assert_eq!(Stepper::new(STEPS, 1).look(3), Look::Todo);
    }

    #[test]
    fn the_circle_has_the_colours_of_its_look_and_bad_is_red() {
        let c = colours();
        let s = Stepper::new(STEPS, 2).skipped([0]).bad([0, 1, 2]);
        assert_eq!(s.dot(0, &c), (c.raise2, c.muted, false), "skipped wins");
        assert_eq!(s.dot(1, &c), (c.err, c.on_accent, false));
        assert_eq!(s.dot(2, &c), (c.err, c.on_accent, true));
        assert_eq!(s.dot(3, &c), (c.raise2, c.muted, false));
        let plain = Stepper::new(STEPS, 2);
        assert_eq!(plain.dot(0, &c), (c.accent, c.on_accent, false));
        assert_eq!(plain.dot(2, &c), (c.raise, c.accent, true));
        assert_eq!(brighter(Color32::from_rgb(100, 250, 0), 1.12).r(), 112);
        assert_eq!(brighter(Color32::from_rgb(100, 250, 0), 1.12).g(), 255);
    }

    #[test]
    fn the_sizes_follow_the_place() {
        let plain = Dims::of(None);
        assert_eq!(
            (plain.dot, plain.rail_top, plain.pad_x, plain.margin),
            (DOT, RAIL_TOP, PAD_X, MARGIN)
        );
        assert_eq!(Dims::of(Some(Place::Setup)).margin, tokens::GAP_L);
        assert_eq!(Dims::of(Some(Place::Row)), plain);
        let panel = Dims::of(Some(Place::Panel));
        assert!(panel.panel);
        assert_eq!(
            (panel.dot, panel.rail_top, panel.pad_x, panel.margin),
            (DOT_PANEL, RAIL_TOP_PANEL, 0.0, 0.0)
        );
        assert_eq!(panel.number, tokens::rem(0.8));
    }

    #[test]
    fn the_tree_names_the_stepper_its_buttons_and_the_current_step() {
        let h = testing::harness(|ui| {
            Stepper::new(STEPS, 1).show(ui);
            Stepper::new(["One", "Two"], 0)
                .label("Installer steps")
                .notes(["Not found", ""])
                .show(ui);
        });
        testing::node(&h, egui::Role::Group, "Setup steps");
        testing::node(&h, egui::Role::Group, "Installer steps");
        let game = testing::node(&h, egui::Role::Button, "Game").accesskit_node();
        assert!(!game.is_disabled());
        assert_eq!(game.aria_current(), None);
        let storage = testing::node(&h, egui::Role::Label, "Storage").accesskit_node();
        assert_eq!(storage.aria_current(), Some(AriaCurrent::Step));
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Engine")
                .is_none(),
            "a step after the current one is no button"
        );
        let one = testing::node(&h, egui::Role::Label, "One").accesskit_node();
        assert_eq!(one.description().as_deref(), Some("Not found"));
        let two = testing::node(&h, egui::Role::Label, "Two").accesskit_node();
        // Without a note a step is described by its title, as egui does for a tooltip: its own name.
        assert_eq!(two.description().as_deref(), Some("Two"));
        let game = testing::node(&h, egui::Role::Button, "Game").accesskit_node();
        assert_eq!(game.description().as_deref(), Some("Go to Game"));
    }

    #[test]
    fn a_press_on_a_finished_step_reaches_the_page() {
        let mut h = testing::harness_state(Vec::<usize>::new(), |ui, went| {
            went.extend(Stepper::new(STEPS, 2).show(ui).go);
        });
        h.get_by_label("Profile").click();
        h.run_steps(2);
        assert!(h.state().is_empty(), "a step ahead does nothing");
        h.get_by_label("Engine").click();
        h.run_steps(2);
        assert!(h.state().is_empty(), "the current step does nothing");
        h.get_by_role_and_label(egui::Role::Button, "Storage")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), [1]);
    }

    #[test]
    fn the_keyboard_opens_a_step_and_reach_opens_a_later_one() {
        let mut h = testing::harness_state(Vec::<usize>::new(), |ui, went| {
            went.extend(Stepper::new(STEPS, 0).reach(3).show(ui).go);
        });
        h.get_by_role_and_label(egui::Role::Button, "Profile")
            .focus();
        h.run_steps(2);
        assert!(
            h.get_by_role_and_label(egui::Role::Button, "Profile")
                .is_focused()
        );
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(*h.state(), [3]);
    }

    #[test]
    fn a_disabled_stepper_does_not_fire() {
        let mut h = testing::harness_state(Vec::<usize>::new(), |ui, went| {
            ui.disable();
            went.extend(Stepper::new(STEPS, 2).show(ui).go);
        });
        let game = h.get_by_label("Game");
        assert!(game.accesskit_node().is_disabled());
        game.click();
        h.run_steps(2);
        assert!(h.state().is_empty());
    }

    #[test]
    fn the_block_the_rails_and_the_names_are_drawn_from_the_tokens() {
        let c = colours();
        let h = testing::harness(|ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
            Stepper::new(STEPS, 2).show(ui);
            ui.label("Under");
        });
        let rects = testing::rects(&h);
        let block = rects
            .iter()
            .find(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_BLOCK)
            })
            .expect("the block");
        let rails: Vec<_> = rects
            .iter()
            .filter(|r| r.corner_radius == egui::CornerRadius::from(tokens::R_RAIL))
            .collect();
        assert_eq!(rails.len(), 3);
        assert_eq!(rails.iter().filter(|r| r.fill == c.accent).count(), 2);
        assert_eq!(rails.iter().filter(|r| r.fill == c.raise2).count(), 1);
        for rail in &rails {
            testing::assert_close(rail.rect.height(), RAIL_H);
            testing::assert_close(rail.rect.top() - block.rect.top(), PAD_Y + RAIL_TOP);
            testing::assert_close(rail.rect.width(), (block.rect.width() - 2.0 * PAD_X) / 4.0);
        }
        assert_eq!(testing::text_colour(&h, "Engine"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "Game"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "3"), Some(c.accent));
        assert_eq!(testing::text_colour(&h, "4"), Some(c.muted));
        assert_eq!(
            testing::text_colour(&h, "1"),
            None,
            "a finished step has the check"
        );
        let group = testing::node(&h, egui::Role::Group, "Setup steps").rect();
        testing::assert_close(group.height(), block.rect.height());
        let name = h.get_by_label("Engine").rect();
        testing::assert_close(block.rect.bottom() - name.bottom(), PAD_Y);
        let under = h.get_by_label("Under").rect();
        testing::assert_close(under.top() - block.rect.bottom(), MARGIN);
    }

    #[test]
    fn in_a_panel_it_is_smaller_with_a_line_under_it() {
        let c = colours();
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::Panel, |ui| {
                Stepper::new(STEPS, 1)
                    .bad([1])
                    .skipped([0])
                    .notes(["Skipped", "Not found", "Waiting", "Waiting"])
                    .show(ui);
            });
        });
        let rects = testing::rects(&h);
        assert!(
            !rects
                .iter()
                .any(|r| r.corner_radius == egui::CornerRadius::from(tokens::R_BLOCK)),
            "no block of its own"
        );
        let group = testing::node(&h, egui::Role::Group, "Setup steps").rect();
        let rail = rects
            .iter()
            .find(|r| r.corner_radius == egui::CornerRadius::from(tokens::R_RAIL))
            .expect("a rail");
        testing::assert_close(rail.rect.top() - group.top(), RAIL_TOP_PANEL);
        testing::assert_close(rail.rect.width(), group.width() / 4.0);
        assert_eq!(testing::text_colour(&h, "Not found"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "2"), Some(c.on_accent));
        let note = h.get_by_label("Storage").rect();
        testing::assert_close(group.bottom() - note.bottom(), tokens::GAP_L + 1.0);
    }

    #[test]
    fn high_contrast_adds_a_border_and_the_pointer_lights_a_step() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            Stepper::new(STEPS, 1).show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(
            testing::rects(&h)
                .iter()
                .any(|r| r.stroke.color == line && (r.stroke.width - 1.0).abs() < f32::EPSILON)
        );
        let c = colours();
        let mut h = testing::harness(|ui| {
            Stepper::new(STEPS, 1).show(ui);
        });
        assert_eq!(testing::text_colour(&h, "Game"), Some(c.muted));
        h.get_by_label("Game").hover();
        h.run_steps(2);
        assert_eq!(testing::text_colour(&h, "Game"), Some(c.text));
    }

    #[test]
    fn a_stepper_without_steps_and_the_demo_draw() {
        let h = testing::harness(|ui| {
            let out = Stepper::new(Vec::<String>::new(), 0).show(ui);
            assert_eq!(out.go, None);
        });
        drop(h);
        let mut h = testing::harness(demo);
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::Button, DEMO_PROFILE)
            .click();
        h.run_steps(2);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DEMO_PROFILE)
                .is_none(),
            "the pressed step is the current one now"
        );
    }
}
