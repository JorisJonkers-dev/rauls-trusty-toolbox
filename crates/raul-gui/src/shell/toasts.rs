// SPDX-License-Identifier: GPL-3.0-only
//! The toast layer: the toasts and, for every page but its own, a snackbar for each long job that runs.

use super::App;
use crate::icons::{self, Icon};
use crate::theme::Tokens;
use crate::widgets;
use eframe::egui::{self, Color32};
use raul_ui_model::job::JobState;
use raul_ui_model::pages::{PageId, View};

impl App {
    /// The toast layer (F-OVERLAY-01): the visible toasts stacked at the bottom centre, ticked by the frame's time.
    /// The next frame is asked for at the next deadline, so nothing repaints while the toasts are still.
    pub(super) fn toast_layer(&mut self, ctx: &egui::Context) {
        let now = self.shell.now;
        let toasts = &mut self.shell.toasts;
        toasts.set_dialog_open(self.dialogs.is_open(), now);
        toasts.tick(now);
        let t = self.tokens;
        let items: Vec<(u64, String, Option<String>)> = toasts
            .visible()
            .iter()
            .map(|x| {
                (
                    x.id,
                    x.text.clone(),
                    x.undo.as_ref().map(|u| u.label.clone()),
                )
            })
            .collect();
        let mut dismissed = None;
        let mut undone = None;
        // The job's own page has its progress and Cancel on it: the snackbar is for every other page.
        let view = self.view;
        let mut running = self.running();
        running.retain(|r| r.view != view);
        let mut go_to = None;
        let mut stack = 0.0_f32;
        // One width for the whole stack: the widest content on one row, up to the maximum.
        let width = snackbar_width(
            ctx,
            running.iter().map(|job| job_natural_width(ctx, job)).chain(
                items
                    .iter()
                    .map(|(_, text, undo)| toast_natural_width(ctx, text, undo.is_some())),
            ),
        );
        if !items.is_empty() || !running.is_empty() {
            let shown = egui::Area::new(egui::Id::unique("toasts"))
                .order(egui::Order::Tooltip)
                .anchor(
                    egui::Align2::CENTER_BOTTOM,
                    egui::vec2(0.0, -(crate::ui::footer::HEIGHT + 8.0)),
                )
                .show(ctx, |ui| {
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    for job in &running {
                        job_snackbar(ui, &t, width, job, &mut go_to);
                    }
                    for (id, text, undo) in &items {
                        toast_row(
                            ui,
                            &t,
                            width,
                            (*id, text, undo.is_some()),
                            &mut dismissed,
                            &mut undone,
                        );
                    }
                });
            stack = shown.response.rect.height();
            ctx.data_mut(|d| d.insert_temp(crate::pages::home::toast_width_id(), width));
        } else {
            ctx.data_mut(|d| d.remove_temp::<f32>(crate::pages::home::toast_width_id()));
        }
        if let Some(view) = go_to {
            self.shell.go_to = Some(view);
        }
        if !running.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        // The snackbar of the untested notice sits above the toasts: it reads this next frame.
        ctx.data_mut(|d| d.insert_temp(crate::pages::home::toast_stack_id(), stack));
        if let Some(id) = dismissed {
            self.shell.toasts.dismiss(id);
        }
        if let Some(id) = undone {
            let targets = self.shell.toasts.undo(id);
            self.shell.undone.extend(targets);
        }
        if let Some(deadline) = self.shell.toasts.next_deadline() {
            let wait = (deadline - now).max(0.0) + 0.02;
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
        }
        if dismissed.is_some() || undone.is_some() {
            ctx.request_repaint();
        }
    }

    /// The long jobs that run now, whichever page runs them: the one source of the sidebar's spinners and of the
    /// snackbars. A job whose Cancel was pressed, or that has ended, is not listed.
    pub(super) fn running(&self) -> Vec<Running> {
        let mut all = Vec::new();
        for page in &self.pages {
            for job in page.running_jobs() {
                let seen = self.jobs.table().get(job.id);
                if self.jobs.is_over(job.id)
                    || seen.is_some_and(|j| matches!(j.state, JobState::Cancelling))
                {
                    continue;
                }
                all.push(Running {
                    label: job.label,
                    view: page.view(),
                    // The stability test's page shows the share the shell keeps for it: the snackbar says the same.
                    fraction: if page.view() == View::Page(PageId::Stability)
                        && self.shell.stability_running.is_some()
                    {
                        self.shell.stability_running
                    } else {
                        seen.and_then(|j| {
                            j.total.filter(|total| *total > 1).map(|total| {
                                #[allow(clippy::cast_precision_loss)]
                                let share = j.done.min(total) as f32 / total as f32;
                                share
                            })
                        })
                    },
                    phase: seen.map_or_else(String::new, |j| j.phase.trim().to_owned()),
                });
            }
        }
        all
    }
}

