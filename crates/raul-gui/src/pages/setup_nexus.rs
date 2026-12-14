// SPDX-License-Identifier: GPL-3.0-only
//! The Nexus key rows and the path field the setup wizard still draws with the old widgets, until the wizard is
//! ported to the `ui` components (Settings has moved on: it draws the key with `parts::nexus_row`).

use super::PageCx;
use super::shared::{NOT_SAVED, error_block};
use crate::icons::Icon;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Row, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::nexus::{KeyStatus, Op, Source};
use raul_ui_model::pages::settings::{Field, Save};

crate::texts!(TEXTS {
    MARK_NOT_SET = "Not set";
    MARK_SAVING = "Saving";
    MARK_NOT_SAVED = "Not saved";
    MARK_FOUND = "Found";
    NEXUS_REFUSED_ROW = "Nexus refused this key. Replace it, or remove it.";
    NEXUS_OFFLINE_ROW = "No connection to Nexus. The key is kept.";
    LABEL_NEXUS_ACCOUNT = "Account";
    NEXUS_CHECK = "Check";
    NEXUS_CHECKING_SHORT = "Checking…";
    NEXUS_NOT_CHECKED_SHORT = "Not checked";
    NEXUS_PREMIUM = "Premium";
    NEXUS_FREE = "Free";
    NEXUS_NOT_CHECKED = "Not checked yet";
    NEXUS_FROM_ENV = "The NEXUS_API_KEY setting of this computer";
    NEXUS_ENV_HINT = "Change it where it is set";
    NEXUS_IN_FILE = "A private file only you can read";
    NEXUS_NO_KEYRING_HINT = "This computer has no keyring";
    NEXUS_IN_KEYRING = "Your system keyring";
    LABEL_NEXUS_KEPT = "Kept in";
    NEXUS_DOWNLOADS_PREMIUM = "The Toolbox downloads the files of a collection for you.";
    NEXUS_AUTOMATIC = "Automatic";
    NEXUS_BY_HAND = "By hand";
    NEXUS_DOWNLOADS_HAND = "Free accounts download manually. The Toolbox picks the file up.";
    NEXUS_NOT_KNOWN = "Not known yet";
    LABEL_NEXUS_DOWNLOADS = "Downloads";
    NEXUS_REMOVE = "Remove…";
    NEXUS_REPLACE = "Replace";
    NEXUS_OUTSIDE = "Set outside the Toolbox";
    NEXUS_MASK = "••••••••••••••••";
    NEXUS_MASK_NAME = "A key is saved. It is never shown.";
    NEXUS_REMOVE_TITLE = "Remove the Nexus key?";
    NEXUS_REMOVE_BODY = "The Toolbox forgets the key. Files you downloaded stay.";
    NEXUS_REMOVE_ACTION = "Remove key";
});

/// The id of the dialog that asks whether to remove the Nexus key.
pub(super) const NEXUS_REMOVE_DIALOG: &str = "settings-nexus-remove";

/// The rows under the key once there is one: the account and its Check, where the key is kept and what the downloads
/// are. The setup wizard's Mods step draws them.
pub(super) fn nexus_account_rows(
    ui: &mut egui::Ui,
    t: &Tokens,
    status: &KeyStatus,
    busy: bool,
    checking: bool,
    failed: Option<&str>,
    ask: &mut Option<Op>,
) {
    let premium = status.is_premium;
    let user = status.user_name.as_deref();
    // The row says why the account is not known: a failed check, a key Nexus refused, or no connection.
    let sub = failed.or(match status.check.as_deref() {
        Some("refused") => Some(NEXUS_REFUSED_ROW),
        Some("offline") => Some(NEXUS_OFFLINE_ROW),
        _ => None,
    });
    let unchecked =
        failed.is_some() || matches!(status.check.as_deref(), Some("refused" | "offline"));
    Row {
        title: LABEL_NEXUS_ACCOUNT,
        sub,
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        ui.add_enabled_ui(!busy, |ui| {
            if widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Refresh), NEXUS_CHECK)
                .clicked()
            {
                *ask = Some(Op::Checking);
            }
        });
        if checking {
            crate::mark::mark(ui, t, crate::mark::Mark::Working, NEXUS_CHECKING_SHORT);
        } else if unchecked {
            crate::mark::mark(ui, t, crate::mark::Mark::Warning, NEXUS_NOT_CHECKED_SHORT);
        } else if let Some(p) = premium {
            if let Some(name) = user {
                ui.label(RichText::new(name).strong());
            }
            if p {
                widgets::tag_icon(ui, Tone::Ok, Some(Icon::Star), NEXUS_PREMIUM);
            } else {
                widgets::tag(ui, Tone::Info, NEXUS_FREE);
            }
        } else {
            crate::mark::mark(ui, t, crate::mark::Mark::Unset, NEXUS_NOT_CHECKED);
        }
    });
    let (kept, kept_icon, hint) = match status.source {
        Some(Source::Env) => (NEXUS_FROM_ENV, Icon::Lock, NEXUS_ENV_HINT),
        Some(Source::File) => (
            NEXUS_IN_FILE,
            Icon::Key,
            if status.keyring_available {
                ""
            } else {
                NEXUS_NO_KEYRING_HINT
            },
        ),
        _ => (NEXUS_IN_KEYRING, Icon::Key, ""),
    };
    Row {
        title: LABEL_NEXUS_KEPT,
        sub: (!hint.is_empty()).then_some(hint),
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        widgets::tag_icon(ui, Tone::Neutral, Some(kept_icon), kept);
    });
    let (sub, tag_text, tone, icon) = match premium {
        Some(true) => (
            NEXUS_DOWNLOADS_PREMIUM,
            NEXUS_AUTOMATIC,
            Tone::Ok,
            Some(Icon::Bolt),
        ),
        Some(false) => (NEXUS_DOWNLOADS_HAND, NEXUS_BY_HAND, Tone::Info, None),
        None => ("", NEXUS_NOT_KNOWN, Tone::Neutral, None),
    };
    Row {
        title: LABEL_NEXUS_DOWNLOADS,
        sub: (!sub.is_empty()).then_some(sub),
        selected: false,
    }
    .show_named_sub(ui, |ui| {
        widgets::tag_icon(ui, tone, icon, tag_text);
    });
}

