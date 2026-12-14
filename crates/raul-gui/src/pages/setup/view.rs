// SPDX-License-Identifier: GPL-3.0-only
//! What the setup wizard draws, as plain data: the snapshot of one frame and the acts the person can do in it. Pure
//! types; `snapshot.rs` builds them from the page's state and `slots.rs` draws them with the `ui` components.

use crate::pages::folders::FolderView;
use crate::pages::parts::confirm::Confirm;
use crate::pages::parts::nexus_row::{self, NexusView};
use crate::ui::lod_hero::LodState;
use crate::ui::status::Kind as StatusKind;
use raul_ui_model::pages::lod_quality::Preset;
use raul_ui_model::pages::mod_lists::{ListDoc, PlanRow};
use raul_ui_model::pages::settings::Key;
use raul_ui_model::pages::setup::Starting;

/// The wizard of one frame.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// The key of the step, which starts the screen at its top when it changes.
    pub key: String,
    /// The names of the steps in the stepper (without the welcome screen).
    pub steps: Vec<String>,
    /// The step on show, from 0, in the stepper.
    pub cur: usize,
    /// The screen is the welcome screen, or the wizard has not read its settings yet: no stepper.
    pub welcome: bool,
    /// The step on show.
    pub body: Body,
    /// Back and Next.
    pub nav: Option<NavView>,
    /// The confirmation over the screen, when one is asked.
    pub dialog: Option<Confirm>,
}

/// The step on show.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum Body {
    /// The welcome screen.
    Welcome,
    /// The settings are being read.
    Reading,
    /// The settings could not be read: why.
    Unreadable(String),
    /// Where the game is.
    Game(GameView),
    /// Where the Toolbox keeps its files.
    Storage(StorageView),
    /// The engine.
    Engine(EngineView),
    /// Tale of Two Wastelands.
    Ttw(TtwView),
    /// The starting profile.
    Profile(ProfileView),
    /// The mods of the list.
    Mods(Box<ModsView>),
    /// The far view.
    Lod(LodStepView),
    /// What setup made.
    Done(Vec<DoneRow>),
}

/// Back, Skip and Next under the step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavView {
    /// Next can be pressed and goes on; pressed early it says what is missing.
    pub ready: bool,
    /// The step's work goes on: Next is busy.
    pub busy: bool,
    /// Next is greyed out while this is `true`, with the reason as its title; `None` is the plain Next.
    pub hold: Option<(bool, String)>,
    /// Skip is offered.
    pub skip: bool,
    /// The words of Next, when they are not "Next".
    pub label: Option<String>,
}

/// A search bar under a folder: how far it is, and what it says when it ends.
#[derive(Debug, Clone, PartialEq)]
pub struct FindView {
    /// How far the search is (0 to 1) while it runs.
    pub p: Option<f32>,
    /// The places it looks in, in order.
    pub places: Vec<String>,
    /// Where it found the thing.
    pub ok: Option<String>,
    /// What to do when it did not.
    pub fail: String,
}

/// A folder of a step, with its search bar.
#[derive(Debug, Clone, PartialEq)]
pub struct PathView {
    /// The folder.
    pub folder: FolderView,
    /// Its search bar.
    pub find: Option<FindView>,
    /// A line and room above it, for a folder after another.
    pub divided: bool,
}

/// The Game step.
#[derive(Debug, Clone, PartialEq)]
pub struct GameView {
    /// The game folder.
    pub path: PathView,
}

/// The Storage step.
#[derive(Debug, Clone, PartialEq)]
pub struct StorageView {
    /// The storage folder.
    pub folder: FolderView,
    /// The folder has less room than the Toolbox wants.
    pub low: bool,
}

/// The Engine step.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineView {
    /// The row's name.
    pub name: String,
    /// The row's line under its name.
    pub sub: String,
    /// The status of the row, as its lead mark and its words.
    pub status: (StatusKind, String),
    /// The work goes on: the bar moves.
    pub working: bool,
    /// What the work is.
    pub doing: Option<String>,
    /// Try again, with whether it pulses.
    pub retry: Option<(bool, bool)>,
    /// What went wrong.
    pub failed: Option<String>,
    /// Why nothing can start.
    pub unavailable: Option<String>,
}

/// The TTW step.
#[derive(Debug, Clone, PartialEq)]
pub struct TtwView {
    /// The Fallout 3 folder.
    pub fo3: PathView,
    /// The installer file.
    pub file: PathView,
    /// The TTW row's name.
    pub name: String,
    /// The row's line.
    pub sub: String,
    /// Its status.
    pub status: (StatusKind, String),
    /// The Install button: its label and whether it is greyed out and pulses.
    pub install: Option<InstallButton>,
    /// Stop the install that runs.
    pub cancel: bool,
    /// How far the install is, in percent, and what it is doing.
    pub progress: Option<ProgressView>,
    /// The notices under the rows.
    pub notices: Vec<NoticeView>,
}

/// The Install button of the TTW row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallButton {
    /// Its words.
    pub label: String,
    /// It waits for what is missing.
    pub disabled: bool,
    /// It pulses: Next was pressed early.
    pub nudge: bool,
    /// Its icon is the retry arrow.
    pub retry: bool,
}

/// A bar of the work of a step.
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressView {
    /// How far, in percent.
    pub pct: f32,
    /// The stage it is in, with the names of all.
    pub stage: Option<(usize, Vec<String>)>,
    /// The work is done.
    pub done: bool,
    /// The bar does not know how far the work is.
    pub indeterminate: bool,
    /// What the work is doing.
    pub doing: Option<String>,
    /// The bar is red.
    pub err: bool,
}

