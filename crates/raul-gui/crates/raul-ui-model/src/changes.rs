// SPDX-License-Identifier: GPL-3.0-only
//! What changed since the current version of a profile (ADR-0025): the changes bar and the View changes dialog read it.
//!
//! A [`Snapshot`] holds what a version keeps of a profile and the Toolbox shows: the mods in load order with their
//! enabled state, whether Tale of Two Wastelands is on, and the LOD settings. [`between`] lists what differs between
//! the current version and the live profile, in the sections the dialog shows. [`Undo`] names the one change a line
//! of the dialog takes back, and [`Snapshot::undo`] takes it back in the live snapshot. Nothing here writes a version:
//! a version is made only when the person saves (ADR-0025).

use crate::mods::ModRow;

/// What a version holds of a profile that the Toolbox shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot {
    /// The mods in load priority order, the first with the highest priority.
    pub mods: Vec<ModRow>,
    /// Whether Tale of Two Wastelands is enabled.
    pub tale: bool,
    /// The LOD settings as (name, value) pairs, in the order the page shows them.
    pub lod: Vec<(String, String)>,
}

/// The sections of the dialog, in the order it shows them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Mods that are in the live profile and not in the version.
    Added,
    /// Mods that are in the version and not in the live profile.
    Removed,
    /// Mods whose enabled state differs.
    Enabled,
    /// Mods that moved in the load order.
    Order,
    /// LOD settings whose value differs.
    Lod,
    /// Whether Tale of Two Wastelands is enabled.
    Tale,
}

impl Kind {
    /// Every section, in the order the dialog shows them.
    pub const ALL: [Kind; 6] = [
        Kind::Added,
        Kind::Removed,
        Kind::Enabled,
        Kind::Order,
        Kind::Lod,
        Kind::Tale,
    ];

    /// The section's title, as the dialog writes it before its count.
    pub const fn title(self) -> &'static str {
        match self {
            Kind::Added => "Mods added",
            Kind::Removed => "Mods removed",
            Kind::Enabled => "Enabled or disabled",
            Kind::Order => "Load order",
            Kind::Lod => "LOD settings",
            Kind::Tale => "Tale of Two Wastelands",
        }
    }
}

/// A change a line of the dialog takes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    /// The enabled state of this mod.
    Enabled(String),
    /// The value of this LOD setting.
    Lod(String),
    /// Whether Tale of Two Wastelands is enabled.
    Tale,
}

/// One change in a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// What changed: a mod, a LOD setting or Tale of Two Wastelands.
    pub name: String,
    /// The value before, when there is one (`disabled`, `#3`, `Balanced`).
    pub from: Option<String>,
    /// The value after, or the word that says what happened (`added`, `removed`).
    pub to: String,
    /// The undo of this change, when the dialog offers one.
    pub undo: Option<Undo>,
}

/// A section of the dialog and its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Which section it is.
    pub kind: Kind,
    /// Its lines, in the order the changes were found.
    pub lines: Vec<Line>,
}

/// Everything that differs between the current version and the live profile, by section. Sections with no change
/// are left out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Changes {
    sections: Vec<Section>,
}

impl Changes {
    /// The sections that have changes, in the dialog's order.
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    /// Whether nothing differs, so the bar goes away.
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// How many changes there are in all.
    pub fn len(&self) -> usize {
        self.sections.iter().map(|s| s.lines.len()).sum()
    }
}

/// The changes from `current` (the version) to `now` (the live profile).
pub fn between(current: &Snapshot, now: &Snapshot) -> Changes {
    let mut by_kind: Vec<Section> = Vec::new();
    let mut push = |kind: Kind, line: Line| match by_kind.iter_mut().find(|s| s.kind == kind) {
        Some(section) => section.lines.push(line),
        None => by_kind.push(Section {
            kind,
            lines: vec![line],
        }),
    };

    for m in &now.mods {
        match current.mods.iter().find(|c| c.name == m.name) {
            None => push(
                Kind::Added,
                Line {
                    name: m.name.clone(),
                    from: None,
                    to: "added".to_owned(),
                    undo: None,
                },
            ),
            Some(c) if c.enabled != m.enabled => push(
                Kind::Enabled,
                Line {
                    name: m.name.clone(),
                    from: Some(word(c.enabled).to_owned()),
                    to: word(m.enabled).to_owned(),
                    undo: Some(Undo::Enabled(m.name.clone())),
                },
            ),
            Some(_) => {}
        }
    }

    for c in &current.mods {
        if !now.mods.iter().any(|m| m.name == c.name) {
            push(
                Kind::Removed,
                Line {
                    name: c.name.clone(),
                    from: None,
                    to: "removed".to_owned(),
                    undo: None,
                },
            );
        }
    }

    for (name, from, to) in moved(current, now) {
        push(
            Kind::Order,
            Line {
                name,
                from: Some(format!("#{from}")),
                to: format!("#{to}"),
                undo: None,
            },
        );
    }

    for (name, value) in &now.lod {
        if let Some((_, before)) = current.lod.iter().find(|(n, _)| n == name)
            && before != value
        {
            push(
                Kind::Lod,
                Line {
                    name: name.clone(),
                    from: Some(before.clone()),
                    to: value.clone(),
                    undo: Some(Undo::Lod(name.clone())),
                },
            );
        }
    }

    if current.tale != now.tale {
        push(
            Kind::Tale,
            Line {
                name: Kind::Tale.title().to_owned(),
                from: Some(word(current.tale).to_owned()),
                to: word(now.tale).to_owned(),
                undo: Some(Undo::Tale),
            },
        );
    }

    Changes {
        sections: Kind::ALL
            .into_iter()
            .filter_map(|k| by_kind.iter().find(|s| s.kind == k).cloned())
            .collect(),
    }
}

