// SPDX-License-Identifier: GPL-3.0-only
//! The groups of the Mods page: which mods sit in which group, the sections the page draws for a search and a
//! filter, the group menu and the drag and drop rules (F-MODS-02, F-MODS-06, F-MODS-09, F-MODS-12).
//!
//! Group names, their order and their members are shared by every profile (F-PROF-04). Which mods are on and
//! their load order are per profile, so the model never stores them: every question takes the profile's
//! [`ModRow`]s as input and a change of the enabled set is returned for the caller to apply.
//!
//! Mods that are in no group fall into the implicit [`UNGROUPED`] bucket, which always comes last, cannot be
//! renamed or deleted and is not stored.

use crate::dialog::{NameError, validate_name};
use crate::mods::ModRow;

/// The implicit bucket of mods that are in no group.
pub const UNGROUPED: &str = "Ungrouped";
/// Menu item: rename a group (not offered for [`UNGROUPED`]).
pub const MENU_RENAME: &str = "Rename…";
/// Menu item: move a group one place up.
pub const MENU_MOVE_UP: &str = "Move up";
/// Menu item: move a group one place down.
pub const MENU_MOVE_DOWN: &str = "Move down";
/// Menu item: delete a group (not offered for [`UNGROUPED`]).
pub const MENU_DELETE: &str = "Delete group…";
/// Tooltip of [`MENU_DELETE`].
pub const MENU_DELETE_HINT: &str = "Its mods move to Ungrouped";
/// The button that opens the new-group dialog.
pub const NEW_GROUP_BUTTON: &str = "New group";
/// Title of the new-group dialog.
pub const NEW_GROUP_TITLE: &str = "New group";
/// The OK button of the new-group dialog.
pub const NEW_GROUP_OK: &str = "Create group";
/// Title of the rename dialog.
pub const RENAME_TITLE: &str = "Rename group";
/// The OK button of the rename dialog.
pub const RENAME_OK: &str = "Rename";
/// The OK button of the delete confirmation.
pub const DELETE_OK: &str = "Delete group";
/// Body of the delete confirmation.
pub const DELETE_BODY: &str = "Its mods move to Ungrouped. Nothing is uninstalled.";
/// Text of an empty group.
pub const EMPTY_GROUP: &str =
    "Empty group. Drag mods here, or use Move to group in a mod’s details.";
/// Text of an empty [`UNGROUPED`] bucket.
pub const EMPTY_UNGROUPED: &str = "Mods without a group land here.";
/// Text when a search or filter matches no mod (without the quoted query).
pub const NO_MATCH: &str = "No mods match";
/// The button next to [`NO_MATCH`].
pub const CLEAR_FILTERS: &str = "Clear filters";

/// Title of the delete confirmation for a group.
#[must_use]
pub fn delete_title(group: &str) -> String {
    format!("Delete the group “{group}”?")
}

/// The “no mods match” line: with the query in quotes when there is one.
#[must_use]
pub fn no_match_text(query: &str) -> String {
    if query.is_empty() {
        format!("{NO_MATCH}.")
    } else {
        format!("{NO_MATCH} “{query}”.")
    }
}

/// Which mods the page lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Every mod.
    #[default]
    All,
    /// The mods that are on.
    On,
    /// The mods that are off.
    Off,
    /// The mods the caller marks as needing attention (for example a missing master).
    Attention,
}

/// The on state of the members of a section, for the group switch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tri {
    /// Every member is on.
    On,
    /// No member is on.
    Off,
    /// Some members are on and some off.
    Mixed,
}

/// One group: a name, the mods in it and whether it is unfolded. Shared by every profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// The group's name, unique ignoring case.
    pub name: String,
    /// The names of its mods, in the order of the group.
    pub members: Vec<String>,
    /// Whether the group is unfolded.
    pub open: bool,
}

/// What the page draws for one group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The group's name ([`UNGROUPED`] for the bucket).
    pub title: String,
    /// Whether this is the implicit bucket (no rename, no delete).
    pub ungrouped: bool,
    /// The count as the page shows it, the number of members (the switch beside it says how many are on); it counts every
    /// member, not only the visible ones.
    pub count: String,
    /// The group switch: `None` when the group has no mods (no switch is drawn).
    pub toggle: Option<Tri>,
    /// Whether the group is drawn unfolded (a search or filter unfolds every group).
    pub open: bool,
    /// The mods to draw, in load order.
    pub rows: Vec<ModRow>,
    /// The text of an empty group, when it has no mods at all.
    pub empty_text: Option<&'static str>,
}