/// A notice of a step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeView {
    /// What it is.
    pub kind: NoticeKind,
    /// Its words.
    pub text: String,
    /// What lies behind its Details.
    pub details: Option<String>,
}

/// The kind of a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    /// Said for information.
    Info,
    /// Said as an error.
    Err,
}

/// The Profile step.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileView {
    /// The cards.
    pub cards: Vec<CardView>,
    /// The chosen card.
    pub chosen: Starting,
    /// The cards take no press: the list's mods are being put in.
    pub locked: bool,
    /// The notices under the cards.
    pub notices: Vec<NoticeView>,
}

/// One starting-profile card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardView {
    /// Which profile it is.
    pub starting: Starting,
    /// Its name.
    pub title: String,
    /// What it is.
    pub text: String,
    /// The facts at its foot, with the tone of an unmet need.
    pub facts: Vec<(String, bool)>,
}

/// One row of the Mods step's summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CountRow {
    /// What is counted.
    pub name: String,
    /// What it means.
    pub sub: String,
    /// The mark in front.
    pub lead: StatusKind,
    /// The count.
    pub count: usize,
    /// The words at its end, with their mark.
    pub status: Option<(StatusKind, String)>,
}

/// The Mods step.
#[derive(Debug, Clone)]
pub struct ModsView {
    /// The Nexus account.
    pub nexus: NexusView,
    /// The TTW row, when the list needs TTW: whether Next was pressed early.
    pub ttw: Option<TtwNeed>,
    /// The counts of what the list comes to.
    pub counts: Vec<CountRow>,
    /// The Install row.
    pub install: InstallRow,
    /// How far the install is.
    pub progress: Option<ProgressView>,
    /// Notices: what could not be read or put in.
    pub notices: Vec<NoticeView>,
    /// The list is being read.
    pub reading: bool,
    /// The mods of the list with where each stands.
    pub list: Option<(ListDoc, Vec<PlanRow>)>,
    /// Why the list of mods could not be read.
    pub list_unread: Option<String>,
}

/// The TTW row of the Mods step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TtwNeed {
    /// The list's name.
    pub list: String,
    /// Next was pressed early: the row says Required.
    pub required: bool,
}

/// The Install row of the Mods step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallRow {
    /// What the row says.
    pub sub: String,
    /// How many mods are ready to put in.
    pub ready: usize,
    /// Install is pressed now.
    pub busy: bool,
    /// The install can be stopped.
    pub cancel: bool,
    /// Install cannot be pressed, and why.
    pub why: Option<String>,
}

/// The LOD step.
#[derive(Debug, Clone, PartialEq)]
pub struct LodStepView {
    /// Why nothing is built yet: the mods come first.
    pub waits: Option<String>,
    /// The picture of the far view.
    pub state: LodState,
    /// The picture's quality.
    pub q: crate::ui::picture::Quality,
    /// What the hero says under its head.
    pub sub: String,
    /// The quality: the presets, the chosen one, the line about it and whether it can change.
    pub quality: QualityView,
    /// The LOD row.
    pub row: LodRow,
    /// The bar.
    pub progress: Option<ProgressView>,
    /// What went wrong.
    pub failed: Option<NoticeView>,
}

/// The quality of the far view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QualityView {
    /// The presets' names.
    pub presets: Vec<(Preset, String)>,
    /// The chosen one.
    pub chosen: Option<Preset>,
    /// What the quality means.
    pub sub: String,
    /// It can change.
    pub enabled: bool,
}

/// The LOD row of the LOD step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LodRow {
    /// What the row says.
    pub sub: String,
    /// Its mark and words.
    pub status: (StatusKind, String),
    /// The Build button: it pulses when Next was pressed early.
    pub build: Option<BuildButton>,
    /// The build runs and can be stopped.
    pub stop: bool,
}

/// The Build button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildButton {
    /// Build can be pressed.
    pub enabled: bool,
    /// It pulses.
    pub nudge: bool,
}

/// One row of the Done step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoneRow {
    /// The part.
    pub name: String,
    /// Its mark and words.
    pub status: (StatusKind, String),
}

/// What the person did in the wizard this frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Start, on the welcome screen.
    Start,
    /// Back.
    Back,
    /// A finished step of the stepper: back to it, by its place in the stepper.
    Go(usize),
    /// Skip.
    Skip,
    /// Next, which can go on.
    Next,
    /// Next, pressed while the step cannot go on.
    Blocked,
    /// Something in a folder.
    Folder(Key, FolderAct),
    /// Open the TTW site, where the installer file is.
    GetTtwFile,
    /// Make the engine, again.
    SetUpEngine,
    /// Install TTW.
    InstallTtw,
    /// Stop the TTW install.
    StopTtw,
    /// A profile card.
    Profile(Starting),
    /// Something in the Nexus row.
    Nexus(nexus_row::Act),
    /// The answer of the confirmation to remove the key.
    RemoveKey(bool),
    /// Put the list's mods in.
    InstallList,
    /// Stop the install of the list.
    CancelList,
    /// Back to the TTW step, from the Mods step.
    ToTtw,
    /// A mod's page.
    OpenUrl(String),
    /// A mod asks questions: they are answered on the Mods page.
    AnswerOptions,
    /// Read the settings again.
    Retry,
    /// Build the far view.
    Build,
    /// Stop that.
    StopBuild,
    /// A quality.
    Quality(Preset),
}

/// What the person did in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderAct {
    /// The path was typed.
    Commit(String),
    /// Browse.
    Browse,
    /// Find.
    Find,
    /// Open it in the file manager.
    Open,
}
