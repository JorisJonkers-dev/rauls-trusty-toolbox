// SPDX-License-Identifier: GPL-3.0-only
//! The profiles of the window: the profile menu under the top bar's chip, its dialogs and what their answers do in
//! the window and in the Instance.

use super::App;
use crate::catalogue as msg;
use crate::dialog::{Answer, Dialog, NameField};
use crate::ui::menu::{Align, Menu};
use crate::ui::types::{IconName, MenuItem as UiItem};
use eframe::egui;
use raul_ui_model::dialog::Named;
use raul_ui_model::job::JobState;
use raul_ui_model::profiles::{DUPLICATE_PROFILE_BODY, MenuItem, Profile, ProfileAction, Profiles};
use std::path::Path;

pub(super) const PROFILE_NEW: &str = "profile-new";
pub(super) const PROFILE_DUPLICATE: &str = "profile-duplicate";
pub(super) const PROFILE_RENAME: &str = "profile-rename";
pub(super) const PROFILE_DELETE: &str = "profile-delete";

impl App {
    /// The profile menu under the top bar's chip (`UiMenu`, the demo's profile menu): the profiles with the active one
    /// checked, then New, Duplicate, Rename and Delete.
    /// Switching calls [`Profiles::switch`] with no toast; the other four open their dialog.
    pub(super) fn profile_menu(&mut self, ui: &mut egui::Ui) {
        let busy = self
            .jobs
            .table()
            .jobs()
            .iter()
            .any(|j| matches!(j.state, JobState::Running));
        let rows = self.menu_items(busy);
        let (items, actions) = menu_rows(&rows);
        let out = Menu::new(msg::PROFILES, &items)
            .anchor(self.profile_anchor)
            .align(Align::Left)
            .show(ui);
        let chosen = out.pick.and_then(|i| actions.get(i).cloned().flatten());
        if out.pick.is_some() || out.close.is_some() {
            self.profile_anchor = None;
        }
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

/// The profile menu as `UiMenu` takes it: a heading, the profiles (the active one checked, the radio of the demo's
/// menu), a separator, then the four actions; and what each line does, in the same order (`None` for the heading and the
/// separator). A line that is not offered is dimmed and explains itself by its note.
pub(super) fn menu_rows(rows: &[MenuItem]) -> (Vec<UiItem>, Vec<Option<ProfileAction>>) {
    let mut items = vec![UiItem::head(msg::PROFILES)];
    let mut actions = vec![None];
    let mut after_profiles = false;
    for row in rows {
        let profile = matches!(row.action, ProfileAction::Switch(_));
        if !after_profiles && !profile {
            after_profiles = true;
            items.push(UiItem::sep());
            actions.push(None);
        }
        let mut item = UiItem::item(row.label.clone())
            .dis(row.disabled)
            .danger(row.danger);
        item = if row.checked {
            item.icon(IconName::Check).cur(true)
        } else {
            item.icon(crate::widgets::action_icon_of(&row.action))
        };
        if profile {
            item = item.cur(row.checked);
        }
        if let Some(note) = row.note {
            item = item.note(note);
        }
        items.push(item);
        actions.push(Some(row.action.clone()));
    }
    (items, actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> Profiles {
        let mut profiles = default_profiles();
        profiles
            .create("Hardcore", "hardcore".to_owned())
            .expect("a new name");
        profiles.switch("default");
        profiles
    }

    #[test]
    fn the_menu_is_a_heading_the_profiles_a_separator_then_the_four_actions() {
        let rows = two().menu(false, |id| id == "hardcore");
        let (items, actions) = menu_rows(&rows);
        assert_eq!(items.len(), actions.len());
        assert_eq!(items[0].head.as_deref(), Some(msg::PROFILES));
        assert_eq!(actions[0], None);
        assert!(items[3].sep, "a separator after the two profiles");
        assert_eq!(actions[3], None);
        let labels: Vec<&str> = items.iter().filter_map(|i| i.label.as_deref()).collect();
        assert_eq!(labels.len(), 6);
        assert_eq!(&labels[..2], ["Default", "Hardcore"]);
        assert!(labels[2].starts_with("New profile"));
        assert!(matches!(actions[1], Some(ProfileAction::Switch(ref id)) if id == "default"));
        assert!(matches!(actions[4], Some(ProfileAction::New)));
        assert!(matches!(actions.last(), Some(Some(ProfileAction::Delete))));
    }

    #[test]
    fn the_active_profile_is_the_chosen_radio_and_a_note_says_what_is_not_tested() {
        let rows = two().menu(false, |id| id == "hardcore");
        let (items, _) = menu_rows(&rows);
        assert_eq!(items[1].cur, Some(true));
        assert_eq!(items[1].icon, Some(IconName::Check));
        assert_eq!(items[2].cur, Some(false));
        assert_eq!(items[2].icon, Some(IconName::User));
        assert_eq!(items[2].note.as_deref(), Some("not tested"));
        assert_eq!(items[1].note, None);
        // The four actions are plain items with the icon of what they do, and Delete is red.
        assert_eq!(items[4].cur, None);
        assert_eq!(items[4].icon, Some(IconName::Plus));
        assert!(items.last().is_some_and(|delete| delete.danger));
    }

    #[test]
    fn another_profile_cannot_be_switched_to_while_a_job_runs() {
        let rows = two().menu(true, |_| false);
        let (items, _) = menu_rows(&rows);
        assert!(!items[1].dis, "the active profile stays");
        assert!(items[2].dis, "the other one waits for the job");
    }
}
