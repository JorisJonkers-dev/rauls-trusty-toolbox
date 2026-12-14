// SPDX-License-Identifier: GPL-3.0-only
//! `ConfirmDialog.vue`: the one confirmation: a question, a sentence, what it will do (sentences and lists of rows),
//! Cancel and the button that does it (red when it deletes).

use crate::ui::button::{Button, Kind};
use crate::ui::dialog::Dialog;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::text::{Spacing, Text};
use eframe::egui;

crate::texts!(TEXTS {
    CANCEL = "Cancel";
});

/// One part of what the dialog says after its first sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum More {
    /// A sentence.
    Text(String),
    /// A list of rows: a name and what it comes to, under the label a screen reader gives the list.
    Rows {
        /// The label of the list.
        label: String,
        /// The rows.
        rows: Vec<Line>,
    },
}

/// One row of a list in the dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The name.
    pub name: String,
    /// What it comes to, at the right.
    pub note: String,
}

/// What a confirmation says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Confirm {
    /// The question.
    pub title: String,
    /// The first sentence.
    pub text: String,
    /// The rest.
    pub more: Vec<More>,
    /// The button that does it.
    pub ok: String,
    /// It deletes: the button is red.
    pub danger: bool,
}

/// What the person did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The button that does it.
    Ok,
    /// Cancel, Escape or a press outside the box.
    Cancel,
}

/// The width the notes of a list take (`mw: 290px`).
const NOTE_W: f32 = 290.0;

/// Draws the dialog over the window and returns the answer, once there is one.
pub fn show(ui: &mut egui::Ui, confirm: &Confirm) -> Option<Answer> {
    let mut answer = None;
    let out = Dialog::new(confirm.title.clone())
        .actions(|ui| {
            if Button::new()
                .kind(Kind::Ghost)
                .label(CANCEL)
                .show(ui)
                .clicked()
            {
                answer = Some(Answer::Cancel);
            }
            if Button::new()
                .kind(Kind::Primary)
                .danger(confirm.danger)
                .label(confirm.ok.clone())
                .k(Dialog::id_of(&confirm.title).with("ok"))
                .show(ui)
                .clicked()
            {
                answer = Some(Answer::Ok);
            }
        })
        .show(ui, |ui| {
            if !confirm.text.is_empty() {
                Text::new()
                    .text(confirm.text.clone())
                    .spacing(Spacing::Block)
                    .show(ui);
            }
            for part in &confirm.more {
                match part {
                    More::Text(text) => {
                        Text::new()
                            .text(text.clone())
                            .spacing(Spacing::Tight)
                            .show(ui);
                    }
                    More::Rows { label, rows } => {
                        Rows::new()
                            .spaced(true)
                            .label(label.clone())
                            .show(ui, |ui| {
                                for line in rows {
                                    Row::new()
                                        .name(line.name.clone())
                                        .meta([line.note.clone()])
                                        .mw([crate::ui::grid::Track::Px(NOTE_W)])
                                        .show(ui);
                                }
                            });
                    }
                }
            }
        });
    if out.close && answer.is_none() {
        answer = Some(Answer::Cancel);
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn sample() -> Confirm {
        Confirm {
            title: "Delete Sample Flora?".into(),
            text: "It is deleted from this device.".into(),
            more: vec![
                More::Text("The mod will be removed from the following profiles:".into()),
                More::Rows {
                    label: "Profiles".into(),
                    rows: vec![
                        Line {
                            name: "Hardcore".into(),
                            note: "2 versions".into(),
                        },
                        Line {
                            name: "Beautiful".into(),
                            note: "No version uses it".into(),
                        },
                    ],
                },
            ],
            ok: "Delete mod".into(),
            danger: true,
        }
    }

    fn open(confirm: Confirm) -> egui_kittest::Harness<'static, Option<Answer>> {
        let mut h = testing::harness_state(None, move |ui, seen| {
            if let Some(answer) = show(ui, &confirm) {
                *seen = Some(answer);
            }
        });
        h.run_steps(4);
        h
    }

    #[test]
    fn the_dialog_says_the_question_the_sentences_and_the_lists_rows() {
        let h = open(sample());
        assert!(
            h.query_by_role_and_label(egui::Role::Heading, "Delete Sample Flora?")
                .is_some()
        );
        assert!(
            h.query_by_label("It is deleted from this device.")
                .is_some()
        );
        assert!(
            h.query_by_label("The mod will be removed from the following profiles:")
                .is_some()
        );
        assert!(
            h.query_by_role_and_label(egui::Role::List, "Profiles")
                .is_some()
        );
        for name in ["Hardcore", "Beautiful"] {
            assert!(h.query_by_label_contains(name).is_some(), "{name}");
        }
        assert!(h.query_by_label_contains("2 versions").is_some());
        assert!(h.query_by_label_contains("No version uses it").is_some());
    }

    #[test]
    fn the_main_button_answers_ok_and_cancel_answers_cancel() {
        let mut h = open(sample());
        h.get_by_label("Delete mod").click();
        h.run_steps(3);
        assert_eq!(*h.state(), Some(Answer::Ok));
        let mut h = open(sample());
        h.get_by_label(CANCEL).click();
        h.run_steps(3);
        assert_eq!(*h.state(), Some(Answer::Cancel));
    }

    #[test]
    fn escape_cancels() {
        let mut h = open(sample());
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert_eq!(*h.state(), Some(Answer::Cancel));
    }

    #[test]
    fn a_dialog_without_a_sentence_or_lists_has_its_title_and_buttons() {
        let h = open(Confirm {
            title: "Quit?".into(),
            text: String::new(),
            more: Vec::new(),
            ok: "Quit".into(),
            danger: false,
        });
        assert!(
            h.query_by_role_and_label(egui::Role::Heading, "Quit?")
                .is_some()
        );
        assert!(h.query_by_label("Quit").is_some());
    }
}