/// The refusals of a group operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupError {
    /// The name is not acceptable.
    Name(NameError),
    /// There is no group of this name.
    Unknown,
    /// [`UNGROUPED`] cannot be renamed or deleted.
    Ungrouped,
}

/// The ordered groups, with the implicit [`UNGROUPED`] bucket after them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Groups {
    list: Vec<Group>,
}

impl Groups {
    /// The groups from stored data, in order.
    #[must_use]
    pub const fn new(list: Vec<Group>) -> Self {
        Self { list }
    }

    /// The groups in order, without the implicit bucket.
    #[must_use]
    pub fn list(&self) -> &[Group] {
        &self.list
    }

    fn index(&self, name: &str) -> Option<usize> {
        self.list.iter().position(|g| g.name == name)
    }

    fn names(&self) -> Vec<&str> {
        self.list.iter().map(|g| g.name.as_str()).collect()
    }

    /// The name of the group a mod is in, or `None` for [`UNGROUPED`].
    #[must_use]
    pub fn group_of(&self, mod_name: &str) -> Option<&str> {
        self.list
            .iter()
            .find(|g| g.members.iter().any(|m| m == mod_name))
            .map(|g| g.name.as_str())
    }

    /// The sections to draw: the groups in order, then [`UNGROUPED`]. Rows are in load order. A search (case
    /// insensitive, on the mod name) or a filter other than `All` hides the sections without a match and
    /// unfolds the rest; without them every group shows, empty ones too.
    pub fn sections(
        &self,
        rows: &[ModRow],
        filter: Filter,
        query: &str,
        attention: impl Fn(&ModRow) -> bool,
    ) -> Vec<Section> {
        let needle = query.to_lowercase();
        let filtered = !needle.is_empty() || filter != Filter::All;
        let matches = |row: &ModRow| {
            (needle.is_empty() || row.name.to_lowercase().contains(&needle))
                && match filter {
                    Filter::All => true,
                    Filter::On => row.enabled,
                    Filter::Off => !row.enabled,
                    Filter::Attention => attention(row),
                }
        };
        let build = |title: &str, ungrouped: bool, open: bool, members: Vec<&ModRow>| {
            let on = members.iter().filter(|r| r.enabled).count();
            let toggle = if members.is_empty() {
                None
            } else if on == members.len() {
                Some(Tri::On)
            } else if on == 0 {
                Some(Tri::Off)
            } else {
                Some(Tri::Mixed)
            };
            let empty_text = members.is_empty().then_some(if ungrouped {
                EMPTY_UNGROUPED
            } else {
                EMPTY_GROUP
            });
            Section {
                title: title.to_owned(),
                ungrouped,
                count: members.len().to_string(),
                toggle,
                open: open || filtered,
                rows: members
                    .iter()
                    .filter(|r| matches(r))
                    .map(|r| (*r).clone())
                    .collect(),
                empty_text,
            }
        };
        let mut out: Vec<Section> = self
            .list
            .iter()
            .map(|g| {
                let members = rows
                    .iter()
                    .filter(|r| g.members.contains(&r.name))
                    .collect();
                build(&g.name, false, g.open, members)
            })
            .collect();
        let loose = rows
            .iter()
            .filter(|r| self.group_of(&r.name).is_none())
            .collect();
        out.push(build(UNGROUPED, true, true, loose));
        if filtered {
            out.retain(|s| !s.rows.is_empty());
        }
        out
    }

    /// Creates a group before [`UNGROUPED`] (at the end of the list), unfolded.
    ///
    /// # Errors
    /// [`GroupError::Name`] when the name is empty, too long or taken (ignoring case, [`UNGROUPED`] included).
    pub fn create(&mut self, name: &str) -> Result<String, GroupError> {
        let mut taken = self.names();
        taken.push(UNGROUPED);
        let name = validate_name(name, &taken, None).map_err(GroupError::Name)?;
        self.list.push(Group {
            name: name.clone(),
            members: Vec::new(),
            open: true,
        });
        Ok(name)
    }

