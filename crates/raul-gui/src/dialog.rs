// SPDX-License-Identifier: GPL-3.0-only
//! The dialog layer: one modal dialog at a time over the shell (UI-RULES A2, T4, X1).
//!
//! A page opens a [`Dialog`] with an id of its own and reads the answer back with [`Dialogs::take_answer`] on a
//! later frame. Esc and the backdrop close a dialog with [`Answer::Closed`], unless it is marked as busy (files
//! are being copied); a confirm dialog states its cost and offers its action and Cancel.

use crate::catalogue::ErrorText;
use eframe::egui;
use raul_ui_model::dialog::{NAME_MAX, Named, validate_name};

/// The id of a name dialog's text field, so a test can find where its text is drawn.
pub fn name_field_id() -> egui::Id {
    egui::Id::unique("dialog-name-field")
}

/// How a dialog was answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The person took the dialog's action.
    Confirmed,
    /// The person closed it: Cancel, Close, Esc or the backdrop.
    Closed,
}

/// One dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    /// The id its answer is filed under; chosen by the page that opens it.
    pub id: &'static str,
    /// Its title.
    pub title: String,
    /// Its text, one paragraph per entry.
    pub body: Vec<String>,
    /// The `raul` command the action runs. Kept for tests and callers; no longer drawn on screen.
    pub command: Option<String>,
    /// The label of its action; `None` for a dialog that only informs.
    pub action: Option<String>,
    /// Whether the action is destructive (drawn as a danger button).
    pub danger: bool,
    /// Whether the dialog must stay open (work that cannot be interrupted); Esc does nothing then.
    pub busy: bool,
    /// The error it shows, when it is one: what went wrong and its detail, drawn as selectable text with a "Copy
    /// details" button.
    pub error: Option<ErrorText>,
    /// The name field of a name dialog; its action stays disabled while the name is not acceptable.
    pub name: Option<NameField>,
    /// The rows of a picker (the demo's "Pick the game folder"): one is picked before the action is enabled.
    pub picks: Option<PickList>,
}

/// The rows of a picker dialog: each a folder with its free space, and one picked before its action is enabled. The
/// row labelled `other`, when there is one, asks for a folder the list does not show (the system dialog opens then).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickList {
    /// The rows, in the order they are drawn.
    pub rows: Vec<PickRow>,
    /// The row picked, by its index.
    pub selected: Option<usize>,
    /// The label of the row that asks for another folder ("Other folder…").
    pub other: Option<String>,
}

/// One row of a picker: its name, the folder it is, and the free space on it when the list knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickRow {
    /// The name drawn on the row.
    pub name: String,
    /// The folder the row picks.
    pub path: std::path::PathBuf,
    /// The free space drawn at the row's end (`142 GB free`), when known.
    pub free: Option<String>,
}

/// What a picker dialog led to, read once by the page that opened it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickOutcome {
    /// The person picked a row and used it.
    Chosen(std::path::PathBuf),
    /// The person asked for a folder the list does not show: the system dialog opens.
    Other,
}

/// The text field of a name dialog (F-OVERLAY-02): the value being typed and what it is checked against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameField {
    /// The caption above the field.
    pub label: String,
    /// What is typed so far.
    pub value: String,
    /// The names already taken.
    pub existing: Vec<String>,
    /// The name being edited, which may stay as it is (a rename).
    pub current: Option<String>,
    /// What is being named, for the wording of the duplicate error.
    pub named: Named,
}

impl NameField {
    /// The trimmed name when it is acceptable, otherwise the reason.
    ///
    /// # Errors
    /// The model's [`raul_ui_model::dialog::NameError`].
    pub fn check(&self) -> Result<String, raul_ui_model::dialog::NameError> {
        let existing: Vec<&str> = self.existing.iter().map(String::as_str).collect();
        validate_name(&self.value, &existing, self.current.as_deref())
    }
}

/// The text of a dialog paragraph without the `<p>` markup the profile model's texts carry.
fn plain(text: &str) -> &str {
    text.trim()
        .trim_start_matches("<p>")
        .trim_end_matches("</p>")
}