/// The saved key in the place of the field, with Replace and Remove…: the mask first, then the two buttons at the
/// end of the row, which is drawn right to left. Returns whether Replace was pressed and whether Remove… was.
pub(super) fn saved_key(ui: &mut egui::Ui, t: &Tokens, outside: bool, busy: bool) -> (bool, bool) {
    let (mut replace, mut remove) = (false, false);
    ui.add_enabled_ui(!outside && !busy, |ui| {
        if widgets::small_button_icon(ui, ButtonKind::Ghost, Some(Icon::Trash), NEXUS_REMOVE)
            .clicked()
        {
            remove = true;
        }
        if widgets::small_button(ui, ButtonKind::Ghost, NEXUS_REPLACE).clicked() {
            replace = true;
        }
    });
    // What is stored is never read, so the field shows a mask and nothing of the key.
    let text = if outside { NEXUS_OUTSIDE } else { NEXUS_MASK };
    nexus_mask(ui, t, text);
    (replace, remove)
}

/// Asks, in a dialog, whether the saved key is to be removed; the answer comes back under [`NEXUS_REMOVE_DIALOG`].
pub(super) fn open_remove(cx: &mut PageCx<'_>) {
    cx.dialogs.open(crate::dialog::Dialog {
        danger: true,
        ..crate::dialog::Dialog::confirm(
            NEXUS_REMOVE_DIALOG,
            NEXUS_REMOVE_TITLE,
            NEXUS_REMOVE_BODY,
            NEXUS_REMOVE_ACTION,
        )
    });
}

/// The mask in the place of a saved key: a dark inset like the field, with nothing of the key.
pub(super) fn nexus_mask(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    let width = 250.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 40.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 12.0, t.sunk.color());
    ui.painter().text(
        egui::pos2(rect.left() + 14.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::monospace(theme::base(ui.ctx())),
        t.text.color(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, NEXUS_MASK_NAME));
}

/// The width of the label column of a form.
pub(crate) const LABEL_WIDTH: f32 = 190.0;

/// The label column of a form in the space `ui` has: [`LABEL_WIDTH`], narrower when the page is (UI-RULES A6).
pub(crate) fn label_width(ui: &egui::Ui) -> f32 {
    let room = ui.available_width();
    if room < 520.0 {
        (room * 0.3).clamp(84.0, LABEL_WIDTH)
    } else {
        LABEL_WIDTH
    }
}

/// One path field (UI-RULES T6): label and hint, the path in monospace, and its mark.
/// Returns true when the field was left with a change to save.
pub(crate) fn path_field(
    ui: &mut egui::Ui,
    t: &Tokens,
    f: &mut Field,
    label: &str,
    hint: &str,
    required: bool,
) -> bool {
    let mut leave = false;
    let label_width = label_width(ui);
    ui.horizontal(|ui| {
        let label_id = ui
            .vertical(|ui| {
                ui.set_width(label_width);
                let id = ui.label(label).id;
                ui.label(
                    RichText::new(hint)
                        .text_style(theme::secondary_style())
                        .color(t.muted.color()),
                );
                id
            })
            .inner;
        let saving = f.save == Save::Saving;
        let response = crate::widgets::TextField::new(&mut f.draft, MARK_NOT_SET)
            .path()
            .width((ui.available_width() - 130.0).max(80.0))
            .enabled(!saving)
            .show(ui)
            .labelled_by(label_id);
        if !f.draft.is_empty() {
            response.clone().on_hover_text(f.draft.clone());
        }
        // Enter also leaves a single-line field, so both save.
        if response.lost_focus() && f.changed() && !saving {
            leave = true;
        }
        match &f.save {
            Save::Saving => crate::mark::mark(ui, t, crate::mark::Mark::Working, MARK_SAVING),
            Save::Refused(_) | Save::Failed(_) => {
                crate::mark::mark(ui, t, crate::mark::Mark::Problem, MARK_NOT_SAVED);
            }
            Save::Idle if f.saved.is_some() => {
                crate::mark::mark(ui, t, crate::mark::Mark::Ok, MARK_FOUND);
            }
            Save::Idle if required => {
                crate::mark::mark(ui, t, crate::mark::Mark::Warning, MARK_NOT_SET);
            }
            Save::Idle => crate::mark::mark(ui, t, crate::mark::Mark::Unset, MARK_NOT_SET),
        }
    });
    ui.horizontal(|ui| {
        ui.add_space(label_width + ui.spacing().item_spacing.x);
        ui.vertical(|ui| {
            if let Save::Refused(why) | Save::Failed(why) = &f.save {
                error_block(ui, t, &NOT_SAVED, Some(why));
            }
        });
    });
    ui.add_space(6.0);
    leave
}