    /// Renames a group, keeping its place and members.
    ///
    /// # Errors
    /// [`GroupError::Ungrouped`] for the bucket, [`GroupError::Unknown`] for a missing group and
    /// [`GroupError::Name`] for an unacceptable name.
    pub fn rename(&mut self, from: &str, to: &str) -> Result<String, GroupError> {
        if from == UNGROUPED {
            return Err(GroupError::Ungrouped);
        }
        let at = self.index(from).ok_or(GroupError::Unknown)?;
        let mut taken = self.names();
        taken.push(UNGROUPED);
        let name = validate_name(to, &taken, Some(from)).map_err(GroupError::Name)?;
        self.list[at].name.clone_from(&name);
        Ok(name)
    }

    /// Deletes a group; its mods fall into [`UNGROUPED`].
    ///
    /// # Errors
    /// [`GroupError::Ungrouped`] for the bucket and [`GroupError::Unknown`] for a missing group.
    pub fn delete(&mut self, name: &str) -> Result<(), GroupError> {
        if name == UNGROUPED {
            return Err(GroupError::Ungrouped);
        }
        let at = self.index(name).ok_or(GroupError::Unknown)?;
        self.list.remove(at);
        Ok(())
    }

    /// Folds or unfolds a group. [`UNGROUPED`] has no stored state and is ignored.
    ///
    /// # Errors
    /// [`GroupError::Unknown`] for a missing group.
    pub fn set_open(&mut self, name: &str, open: bool) -> Result<(), GroupError> {
        if name == UNGROUPED {
            return Ok(());
        }
        let at = self.index(name).ok_or(GroupError::Unknown)?;
        self.list[at].open = open;
        Ok(())
    }

    /// Moves a group one place up (`delta` -1) or down (1), as the menu and Alt+Up and Alt+Down do. Returns
    /// whether it moved; the first group cannot go up and the last cannot go down.
    ///
    /// # Errors
    /// [`GroupError::Ungrouped`] for the bucket and [`GroupError::Unknown`] for a missing group.
    pub fn move_group(&mut self, name: &str, delta: i8) -> Result<bool, GroupError> {
        if name == UNGROUPED {
            return Err(GroupError::Ungrouped);
        }
        let at = self.index(name).ok_or(GroupError::Unknown)?;
        let to = if delta < 0 {
            at.checked_sub(1)
        } else {
            Some(at + 1).filter(|t| *t < self.list.len())
        };
        let Some(to) = to else { return Ok(false) };
        self.list.swap(at, to);
        Ok(true)
    }

    /// Puts the group `name` at place `to` among the groups (0 is the first), the groups between shifting by one.
    /// Returns whether the order changed.
    ///
    /// # Errors
    /// [`GroupError::Ungrouped`] for the bucket and [`GroupError::Unknown`] for a missing group.
    pub fn move_group_to(&mut self, name: &str, to: usize) -> Result<bool, GroupError> {
        if name == UNGROUPED {
            return Err(GroupError::Ungrouped);
        }
        let at = self.index(name).ok_or(GroupError::Unknown)?;
        let to = to.min(self.list.len() - 1);
        if at == to {
            return Ok(false);
        }
        let group = self.list.remove(at);
        self.list.insert(to, group);
        Ok(true)
    }

    /// Drops a mod into a group at `index` among its members (past the end means last), taking it out of the
    /// group it was in. Dropping into [`UNGROUPED`] only removes it from its group.
    ///
    /// # Errors
    /// [`GroupError::Unknown`] when the target group is missing.
    pub fn move_member(
        &mut self,
        mod_name: &str,
        to_group: &str,
        index: usize,
    ) -> Result<(), GroupError> {
        let target = if to_group == UNGROUPED {
            None
        } else {
            Some(self.index(to_group).ok_or(GroupError::Unknown)?)
        };
        for g in &mut self.list {
            g.members.retain(|m| m != mod_name);
        }
        if let Some(at) = target {
            let members = &mut self.list[at].members;
            members.insert(index.min(members.len()), mod_name.to_owned());
        }
        Ok(())
    }

