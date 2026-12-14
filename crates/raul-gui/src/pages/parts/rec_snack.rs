// SPDX-License-Identifier: GPL-3.0-only
//! `RecSnack.vue`: the "Not tested yet" bar of a page, shown when the profile's mods and order have not been tested
//! and the person has not dismissed it for this state, and no test is running.

use crate::pages::{PageCx, Task};
use crate::ui::button::{Button, Kind};
use crate::ui::toast::Toast;
use crate::ui::types::IconName;
use eframe::egui;
use raul_ui_model::pages::{PageId, View};

crate::texts!(TEXTS {
    TITLE = "Not tested yet";
    HIDDEN_TOAST = "Hidden until the mod setup changes";
    NOT_NOW = "Not now";
    REVERT = "Revert to last stable version";
    RUN = "Run stability test";
    RUN_HOVER = "A 20-minute test checks these mods in this order.";
});

/// The toast after "Not now".
pub const BANNER_HIDDEN_TOAST: &str = HIDDEN_TOAST;

/// Asks the shell to open Home and ask whether to go back to the last stable setup.
pub fn revert_to_stable(cx: &mut PageCx<'_>) {
    cx.shell.go_to = Some(View::Page(PageId::Home));
    cx.shell.task = Some(Task::RevertToStable);
}

/// Asks the shell to open the Stability tests page and start the run.
pub fn run_stability_test(cx: &mut PageCx<'_>) {
    cx.shell.go_to = Some(View::Page(PageId::Stability));
    cx.shell.task = Some(Task::RunStabilityTest);
}

/// What the person pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Hide the bar until the setup changes (the button, and the close button).
    NotNow,
    /// Go back to the last version that passed a test.
    Revert,
    /// Start the stability test.
    Run,
}

/// Draws the bar; `revert` is whether there is a stable version to go back to.
pub fn show(ui: &mut egui::Ui, revert: bool) -> Option<Answer> {
    let mut answer = None;
    let out = Toast::new(TITLE)
        .snack(true)
        .icon(IconName::Flask)
        .actions(|ui| {
            if Button::new()
                .kind(Kind::Ghost)
                .sm(true)
                .label(NOT_NOW)
                .show(ui)
                .clicked()
            {
                answer = Some(Answer::NotNow);
            }
            if revert
                && Button::new()
                    .sm(true)
                    .icon(IconName::Undo)
                    .label(REVERT)
                    .show(ui)
                    .clicked()
            {
                answer = Some(Answer::Revert);
            }
            if Button::new()
                .kind(Kind::Primary)
                .sm(true)
                .icon(IconName::Play)
                .label(RUN)
                .title(RUN_HOVER)
                .show(ui)
                .clicked()
            {
                answer = Some(Answer::Run);
            }
        })
        .show(ui);
    if out.close {
        answer = Some(Answer::NotNow);
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn bar(revert: bool) -> egui_kittest::Harness<'static, Option<Answer>> {
        let mut h = testing::harness_state(None, move |ui, seen| {
            if let Some(answer) = show(ui, revert) {
                *seen = Some(answer);
            }
        });
        h.run_steps(3);
        h
    }

    #[test]
    fn the_bar_is_a_note_with_its_three_answers() {
        let h = bar(true);
        assert!(
            h.query_by_role_and_label(egui::Role::Note, TITLE).is_some(),
            "a note named for what it says"
        );
        for label in [NOT_NOW, REVERT, RUN] {
            assert!(h.query_by_label(label).is_some(), "{label}");
        }
    }

    #[test]
    fn reverting_is_offered_only_with_a_stable_version_to_go_back_to() {
        assert!(bar(false).query_by_label(REVERT).is_none());
    }

    #[test]
    fn each_button_and_the_close_button_answers() {
        for (label, want) in [
            (NOT_NOW, Answer::NotNow),
            (REVERT, Answer::Revert),
            (RUN, Answer::Run),
            ("Dismiss", Answer::NotNow),
        ] {
            let mut h = bar(true);
            h.get_by_label(label).click();
            h.run_steps(3);
            assert_eq!(*h.state(), Some(want), "{label}");
        }
    }
}