impl Dialog {
    /// Whether it must stay open until its action is taken: busy, and with an action to take. A busy dialog with no
    /// action can always be closed, so it can never trap the window.
    pub fn holds(&self) -> bool {
        self.busy && self.action.is_some()
    }

    /// A dialog that only informs, with a Close button.
    pub fn info(id: &'static str, title: impl Into<String>, body: Vec<String>) -> Dialog {
        Dialog {
            id,
            title: title.into(),
            body,
            command: None,
            action: None,
            danger: false,
            busy: false,
            error: None,
            name: None,
            picks: None,
        }
    }

    /// A dialog that asks for a name (F-OVERLAY-02): a field holding `value`, checked live against `existing`.
    pub fn name(
        id: &'static str,
        title: impl Into<String>,
        body: Option<&str>,
        action: impl Into<String>,
        field: NameField,
    ) -> Dialog {
        Dialog {
            action: Some(action.into()),
            name: Some(field),
            ..Dialog::info(
                id,
                title,
                body.map(plain).map(str::to_owned).into_iter().collect(),
            )
        }
    }

    /// A dialog that asks once before an action, stating its cost (UI-RULES T4).
    pub fn confirm(
        id: &'static str,
        title: impl Into<String>,
        cost: impl Into<String>,
        action: impl Into<String>,
    ) -> Dialog {
        Dialog {
            action: Some(action.into()),
            ..Dialog::info(id, title, vec![cost.into()])
        }
    }

    /// The same dialog carrying the command its action runs. The command is kept for tests and callers but is no
    /// longer drawn on screen.
    #[must_use]
    pub fn with_command(mut self, command: impl Into<String>) -> Dialog {
        self.command = Some(command.into());
        self
    }

    /// The same dialog with a destructive action.
    #[must_use]
    pub fn danger(mut self) -> Dialog {
        self.danger = true;
        self
    }

    /// The same dialog showing `error` as an error surface: its title and detail are selectable text and it has a
    /// "Copy details" button.
    #[must_use]
    pub fn with_error(mut self, error: ErrorText) -> Dialog {
        self.body = vec![error.detail.to_owned()];
        self.error = Some(error);
        self
    }
}

