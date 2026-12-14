// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiToast.vue`: a toast with an icon, the text, its actions (`actions`) and the dismiss button, which
//! reports `close`. `bad` is the error look; `snack` the larger note with its own actions (Not tested yet); `job` a
//! running job (its name in `label`), with the button to its page in `actions` and no dismiss button. Toasts stack
//! in [`super::toasts::Toasts`] at the bottom of the window. `tid` is the toast's identity: the id of its response,
//! so a page can pause the timer of the toast under the pointer.
//!
//! The words of a snack stay on one line and are cut with an ellipsis where the demo lets its actions wrap under
//! them. The pop of a new toast (`ui-pop`) is not drawn.

use super::button::{Button, Kind};
use super::context::{self, Place};
use super::icon::Icon;
use super::state;
use super::tokens;
use super::types::IconName;
use eframe::egui::{self, Color32};
use std::sync::Arc;

crate::texts!(TEXTS {
    DISMISS = "Dismiss";
    RUNNING = "Running:";
});

/// The least height of a toast.
pub const MIN_H: f32 = 52.0;
/// The gap between the parts of a toast.
pub const GAP: f32 = 10.0;
/// The side of the round tile behind the icon.
pub const TILE: f32 = 28.0;
/// The size of the icon.
pub const ICON_SIZE: f32 = 16.0;
/// The tag a stack of toasts provides the key of its width under: a toast says there how wide it wants to be.
pub const STACK: &str = "raul-ui-toasts";

/// What a toast reports (`UiToast`'s events).
#[derive(Debug)]
pub struct ToastOutput {
    /// The response of the whole toast: `hovered()` says the pointer is over it.
    pub response: egui::Response,
    /// `close`: the dismiss button was pressed.
    pub close: bool,
}

/// A toast (`UiToast`).
#[must_use]
pub struct Toast<'a> {
    text: String,
    icon: IconName,
    bad: bool,
    snack: bool,
    job: bool,
    label: Option<String>,
    tid: Option<String>,
    actions: Option<Box<dyn FnOnce(&mut egui::Ui) + 'a>>,
}

