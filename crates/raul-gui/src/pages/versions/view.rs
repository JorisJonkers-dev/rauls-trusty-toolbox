// SPDX-License-Identifier: GPL-3.0-only
//! What the System page shows, as plain data (`SystemPage.vue`): the bar, the cards of what runs or went wrong, the
//! rows of the load order rules, the Toolbox and the engine, and the folders. The page builds a [`Snapshot`] from
//! its state once a frame (`snapshot.rs`); `slots.rs` draws it and answers with [`Act`]s. Nothing here draws.

use super::Part;
use crate::ui::changelog::Release;
use crate::ui::folder::State as FolderState;
use crate::ui::kv::KvItem;
use crate::ui::notice::Kind as NoticeKind;
use crate::ui::status::Kind as StatusKind;
use crate::ui::types::{IconName, TimeBar};
use raul_ui_model::pages::settings::Key;

/// The tab of the page: the demo's `u` and `f`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    /// The notices, the job cards and the rows of what updates.
    #[default]
    Updates,
    /// Where the game and the storage are.
    Folders,
}

impl Tab {
    /// Every tab, in the bar's order.
    pub const ALL: [Tab; 2] = [Tab::Updates, Tab::Folders];

    /// The id the tab strip keeps (the demo's `u` and `f`).
    pub fn id(self) -> &'static str {
        match self {
            Tab::Updates => "u",
            Tab::Folders => "f",
        }
    }

    /// The tab of an id.
    pub fn of(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }
}

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// Another tab was chosen.
    Tab(Tab),
    /// The check for updates.
    Check,
    /// The main button: Update all, Install, Restart or Try again.
    Primary,
    /// Cancel the Toolbox change that runs.
    Cancel,
    /// The row of a part was pressed: its list opens or closes.
    Open(Part),
    /// The Toolbox's own Update.
    UpdateToolbox,
    /// Go back to the version before.
    GoBack,
    /// The engine's Update.
    UpdateEngine,
    /// The rules' Update.
    UpdateRules,
    /// The engine builds fold or unfold.
    ToggleBuilds,
    /// Make a kept build the one that runs.
    UseBuild(String),
    /// Remove a kept build.
    RemoveBuild(String),
    /// Read the engine and the rules again.
    RetryParts,
    /// A folder's field was left with a path.
    Commit(Key, String),
    /// A folder's Browse.
    Browse(Key),
    /// A folder's open button.
    OpenFolder(Key),
    /// Read the folders again.
    RetryFolders,
}

/// A button in a card, with what a press does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Press {
    /// Its words.
    pub label: String,
    /// What a press does.
    pub act: Act,
    /// It cannot be pressed now.
    pub dis: bool,
}

/// The page bar.
#[derive(Debug, Clone, PartialEq)]
pub struct BarView {
    /// The tab that shows.
    pub tab: Tab,
    /// The kind and the words of the status.
    pub status: (StatusKind, String),
    /// The muted line after the status: when the check was.
    pub note: Option<String>,
    /// The main action: what it does, how it reads.
    pub main: Option<(Act, crate::pages::parts::page_acts::Act)>,
    /// The other actions, in the ⋮ menu.
    pub rest: Vec<(Act, crate::pages::parts::page_acts::Act)>,
}

/// A notice (`UiNotice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeView {
    /// What it is about.
    pub kind: NoticeKind,
    /// The sentence.
    pub text: String,
    /// The line under it.
    pub details: Option<String>,
    /// The icon turns: work goes on.
    pub spin: bool,
    /// The text "Copy details" puts on the clipboard, when the notice offers it.
    pub copy: Option<String>,
    /// The button at its end.
    pub action: Option<Press>,
}

impl NoticeView {
    /// A notice of `kind` that says `text`.
    pub fn new(kind: NoticeKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
            details: None,
            spin: false,
            copy: None,
            action: None,
        }
    }

    /// The line under the sentence.
    #[must_use]
    pub fn details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// The icon turns.
    #[must_use]
    pub fn spin(mut self) -> Self {
        self.spin = true;
        self
    }

    /// The details can be copied.
    #[must_use]
    pub fn copy(mut self, text: impl Into<String>) -> Self {
        self.copy = Some(text.into());
        self
    }

    /// The button at its end.
    #[must_use]
    pub fn action(mut self, press: Press) -> Self {
        self.action = Some(press);
        self
    }
}

/// A job card (`UiJobCard`): a change that runs.
#[derive(Debug, Clone, PartialEq)]
pub struct JobView {
    /// What it does.
    pub title: String,
    /// Its bar.
    pub bar: TimeBar,
    /// The line under the bar.
    pub note: Option<String>,
    /// It can be cancelled.
    pub cancel: bool,
}

/// One card of the top of the Updates tab.
#[derive(Debug, Clone, PartialEq)]
pub enum Card {
    /// A notice.
    Notice(NoticeView),
    /// A job.
    Job(JobView),
}

/// What a row opens to.
#[derive(Debug, Clone, PartialEq)]
pub enum Detail {
    /// Nothing: the part cannot say.
    None,
    /// The rules: what is new, as pairs.
    Rules {
        /// The title of the detail.
        title: String,
        /// The pairs.
        items: Vec<KvItem>,
    },
    /// A part: its releases.
    Notes {
        /// The title over the releases, when it has one.
        title: Option<String>,
        /// The releases.
        releases: Vec<Release>,
    },
}