impl Snapshot {
    /// Takes one change back: the value `undo` names is put back to what `current` holds. Only the changes the dialog
    /// offers an undo for are handled; a name that is not in both snapshots is left alone.
    pub fn undo(&mut self, current: &Snapshot, undo: &Undo) {
        match undo {
            Undo::Enabled(name) => {
                let before = current.mods.iter().find(|m| &m.name == name);
                if let (Some(before), Some(now)) =
                    (before, self.mods.iter_mut().find(|m| &m.name == name))
                {
                    now.enabled = before.enabled;
                }
            }
            Undo::Lod(name) => {
                let before = current.lod.iter().find(|(n, _)| n == name);
                if let (Some((_, value)), Some((_, now))) = (
                    before,
                    self.lod.iter_mut().find(|(n, _)| n == name),
                ) {
                    now.clone_from(value);
                }
            }
            Undo::Tale => self.tale = current.tale,
        }
    }
}

/// The mods that moved in the load order: each as its name, its 1-based place in the version and its 1-based place
/// in the live profile. Mods that keep their relative order (the longest run of them) do not count, so moving one
/// mod is one line. Mods that are added or removed are not compared here.
fn moved(current: &Snapshot, now: &Snapshot) -> Vec<(String, usize, usize)> {
    let place = |list: &[ModRow], name: &str| list.iter().position(|m| m.name == name);
    // The mods both hold, in the version's order and in the live order.
    let in_version: Vec<&str> = current
        .mods
        .iter()
        .map(|m| m.name.as_str())
        .filter(|n| place(&now.mods, n).is_some())
        .collect();
    let in_live: Vec<&str> = now
        .mods
        .iter()
        .map(|m| m.name.as_str())
        .filter(|n| place(&current.mods, n).is_some())
        .collect();
    // Along the version's order, the live rank of each shared mod: the longest increasing run kept in place.
    let ranks: Vec<usize> = in_version
        .iter()
        .map(|n| in_live.iter().position(|x| x == n).unwrap_or(usize::MAX))
        .collect();
    let kept = longest_increasing(&ranks);
    in_version
        .iter()
        .enumerate()
        .filter(|(i, _)| !kept.contains(i))
        .filter_map(|(_, name)| {
            let from = place(&current.mods, name)? + 1;
            let to = place(&now.mods, name)? + 1;
            Some(((*name).to_owned(), from, to))
        })
        .collect()
}

/// The indices of one longest strictly increasing run of `values`.
fn longest_increasing(values: &[usize]) -> Vec<usize> {
    let n = values.len();
    let mut len = vec![1_usize; n];
    let mut prev = vec![usize::MAX; n];
    for i in 0..n {
        for j in 0..i {
            if values[j] < values[i] && len[j] + 1 > len[i] {
                len[i] = len[j] + 1;
                prev[i] = j;
            }
        }
    }
    let Some(mut at) = (0..n).max_by_key(|&i| (len[i], std::cmp::Reverse(i))) else {
        return Vec::new();
    };
    let mut run = vec![at];
    while prev[at] != usize::MAX {
        at = prev[at];
        run.push(at);
    }
    run
}

