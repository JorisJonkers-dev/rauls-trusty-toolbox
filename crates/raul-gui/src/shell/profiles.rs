// SPDX-License-Identifier: GPL-3.0-only
//! The profiles of the window: the profile menu under the top bar's chip, its dialogs and what their answers do in
//! the window and in the Instance.

use super::App;
use crate::catalogue as msg;
use crate::dialog::{Answer, Dialog, NameField};
use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};
use crate::widgets;
use eframe::egui::{self, Color32, RichText, Stroke};
use raul_ui_model::dialog::Named;
use raul_ui_model::job::JobState;
use raul_ui_model::profiles::{DUPLICATE_PROFILE_BODY, MenuItem, Profile, ProfileAction, Profiles};
use std::path::Path;

pub(super) const PROFILE_NEW: &str = "profile-new";
pub(super) const PROFILE_DUPLICATE: &str = "profile-duplicate";
pub(super) const PROFILE_RENAME: &str = "profile-rename";
pub(super) const PROFILE_DELETE: &str = "profile-delete";

impl App {
    /// The profile menu under `anchor` (a profile chip): the profiles with the active one checked, then New,
    /// Duplicate, Rename and Delete.
    /// Switching calls [`Profiles::switch`] with no toast; the other four open their dialog.
    pub(super) fn profile_menu(&mut self, anchor: &egui::Response) {
        let t = self.tokens;
        let busy = self
            .jobs
            .table()
            .jobs()
            .iter()
            .any(|j| matches!(j.state, JobState::Running));
        let items = self.menu_items(busy);
        let mut chosen = None;
        egui::Popup::menu(anchor)
            .align(egui::RectAlign::BOTTOM_START)
            .width(250.0)
            .gap(6.0)
            .frame(
                // `.menu`: `raise2` with a deep shadow and a faint edge.
                egui::Frame::new()
                    .fill(t.raise2.color())
                    .stroke(Stroke::new(
                        1.0,
                        if theme::display(&anchor.ctx).high_contrast {
                            t.line.color()
                        } else {
                            // The menu is `raise2`, like the rows of a card behind it: a faint edge keeps it apart.
                            Color32::from_white_alpha(18)
                        },
                    ))
                    .corner_radius(14)
                    .inner_margin(egui::Margin::same(6))
                    .shadow(egui::Shadow {
                        offset: [0, 14],
                        blur: 40,
                        spread: 0,
                        color: Color32::from_black_alpha(153),
                    }),
            )
            .show(|ui| {
                ui.set_width(238.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                menu_head(ui, &t, msg::PROFILES);
                let mut after_profiles = false;
                for item in &items {
                    if !after_profiles && !matches!(item.action, ProfileAction::Switch(_)) {
                        after_profiles = true;
                        // `.sepm`: a hairline with 6 above and below and 8 in from each side.
                        ui.add_space(6.0);
                        let (rect, _) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 1.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().rect_filled(
                            rect.shrink2(egui::vec2(8.0, 0.0)),
                            0.0,
                            t.line.color(),
                        );
                        ui.add_space(6.0);
                    }
                    if menu_row(ui, &t, item).clicked() {
                        chosen = Some(item.action.clone());
                    }
                }
            });
        match chosen {
            // A switch shows no toast: the demo has none for it.
            Some(ProfileAction::Switch(id)) => {
                self.profiles.switch(&id);
            }
            Some(ProfileAction::New) => self.open_new_profile(),
            Some(ProfileAction::Duplicate) => {
                let name = self.profiles.active().name.clone();
                self.dialogs.open(self.name_dialog(
                    PROFILE_DUPLICATE,
                    &format!("Duplicate “{name}”"),
                    DUPLICATE_PROFILE_BODY,
                    "Duplicate",
                    format!("{name} copy"),
                    None,
                ));
            }
            Some(ProfileAction::Rename) => {
                let name = self.profiles.active().name.clone();
                self.dialogs.open(self.name_dialog(
                    PROFILE_RENAME,
                    "Rename profile",
                    "",
                    "Rename",
                    name.clone(),
                    Some(name),
                ));
            }
            Some(ProfileAction::Delete) => {
                let (title, body, action) = self.profiles.delete_confirm_text();
                self.dialogs
                    .open(Dialog::confirm(PROFILE_DELETE, title, body, action).danger());
            }
            None => {}
        }
    }

    /// The rows of the profile menu. A profile carries the "not tested" note only when the setup it holds passed no
    /// stability test: the active Profile's record against the setup the Mods page shares, and another Profile's own
    /// record, which is what the shell knows of it.
    pub(super) fn menu_items(&self, busy: bool) -> Vec<MenuItem> {
        let active = self.profiles.active().id.as_str();
        let live = self.shell.stability.as_ref();
        let setup = self
            .shell
            .mod_setup
            .as_ref()
            .map(raul_core::stability::signature);
        let stored = &self.per_profile;
        let untested = |id: &str| -> bool {
            if id == active {
                return match (live, &setup) {
                    (Some(record), Some(signature)) => !record.is_known_stable(signature),
                    // The Mods page has not shared this Profile's setup yet: a passing test is all the shell knows.
                    (Some(record), None) => record.last_stable().is_none(),
                    (None, _) => true,
                };
            }
            stored
                .get(id)
                .is_none_or(|data| data.stability.last_stable().is_none())
        };
        self.profiles.menu(busy, untested)
    }

    /// A name dialog for a profile, checked against the profiles' names.
    pub(super) fn name_dialog(
        &self,
        id: &'static str,
        title: &str,
        body: &str,
        action: &str,
        value: String,
        current: Option<String>,
    ) -> Dialog {
        let field = NameField {
            label: "Name".to_owned(),
            value,
            existing: self
                .profiles
                .list()
                .iter()
                .map(|p| p.name.clone())
                .collect(),
            current,
            named: Named::Profile,
        };
        Dialog::name(
            id,
            title,
            Some(body).filter(|b| !b.is_empty()),
            action,
            field,
        )
    }

    /// Makes every profile of the window a profile of the Instance, when the Instance is there and the window's
    /// profiles or the Instance changed since the last check (the start-up included). A profile the Instance lacks
    /// is made; one that cannot be made is a toast, and the check is not repeated until the list changes.
    pub(super) fn back_profiles(&mut self) {
        let Some(root) = self.shell.instance.clone() else {
            return;
        };
        let names: Vec<String> = self
            .profiles
            .list()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        if self
            .backed
            .as_ref()
            .is_some_and(|(r, n)| *r == root && *n == names)
        {
            return;
        }
        for (name, why) in raul_ui_service::profile_backing::ensure_all(Path::new(&root), &names) {
            self.shell.toast(format!("{name} could not be made: {why}"));
        }
        self.backed = Some((root, names));
    }

    /// Runs `change` against the Instance the window shows, with a toast for its refusal. Nothing when no Instance
    /// is shown: the profile is then made when one is.
    pub(super) fn in_instance(&mut self, change: impl FnOnce(&Path) -> Result<(), String>) {
        let Some(root) = self.shell.instance.clone() else {
            return;
        };
        if let Err(why) = change(Path::new(&root)) {
            self.shell.toast(why);
        }
    }

    /// Acts on the answers of the profile dialogs. Each change is made in the Instance too; only a failure and a
    /// removal say so in a toast, as the demo does.
    pub(super) fn profile_answers(&mut self) {
        use raul_ui_service::profile_backing as backing;
        if let Some(name) = self.dialogs.take_name(PROFILE_NEW) {
            let id = fresh_profile_id(&self.profiles);
            if self.profiles.create(&name, id).is_ok() {
                let made = name.clone();
                self.in_instance(|root| backing::ensure(root, &made));
            }
        }
        if let Some(name) = self.dialogs.take_name(PROFILE_DUPLICATE) {
            let id = fresh_profile_id(&self.profiles);
            let from = self.profiles.active().id.clone();
            let from_name = self.profiles.active().name.clone();
            if self.profiles.duplicate(&name, id.clone()).is_ok() {
                self.copied = Some((id, from));
                let made = name.clone();
                self.in_instance(|root| backing::copy(root, &from_name, &made));
            }
        }
        if let Some(name) = self.dialogs.take_name(PROFILE_RENAME) {
            let old = self.profiles.active().name.clone();
            if self.profiles.rename(&name).is_ok() {
                let new = name.clone();
                self.in_instance(|root| backing::rename(root, &old, &new));
            }
        }
        if self.dialogs.take_answer(PROFILE_DELETE) == Some(Answer::Confirmed) {
            let gone = self.profiles.active().name.clone();
            if let Some(toast) = self.profiles.delete_active() {
                self.shell.toast(toast);
                let next = self.profiles.active().name.clone();
                self.in_instance(|root| backing::delete(root, &gone, Some(&next)));
            }
        }
        for id in [PROFILE_NEW, PROFILE_DUPLICATE, PROFILE_RENAME] {
            let _ = self.dialogs.take_answer(id);
        }
    }

    /// Gives the active profile the name the setup wizard chose, in the window and in the Instance the wizard made. The
    /// wizard names that Instance itself, since the window may not have looked it up yet.
    pub(super) fn apply_wizard_name(&mut self, profile: &str) {
        let Some((instance, name)) = self.shell.rename_profile.take() else {
            return;
        };
        if name == profile || self.profiles.rename(&name).is_err() {
            return;
        }
        if let Err(why) =
            raul_ui_service::profile_backing::rename(Path::new(&instance), profile, &name)
        {
            self.shell.toast(why);
        }
    }

    /// Keeps [`ShellState`]'s names of the active profile current, and the wizard's name with it.
    pub(super) fn sync_active_profile(&mut self) {
        let profile = self.profiles.active().name.clone();
        self.shell.active_profile.clone_from(&profile);
        self.shell.profile_names = self
            .profiles
            .list()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        self.apply_wizard_name(&profile);
    }
}

/// An id no profile has yet.
pub(super) fn fresh_profile_id(profiles: &Profiles) -> String {
    let mut n = profiles.list().len();
    loop {
        let id = format!("profile-{n}");
        if profiles.get(&id).is_none() {
            return id;
        }
        n += 1;
    }
}

/// The profiles a session starts with: the one setup makes, in memory only.
pub(super) fn default_profiles() -> Profiles {
    Profiles::new(
        vec![Profile {
            id: "default".to_owned(),
            name: msg::DEFAULT_PROFILE.to_owned(),
            copied_from: None,
        }],
        "default".to_owned(),
    )
}

/// One row of the profile menu: a check at the left for the active profile, the label, and the muted note at the
/// right. A row that is not offered (disabled) is dimmed and explains itself.
pub(super) fn menu_row(ui: &mut egui::Ui, t: &Tokens, item: &MenuItem) -> egui::Response {
    let base = theme::base(ui.ctx());
    let offered = !item.disabled;
    let colour = if item.danger {
        t.err
    } else if offered || item.checked {
        t.text
    } else {
        t.muted
    };
    let label = ui.painter().layout_no_wrap(
        item.label.clone(),
        egui::FontId::proportional(base),
        colour.color(),
    );
    let note = item.note.map(|n| {
        ui.painter().layout_no_wrap(
            n.to_owned(),
            egui::FontId::proportional(base * 16.0 / 14.0 * 0.8),
            t.muted.color(),
        )
    });
    let width = ui.available_width();
    let sense = if offered {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 38.0), sense);
    let response = widgets::hand(response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, offered, item.checked, &item.label)
    });
    if offered && (response.hovered() || response.has_focus()) {
        ui.painter().rect_filled(rect, 10.0, t.sel.color());
    }
    let p = ui.painter();
    let at = egui::Rect::from_center_size(
        egui::pos2(rect.left() + 20.0, rect.center().y),
        egui::vec2(16.0, 16.0),
    );
    if item.checked {
        // The demo's `check` at 16 in the accent: the active profile.
        icons::paint(p, at, Icon::Check, t.accent.color());
    } else {
        widgets::action_icon(p, at, &item.action, colour.color());
    }
    p.galley(
        egui::pos2(rect.left() + 38.0, rect.center().y - label.size().y / 2.0),
        label,
        colour.color(),
    );
    if let Some(note) = note {
        p.galley(
            egui::pos2(
                rect.right() - 12.0 - note.size().x,
                rect.center().y - note.size().y / 2.0,
            ),
            note,
            t.muted.color(),
        );
    }
    response
}

/// A heading in a menu (`.mh`): small uppercase bold muted text, 8 above, 4 below and 12 in from the left.
pub(super) fn menu_head(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        ui.label(
            RichText::new(text.to_uppercase())
                .size(theme::base(ui.ctx()) * 16.0 / 14.0 * 0.74)
                .family(egui::FontFamily::Name(theme::SEMIBOLD.into()))
                .color(t.muted.color())
                .extra_letter_spacing(0.9),
        );
    });
    ui.add_space(4.0);
}