/// `text` on one line, cut with an ellipsis where it is wider than `width`.
fn elided(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

impl<'a> Toast<'a> {
    /// A toast that says `text`, with the info icon.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon: IconName::Info,
            bad: false,
            snack: false,
            job: false,
            label: None,
            tid: None,
            actions: None,
        }
    }

    /// `icon`: the icon before the text.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// `bad`: the error look, with the error icon.
    pub fn bad(mut self, bad: bool) -> Self {
        self.bad = bad;
        self
    }

    /// `snack`: the larger note with its own actions.
    pub fn snack(mut self, snack: bool) -> Self {
        self.snack = snack;
        self
    }

    /// `job`: a running job, without a dismiss button.
    pub fn job(mut self, job: bool) -> Self {
        self.job = job;
        self
    }

    /// `label`: the name of the running job, which assistive technology reads in place of the text.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// `tid`: the toast's identity; the id of its response is made from it.
    pub fn tid(mut self, tid: impl Into<String>) -> Self {
        self.tid = Some(tid.into());
        self
    }

    /// The slot `actions`: the buttons of the toast, before the dismiss button.
    pub fn actions(mut self, actions: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// The id of the response of the toast with the identity `tid`.
    pub fn id_of(tid: &str) -> egui::Id {
        egui::Id::unique(("ui-toast", tid))
    }

    /// The colour of the icon: a snack warns, a job runs, a bad toast failed, any other is quiet.
    fn icon_colour(&self, c: &tokens::Colors) -> Color32 {
        if self.snack {
            c.warn
        } else if self.job {
            c.accent
        } else if self.bad {
            c.err
        } else {
            c.muted
        }
    }

    /// The role and the name assistive technology gets: a job is a group named after it, a snack a note, any other
    /// a status that is read out.
    fn role_and_name(&self) -> (egui::Role, String) {
        if self.job {
            let name = self.label.as_deref().unwrap_or(&self.text);
            (egui::Role::Group, format!("{RUNNING} {name}"))
        } else if self.snack {
            (egui::Role::Note, self.text.clone())
        } else {
            (egui::Role::Status, self.text.clone())
        }
    }

    /// Draws the toast over the width of its stack and returns what happened in it.
    pub fn show(self, ui: &mut egui::Ui) -> ToastOutput {
        let c = tokens::colors(ui);
        let (role, name) = self.role_and_name();
        let icon_colour = self.icon_colour(&c);
        let (pad_left, pad) = (tokens::GAP_L, tokens::GAP_M);
        let width = ui.available_width();
        let id = match &self.tid {
            Some(tid) => Self::id_of(tid),
            None => ui.next_auto_id(),
        };
        let actions_key = id.with("actions");
        let known = state::get::<f32>(ui.ctx(), actions_key).filter(|_| self.actions.is_some());
        let actions_w = known.unwrap_or(0.0);
        let dismiss = !self.job;
        let mut text_w = width - pad_left - pad - TILE - GAP;
        if self.actions.is_some() {
            text_w -= actions_w + GAP;
        }
        if dismiss {
            text_w -= tokens::BTN_H + GAP;
        }
        let text_w = text_w.max(0.0);
        let one_line = self.job || self.snack;
        let font = if self.snack {
            tokens::semibold(ui, tokens::FS)
        } else {
            tokens::regular(ui, tokens::FS)
        };
        let whole = ui
            .painter()
            .layout_no_wrap(self.text.clone(), font.clone(), c.text);
        let words = if one_line {
            elided(ui, &self.text, font, c.text, text_w)
        } else {
            ui.painter().layout(self.text.clone(), font, c.text, text_w)
        };
        // What the toast would take with its text on one line: its stack grows to the widest of its toasts.
        if let Some(stack) = context::inject::<egui::Id>(ui, STACK) {
            let natural = width - text_w + whole.size().x;
            let widest = state::get::<f32>(ui.ctx(), stack).unwrap_or(0.0);
            state::set(ui.ctx(), stack, widest.max(natural));
        }
        let height = (words.size().y + 2.0 * pad).max(MIN_H);
        let size = egui::vec2(width, height);
        let (rect, response) = if self.tid.is_some() {
            let (_, rect) = ui.allocate_space(size);
            (rect, ui.interact(rect, id, egui::Sense::hover()))
        } else {
            ui.allocate_exact_size(size, egui::Sense::hover())
        };
        response.widget_info(|| egui::WidgetInfo::labeled(role, true, &name));
        if ui.is_rect_visible(rect) {
            ui.painter()
                .add(tokens::shadow_toast().as_shape(rect, tokens::R_TOAST));
            ui.painter().rect_filled(rect, tokens::R_TOAST, c.sel);
            let mid = rect.center().y;
            let tile = egui::pos2(rect.left() + pad_left + TILE / 2.0, mid);
            ui.painter().circle_filled(tile, TILE / 2.0, c.raise2);
            let shown = if self.bad { IconName::Err } else { self.icon };
            Icon::new(shown).color(icon_colour).paint(
                ui,
                egui::Rect::from_center_size(tile, egui::Vec2::splat(ICON_SIZE)),
            );
            let at = egui::pos2(
                rect.left() + pad_left + TILE + GAP,
                mid - words.size().y / 2.0,
            );
            ui.painter().galley(at, words, c.text);
        }
        let mut right = rect.right() - pad;
        let mut close = false;
        if dismiss {
            let room = egui::Rect::from_min_max(
                egui::pos2(right - tokens::BTN_H, rect.top()),
                egui::pos2(right, rect.bottom()),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::left_to_right(egui::Align::Center))
                    .accessibility_parent(response.id),
            );
            close = context::in_place(&mut child, Place::Toast, |ui| {
                Button::new()
                    .kind(Kind::Ghost)
                    .icon(IconName::X)
                    .title(DISMISS)
                    .show(ui)
                    .clicked()
            });
            right = room.left() - GAP;
        }
        if let Some(actions) = self.actions {
            let room = egui::Rect::from_min_max(
                egui::pos2(right - actions_w, rect.top()),
                egui::pos2(right, rect.bottom()),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(room)
                    .layout(egui::Layout::left_to_right(egui::Align::Center))
                    .accessibility_parent(response.id),
            );
            if known.is_none() {
                // The width of the slot is known once it is drawn: the next frame places it.
                child.set_invisible();
            }
            child.spacing_mut().item_spacing.x = if self.snack { tokens::GAP_M } else { GAP };
            context::in_place(&mut child, Place::Toast, actions);
            let drawn = child.min_rect().width();
            if known.is_none_or(|known| (drawn - known).abs() > 0.5) {
                state::set(ui.ctx(), actions_key, drawn);
                ui.ctx().request_repaint();
            }
        }
        ToastOutput { response, close }
    }
}

