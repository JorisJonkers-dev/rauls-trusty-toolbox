// SPDX-License-Identifier: GPL-3.0-only
//! The toast layer: the toasts and, for every page but its own, a snackbar for each long job that runs.

use super::App;
use crate::icons::Icon;
use crate::ui::button::{Button, Kind};
use crate::ui::toast::Toast;
use crate::ui::toasts::Toasts;
use crate::ui::types::IconName;
use eframe::egui;
use raul_ui_model::job::JobState;
use raul_ui_model::pages::{PageId, View};

crate::texts!(TEXTS {
    UNDO = "Undo";
});

impl App {
    /// The toast layer (`ToastLayer`, `UiToasts`): the jobs that run on another page, then the notes, stacked at the
    /// bottom centre, ticked by the frame's time. The next frame is asked for at the next deadline, so nothing
    /// repaints while the toasts are still.
    pub(super) fn toast_layer(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let now = self.shell.now;
        let toasts = &mut self.shell.toasts;
        toasts.set_dialog_open(self.dialogs.is_open(), now);
        toasts.tick(now);
        let items: Vec<(u64, String, bool)> = toasts
            .visible()
            .iter()
            .map(|x| (x.id, x.text.clone(), x.undo.is_some()))
            .collect();
        let mut dismissed = None;
        let mut undone = None;
        // The job's own page has its progress and Cancel on it: the snackbar is for every other page.
        let view = self.view;
        let mut running = self.running();
        running.retain(|r| r.view != view);
        let mut go_to = None;
        if !items.is_empty() || !running.is_empty() {
            Toasts::new().show(ui, |ui| {
                for (n, job) in running.iter().enumerate() {
                    job_toast(ui, n, job, &mut go_to);
                }
                for (id, text, undo) in &items {
                    note_toast(ui, (*id, text, *undo), &mut dismissed, &mut undone);
                }
            });
        }
        if let Some(view) = go_to {
            self.shell.go_to = Some(view);
        }
        if !running.is_empty() {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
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

/// Whether a toast reports a failure, so its indicator is the error mark.
pub(super) fn toast_failed(text: &str) -> bool {
    let low = text.to_lowercase();
    ["could not", "couldn't", "failed", "error"]
        .iter()
        .any(|w| low.contains(w))
}

/// A toast: its words, the Undo button when it has one, and the dismiss button (`UiToast`). `toast` is its id, its
/// text and whether it has Undo; the id of the one that was closed or undone goes to `dismissed` or `undone`.
pub(super) fn note_toast(
    ui: &mut egui::Ui,
    toast: (u64, &str, bool),
    dismissed: &mut Option<u64>,
    undone: &mut Option<u64>,
) {
    let (id, text, undo) = toast;
    let mut note = Toast::new(text)
        .bad(toast_failed(text))
        .tid(format!("toast:{id}"));
    if undo {
        note = note.actions(|ui| {
            if Button::new()
                .kind(Kind::Ghost)
                .icon(IconName::Undo)
                .label(UNDO)
                .show(ui)
                .clicked()
            {
                *undone = Some(id);
            }
        });
    }
    if note.show(ui).close {
        *dismissed = Some(id);
    }
}

/// A toast for a running job on another page: its icon, "job · how far" and a button to its page. Cancel and the
/// bar stay on the job's own page. `n` tells it from the other jobs.
pub(super) fn job_toast(ui: &mut egui::Ui, n: usize, job: &Running, go_to: &mut Option<View>) {
    let (icon, show) = job_look(job.view);
    let words = job_words(job);
    Toast::new(words.clone())
        .job(true)
        .icon(icon)
        .label(words)
        .tid(format!("job:{n}:{}", job.label))
        .actions(|ui| {
            if Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .label(show)
                .show(ui)
                .clicked()
            {
                *go_to = Some(job.view);
            }
        })
        .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use crate::ui::toast::MIN_H;
    use egui_kittest::kittest::Queryable;
    use raul_ui_model::pages::Flow;
    use std::collections::HashSet;

    /// Every kind of long job, with the page that runs it and what its toast's button says.
    const JOB_KINDS: [(View, &str); 6] = [
        (View::Page(PageId::Stability), "Show test"),
        (View::Page(PageId::Benchmarks), "Show benchmark"),
        (View::Page(PageId::SideBySide), "Show pictures"),
        (View::Page(PageId::Lod), "Show LOD"),
        (View::Page(PageId::Collections), "Show collection"),
        (View::Flow(Flow::Ttw), "Show install"),
    ];

    #[test]
    fn every_kind_of_job_has_its_own_icon_and_a_one_row_toast_with_show_and_no_cancel() {
        let icons: HashSet<_> = JOB_KINDS.iter().map(|(v, _)| job_look(*v).0).collect();
        assert_eq!(icons.len(), JOB_KINDS.len(), "each kind has its own icon");
        for (view, show) in JOB_KINDS {
            let job = Running {
                label: "A long job",
                view,
                fraction: Some(0.25),
                phase: String::new(),
            };
            let mut h = testing::harness_state(None::<View>, |ui, go| {
                Toasts::new().show(ui, |ui| job_toast(ui, 0, &job, go));
            });
            h.run_steps(4);
            assert_eq!(job_look(view).1, show);
            let toast =
                testing::node(&h, egui::Role::Group, "Running: A long job \u{b7} 25 %").rect();
            let button = testing::node(&h, egui::Role::Button, show).rect();
            assert!(h.query_by_label("Cancel").is_none(), "{show}: no Cancel");
            testing::assert_close(toast.height(), MIN_H);
            assert!(
                button.right() <= toast.right() && button.left() > toast.left(),
                "{show}: the button is inside the toast"
            );
            testing::node(&h, egui::Role::Button, show).click();
            h.run_steps(2);
            assert_eq!(*h.state(), Some(view), "{show}: it goes to the job's page");
        }
    }

    #[test]
    fn a_job_says_how_far_it_is_or_what_it_does() {
        let job = |fraction, phase: &str| Running {
            label: "Build",
            view: View::Page(PageId::Lod),
            fraction,
            phase: phase.to_owned(),
        };
        assert_eq!(job_words(&job(Some(0.5), "")), "Build \u{b7} 50 %");
        assert_eq!(job_words(&job(None, "")), "Build");
        assert_eq!(job_words(&job(None, "Sorting")), "Build \u{b7} Sorting");
        assert_eq!(job_words(&job(Some(9.0), "Sorting")), "Build \u{b7} 100 %");
    }

    #[test]
    fn a_note_reports_its_close_and_its_undo_by_id() {
        let mut h =
            testing::harness_state((None::<u64>, None::<u64>), |ui, (dismissed, undone)| {
                Toasts::new().show(ui, |ui| {
                    note_toast(ui, (7, "Moved a mod", true), dismissed, undone);
                    note_toast(ui, (8, "Could not save", false), dismissed, undone);
                });
            });
        h.run_steps(4);
        testing::node(&h, egui::Role::Button, UNDO).click();
        h.run_steps(2);
        assert_eq!(h.state().1, Some(7));
        assert_eq!(h.query_all_by_label(crate::ui::toast::DISMISS).count(), 2);
        h.query_all_by_label(crate::ui::toast::DISMISS)
            .last()
            .expect("a dismiss button")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().0, Some(8));
    }

    #[test]
    fn a_toast_that_says_it_failed_has_the_error_look() {
        assert!(toast_failed("Could not save the thing"));
        assert!(toast_failed("The download failed"));
        assert!(!toast_failed("Saved the thing"));
    }
}