    /// The enabled changes the group switch makes: if every mod of the group is on they all go off, otherwise
    /// they all go on. Only the mods that change are returned, as the mod name and its new state; the caller
    /// applies them to the profile.
    #[must_use]
    pub fn toggle_group(&self, rows: &[ModRow], group: &str) -> Vec<(String, bool)> {
        let members: Vec<&ModRow> = if group == UNGROUPED {
            rows.iter()
                .filter(|r| self.group_of(&r.name).is_none())
                .collect()
        } else {
            self.index(group).map_or_else(Vec::new, |at| {
                rows.iter()
                    .filter(|r| self.list[at].members.contains(&r.name))
                    .collect()
            })
        };
        let on = !members.iter().all(|r| r.enabled);
        members
            .into_iter()
            .filter(|r| r.enabled != on)
            .map(|r| (r.name.clone(), on))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, enabled: bool) -> ModRow {
        ModRow {
            name: name.to_owned(),
            enabled,
        }
    }

    fn group(name: &str, members: &[&str], open: bool) -> Group {
        Group {
            name: name.to_owned(),
            members: members.iter().map(|m| (*m).to_owned()).collect(),
            open,
        }
    }

    fn rows() -> Vec<ModRow> {
        vec![
            row("YUP", true),
            row("NVAC", false),
            row("Ojo Bueno", true),
            row("WRP", true),
            row("FCO", false),
        ]
    }

    fn groups() -> Groups {
        Groups::new(vec![
            group("Fixes", &["YUP", "NVAC", "WRP"], true),
            group("Textures", &["Ojo Bueno"], false),
            group("Spare", &[], true),
        ])
    }

    fn names(s: &Section) -> Vec<&str> {
        s.rows.iter().map(|r| r.name.as_str()).collect()
    }

    fn none(_: &ModRow) -> bool {
        false
    }

    #[test]
    fn sections_count_and_tri_state() {
        let s = groups().sections(&rows(), Filter::All, "", none);
        assert_eq!(s.len(), 4);
        assert_eq!(s[0].count, "3");
        assert_eq!(s[0].toggle, Some(Tri::Mixed));
        assert_eq!(names(&s[0]), ["YUP", "NVAC", "WRP"]);
        assert_eq!(s[1].toggle, Some(Tri::On));
        assert!(!s[1].open);
        assert_eq!(s[2].toggle, None);
        assert_eq!(s[2].count, "0");
        assert_eq!(s[2].empty_text, Some(EMPTY_GROUP));
        assert_eq!(s[3].title, UNGROUPED);
        assert!(s[3].ungrouped);
        assert_eq!(s[3].toggle, Some(Tri::Off));
        assert_eq!(names(&s[3]), ["FCO"]);
    }

    #[test]
    fn filters_on_off_attention() {
        let g = groups();
        let on = g.sections(&rows(), Filter::On, "", none);
        assert_eq!(
            on.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(),
            ["Fixes", "Textures"]
        );
        assert_eq!(names(&on[0]), ["YUP", "WRP"]);
        assert_eq!(on[0].count, "3");
        assert!(on[1].open);
        let off = g.sections(&rows(), Filter::Off, "", none);
        assert_eq!(names(&off[0]), ["NVAC"]);
        assert_eq!(names(&off[1]), ["FCO"]);
        let att = g.sections(&rows(), Filter::Attention, "", |r| r.name == "WRP");
        assert_eq!(att.len(), 1);
        assert_eq!(names(&att[0]), ["WRP"]);
    }