/// A long job as the sidebar and the snackbar show it.
pub(super) struct Running {
    pub(super) label: &'static str,
    /// The page that runs it, which Go to opens.
    pub(super) view: View,
    /// How far it is, when it has said.
    pub(super) fraction: Option<f32>,
    /// What it is doing now, when it says.
    pub(super) phase: String,
}

/// The narrowest snackbar: the old fixed width, kept so a short toast does not shrink to nothing.
pub(super) const SNACKBAR_MIN_WIDTH: f32 = 440.0;
/// The frame's side margins (12 left, 8 right): what a snackbar's content is narrower than the snackbar.
pub(super) const TOAST_PADDING: f32 = 20.0;
/// The first column of every snackbar: its 28 point indicator disc and the gap before the words.
pub(super) const INDICATOR_COLUMN: f32 = 38.0;
/// The widest snackbar before its words wrap.
pub(super) const SNACKBAR_MAX_WIDTH: f32 = 720.0;
/// The space kept free at each side of the window.
pub(super) const SNACKBAR_MARGIN: f32 = 16.0;

/// The width of every snackbar in the stack: the widest `natural` width, between the minimum and the maximum (which
/// is smaller in a narrow window). Only a text longer than that wraps.
pub(super) fn snackbar_width(ctx: &egui::Context, natural: impl Iterator<Item = f32>) -> f32 {
    let cap = SNACKBAR_MAX_WIDTH.min(ctx.content_rect().width() - 2.0 * SNACKBAR_MARGIN);
    let widest = natural.fold(0.0_f32, f32::max);
    widest.clamp(SNACKBAR_MIN_WIDTH.min(cap), cap.max(1.0))
}

/// How wide `text` is on one line, in the body font.
pub(super) fn one_line_width(ctx: &egui::Context, text: &str) -> f32 {
    let font = egui::TextStyle::Body.resolve(&ctx.global_style());
    ctx.layer_painter(egui::LayerId::background())
        .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
        .size()
        .x
}

/// The width a toast needs for its text on one row: the margins, the text, Undo when it has one and the close X.
pub(super) fn toast_natural_width(ctx: &egui::Context, text: &str, undo: bool) -> f32 {
    let undo = if undo { 80.0 } else { 0.0 };
    TOAST_PADDING + INDICATOR_COLUMN + one_line_width(ctx, text) + 16.0 + undo + 32.0 + 8.0
}

/// The width a job snackbar needs for its words on one row: the margins, the words, Cancel and Go to.
pub(super) fn job_natural_width(ctx: &egui::Context, job: &Running) -> f32 {
    TOAST_PADDING + INDICATOR_COLUMN + one_line_width(ctx, &job_words(job)) + 16.0 + 140.0
}

/// What a job snackbar says: the job and how far it is, or its step when the length is not known.
pub(super) fn job_words(job: &Running) -> String {
    match (job.fraction, job.phase.as_str()) {
        (Some(f), _) => format!("{} · {:.0} %", job.label, f.clamp(0.0, 1.0) * 100.0),
        (None, "") => job.label.to_owned(),
        (None, step) => format!("{} · {step}", job.label),
    }
}

/// The icon of a job's snackbar and the words of its button, by the page that runs the job.
pub(super) fn job_look(view: View) -> (Icon, &'static str) {
    match view {
        View::Page(PageId::Stability) => (Icon::Flask, "Show test"),
        View::Page(PageId::Benchmarks) => (Icon::Bolt, "Show benchmark"),
        View::Page(PageId::SideBySide) => (Icon::Camera, "Show pictures"),
        View::Page(PageId::Lod) => (Icon::Lod, "Show LOD"),
        View::Page(PageId::Collections) => (Icon::Box, "Show collection"),
        _ => (Icon::Dl, "Show install"),
    }
}

/// The frame of a toast and of a job snackbar: the same fill, corners and shadow.
pub fn toast_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(t.sel.color())
        .corner_radius(14)
        .inner_margin(egui::Margin {
            left: 12,
            right: 8,
            top: 8,
            bottom: 8,
        })
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: egui::Color32::from_black_alpha(120),
        })
}

/// Whether a toast reports a failure, so its indicator is the error mark.
pub(super) fn toast_failed(text: &str) -> bool {
    let low = text.to_lowercase();
    ["could not", "couldn't", "failed", "error"]
        .iter()
        .any(|w| low.contains(w))
}

