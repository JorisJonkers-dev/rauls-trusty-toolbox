// SPDX-License-Identifier: GPL-3.0-only
//! What the Settings page shows, as plain data (`SettingsPage.vue`): the bar with its tabs, the folders of General
//! (the game installations and the Toolbox storage), the Nexus Mods account, and the rows of More. The page builds a
//! [`Snapshot`] from its state once a frame (`snapshot.rs`); `slots.rs` draws it and answers with [`Act`]s. Nothing
//! here draws.

use crate::pages::folders::{self, FolderView};
use crate::pages::parts::confirm::{Answer, Confirm};
use crate::pages::parts::nexus_row::{self, NexusView};
use crate::ui::status::Kind as StatusKind;

/// The tab of the page: the demo's `general` and `more`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// Where the games and the Toolbox's files are, and the Nexus account.
    #[default]
    General,
    /// Appearance, updates and the advanced rows.
    More,
}

impl Tab {
    /// Every tab, in the bar's order.
    pub const ALL: [Tab; 2] = [Tab::General, Tab::More];

    /// The id the tab strip keeps (the demo's `general` and `more`).
    pub fn id(self) -> &'static str {
        match self {
            Tab::General => "general",
            Tab::More => "more",
        }
    }

    /// The tab of an id.
    pub fn of(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// The groups of the page, which fold: the keys of their folds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    /// Game installations.
    Games,
    /// Toolbox storage.
    Storage,
    /// Appearance.
    Look,
    /// Updates.
    Updates,
    /// Advanced.
    Advanced,
}

impl Group {
    /// The name its fold is kept under.
    pub fn key(self) -> &'static str {
        match self {
            Group::Games => "games",
            Group::Storage => "storage",
            Group::Look => "appearance",
            Group::Updates => "updates",
            Group::Advanced => "advanced",
        }
    }
}

/// The switches of the display and of the update check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toggle {
    /// Reduce motion.
    Motion,
    /// High contrast.
    Contrast,
    /// Larger text.
    Larger,
    /// Check for updates when System opens.
    AutoCheck,
}

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// Another tab was chosen.
    Tab(Tab),
    /// A group was folded or unfolded: whether it is open now.
    Fold(Group, bool),
    /// Something was done in a game or storage folder.
    Folder(folders::Act),
    /// The open button of the download cache.
    OpenCache,
    /// The Tale of Two Wastelands row's button: show it in Installed.
    ShowTtw,
    /// Start the Tale of Two Wastelands install.
    InstallTtw,
    /// Read the mod list again, to learn whether Tale of Two Wastelands is installed.
    ReadTtw,
    /// Something was done in the Nexus row.
    Nexus(nexus_row::Act),
    /// A switch was set.
    Switch(Toggle, bool),
    /// Read the update check setting again.
    RetryAutoCheck,
    /// Make a bug report.
    BugReport,
    /// Start setup again: the page asks first.
    StartAgain,
    /// The confirmation was answered.
    Answer(Answer),
}

/// What a row button of the Tale of Two Wastelands row does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    /// Nothing.
    None,
    /// Show it in Installed.
    ShowTtw,
    /// Install it.
    InstallTtw,
    /// Read the mod list again.
    ReadTtw,
    /// Read the room of the storage again.
    RetryRoom,
}

/// One row of the folder groups: a folder and the button in its field.
#[derive(Debug, Clone, PartialEq)]
pub struct LocView {
    /// The folder.
    pub folder: FolderView,
    /// The button between Find and Browse.
    pub extra: Extra,
}

/// One group of folders.
#[derive(Debug, Clone, PartialEq)]
pub struct LocGroup {
    /// Which group it is.
    pub group: Group,
    /// Its title.
    pub title: &'static str,
    /// Whether it is open.
    pub open: bool,
    /// Its rows.
    pub rows: Vec<LocView>,
}

/// The folders of General.
#[derive(Debug, Clone, PartialEq)]
pub enum FoldersView {
    /// The configuration is read.
    Reading,
    /// It could not be read: why.
    Failed(String),
    /// The groups.
    Listed(Vec<LocGroup>),
}

/// The General tab.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneralView {
    /// The folders.
    pub folders: FoldersView,
    /// The Nexus Mods account.
    pub nexus: NexusView,
}

/// A row with a switch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchRow {
    /// What the switch does.
    pub toggle: Toggle,
    /// Its name.
    pub name: &'static str,
    /// What the switch is called for assistive technology.
    pub label: &'static str,
    /// The line under the name.
    pub sub: Option<&'static str>,
    /// Whether it is on.
    pub on: bool,
    /// It cannot be set: the answer it needs is not there.
    pub dis: bool,
}

/// An error under the Updates rows: the headline, the plain detail, what the command said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// What went wrong.
    pub what: &'static str,
    /// What is untouched.
    pub detail: &'static str,
    /// What the command said.
    pub said: String,
    /// Whether a Try again is offered.
    pub retry: bool,
}

/// The More tab.
#[derive(Debug, Clone, PartialEq)]
pub struct MoreView {
    /// Appearance: Reduce motion, High contrast and Larger text.
    pub look: Vec<SwitchRow>,
    /// Whether Appearance is open.
    pub look_open: bool,
    /// Updates: the check switch.
    pub update: SwitchRow,
    /// The engine channel: the line under it and whether it is Rolling.
    pub channel: (String, bool),
    /// Whether Updates is open.
    pub updates_open: bool,
    /// What went wrong with the update check setting.
    pub problem: Option<Problem>,
    /// Whether Advanced is open.
    pub advanced_open: bool,
}

/// The body of the page.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// General.
    General(GeneralView),
    /// More.
    More(MoreView),
}

/// The page bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarView {
    /// The tab that shows.
    pub tab: Tab,
    /// The kind and the words of the status.
    pub status: (StatusKind, String),
}

/// Everything one frame of the page draws.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: Body,
    /// The confirmation over the page, when one is asked.
    pub dialog: Option<Confirm>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tabs_map_to_the_demos_ids_and_back() {
        for tab in Tab::ALL {
            assert_eq!(Tab::of(tab.id()), Some(tab));
        }
        assert_eq!(Tab::of("x"), None);
        assert_eq!(Tab::default(), Tab::General);
    }

    #[test]
    fn every_group_keeps_its_fold_under_its_own_name() {
        let keys: Vec<_> = [
            Group::Games,
            Group::Storage,
            Group::Look,
            Group::Updates,
            Group::Advanced,
        ]
        .into_iter()
        .map(Group::key)
        .collect();
        let mut sorted = keys.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), keys.len());
    }
}