crate::texts!(DEMO {
    DEMO_SAVED = "The load order is saved.";
    DEMO_FAILED = "The download of Frontier Signs failed.";
    DEMO_RETRY = "Retry";
    DEMO_SNACK = "Not tested yet: run a stability test before you play a long session.";
    DEMO_RUN_TEST = "Run a test";
    DEMO_LATER = "Later";
    DEMO_JOB = "Building the LOD of the Mojave, step 3 of 7";
    DEMO_JOB_LABEL = "LOD build";
    DEMO_SHOW = "Show";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = tokens::GAP_M;
    ui.set_max_width(560.0);
    Toast::new(DEMO_SAVED).icon(IconName::Ok).show(ui);
    Toast::new(DEMO_FAILED)
        .bad(true)
        .actions(|ui| {
            Button::new().label(DEMO_RETRY).sm(true).show(ui);
        })
        .show(ui);
    Toast::new(DEMO_SNACK)
        .snack(true)
        .icon(IconName::Warn)
        .actions(|ui| {
            Button::new().label(DEMO_RUN_TEST).sm(true).show(ui);
            Button::new()
                .label(DEMO_LATER)
                .kind(Kind::Ghost)
                .sm(true)
                .show(ui);
        })
        .show(ui);
    Toast::new(DEMO_JOB)
        .job(true)
        .icon(IconName::Refresh)
        .label(DEMO_JOB_LABEL)
        .actions(|ui| {
            Button::new().label(DEMO_SHOW).sm(true).show(ui);
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn colours() -> tokens::Colors {
        tokens::Colors::of(theme::Display::default())
    }

    #[test]
    fn the_kinds_have_their_role_name_and_icon_colour() {
        let c = colours();
        let plain = Toast::new("Saved.");
        assert_eq!(
            plain.role_and_name(),
            (egui::Role::Status, "Saved.".to_owned())
        );
        assert_eq!(plain.icon_colour(&c), c.muted);
        let bad = Toast::new("Failed.").bad(true);
        assert_eq!(bad.role_and_name().0, egui::Role::Status);
        assert_eq!(bad.icon_colour(&c), c.err);
        let snack = Toast::new("Not tested yet.").snack(true).bad(true);
        assert_eq!(
            snack.role_and_name(),
            (egui::Role::Note, "Not tested yet.".to_owned())
        );
        assert_eq!(snack.icon_colour(&c), c.warn);
        let job = Toast::new("Step 3 of 7").job(true).bad(true);
        assert_eq!(
            job.role_and_name(),
            (egui::Role::Group, "Running: Step 3 of 7".to_owned())
        );
        assert_eq!(job.icon_colour(&c), c.accent);
        let named = Toast::new("Step 3 of 7").job(true).label("LOD build");
        assert_eq!(named.role_and_name().1, "Running: LOD build");
    }

    #[test]
    fn the_text_starts_after_the_padding_the_tile_and_the_gap_of_the_demo() {
        // `UiToast.vue`: padding 8 12, a 28 tile, a 10 gap, then the text; at least 52 high.
        let mut h = testing::harness(|ui| {
            Toast::new("Saved.").tid("pin").show(ui);
        });
        h.run_steps(3);
        let toast = testing::node(&h, egui::Role::Status, "Saved.").rect();
        let text = testing::text_rect(&h, "Saved.").expect("the text is painted");
        testing::assert_close(text.left() - toast.left(), 12.0 + 28.0 + 10.0);
        testing::assert_close(text.center().y, toast.center().y);
        testing::assert_close(toast.height(), MIN_H);
    }

    #[test]
    fn the_dismiss_button_reports_close_and_the_tree_reads_the_toast() {
        let mut h = testing::harness_state(0_u32, |ui, closes| {
            let out = Toast::new("Saved.").tid("saved").show(ui);
            assert_eq!(out.response.id, Toast::id_of("saved"));
            if out.close {
                *closes += 1;
            }
        });
        let toast = testing::node(&h, egui::Role::Status, "Saved.");
        testing::assert_close(toast.rect().height(), MIN_H);
        let dismiss = testing::node(&h, egui::Role::Button, DISMISS);
        testing::assert_close(dismiss.rect().width(), tokens::BTN_H);
        testing::assert_close(toast.rect().right() - dismiss.rect().right(), tokens::GAP_M);
        assert!(
            toast
                .query_by_role_and_label(egui::Role::Button, DISMISS)
                .is_some(),
            "the button is a part of the toast"
        );
        dismiss.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn a_job_has_no_dismiss_button_and_its_actions_sit_at_the_end_in_their_order() {
        let mut h = testing::harness_state(Vec::<&str>::new(), |ui, pressed| {
            let place = std::cell::Cell::new(None);
            let out = Toast::new("Building the LOD")
                .job(true)
                .label("LOD build")
                .actions(|ui| {
                    place.set(context::place(ui));
                    if Button::new().label("Show").sm(true).show(ui).clicked() {
                        pressed.push("show");
                    }
                    if Button::new().label("Stop").sm(true).show(ui).clicked() {
                        pressed.push("stop");
                    }
                })
                .show(ui);
            assert!(!out.close);
            assert_eq!(place.get(), Some(Place::Toast));
        });
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Button, DISMISS)
                .is_none()
        );
        let toast = testing::node(&h, egui::Role::Group, "Running: LOD build").rect();
        let show = testing::node(&h, egui::Role::Button, "Show").rect();
        let stop = testing::node(&h, egui::Role::Button, "Stop").rect();
        assert!(show.right() < stop.left(), "{show:?} {stop:?}");
        testing::assert_close(toast.right() - stop.right(), tokens::GAP_M);
        testing::assert_close(stop.left() - show.right(), GAP);
        testing::assert_close(show.center().y, toast.center().y);
        testing::node(&h, egui::Role::Button, "Stop").click();
        h.run_steps(2);
        assert_eq!(*h.state(), ["stop"]);
    }

    #[test]
    fn the_toast_is_painted_from_the_tokens() {
        let c = colours();
        let h = testing::harness(|ui| {
            Toast::new("Failed.").bad(true).show(ui);
        });
        let body = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.sel)
            .expect("the toast");
        assert_eq!(
            body.corner_radius,
            egui::CornerRadius::from(tokens::R_TOAST)
        );
        assert_eq!(testing::text_colour(&h, "Failed."), Some(c.text));
    }

    #[test]
    fn long_words_wrap_but_a_job_and_a_snack_stay_on_one_line() {
        let long = "many words ".repeat(30);
        let (plain, job, snack) = testing::probe(|ui| {
            ui.set_max_width(400.0);
            (
                Toast::new(long.clone()).show(ui).response.rect,
                Toast::new(long.clone()).job(true).show(ui).response.rect,
                Toast::new(long.clone()).snack(true).show(ui).response.rect,
            )
        });
        assert!(plain.height() > MIN_H + 10.0, "{plain:?}");
        testing::assert_close(plain.width(), 400.0);
        testing::assert_close(job.height(), MIN_H);
        testing::assert_close(snack.height(), MIN_H);
    }

    #[test]
    fn a_toast_tells_its_stack_how_wide_it_wants_to_be() {
        let key = egui::Id::unique("stack");
        let (wanted, short) = testing::probe(|ui| {
            ui.set_max_width(300.0);
            state::set(ui.ctx(), key, 0.0_f32);
            context::provide(ui, STACK, key, |ui| {
                Toast::new("Short.").show(ui);
                let short = state::get::<f32>(ui.ctx(), key).unwrap_or(0.0);
                Toast::new("many words ".repeat(30)).show(ui);
                (state::get::<f32>(ui.ctx(), key).unwrap_or(0.0), short)
            })
        });
        assert!(short > 100.0 && short < 300.0, "{short}");
        assert!(wanted > 1000.0, "{wanted}");
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(
            h.query_by_role_and_label(egui::Role::Note, DEMO_SNACK)
                .is_some()
        );
    }
}