/// The first column of a snackbar: a 28 point disc with a 16 point `icon`, the same place and size in every snackbar.
pub fn snack_indicator(ui: &mut egui::Ui, t: &Tokens, icon: Icon, colour: Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
    ui.painter()
        .circle_filled(rect.center(), 14.0, t.raise2.color());
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        icon,
        colour,
    );
}

/// A toast: its words, then Undo when it has one and the close X at the right. `toast` is its id, text and whether it
/// has Undo; the id of the one that was closed or undone goes to `dismissed` or `undone`.
pub(super) fn toast_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    width: f32,
    toast: (u64, &str, bool),
    dismissed: &mut Option<u64>,
    undone: &mut Option<u64>,
) {
    let (id, text, undo) = toast;
    toast_frame(t).show(ui, |ui| {
        ui.set_width(width - TOAST_PADDING);
        egui::containers::Sides::new().height(32.0).wrap().show(
            ui,
            |ui| {
                let (icon, colour) = if toast_failed(text) {
                    (Icon::Err, t.err.color())
                } else {
                    (Icon::Info, t.muted.color())
                };
                snack_indicator(ui, t, icon, colour);
                ui.add(egui::Label::new(text).wrap());
            },
            |ui| {
                if widgets::snack_close_button(ui).clicked() {
                    *dismissed = Some(id);
                }
                if undo && widgets::small_button(ui, widgets::ButtonKind::Ghost, "Undo").clicked() {
                    *undone = Some(id);
                }
            },
        );
    });
}

/// A snackbar for a running job, one row: its icon, "job · how far" and a button to its page. Cancel and the bar stay
/// on the job's own page.
pub(super) fn job_snackbar(
    ui: &mut egui::Ui,
    t: &Tokens,
    width: f32,
    job: &Running,
    go_to: &mut Option<View>,
) {
    let (icon, show) = job_look(job.view);
    toast_frame(t).show(ui, |ui| {
        ui.set_width(width - TOAST_PADDING);
        egui::containers::Sides::new().height(32.0).truncate().show(
            ui,
            |ui| {
                snack_indicator(ui, t, icon, t.accent.color());
                ui.add(egui::Label::new(job_words(job)).truncate());
            },
            |ui| {
                if widgets::small_button(ui, widgets::ButtonKind::Ghost, show).clicked() {
                    *go_to = Some(job.view);
                }
            },
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use egui_kittest::kittest::Queryable;
    use raul_ui_model::pages::Flow;
    use std::collections::HashSet;

    /// Every kind of long job, with the page that runs it and what its snackbar's button says.
    const JOB_KINDS: [(View, &str); 6] = [
        (View::Page(PageId::Stability), "Show test"),
        (View::Page(PageId::Benchmarks), "Show benchmark"),
        (View::Page(PageId::SideBySide), "Show pictures"),
        (View::Page(PageId::Lod), "Show LOD"),
        (View::Page(PageId::Collections), "Show collection"),
        (View::Flow(Flow::Ttw), "Show install"),
    ];

    #[test]
    fn every_kind_of_job_has_its_own_icon_and_a_one_row_snackbar_with_show_and_no_cancel() {
        let icons: HashSet<_> = JOB_KINDS.iter().map(|(v, _)| job_look(*v).0).collect();
        assert_eq!(icons.len(), JOB_KINDS.len(), "each kind has its own icon");
        for (view, show) in JOB_KINDS {
            let job = Running {
                label: "A long job",
                view,
                fraction: Some(0.25),
                phase: String::new(),
            };
            let mut go = None;
            let mut h = egui_kittest::Harness::builder()
                .with_size([900.0, 300.0])
                .build_ui(|ui| {
                    crate::set_up(ui.ctx());
                    let t = theme::display(ui.ctx()).tokens();
                    ui.set_width(460.0);
                    job_snackbar(ui, &t, 460.0, &job, &mut go);
                });
            h.run_steps(3);
            assert_eq!(job_look(view).1, show);
            let button = h.get_by_label(show).rect();
            let words = h.get_by_label("A long job · 25 %").rect();
            assert!(h.query_by_label("Cancel").is_none(), "{show}: no Cancel");
            assert!(
                button.height() < 40.0 && words.height() < 32.0,
                "{show}: one row"
            );
            // The icon column: the words start after the 28 point indicator and its gap.
            assert!(words.left() >= 38.0, "{show}: {words:?}");
            assert!(
                button.right() <= 460.0 && words.right() <= button.left(),
                "{show}"
            );
            h.get_by_label(show).click();
            h.run_steps(2);
            drop(h);
            assert_eq!(go, Some(view), "{show}: it goes to the job's page");
        }
    }
}