/// A row of the Updates tab (`UiRow` with `ROW` parts).
#[derive(Debug, Clone, PartialEq)]
pub struct RowView {
    /// The part it is about.
    pub part: Part,
    /// The name.
    pub name: String,
    /// The line under the name.
    pub sub: String,
    /// The icon at its start.
    pub icon: IconName,
    /// The kind and the words of its state.
    pub status: (StatusKind, String),
    /// The warning tag of a development build next to the buttons.
    pub dev: bool,
    /// The Update button.
    pub update: Option<Press>,
    /// The way back.
    pub back: Option<Press>,
    /// Its list is open.
    pub open: bool,
    /// What it opens to.
    pub detail: Detail,
}

/// One kept engine build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildView {
    /// Its version.
    pub version: String,
    /// It is the one that runs.
    pub in_use: bool,
    /// A change to it runs.
    pub changing: bool,
}

/// The engine builds the page keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildsView {
    /// The list shows.
    pub open: bool,
    /// The builds.
    pub builds: Vec<BuildView>,
    /// A press would start nothing: the parts are read or changed.
    pub busy: bool,
}

/// The Updates tab.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatesView {
    /// The notices and job cards, in the demo's order.
    pub cards: Vec<Card>,
    /// The rows: the rules, the Toolbox and the engine.
    pub rows: Vec<RowView>,
    /// The kept builds, when the engine is read.
    pub builds: Option<BuildsView>,
}

/// One folder of the Folders tab (`UiFolder`).
#[derive(Debug, Clone, PartialEq)]
pub struct FolderView {
    /// Its key in the configuration.
    pub key: Key,
    /// Its name.
    pub label: String,
    /// Its path, as typed.
    pub path: String,
    /// How it is.
    pub state: FolderState,
    /// What the state means.
    pub why: Option<String>,
    /// The free room in GB and what the folder needs, for the storage.
    pub space: Option<(f32, f32)>,
}

/// The Folders tab.
#[derive(Debug, Clone, PartialEq)]
pub enum FoldersView {
    /// The configuration is read.
    Reading,
    /// It could not be read: why.
    Failed(String),
    /// The folders.
    Listed(Vec<FolderView>),
}

/// The body of the page.
#[derive(Debug, Clone, PartialEq)]
pub enum Body {
    /// The Updates tab.
    Updates(UpdatesView),
    /// The Folders tab.
    Folders(FoldersView),
}

/// Everything one frame of the page draws.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: Body,
}

/// The step of a change from its fraction, as the demo's four steps: 0 to 3.
pub fn step_of(fraction: Option<f32>) -> usize {
    fraction.map_or(0, |f| {
        let quarter = (f.clamp(0.0, 1.0) * 4.0).floor();
        if quarter >= 3.0 {
            3
        } else if quarter >= 2.0 {
            2
        } else if quarter >= 1.0 {
            1
        } else {
            0
        }
    })
}

/// The bar of a job card: how far it is, or one that moves when that is not known.
pub fn job_bar(fraction: Option<f32>, left: String) -> TimeBar {
    TimeBar {
        pct: fraction.map(|f| f.clamp(0.0, 1.0) * 100.0),
        ind: fraction.is_none(),
        left: Some(left),
        right: fraction.map(|f| format!("{} %", super::whole_percent(f))),
        ..TimeBar::default()
    }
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
        assert_eq!(Tab::default(), Tab::Updates);
    }

    #[test]
    fn a_fraction_is_one_of_four_steps() {
        assert_eq!(step_of(None), 0);
        assert_eq!(step_of(Some(0.1)), 0);
        assert_eq!(step_of(Some(0.25)), 1);
        assert_eq!(step_of(Some(0.41)), 1);
        assert_eq!(step_of(Some(0.6)), 2);
        assert_eq!(step_of(Some(0.9)), 3);
        assert_eq!(step_of(Some(1.0)), 3);
        assert_eq!(step_of(Some(7.0)), 3);
    }

    #[test]
    fn a_job_bar_shows_how_far_it_is_or_moves() {
        let known = job_bar(Some(0.41), "Step 2 of 4".to_owned());
        assert_eq!(known.pct, Some(41.0));
        assert!(!known.ind);
        assert_eq!(known.right.as_deref(), Some("41 %"));
        let unknown = job_bar(None, "Step 1 of 4".to_owned());
        assert_eq!(unknown.pct, None);
        assert!(unknown.ind);
        assert_eq!(unknown.right, None);
    }

    #[test]
    fn a_notice_is_built_up_from_its_parts() {
        let notice = NoticeView::new(NoticeKind::Err, "It stopped")
            .details("Why")
            .copy("Why")
            .spin()
            .action(Press {
                label: "Try again".to_owned(),
                act: Act::Primary,
                dis: false,
            });
        assert_eq!(notice.details.as_deref(), Some("Why"));
        assert_eq!(notice.copy.as_deref(), Some("Why"));
        assert!(notice.spin);
        assert_eq!(notice.action.map(|p| p.act), Some(Act::Primary));
    }
}