    #[test]
    fn search_is_case_insensitive_on_the_name() {
        let s = groups().sections(&rows(), Filter::All, "oJO", none);
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].title, "Textures");
        assert!(s[0].open);
        assert!(
            groups()
                .sections(&rows(), Filter::All, "zzz", none)
                .is_empty()
        );
    }

    #[test]
    fn empty_groups_show_only_without_search_or_filter() {
        let g = groups();
        assert!(
            g.sections(&rows(), Filter::All, "", none)
                .iter()
                .any(|s| s.title == "Spare")
        );
        assert!(
            !g.sections(&rows(), Filter::On, "", none)
                .iter()
                .any(|s| s.title == "Spare")
        );
        assert!(
            !g.sections(&rows(), Filter::All, "y", none)
                .iter()
                .any(|s| s.title == "Spare")
        );
        let empty = Groups::default().sections(&[], Filter::All, "", none);
        assert_eq!(empty[0].empty_text, Some(EMPTY_UNGROUPED));
    }

    #[test]
    fn create_validates_and_goes_before_ungrouped() {
        let mut g = groups();
        assert_eq!(g.create("  Fixes2 "), Ok("Fixes2".to_owned()));
        assert_eq!(g.list().last().map(|x| x.name.as_str()), Some("Fixes2"));
        assert_eq!(
            g.create("fixes"),
            Err(GroupError::Name(NameError::Duplicate))
        );
        assert_eq!(
            g.create("UNGROUPED"),
            Err(GroupError::Name(NameError::Duplicate))
        );
        assert_eq!(g.create("  "), Err(GroupError::Name(NameError::Empty)));
        assert_eq!(
            g.rename("Fixes", "textures"),
            Err(GroupError::Name(NameError::Duplicate))
        );
        assert_eq!(g.rename("Fixes", "FIXES"), Ok("FIXES".to_owned()));
        assert_eq!(g.rename(UNGROUPED, "x"), Err(GroupError::Ungrouped));
    }

    #[test]
    fn delete_moves_members_to_ungrouped() {
        let mut g = groups();
        assert_eq!(g.delete("Fixes"), Ok(()));
        let s = g.sections(&rows(), Filter::All, "", none);
        assert_eq!(s.last().map(names), Some(vec!["YUP", "NVAC", "WRP", "FCO"]));
        assert_eq!(g.delete(UNGROUPED), Err(GroupError::Ungrouped));
        assert_eq!(g.delete("Nope"), Err(GroupError::Unknown));
    }

    #[test]
    fn move_member_sets_group_and_order() {
        let mut g = groups();
        assert_eq!(g.move_member("FCO", "Fixes", 1), Ok(()));
        assert_eq!(g.list()[0].members, ["YUP", "FCO", "NVAC", "WRP"]);
        assert_eq!(g.move_member("YUP", "Textures", 99), Ok(()));
        assert_eq!(g.list()[1].members, ["Ojo Bueno", "YUP"]);
        assert_eq!(g.group_of("YUP"), Some("Textures"));
        assert_eq!(g.move_member("WRP", UNGROUPED, 0), Ok(()));
        assert_eq!(g.group_of("WRP"), None);
        assert_eq!(g.move_member("WRP", "Nope", 0), Err(GroupError::Unknown));
        assert_eq!(g.move_group("Spare", -1), Ok(true));
        assert_eq!(g.move_group("Fixes", -1), Ok(false));
        assert_eq!(g.set_open("Fixes", false), Ok(()));
        assert!(!g.list()[0].open);
    }

    #[test]
    fn toggle_group_turns_all_on_or_all_off() {
        let g = groups();
        let mut changes = g.toggle_group(&rows(), "Fixes");
        changes.sort();
        assert_eq!(changes, [("NVAC".to_owned(), true)]);
        let all_on = [row("YUP", true), row("NVAC", true), row("WRP", true)];
        let mut off = g.toggle_group(&all_on, "Fixes");
        off.sort();
        assert_eq!(
            off,
            [
                ("NVAC".to_owned(), false),
                ("WRP".to_owned(), false),
                ("YUP".to_owned(), false)
            ]
        );
        assert_eq!(
            g.toggle_group(&rows(), UNGROUPED),
            [("FCO".to_owned(), true)]
        );
        assert!(g.toggle_group(&rows(), "Spare").is_empty());
    }

    #[test]
    fn a_group_moves_to_a_place_and_the_ones_between_shift() {
        let g = |n: &str| Group {
            name: n.to_owned(),
            members: vec![],
            open: true,
        };
        let mut groups = Groups::new(vec![g("A"), g("B"), g("C")]);
        assert_eq!(groups.move_group_to("A", 2), Ok(true));
        let names = |gs: &Groups| gs.list().iter().map(|g| g.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&groups), ["B", "C", "A"]);
        assert_eq!(groups.move_group_to("A", 99), Ok(false), "already last");
        assert_eq!(groups.move_group_to("A", 0), Ok(true));
        assert_eq!(names(&groups), ["A", "B", "C"]);
        assert_eq!(groups.move_group_to("B", 1), Ok(false), "on itself");
        assert_eq!(groups.move_group_to("Z", 0), Err(GroupError::Unknown));
        assert_eq!(
            groups.move_group_to(UNGROUPED, 0),
            Err(GroupError::Ungrouped)
        );
    }
}