/// The open dialog and the answers not read yet.
#[derive(Debug, Default)]
pub struct Dialogs {
    open: Option<Dialog>,
    answers: Vec<(&'static str, Answer)>,
    /// The names typed into confirmed name dialogs and not read yet.
    names: Vec<(&'static str, String)>,
    /// Whether the open dialog still has to put the keyboard focus on its name field.
    focus_pending: bool,
    /// What the picker dialogs led to, not read yet.
    picks: Vec<(&'static str, PickOutcome)>,
}

impl Dialogs {
    /// Opens `dialog`. A dialog that is already open is replaced and counts as closed, unless it is busy: then the
    /// new one is not opened and counts as closed itself.
    pub fn open(&mut self, dialog: Dialog) {
        if self.open.as_ref().is_some_and(Dialog::holds) {
            self.answers.push((dialog.id, Answer::Closed));
            return;
        }
        if let Some(old) = self.open.take() {
            self.answers.push((old.id, Answer::Closed));
        }
        self.open = Some(dialog);
        self.focus_pending = true;
    }

    /// The name typed into the confirmed name dialog `id`, once.
    pub fn take_name(&mut self, id: &str) -> Option<String> {
        let at = self.names.iter().position(|(i, _)| *i == id)?;
        Some(self.names.remove(at).1)
    }

    /// What the picker dialog `id` led to, once.
    pub fn take_pick(&mut self, id: &str) -> Option<PickOutcome> {
        let at = self.picks.iter().position(|(i, _)| *i == id)?;
        Some(self.picks.remove(at).1)
    }

    /// The open dialog.
    pub fn current(&self) -> Option<&Dialog> {
        self.open.as_ref()
    }

    /// Whether a dialog is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// The answer to the dialog `id`, once: a second call returns `None`.
    pub fn take_answer(&mut self, id: &str) -> Option<Answer> {
        let at = self.answers.iter().position(|(i, _)| *i == id)?;
        Some(self.answers.remove(at).1)
    }

    /// Answers the open dialog. A busy dialog with an action cannot be closed this way, only confirmed.
    pub fn answer(&mut self, answer: Answer) {
        if let Some(d) = &self.open
            && (answer == Answer::Confirmed || !d.holds())
        {
            if answer == Answer::Confirmed
                && let Some(field) = &d.name
            {
                // A name that is not acceptable keeps the dialog open.
                let Ok(name) = field.check() else {
                    return;
                };
                self.names.push((d.id, name));
            }
            self.answers.push((d.id, answer));
            self.open = None;
        }
    }

    /// Draws the open dialog, if any, over everything else (`UiDialog`: the scrim and the box), built from the
    /// components of `crate::ui` like the demo's `ConfirmDialog`, `NameDialog` and `FolderPicker`.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        use crate::ui::dialog::Dialog as UiDialog;
        let Some(dialog) = self.open.clone() else {
            return;
        };
        let focus = std::mem::take(&mut self.focus_pending);
        let chosen = std::cell::Cell::new(None);
        let other = std::cell::Cell::new(false);
        let valid = std::cell::Cell::new(true);
        let shown = std::cell::RefCell::new(dialog);
        let (title, wide, detail) = {
            let d = shown.borrow();
            (d.title.clone(), d.picks.is_some(), d.body.join("\n"))
        };
        let ok = UiDialog::id_of(&title).with("ok");
        let out = UiDialog::new(title)
            .size(if wide {
                crate::ui::dialog::Size::Wide
            } else {
                crate::ui::dialog::Size::Small
            })
            .actions(|ui| Self::actions(ui, &shown.borrow(), ok, &chosen, &detail))
            .show(ui, |ui| {
                let (mut c, mut o, mut v) = (None, false, true);
                Self::content(ui, &mut shown.borrow_mut(), focus, &mut c, &mut o, &mut v);
                if c.is_some() {
                    chosen.set(c);
                }
                other.set(other.get() | o);
                valid.set(valid.get() & v);
            });
        let mut dialog = shown.into_inner();
        let (mut chosen, other) = (chosen.get(), other.get());
        if let (Some(open), Some(field)) = (&mut self.open, dialog.name.take()) {
            open.name = Some(field);
        }
        if let Some(list) = dialog.picks.take()
            && let Some(open) = &mut self.open
        {
            if let Some(i) = list
                .selected
                .filter(|_| chosen == Some(Answer::Confirmed) && !other)
            {
                let path = list.rows[i].path.clone();
                self.picks.push((dialog.id, PickOutcome::Chosen(path)));
            } else if other {
                self.picks.push((dialog.id, PickOutcome::Other));
            }
            open.picks = Some(list);
        }
        if chosen.is_none() && out.close {
            chosen = Some(Answer::Closed);
        }
        if let Some(answer) = chosen {
            self.answer(answer);
        }
    }

    /// The buttons of the open dialog: Close for an info dialog, else Cancel and the action, which waits until the
    /// content is acceptable.
    fn actions(
        ui: &mut egui::Ui,
        dialog: &Dialog,
        ok: egui::Id,
        chosen: &std::cell::Cell<Option<Answer>>,
        detail: &str,
    ) {
        use crate::ui::button::{Button, Kind};
        let Some(action) = &dialog.action else {
            if Button::new()
                .kind(Kind::Primary)
                .label(crate::catalogue::CLOSE)
                .k(ok)
                .show(ui)
                .clicked()
            {
                chosen.set(Some(Answer::Closed));
            }
            return;
        };
        if let Some(error) = &dialog.error
            && Button::new()
                .kind(Kind::Ghost)
                .label(crate::catalogue::COPY_DETAILS)
                .show(ui)
                .clicked()
        {
            ui.ctx().copy_text(crate::shell::helpers::copy_text(
                error.detail,
                error.what,
                detail,
            ));
        }
        if !dialog.busy
            && Button::new()
                .kind(Kind::Ghost)
                .label(crate::catalogue::CANCEL)
                .show(ui)
                .clicked()
        {
            chosen.set(Some(Answer::Closed));
        }
        // The primary button is as enabled as the dialog's content: a name that is not accepted, a list with
        // nothing picked.
        let ready = dialog.name.as_ref().is_none_or(|f| f.check().is_ok())
            && dialog
                .picks
                .as_ref()
                .is_none_or(|list| list.selected.is_some());
        if Button::new()
            .kind(Kind::Primary)
            .danger(dialog.danger)
            .dis(!ready)
            .label(action.clone())
            .k(ok)
            .show(ui)
            .clicked()
        {
            chosen.set(Some(Answer::Confirmed));
        }
    }

    /// The body of the open dialog: its name field, its words or its error, its list of places.
    fn content(
        ui: &mut egui::Ui,
        dialog: &mut Dialog,
        focus: bool,
        chosen: &mut Option<Answer>,
        other: &mut bool,
        valid: &mut bool,
    ) {
        use crate::ui::notice::{Kind, Notice};
        use crate::ui::text::{Spacing, Text};
        if let Some(field) = &mut dialog.name {
            let check = field.check();
            *valid = check.is_ok();
            let mut input = crate::ui::field::Field::new(
                name_field_id(),
                &mut field.value,
                field.label.clone(),
            )
            .max(NAME_MAX);
            if let Err(e) = &check
                && let Some(text) = e.text(field.named)
            {
                input = input.error(text);
            }
            let out = input.show(ui);
            if focus {
                out.response.request_focus();
            }
            if out.enter && *valid {
                *chosen = Some(Answer::Confirmed);
            }
        }
        if let Some(error) = &dialog.error {
            Notice::new(Kind::Err, error.what)
                .inline(true)
                .details(error.detail)
                .show(ui);
        } else {
            let last = dialog.body.len().saturating_sub(1);
            for (i, paragraph) in dialog.body.iter().enumerate() {
                Text::new()
                    .text(paragraph.clone())
                    .spacing(if i == last {
                        Spacing::Block
                    } else {
                        Spacing::Tight
                    })
                    .show(ui);
            }
        }
        if let Some(list) = &mut dialog.picks {
            Self::picks(ui, list, chosen, other, valid);
        }
    }

    /// The rows of a picker dialog (`UiPickList`): one is picked before the action is enabled; the row that asks for
    /// another folder answers at once.
    fn picks(
        ui: &mut egui::Ui,
        list: &mut PickList,
        chosen: &mut Option<Answer>,
        other: &mut bool,
        valid: &mut bool,
    ) {
        use crate::ui::pick_list::{PickItem, PickList as Places};
        const OTHER: &str = "other";
        let mut items: Vec<PickItem> = list
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let mut item = PickItem::new(
                    i.to_string(),
                    crate::ui::types::IconName::Folder,
                    row.name.clone(),
                )
                .sub(row.path.display().to_string())
                .path(true);
                if let Some(free) = &row.free {
                    item = item.meta(free.clone());
                }
                item
            })
            .collect();
        if let Some(label) = &list.other {
            items.push(PickItem::new(
                OTHER,
                crate::ui::types::IconName::Folderplus,
                label.clone(),
            ));
        }
        let mut sel = list.selected.map(|i| i.to_string());
        let out = Places::new(&mut sel, &items, crate::catalogue::PICK_LABEL)
            .scroll(true)
            .show(ui);
        if out.response.changed() || out.choose.is_some() {
            match sel.as_deref() {
                Some(OTHER) => {
                    *other = true;
                    *chosen = Some(Answer::Confirmed);
                }
                Some(id) => list.selected = id.parse().ok(),
                None => {}
            }
        }
        if let Some(id) = out.choose
            && id != OTHER
        {
            *chosen = Some(Answer::Confirmed);
        }
        *valid = list.selected.is_some();
    }
}

