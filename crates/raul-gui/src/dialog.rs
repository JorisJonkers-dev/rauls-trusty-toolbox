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
    /// Rows drawn under the text, each a label with a tag at its end (the demo's dialog rows, e.g. "This version"
    /// with a red "Deleted").
    pub tag_rows: Vec<(String, String)>,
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
            tag_rows: Vec::new(),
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

    /// The same dialog with a row of `label` and a red `tag` under its text.
    #[must_use]
    pub fn with_tag_row(mut self, label: impl Into<String>, tag: impl Into<String>) -> Dialog {
        self.tag_rows.push((label.into(), tag.into()));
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

/// The rows of a dialog that carry a red tag at their end, such as "This version" with "Deleted".
fn tag_rows(ui: &mut egui::Ui, rows: &[(String, String)]) {
    for (label, tag) in rows {
        crate::widgets::Row {
            title: label,
            sub: None,
            selected: false,
        }
        .show(ui, |ui| {
            crate::widgets::tag(ui, crate::widgets::Tone::Err, tag);
        });
    }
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

    /// Draws the open dialog, if any, over everything else (the demo's `.scrim` and `.dlg`).
    #[allow(clippy::too_many_lines)]
    pub fn show(&mut self, ctx: &egui::Context, tokens: &crate::theme::Tokens) {
        use crate::widgets::{ButtonKind, button};
        let Some(mut dialog) = self.open.clone() else {
            return;
        };
        let focus = std::mem::take(&mut self.focus_pending);
        let frame = egui::Frame::new()
            .fill(tokens.raise.color())
            .corner_radius(20)
            .inner_margin(egui::Margin::symmetric(22, 20))
            .shadow(egui::Shadow {
                offset: [0, 12],
                blur: 40,
                spread: 0,
                color: egui::Color32::from_black_alpha(150),
            });
        let mut chosen = None;
        let mut other = false;
        let response = egui::Modal::new(egui::Id::unique(("dialog", dialog.id)))
            .frame(frame)
            .backdrop_color(egui::Color32::from_black_alpha(140))
            .show(ctx, |ui| {
                ui.set_width(476.0_f32.min(ui.ctx().content_rect().width() - 70.0));
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&dialog.title)
                            .text_style(crate::theme::title_style())
                            .size(crate::theme::base(ctx) * 1.25),
                    )
                    .wrap()
                    .selectable(true),
                );
                ui.add_space(6.0);
                let mut valid = true;
                if let Some(field) = &mut dialog.name {
                    let check = field.check();
                    valid = check.is_ok();
                    let enter = Self::name_field(ui, tokens, field, &check, focus);
                    if enter && valid {
                        chosen = Some(Answer::Confirmed);
                    }
                    ui.add_space(12.0);
                }
                if let Some(error) = &dialog.error {
                    // The dialog's own paragraphs are the detail; the shared widget adds the copy button.
                    let detail = dialog.body.join("\n");
                    crate::shell::error_widget(ui, tokens, error.detail, error.what, &detail);
                } else {
                    for paragraph in &dialog.body {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(paragraph).color(tokens.muted.color()),
                            )
                            .wrap()
                            .selectable(true),
                        );
                    }
                }
                tag_rows(ui, &dialog.tag_rows);
                if let Some(list) = &mut dialog.picks {
                    for (i, row) in list.rows.iter().enumerate() {
                        let sub = row.path.display().to_string();
                        let picked = crate::widgets::Row {
                            title: &row.name,
                            sub: Some(&sub),
                            selected: list.selected == Some(i),
                        }
                        .show(ui, |ui| {
                            if let Some(free) = &row.free {
                                ui.label(egui::RichText::new(free).color(tokens.muted.color()));
                            }
                        });
                        if picked.clicked() {
                            list.selected = Some(i);
                        }
                    }
                    if let Some(label) = &list.other {
                        let asked = crate::widgets::Row {
                            title: label,
                            sub: None,
                            selected: false,
                        }
                        .show(ui, |_| {});
                        if asked.clicked() {
                            other = true;
                            chosen = Some(Answer::Confirmed);
                        }
                    }
                    valid = list.selected.is_some();
                }
                ui.add_space(12.0);
                crate::widgets::dialog_footer(ui, |ui| {
                    if let Some(action) = &dialog.action {
                        let kind = if dialog.danger {
                            ButtonKind::Danger
                        } else {
                            ButtonKind::Primary
                        };
                        let primary = ui.add_enabled_ui(valid, |ui| button(ui, kind, action));
                        if primary.inner.clicked() {
                            chosen = Some(Answer::Confirmed);
                        }
                        // Cancel is the demo's ghost button: muted text, no fill, the kit's 18 px of padding.
                        let cancel = egui::Button::new(
                            egui::RichText::new(crate::catalogue::CANCEL)
                                .color(tokens.muted.color())
                                .family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
                        )
                        .frame(false)
                        .min_size(egui::vec2(0.0, 40.0));
                        if !dialog.busy
                            && ui
                                .scope(|ui| {
                                    ui.spacing_mut().button_padding.x = 18.0;
                                    ui.add(cancel)
                                })
                                .inner
                                .clicked()
                        {
                            chosen = Some(Answer::Closed);
                        }
                    } else if button(ui, ButtonKind::Primary, crate::catalogue::CLOSE).clicked() {
                        chosen = Some(Answer::Closed);
                    }
                });
            });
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
        if chosen.is_none() && response.should_close() {
            chosen = Some(Answer::Closed);
        }
        if let Some(answer) = chosen {
            self.answer(answer);
        }
    }

    /// The name field: its caption, the input, and the live error under it. Returns whether Enter was pressed in it.
    fn name_field(
        ui: &mut egui::Ui,
        t: &crate::theme::Tokens,
        field: &mut NameField,
        check: &Result<String, raul_ui_model::dialog::NameError>,
        focus: bool,
    ) -> bool {
        ui.add(egui::Label::new(
            egui::RichText::new(&field.label)
                .family(egui::FontFamily::Name(crate::theme::SEMIBOLD.into())),
        ));
        ui.add_space(4.0);
        let input = crate::widgets::TextField::new(&mut field.value, "")
            .id(name_field_id())
            .char_limit(NAME_MAX)
            .show(ui);
        if focus {
            input.request_focus();
        }
        if let Err(e) = check
            && let Some(text) = e.text(field.named)
        {
            ui.add_space(4.0);
            ui.add(egui::Label::new(
                egui::RichText::new(text).color(t.err.color()),
            ));
        }
        input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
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
    use egui_kittest::kittest::Queryable;

    /// Draws `dialog` in a tall window and checks the footer: it ends at the frame's bottom inset (20), its buttons
    /// reach the right inset (22), the primary one is the rightmost, and no band is left above it.
    fn assert_fits(dialog: Dialog, buttons: &[&str], last_text: &str) {
        let mut dialogs = Dialogs::default();
        dialogs.open(dialog);
        let mut h = Harness::builder()
            .with_size([900.0, 900.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| dialogs.show(ui.ctx(), &crate::theme::DARK));
        h.run();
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
        assert!(top - text.bottom() < 30.0, "empty band above the footer");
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
}
