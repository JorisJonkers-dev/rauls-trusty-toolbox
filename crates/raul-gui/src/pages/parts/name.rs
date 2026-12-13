// SPDX-License-Identifier: GPL-3.0-only
//! `NameDialog.vue`: a name to type: a new group, a rename. The page holds the text and checks it (a name that exists
//! is refused with its message under the field); Enter does what the main button does.

use crate::ui::button::{Button, Kind};
use crate::ui::dialog::Dialog;
use crate::ui::field::Field;
use crate::ui::text::{Spacing, Text};
use eframe::egui;
use raul_ui_model::dialog::NAME_MAX;

crate::texts!(TEXTS {
    LABEL = "Name";
    CANCEL_NAME = "Cancel";
});

/// The dialog's data: what it says and what has been typed in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    /// The title.
    pub title: String,
    /// The text of the main button.
    pub ok: String,
    /// What has been typed.
    pub text: String,
    /// Why the text was refused, under the field.
    pub error: Option<String>,
    /// A sentence under the field.
    pub extra: Option<String>,
    /// The field takes the focus in the next frame: the dialog has just opened.
    pub fresh: bool,
}

impl Name {
    /// A dialog that has just opened, with `text` in the field.
    pub fn new(title: impl Into<String>, ok: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ok: ok.into(),
            text: text.into(),
            error: None,
            extra: None,
            fresh: true,
        }
    }
}

/// What the person did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The main button, or Enter in the field, with a name typed.
    Ok,
    /// Cancel, Escape or a press outside the box.
    Cancel,
}

/// The id of the field of the dialog `title`.
pub fn field_id(title: &str) -> egui::Id {
    Dialog::id_of(title).with("name")
}

/// Draws the dialog over the window and returns the answer, once there is one.
pub fn show(ui: &mut egui::Ui, name: &mut Name) -> Option<Answer> {
    let answer = std::cell::Cell::new(None);
    let id = field_id(&name.title);
    let typed = !name.text.trim().is_empty();
    let Name {
        title,
        ok,
        text,
        error,
        extra,
        fresh,
    } = name;
    let out = Dialog::new(title.clone())
        .actions(|ui| {
            if Button::new()
                .kind(Kind::Ghost)
                .label(CANCEL_NAME)
                .show(ui)
                .clicked()
            {
                answer.set(Some(Answer::Cancel));
            }
            if Button::new()
                .kind(Kind::Primary)
                .label(ok.clone())
                .dis(!typed)
                .show(ui)
                .clicked()
            {
                answer.set(Some(Answer::Ok));
            }
        })
        .show(ui, |ui| {
            let mut field = Field::new(id, text, LABEL).max(NAME_MAX);
            if let Some(error) = error.as_deref() {
                field = field.error(error);
            }
            let out = field.show(ui);
            if std::mem::take(fresh) {
                out.response.request_focus();
            }
            if out.enter && typed {
                answer.set(Some(Answer::Ok));
            }
            if let Some(extra) = extra.as_deref() {
                Text::new().text(extra).spacing(Spacing::Block).show(ui);
            }
        });
    if out.close && answer.get().is_none() {
        answer.set(Some(Answer::Cancel));
    }
    answer.get()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    struct Seen {
        name: Name,
        answer: Option<Answer>,
    }

    fn open(name: Name) -> egui_kittest::Harness<'static, Seen> {
        let mut h = testing::harness_state(Seen { name, answer: None }, |ui, seen| {
            if let Some(answer) = show(ui, &mut seen.name) {
                seen.answer = Some(answer);
            }
        });
        h.run_steps(4);
        h
    }

    #[test]
    fn the_field_has_the_focus_when_the_dialog_opens_and_holds_what_was_given() {
        let h = open(Name::new("Rename the group", "Rename", "Fixes"));
        let field = h.get_by_role_and_label(egui::Role::TextInput, LABEL);
        assert!(field.is_focused());
        assert_eq!(field.value().as_deref(), Some("Fixes"));
        assert!(!h.state().name.fresh);
    }

    #[test]
    fn typing_changes_the_text_and_the_main_button_answers_ok() {
        let mut h = open(Name::new("New group", "Create group", ""));
        h.get_by_role_and_label(egui::Role::TextInput, LABEL)
            .type_text("Textures");
        h.run_steps(3);
        assert_eq!(h.state().name.text, "Textures");
        h.get_by_label("Create group").click();
        h.run_steps(3);
        assert_eq!(h.state().answer, Some(Answer::Ok));
    }

    #[test]
    fn nothing_typed_cannot_be_confirmed_by_the_button_or_by_enter() {
        let mut h = open(Name::new("New group", "Create group", "  "));
        h.get_by_label("Create group").click();
        h.run_steps(3);
        assert_eq!(h.state().answer, None);
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().answer, None);
    }

    #[test]
    fn enter_in_the_field_confirms_a_typed_name() {
        let mut h = open(Name::new("New group", "Create group", "Textures"));
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().answer, Some(Answer::Ok));
    }

    #[test]
    fn cancel_and_escape_cancel() {
        let mut h = open(Name::new("New group", "Create group", "x"));
        h.get_by_label(CANCEL_NAME).click();
        h.run_steps(3);
        assert_eq!(h.state().answer, Some(Answer::Cancel));
        let mut h = open(Name::new("New group", "Create group", "x"));
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert_eq!(h.state().answer, Some(Answer::Cancel));
    }

    #[test]
    fn the_reason_a_name_was_refused_and_the_extra_sentence_are_shown() {
        let mut name = Name::new("New group", "Create group", "Fixes");
        name.error = Some("A group called Fixes exists.".into());
        name.extra = Some("The group goes after the last one.".into());
        let h = open(name);
        let alert = h.get_by_role(egui::Role::Alert);
        let said = alert
            .accesskit_node()
            .value()
            .or(alert.accesskit_node().label());
        assert_eq!(said.as_deref(), Some("A group called Fixes exists."));
        assert!(
            h.query_by_label("The group goes after the last one.")
                .is_some()
        );
    }
}