/// The frame of the one modal on screen, for the layout tests: the visible area that is not the whole window.
#[cfg(test)]
pub(crate) fn modal_rect(ctx: &egui::Context) -> egui::Rect {
    let screen = ctx.content_rect();
    ctx.memory(|m| {
        m.areas()
            .visible_layer_ids()
            .into_iter()
            .filter_map(|l| m.area_rect(l.id))
            .find(|r| r.width() < screen.width() - 1.0 && r.height() < screen.height() - 1.0)
    })
    .expect("a modal is on screen")
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    /// The band the shared dialog leaves between the last line of its body and its buttons.
    const FOOTER_BAND: f32 = 40.0;

    /// Draws `dialog` in a tall window and checks the footer: it ends at the frame's bottom inset (20), its buttons
    /// reach the right inset (22), the primary one is the rightmost, and the band above it is the shared one.
    fn assert_fits(dialog: Dialog, buttons: &[&str], last_text: &str) {
        let mut dialogs = Dialogs::default();
        dialogs.open(dialog);
        let mut h = Harness::builder()
            .with_size([900.0, 900.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| dialogs.show(ui));
        h.run_steps(8);
        let frame = modal_rect(&h.ctx);
        let rects: Vec<egui::Rect> = buttons.iter().map(|b| h.get_by_label(b).rect()).collect();
        let bottom = rects.iter().map(egui::Rect::bottom).fold(0.0, f32::max);
        assert!(
            (frame.bottom() - 20.0 - bottom).abs() < 1.5,
            "footer bottom {bottom} vs frame {}",
            frame.bottom()
        );
        let right = rects.iter().map(egui::Rect::right).fold(0.0, f32::max);
        assert!((frame.right() - 22.0 - right).abs() < 1.5, "right edge");
        assert!(
            rects.windows(2).all(|w| w[0].right() >= w[1].right()),
            "the primary button is the rightmost"
        );
        let text = h.get_by_label_contains(last_text).rect();
        let top = rects.iter().map(egui::Rect::top).fold(f32::MAX, f32::min);
        let band = top - text.bottom();
        assert!(
            (band - FOOTER_BAND).abs() <= 0.5,
            "the footer follows the last line at the components' gap: {band}"
        );
    }

    #[test]
    fn an_info_dialog_ends_in_its_close_button() {
        assert_fits(
            Dialog::info("about", "About", vec!["Just some words.".into()]),
            &["Close"],
            "Just some",
        );
    }

    #[test]
    fn a_confirm_dialog_puts_its_action_rightmost() {
        assert_fits(
            Dialog::confirm("rm", "Remove?", "It costs a lot.", "Remove").danger(),
            &["Remove", "Cancel"],
            "It costs",
        );
    }

    #[test]
    fn a_name_dialog_sits_on_its_footer() {
        let field = NameField {
            label: "Name".into(),
            value: "Mine".into(),
            existing: Vec::new(),
            current: None,
            named: Named::Profile,
        };
        let d = Dialog::name("name", "New profile", Some("Pick a name."), "Create", field);
        assert_fits(d, &["Create", "Cancel"], "Pick a name");
    }

    #[test]
    fn an_answer_is_read_once() {
        let mut d = Dialogs::default();
        d.open(Dialog::confirm("remove", "Remove?", "It costs.", "Remove"));
        assert!(d.is_open());
        d.answer(Answer::Confirmed);
        assert!(!d.is_open());
        assert_eq!(d.take_answer("remove"), Some(Answer::Confirmed));
        assert_eq!(d.take_answer("remove"), None);
    }

    #[test]
    fn a_replaced_dialog_counts_as_closed() {
        let mut d = Dialogs::default();
        d.open(Dialog::info("a", "A", vec![]));
        d.open(Dialog::info("b", "B", vec![]));
        assert_eq!(d.take_answer("a"), Some(Answer::Closed));
        assert_eq!(d.current().map(|x| x.id), Some("b"));
    }

    #[test]
    fn a_busy_dialog_stays_open_until_confirmed() {
        let mut d = Dialogs::default();
        let mut busy = Dialog::confirm("copy", "Copying", "Files are being copied.", "Hide");
        busy.busy = true;
        d.open(busy);
        d.answer(Answer::Closed);
        assert!(d.is_open());
        d.answer(Answer::Confirmed);
        assert_eq!(d.take_answer("copy"), Some(Answer::Confirmed));
    }

    #[test]
    fn a_busy_dialog_with_no_action_can_still_be_closed() {
        let mut d = Dialogs::default();
        let mut busy = Dialog::info("wait", "Wait", vec![]);
        busy.busy = true;
        d.open(busy);
        d.answer(Answer::Closed);
        assert!(!d.is_open());
    }

    #[test]
    fn a_busy_dialog_is_not_replaced() {
        let mut d = Dialogs::default();
        let mut busy = Dialog::confirm("copy", "Copying", "Files are being copied.", "Hide");
        busy.busy = true;
        d.open(busy);
        d.open(Dialog::info("about", "About", vec![]));
        assert_eq!(d.current().map(|x| x.id), Some("copy"));
        assert_eq!(d.take_answer("about"), Some(Answer::Closed));
        assert_eq!(d.take_answer("copy"), None);
    }

    #[test]
    fn an_error_dialog_shows_the_error_and_its_detail() {
        let e = crate::catalogue::PLAY_NO_GAME;
        let d = Dialog::confirm("play", "Blocked", "gone", "Fix").with_error(e);
        assert_eq!(d.error, Some(e));
        assert_eq!(d.body, [e.detail]);
        assert!(Dialog::info("about", "About", vec![]).error.is_none());
    }

    #[test]
    fn builders_set_the_command_and_the_danger_flag() {
        let d = Dialog::confirm("x", "T", "C", "Go")
            .with_command("raul rollback")
            .danger();
        assert_eq!(d.command.as_deref(), Some("raul rollback"));
        assert!(d.danger);
    }

    /// A harness that draws the dialogs layer over `dialogs`, which the test reads back with `h.state()`.
    fn layer(dialogs: Dialogs) -> Harness<'static, Dialogs> {
        let mut h = Harness::builder()
            .with_size([900.0, 900.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui_state(|ui, dialogs: &mut Dialogs| dialogs.show(ui), dialogs);
        h.run_steps(8);
        h
    }

    fn name_field(existing: &[&str]) -> NameField {
        NameField {
            label: "Name".into(),
            value: String::new(),
            existing: existing.iter().map(|n| (*n).to_owned()).collect(),
            current: None,
            named: Named::Profile,
        }
    }

    #[test]
    fn the_name_field_takes_the_typing_refuses_a_used_name_and_enter_takes_the_action() {
        use egui::accesskit::Role;
        let mut dialogs = Dialogs::default();
        dialogs.open(Dialog::name(
            "name",
            "New profile",
            Some("Pick a name."),
            "Create",
            name_field(&["Hardcore"]),
        ));
        let mut h = layer(dialogs);
        h.get_by_role(Role::TextInput).type_text("hardcore");
        h.run_steps(3);
        let alert = h.get_by_role(egui::accesskit::Role::Alert);
        assert_eq!(
            alert.accesskit_node().value().as_deref(),
            Some("A profile with that name exists.")
        );
        assert!(
            h.get_by_label("Create").accesskit_node().is_disabled(),
            "the action waits for an acceptable name"
        );
        h.get_by_role(Role::TextInput).type_text("2");
        h.run_steps(3);
        assert!(
            h.query_by_role(egui::accesskit::Role::Alert).is_none(),
            "a free name has no error"
        );
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert!(!h.state().is_open());
        assert_eq!(
            h.state_mut().take_name("name").as_deref(),
            Some("hardcore2")
        );
        assert_eq!(h.state_mut().take_answer("name"), Some(Answer::Confirmed));
    }

    #[test]
    fn the_name_field_has_the_height_of_the_demos_field() {
        let mut dialogs = Dialogs::default();
        dialogs.open(Dialog::name(
            "name",
            "New profile",
            None,
            "Create",
            name_field(&[]),
        ));
        let h = layer(dialogs);
        let fill = crate::ui::tokens::Colors::of(crate::theme::Display::default()).raise2;
        let field = crate::ui::testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == fill)
            .expect("the field is painted")
            .rect;
        crate::ui::testing::assert_close(field.height(), crate::ui::field::HEIGHT);
    }

    fn picker() -> Dialog {
        let mut d = Dialog::confirm("pick", "Pick the game folder", "", "Use this folder");
        d.body.clear();
        d.picks = Some(PickList {
            rows: vec![
                PickRow {
                    name: "Steam".into(),
                    path: "/games/steam/New Vegas".into(),
                    free: Some("142 GB free".into()),
                },
                PickRow {
                    name: "GOG".into(),
                    path: "/games/gog/New Vegas".into(),
                    free: None,
                },
            ],
            selected: None,
            other: Some("Other folder\u{2026}".into()),
        });
        d
    }

    #[test]
    fn a_picker_waits_for_a_row_and_hands_the_chosen_folder_back() {
        let mut dialogs = Dialogs::default();
        dialogs.open(picker());
        let mut h = layer(dialogs);
        assert!(
            h.get_by_label("Use this folder")
                .accesskit_node()
                .is_disabled(),
            "nothing is picked yet"
        );
        h.get_by_label_contains("GOG").click();
        h.run_steps(3);
        h.get_by_label("Use this folder").click();
        h.run_steps(3);
        assert_eq!(h.state_mut().take_answer("pick"), Some(Answer::Confirmed));
        assert_eq!(
            h.state_mut().take_pick("pick"),
            Some(PickOutcome::Chosen("/games/gog/New Vegas".into()))
        );
    }

    #[test]
    fn the_row_that_asks_for_another_folder_answers_at_once() {
        let mut dialogs = Dialogs::default();
        dialogs.open(picker());
        let mut h = layer(dialogs);
        h.get_by_label_contains("Other folder").click();
        h.run_steps(3);
        assert_eq!(h.state_mut().take_pick("pick"), Some(PickOutcome::Other));
        assert!(!h.state().is_open());
    }

    #[test]
    fn an_error_dialog_says_what_went_wrong_and_copies_its_details() {
        let e = crate::catalogue::PLAY_NO_GAME;
        let mut dialogs = Dialogs::default();
        dialogs.open(Dialog::confirm("play", "Blocked", "gone", "Fix").with_error(e));
        let mut h = layer(dialogs);
        assert!(h.query_by_label_contains(e.what).is_some());
        h.get_by_label(crate::catalogue::COPY_DETAILS).click();
        let mut copied = false;
        for _ in 0..4 {
            h.step();
            copied |= h
                .output()
                .platform_output
                .commands
                .iter()
                .any(|c| matches!(c, egui::OutputCommand::CopyText(text) if text.starts_with("What: ") && text.contains(e.detail)));
        }
        assert!(copied, "the detail is on the clipboard");
    }

    #[test]
    fn cancel_and_escape_close_a_dialog_and_a_busy_one_has_no_cancel() {
        let mut dialogs = Dialogs::default();
        dialogs.open(Dialog::confirm("a", "Remove?", "It costs.", "Remove"));
        let mut h = layer(dialogs);
        h.get_by_label("Cancel").click();
        h.run_steps(3);
        assert_eq!(h.state_mut().take_answer("a"), Some(Answer::Closed));
        h.state_mut()
            .open(Dialog::confirm("b", "Remove?", "It costs.", "Remove"));
        h.run_steps(4);
        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert_eq!(h.state_mut().take_answer("b"), Some(Answer::Closed));
        let mut busy = Dialog::confirm("c", "Copying", "Files are being copied.", "Hide");
        busy.busy = true;
        h.state_mut().open(busy);
        h.run_steps(4);
        assert!(
            h.query_by_label("Cancel").is_none(),
            "a busy dialog cannot be cancelled"
        );
    }
}