fn word(on: bool) -> &'static str {
    if on { "enabled" } else { "disabled" }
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

    fn snap(mods: &[(&str, bool)]) -> Snapshot {
        Snapshot {
            mods: mods.iter().map(|(n, e)| row(n, *e)).collect(),
            tale: false,
            lod: vec![("Quality".to_owned(), "Balanced".to_owned())],
        }
    }

    #[test]
    fn nothing_changed_is_empty() {
        let a = snap(&[("A", true), ("B", false)]);
        let c = between(&a, &a.clone());
        assert!(c.is_empty());
        assert_eq!(c.len(), 0);
        assert!(c.sections().is_empty());
    }

    #[test]
    fn a_switched_mod_is_enabled_or_disabled_with_its_undo() {
        let before = snap(&[("A", false)]);
        let now = snap(&[("A", true)]);
        let c = between(&before, &now);
        assert_eq!(c.sections().len(), 1);
        let s = &c.sections()[0];
        assert_eq!(s.kind, Kind::Enabled);
        assert_eq!(
            s.lines,
            vec![Line {
                name: "A".to_owned(),
                from: Some("disabled".to_owned()),
                to: "enabled".to_owned(),
                undo: Some(Undo::Enabled("A".to_owned())),
            }]
        );
    }

    #[test]
    fn added_and_removed_mods_have_no_undo() {
        let before = snap(&[("A", true), ("Gone", true)]);
        let now = snap(&[("A", true), ("New", true)]);
        let c = between(&before, &now);
        let kinds: Vec<Kind> = c.sections().iter().map(|s| s.kind).collect();
        assert_eq!(kinds, vec![Kind::Added, Kind::Removed]);
        assert_eq!(c.sections()[0].lines[0].to, "added");
        assert_eq!(c.sections()[1].lines[0].to, "removed");
        assert!(c.sections().iter().all(|s| s.lines[0].undo.is_none()));
    }

    #[test]
    fn a_moved_mod_is_one_load_order_line_with_its_places() {
        let before = snap(&[("A", true), ("B", true), ("C", true)]);
        let now = snap(&[("B", true), ("C", true), ("A", true)]);
        let c = between(&before, &now);
        let s = &c.sections()[0];
        assert_eq!(s.kind, Kind::Order);
        assert_eq!(s.lines.len(), 1);
        assert_eq!(s.lines[0].name, "A");
        assert_eq!(s.lines[0].from.as_deref(), Some("#1"));
        assert_eq!(s.lines[0].to, "#3");
    }

    #[test]
    fn a_lod_setting_and_tale_of_two_wastelands_have_their_sections() {
        let before = snap(&[]);
        let mut now = snap(&[]);
        now.lod = vec![("Quality".to_owned(), "High".to_owned())];
        now.tale = true;
        let c = between(&before, &now);
        let kinds: Vec<Kind> = c.sections().iter().map(|s| s.kind).collect();
        assert_eq!(kinds, vec![Kind::Lod, Kind::Tale]);
        assert_eq!(c.sections()[0].lines[0].from.as_deref(), Some("Balanced"));
        assert_eq!(c.sections()[0].lines[0].to, "High");
        assert_eq!(c.sections()[1].lines[0].name, "Tale of Two Wastelands");
        assert_eq!(c.sections()[1].lines[0].from.as_deref(), Some("disabled"));
        assert_eq!(c.sections()[1].lines[0].to, "enabled");
        assert_eq!(c.len(), 2);
    }

    #[test]
    fn sections_follow_the_dialog_order() {
        let before = snap(&[("A", false), ("B", true)]);
        let mut now = snap(&[("B", true), ("A", true), ("New", true)]);
        now.tale = true;
        now.lod = vec![("Quality".to_owned(), "Far".to_owned())];
        let kinds: Vec<Kind> = between(&before, &now)
            .sections()
            .iter()
            .map(|s| s.kind)
            .collect();
        assert_eq!(
            kinds,
            vec![Kind::Added, Kind::Enabled, Kind::Order, Kind::Lod, Kind::Tale]
        );
    }

    #[test]
    fn undo_puts_one_change_back_and_leaves_the_rest() {
        let before = snap(&[("A", false), ("B", false)]);
        let mut now = snap(&[("A", true), ("B", true)]);
        now.tale = true;
        now.lod = vec![("Quality".to_owned(), "High".to_owned())];
        now.undo(&before, &Undo::Enabled("A".to_owned()));
        now.undo(&before, &Undo::Tale);
        now.undo(&before, &Undo::Lod("Quality".to_owned()));
        let c = between(&before, &now);
        assert_eq!(c.len(), 1);
        assert_eq!(c.sections()[0].lines[0].name, "B");
        assert!(!now.mods[0].enabled);
        assert!(!now.tale);
    }

    #[test]
    fn undo_of_a_name_the_version_lacks_is_a_no_op() {
        let before = snap(&[]);
        let mut now = snap(&[("New", true)]);
        now.undo(&before, &Undo::Enabled("New".to_owned()));
        now.undo(&before, &Undo::Lod("Nope".to_owned()));
        assert!(now.mods[0].enabled);
        assert_eq!(now.lod, before.lod);
    }

    #[test]
    fn the_longest_run_stays_and_only_the_rest_moves() {
        assert_eq!(longest_increasing(&[]), Vec::<usize>::new());
        assert_eq!(longest_increasing(&[0, 1, 2]), vec![2, 1, 0]);
        assert_eq!(longest_increasing(&[2, 0, 1]), vec![2, 1]);
    }
}
