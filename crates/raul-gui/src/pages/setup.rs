// SPDX-License-Identifier: GPL-3.0-only
//! The setup wizard on the shell (UI-RULES P2, G3, G5), as the demo draws it: eight steps (Welcome, Game, Storage,
//! Engine, TTW, Profile, LOD, Done), the step bar under the top bar, the step's card, and Back and Next in the action
//! bar. The step and what was skipped are kept in the state file, so the wizard resumes where it was left. Nothing
//! changes in a game folder.
//!
//! What the steps really do: Game and Storage save the folders with `raul config set` (Browse opens the system dialog,
//! see [`crate::picker`]); Engine makes the Instance; TTW runs the real `raul ttw` install on that Instance, with its
//! progress and Cancel; Profile puts the Mods of the chosen Mod list that are in the downloads folder into the
//! Instance and says how many still need a download; LOD sets the real texture-size setting the build uses and builds.

use super::home::{Mark, mark};
use super::lod::{FarState, hero, step_text};
use super::mod_lists::{self as collections, Event, PlanView, RowMarks};
use super::setup_nexus::{
    NEXUS_REMOVE_DIALOG, nexus_account_rows, open_remove, path_field, saved_key,
};
use super::setup_view::{self, Card};
use super::shared::{
    Pending, Visits, WAITING, available, config_answer, error_block, failure_of, read_config,
    settle, share_config, start, start_then,
};
use super::ttw::{phase_words, report_of};
use super::{Fixture, Page, PageCx, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Dialog, PickList, PickOutcome, PickRow};
use crate::icons::Icon;
use crate::layout;
use crate::picker::{Ask, Reply};
use crate::stepper;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind};
use eframe::egui::{self, RichText};
use raul_core::detect::Game;
use raul_ui_model::dialog::{NAME_MAX, NameError, Named};
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobId, JobState};
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::lod::{
    Estimate, Progress as LodProgress, estimate_command, generate_command, parse_estimate,
    read_result, size_words,
};
use raul_ui_model::pages::lod_quality::{PRESETS, Preset, preset_commands, preset_of};
use raul_ui_model::pages::lod_settings::{parse as parse_settings, show_command};
use raul_ui_model::pages::mod_lists::{
    self as lists_model, Counts, Install, ListDoc, Overlay, Plan, PlanRow, Row, Where,
};
use raul_ui_model::pages::mods::{list_command, parse_list};
use raul_ui_model::pages::nexus::{self, KeyStatus, Op, Source};
use raul_ui_model::pages::settings::{Answer, Command, Config, Fetch, Field, Key, Save};
use raul_ui_model::pages::setup::{
    Choice, Existing, FIRST_PROFILE, Far, GB, GameInfo, InstanceStep, ListPlan, Missing, NEEDED_GB,
    PackageSearch, Progress, Starting, State, Step, TtwRun, detect_command, detect_folder_command,
    init_and_profile_command, init_and_profile_commands, list_preview_command, parse_detect,
    parse_game_info, parse_list_plan, suggest_storage, target_command,
};
use raul_ui_model::pages::ttw::{
    DEFAULT_NEEDED_BYTES, Progress as TtwProgress, free_bytes_of, install_command, space_command,
    usual_folders,
};
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;
use raul_ui_service::collection_install::install_missing;
use raul_ui_service::mod_facts;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

crate::texts!(TEXTS {
    STATE_STEP = "step {n} of {total}";
    BACK = "Back";
    NEXT = "Next";
    START = "Start";
    NEXT_NO_TTW = "Next without TTW";
    FINISH = "Go to Home";
    RAIL_WELCOME = "Welcome";
    RAIL_GAME = "Game";
    RAIL_STORAGE = "Storage";
    RAIL_ENGINE = "Engine";
    RAIL_TTW = "TTW";
    RAIL_PROFILE = "Profile";
    RAIL_MODS = "Mods";
    RAIL_LOD = "LOD";
    RAIL_DONE = "Done";
    WELCOME_TITLE = "Let's get New Vegas ready.";
    WELCOME_LEAD = "A few steps: find the game, install the engine, pick a starting setup. Nothing in your game folder changes.";
    WELCOME_TIME = "About 5 minutes, plus the LOD build if you want it now.";
    TITLE_GAME = "Find Fallout: New Vegas";
    TITLE_STORAGE = "Toolbox storage";
    TITLE_ENGINE = "Install the engine";
    TITLE_TTW = "Tale of Two Wastelands";
    TITLE_MODS = "Mods";
    MODS_ABOUT = "Raul gets the mods of {list} and installs them in order. With a Premium Nexus key it downloads for you.";
    MODS_READING = "Reading the list…";
    MODS_INSTALLING = "The Mods are being put in.";
    MODS_TILE_PRESENT = "Present";
    MODS_TILE_READY = "Ready to install";
    MODS_TILE_DOWNLOAD = "To download";
    MODS_TILE_HELD = "Needs a choice";
    MODS_INSTALL = "Install {n} mods…";
    MODS_INSTALL_NONE = "Install";
    MODS_INSTALL_NONE_YET = "No downloaded files to install yet";
    MODS_TTW_FIRST = "Install TTW first";
    MODS_INSTALLING_HOVER = "The mods are being installed.";
    MODS_LIST_UNREAD = "The list of Mods could not be read: {why}";
    MODS_SKIP = "Skip for now";
    MODS_CANCEL = "Cancel";
    MODS_WAIT = "Next waits until the Mods are in, or Skip for now.";
    MODS_UNREAD_WAIT = "The list of Mods could not be read. Skip for now, or try again.";
    NEXT_TO_GO = "Next: {n} mods missing";
    LOD_WAITS_TITLE = "Later: finish the mods first";
    LOD_WAITS_BODY = "LOD is built from your mods. {n} mods still to install. You can build it from the LOD page.";
    LOD_WAITS_UNREAD = "LOD is built from your mods. The list of Mods could not be read. You can build it from the LOD page.";
    NEXUS_LABEL = "Nexus key";
    NEXUS_HINT_NEW = "Checks your account. Premium downloads automatically. Without it you download manually.";
    NEXUS_HINT_SAVED = "A key is saved. It is never shown.";
    NEXUS_PASTE = "Paste your key";
    NEXUS_SAVE = "Save";
    NEXUS_GET = "Get your key";
    NEXUS_CANCEL = "Cancel";
    NEXUS_SAVING = "Saving…";
    SUB_TTW = "Plays Fallout 3 inside New Vegas. You can install it later from Installed.";
    TITLE_PROFILE = "Pick a starting profile";
    SUB_PROFILE = "A profile is a whole setup: mods, load order, settings and LOD. Switch any time from the top bar.";
    TITLE_LOD = "First LOD";
    SUB_LOD = "LOD is what you see in the distance. Build it now, or later from the LOD page.";
    TAG_OPTIONAL = "Optional";
    ROW_GAME = "Fallout: New Vegas";
    ROW_STORAGE = "Storage folder";
    ROW_SPACE = "Space";
    ROW_ENGINE = "Engine";
    ROW_FALLOUT3 = "Fallout 3";
    ROW_PACKAGE = "TTW installer file";
    NO_FOLDER = "No folder yet";
    NO_FILE = "No file yet";
    LOOKING_IN = "Looking for copies on your drives…";
    LABEL_GAME = "Game folder";
    HINT_GAME = "Holds FalloutNV.exe";
    LABEL_STORAGE = "Storage folder";
    HINT_STORAGE = "Where the Toolbox keeps its files";
    LABEL_FALLOUT3 = "Fallout 3 folder";
    HINT_FALLOUT3 = "Needed for TTW";
    LABEL_PACKAGE = "TTW installer file";
    HINT_PACKAGE = "The package from taleoftwowastelands.com";
    BROWSE = "Browse…";
    FIND = "Find";
    DIALOG_GAME = "Pick the Fallout: New Vegas folder";
    DIALOG_STORAGE = "Pick the Toolbox storage folder";
    DIALOG_FALLOUT3 = "Pick the Fallout 3 folder";
    DIALOG_PACKAGE = "Pick the TTW installer file";
    NO_DIALOG = "No file dialog can open here. Type the path instead.";
    ST_LOOKING = "Looking…";
    ST_SAVING = "Saving…";
    ST_FOUND = "Found";
    ST_NOT_CHECKED = "Not checked";
    ST_NOT_FOUND = "Not found";
    ST_WRONG = "No game in this folder";
    ST_ENGINE_READY = "Installed";
    ST_ENGINE_NOT = "Not installed";
    ST_ENGINE_WORKING = "Working";
    ST_ENGINE_FAILED = "Install failed";
    ST_FREE = "{n} GB free";
    ST_FREE_UNKNOWN = "Free space unknown";
    ST_READING = "Reading";
    ST_BUILT = "Built";
    ST_NOT_BUILT = "Not built";
    ST_ADDED = "Installed";
    ST_NOT_ADDED = "Not installed";
    BAN_NOT_FOUND = "Fallout: New Vegas was not found";
    BAN_WRONG = "That folder has no FalloutNV.exe";
    BAN_FIND_BODY = "Pick the folder that holds FalloutNV.exe, usually in your Steam or GOG library.";
    FIND_WAITING = "Find is not in this build yet. Pick the folder instead.";
    FIND_RUNNING = "Find is already running.";
    SPACE_NEEDED = "About 30 GB for mods, LOD and TTW";
    BAN_LOW = "Low on space";
    BAN_LOW_BODY = "You can go on; TTW and a High LOD may not fit.";
    PICK_ANOTHER_DRIVE = "Pick another drive";
    STORAGE_NOTE = "Mods live here, never in the game folder.";
    ENGINE_SUB = "Runs the game · script extenders built in · no download";
    SET_UP_ENGINE = "Install engine";
    TRY_AGAIN = "Try again";
    INITIALISING = "Making the Instance in the storage folder";
    TARGETING = "Pointing the Instance at the built-in engine";
    SET_UP_WAITING = "This build cannot set up from the window yet.";
    TTW_SKIP = "Skip for now";
    TTW_ADD = "Install TTW";
    TTW_ADD_INSTEAD = "Install TTW instead";
    TTW_CANCEL = "Cancel";
    TTW_INSTALLING = "TTW is being installed.";
    TTW_TRY_AGAIN = "Try TTW again";
    BAN_TTW_ADDED = "TTW installed";
    BAN_TTW_ADDED_VERSION = "TTW {v} installed";
    BAN_TTW_ADDED_BODY = "It shows in Installed, pinned at the top.";
    BAN_TTW_SKIPPED = "Skipped";
    BAN_TTW_SKIPPED_BODY = "Home keeps TTW as an optional row. Install it any time.";
    BAN_TTW_SPACE = "Not enough space for TTW";
    BAN_TTW_SPACE_BODY = "TTW requires {need} GB; the storage folder has {free} GB free. Skip it, or install it later from Installed.";
    TTW_STOPPED = "Stopped. Nothing was installed; Install TTW starts again where it stopped.";
    PROFILE_EMPTY_ABOUT = "Every mod off. Build your own setup.";
    PROFILE_EMPTY_FACTS = "0 mods on";
    PROFILE_BEAUTIFUL_ABOUT = "The bundled Beautiful list: TTW with new textures, lighting, flora and a generated LOD.";
    PROFILE_READING = "Reading the list…";
    PROFILE_NEEDS_TTW = "Requires TTW";
    PROFILE_ADD_TTW_LATER = "install it later";
    PROFILE_NAME_TAKEN = "A profile with this name is there already.";
    PROFILE_TOO_LONG = "The name is too long. A profile name holds up to {n} characters.";
    PROFILE_KEEP_ABOUT = "The profile you have: its Mods, load order and name stay as they are.";
    LATER = "Later";
    BUILD_NOW = "Build now";
    BUILD_NOW_INSTEAD = "Build now instead";
    STOP = "Stop";
    LOD_LATER = "Later · shows as Not built";
    LOD_NOT_BUILT = "The far view was not built.";
    BUILD_WAITING = "This build cannot build the far view from the window yet.";
    SECTION_QUALITY = "Quality";
    QUALITY_UNKNOWN = "The quality is read once the Instance is.";
    QUALITY_READ_FAILED = "The quality could not be read. It is read again the next time this step opens.";
    QUALITY_CUSTOM = "Your own texture sizes; pick a preset to replace them.";
    INFO_FAILED = "The version could not be read.";
    ESTIMATE_NONE = "No estimate yet";
    ESTIMATE_HOVER = "What the LOD plan expects for the terrain; the objects and trees add to it.";
    DONE_TITLE = "You're set.";
    DONE_LEAD = "Press Play any time. Raul checks your setup first.";
    ROW_DONE_GAME = "Fallout: New Vegas";
    ROW_DONE_STORAGE = "Toolbox storage";
    ROW_DONE_TTW = "Tale of Two Wastelands";
    ROW_DONE_PROFILE = "Profile";
    ROW_DONE_LOD = "LOD";
    ST_ENGINE_BUILT_IN = "Built in";
    ST_ENGINE_FROM_SOURCE = "Built from source";
    READING = "Reading the settings";
    RETRY = "Try again";
    NO_STORAGE_YET = "There is no storage folder yet; go back to the Storage step.";
});

crate::errors!(ERRORS {
    SET_UP_FAILED = (
        "The Instance was not set up",
        "Your game folder did not change."
    );
    LOD_FAILED = (
        "The far view was not built",
        "Nothing in your game folder changed. You can build it later from the LOD page."
    );
    UNREADABLE = (
        "The settings could not be read",
        "Nothing changed. The detail below says why."
    );
    TTW_FAILED = (
        "TTW was not installed",
        "Nothing in your game folders changed. The detail below says why."
    );
    LIST_FAILED = (
        "The Mod list was not put in",
        "Nothing in your game folder changed. Pick Empty to go on, or try again."
    );
    QUALITY_FAILED = (
        "The quality was not changed",
        "The LOD keeps the settings it had."
    );
});

/// What the LOD settings say about quality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Quality {
    /// Not read yet.
    #[default]
    Unknown,
    /// The person's own texture sizes, which no preset stands for.
    Custom,
    /// The sizes of this preset.
    Is(Preset),
}

impl Quality {
    fn of(preset: Option<Preset>) -> Quality {
        preset.map_or(Quality::Custom, Quality::Is)
    }
}

/// Whether the Find of a row can be pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Finder {
    /// It can.
    On,
    /// It cannot; what its hover says, when there is something to say.
    Off(Option<&'static str>),
}

/// The wizard's own state beside [`State`]: what only the window knows.
// The flags are separate because each is set by its own read or step, and none can stand for another.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Default)]
struct Extras {
    /// The folders whose path is typed instead of picked, because no dialog can open.
    typed: Vec<Key>,
    /// The game folder `raul detect --folder` was asked about last, so it is read once per folder.
    info_for: Option<String>,
    /// The preset the settings stand for.
    preset: Quality,
    /// What `raul lod estimate` expects, once read.
    estimate: Option<Estimate>,
    /// The commands of a preset still to run, one after the other.
    queue: VecDeque<Command>,
    /// The preset being written.
    applying: Option<Preset>,
    /// Why the preset was not written.
    quality_failed: Option<String>,
    /// Whether the quality was asked for on this visit of the LOD step.
    quality_asked: bool,
    /// Why the quality is not known: the read of it failed this visit.
    quality_error: bool,
    /// Why the version is not known: the read of it failed this visit.
    info_error: bool,
    /// The version of the installed TTW, as its Mod folder says it.
    ttw_version: Option<String>,
    /// The read of that version, running off the UI thread.
    ttw_version_read: Option<Receiver<Option<String>>>,
    /// Whether that version was asked for on this visit.
    ttw_version_asked: bool,
    /// `raul ttw --resume` continues the run that stopped.
    ttw_resume: bool,
    /// The paths that wait for the save in flight to end, in the order they came: one `config set` runs at a time.
    queued: Vec<(Key, String)>,
}

/// The steps the step bar shows: Mods only when the profile is a Mod list.
fn rail_steps(state: &State) -> Vec<Step> {
    Step::ALL
        .into_iter()
        .filter(|s| *s != Step::Mods || state.has_mods_step())
        .collect()
}

/// The steps the step bar shows and the top bar counts: every step after Welcome.
fn bar_steps(state: &State) -> Vec<Step> {
    rail_steps(state)
        .into_iter()
        .filter(|s| *s != Step::Welcome)
        .collect()
}

/// Where the Nexus key is made.
const NEXUS_KEY_PAGE: &str = "https://www.nexusmods.com/users/myaccount?tab=api";

/// The setup wizard.
#[derive(Debug, Default)]
pub struct Setup {
    /// Its toolkit-free state.
    pub state: State,
    /// What the state file held when the window opened, and what the wizard keeps while it is not open.
    restored: Progress,
    pending: Pending<Job>,
    visits: Visits,
    generate: Option<JobId>,
    ttw_job: Option<JobId>,
    /// The install of the list's Mods, while it runs: its count of files and its last line are shown.
    list_job: Option<JobId>,
    /// An install of the list that was cancelled and has not ended yet: no other install starts until it has.
    list_stopping: Option<JobId>,
    extras: Extras,
    /// What was read from the disks, kept for the whole session: opening the wizard again does not read them again.
    disks: Disks,
    /// The Nexus key section of the Mods step: the status read and the typed key.
    nexus: nexus::State,
    nexus_pending: Pending<nexus::Op>,
    /// Whether the saved key is being replaced: the field shows in its place while it is.
    nexus_replacing: bool,
    /// What the Mods step's plan of the list is read from.
    list: ListReads,
    /// The search, the filter and the folds of the Mods step's list of mods.
    list_view: PlanView,
}

/// A scan of the disks, to run on a thread of its own.
type ScanJob = Box<dyn FnOnce() + Send>;

/// What starts the thread of a scan, or says why it could not.
type StartScan = dyn Fn(ScanJob) -> std::io::Result<()> + Send + Sync;

/// What starts the threads of the scans: a test's own holds or refuses them.
#[derive(Clone)]
struct Threads(std::sync::Arc<StartScan>);

impl Default for Threads {
    fn default() -> Self {
        Threads(std::sync::Arc::new(|job: ScanJob| {
            std::thread::Builder::new()
                .name("setup-scan".to_owned())
                .spawn(job)
                .map(drop)
        }))
    }
}

impl std::fmt::Debug for Threads {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Threads")
    }
}

/// A game copy `raul detect` found: the game, its storefront and its folder.
type GameRow = (Game, String, PathBuf);

/// How far the scan of the disks for game copies is.
#[derive(Debug, Default)]
enum Copies {
    /// Not started, or it could not be: the next picker starts it.
    #[default]
    Unread,
    /// It runs.
    Reading(Receiver<Vec<GameRow>>),
    /// What it found.
    Read(Vec<GameRow>),
}

/// How long a picker that starts the scan waits for it before it opens with the loading row: a scan that ends at
/// once never shows the row, and a slow one never freezes the window.
const COPIES_GRACE: std::time::Duration = std::time::Duration::from_millis(100);

/// What the wizard reads from the disks, each once per session.
#[derive(Debug, Default)]
struct Disks {
    threads: Threads,
    /// The game copies the pickers offer.
    copies: Copies,
    /// The TTW installer files of the Downloads folder the picker offers; `None` until the folder was listed.
    ttw_files: Option<Vec<PickRow>>,
    /// The search for the TTW installer file, running off the UI thread.
    package: Option<Receiver<Option<PathBuf>>>,
    /// Whether that search was started: the TTW step starts it once, and Find starts it again.
    package_scanned: bool,
    /// Whether the last search found nothing, which the row says again when the step is opened again.
    package_missed: bool,
}

impl Disks {
    /// Starts the scan for game copies off the UI thread, unless it runs or ran already.
    fn read_copies(&mut self, cx: &PageCx<'_>) {
        if !matches!(self.copies, Copies::Unread) {
            return;
        }
        let roots = cx.jobs.context().search_roots();
        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = cx.repaint.clone();
        let started = (self.threads.0)(Box::new(move || {
            let found: Vec<GameRow> = raul_core::detect::detect(&roots)
                .into_iter()
                .map(|copy| (copy.game, copy.storefront, copy.path))
                .collect();
            let _ = tx.send(found);
            if let Some(repaint) = repaint {
                repaint.request_repaint();
            }
        }));
        if started.is_ok() {
            self.copies = match rx.recv_timeout(COPIES_GRACE) {
                Ok(found) => Copies::Read(found),
                Err(_) => Copies::Reading(rx),
            };
        }
    }

    /// The rows of the game copies found for `game`, one per storefront copy.
    fn copy_rows(&self, game: Game, label: &str) -> Vec<PickRow> {
        let Copies::Read(copies) = &self.copies else {
            return Vec::new();
        };
        copies
            .iter()
            .filter(|(g, _, _)| *g == game)
            .map(|(_, storefront, path)| PickRow {
                name: format!("{label} · {storefront}"),
                path: path.clone(),
                free: None,
            })
            .collect()
    }

    /// Forgets the search for the TTW installer file, so the TTW step looks again.
    fn forget_package(&mut self) {
        self.package = None;
        self.package_scanned = false;
        self.package_missed = false;
        self.ttw_files = None;
    }
}

/// The three answers the Mods step's list of mods is built from, and the install's answer once it ran.
#[derive(Debug, Default)]
struct ListReads {
    /// The Mods of the list, in order.
    doc: Option<ListDoc>,
    /// What the Profile has and lacks of the list.
    plan: Option<Plan>,
    /// What an install would put in.
    preview: Option<Install>,
    /// What the install that ran reported, which marks the Mods it did not put in.
    install: Option<Install>,
    /// Why the list of Mods could not be read. The list is extra to the step: the dry run alone decides Install
    /// and Next, so a failed read of the list says so under the tiles and stops nothing.
    failed: Option<String>,
}

impl ListReads {
    /// The rows of the list, once all three answers are in.
    fn rows(&self) -> Option<(ListDoc, Vec<PlanRow>)> {
        let (doc, plan, preview) = (
            self.doc.as_ref()?,
            self.plan.as_ref()?,
            self.preview.as_ref()?,
        );
        let overlay = self.install.as_ref().map_or(
            Overlay {
                failed: Vec::new(),
                asking: Vec::new(),
            },
            Overlay::of,
        );
        Some((
            doc.clone(),
            raul_ui_model::pages::mod_lists::rows(doc, plan, preview, &overlay),
        ))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Config,
    Save(Key),
    /// The answer of a Find: which field it looked for.
    Find(Key),
    Space,
    Init,
    Target,
    Generate,
    GameInfo,
    Ttw,
    Existing,
    ListPlan,
    ListShow,
    ListPlanRead,
    Quality,
    Estimate,
    Apply,
}

/// The name a Browse button goes by in the [`crate::picker::Picker`].
/// The picker's titles and buttons (the demo's folder dialog, overlays.js).
const PICK_GAME: &str = "Pick the game folder";
const PICK_FALLOUT3: &str = "Pick the Fallout 3 folder";
const PICK_STORAGE: &str = "Pick a storage folder";
const PICK_TTW: &str = "Pick the TTW installer file";
const USE_FOLDER: &str = "Use this folder";
const USE_FILE: &str = "Use this file";
const OTHER_FOLDER: &str = "Other folder…";
const OTHER_FILE: &str = "Other file…";
/// The row of the storage folder the wizard already holds.
const STORAGE_IN_USE: &str = "Storage folder in use";

/// The rows of the TTW installer files in the Downloads folder; `None` when the folder cannot be listed.
fn ttw_rows(cx: &PageCx<'_>) -> Option<Vec<PickRow>> {
    let home = cx.shell.home.as_ref()?;
    let read = std::fs::read_dir(home.join("Downloads")).ok()?;
    let mut rows: Vec<PickRow> = read
        .flatten()
        .map(|entry| entry.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("mpi")))
        .map(|p| PickRow {
            name: p
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
            path: p,
            free: None,
        })
        .collect();
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    Some(rows)
}

/// A volume's free space as the picker draws it: `142 GB free`.
/// What the engine row says when no engine package runs: the engine built into the Toolbox, which a development build
/// built from source.
fn engine_built_in(development: bool) -> &'static str {
    if development {
        ST_ENGINE_FROM_SOURCE
    } else {
        ST_ENGINE_BUILT_IN
    }
}

fn free_gb(bytes: u64) -> String {
    format!("{} GB free", bytes / 1_000_000_000)
}

/// The answer of the TTW installer file's search, once it has one.
#[derive(Debug, PartialEq, Eq)]
enum PackageAnswer {
    /// The scan still runs.
    Waiting,
    /// It found this file.
    Found(PathBuf),
    /// It found nothing, or its thread is gone without an answer: a scan whose channel is disconnected cannot be
    /// waited for, so it says nothing was found and the step's `Looking…` ends.
    NotFound,
}

/// The answer of the TTW installer file's search so far.
fn package_answer(rx: &Receiver<Option<PathBuf>>) -> PackageAnswer {
    match rx.try_recv() {
        Ok(Some(path)) => PackageAnswer::Found(path),
        Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => PackageAnswer::NotFound,
        Err(std::sync::mpsc::TryRecvError::Empty) => PackageAnswer::Waiting,
    }
}

fn tag_of(key: Key) -> &'static str {
    match key {
        Key::NewVegas => "setup.game",
        Key::StorageRoot => "setup.storage",
        Key::Fallout3 => "setup.fallout3",
        Key::TtwPackage => "setup.package",
        Key::Instance => "setup.instance",
    }
}

impl Setup {
    /// The wizard in `state`, as a fixture shows it.
    pub fn with(state: State) -> Setup {
        Setup {
            state,
            ..Setup::default()
        }
    }

    /// The same, with the preset and the estimate the LOD step read.
    #[must_use]
    pub fn with_quality(mut self, preset: Option<Preset>, estimate: Option<Estimate>) -> Setup {
        self.extras.preset = Quality::of(preset);
        self.extras.estimate = estimate;
        self.extras.quality_asked = true;
        self
    }

    /// The same, with the TTW installer search shown as done: the dialog-less rows of a fixture.
    #[must_use]
    pub fn typing_in(mut self, key: Key) -> Setup {
        self.extras.typed.push(key);
        self
    }

    fn load(&mut self, cx: &mut PageCx<'_>, first: bool) {
        match start(cx, &Command::config_list()) {
            Ok(id) => {
                self.pending.add(Job::Config, id);
                self.state.config = Fetch::Loading;
                if first {
                    settle(cx.jobs);
                }
            }
            Err(e) => self.state.config = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Saves what the field of `key` holds. While another save runs it waits its turn: a second writer would be
    /// refused as busy, and the path would be lost.
    fn save(&mut self, cx: &mut PageCx<'_>, key: Key) {
        let saving = self.state.saving();
        let Some(field) = self.state.field_mut(key) else {
            return;
        };
        self.extras.queued.retain(|(k, _)| *k != key);
        if saving {
            self.extras.queued.push((key, field.draft.clone()));
            return;
        }
        match start(cx, &field.command()) {
            Ok(id) => {
                field.save = Save::Saving;
                self.pending.add(Job::Save(key), id);
            }
            Err(e) => {
                field.save = Save::Failed(e.what.to_owned());
                self.state.advancing = false;
                self.state.adding = false;
            }
        }
    }

    /// Starts the next save that waited, once none runs. The path is put back in its field first: the answer of an
    /// earlier save of the same field wrote over it.
    fn save_queued(&mut self, cx: &mut PageCx<'_>) {
        while !self.state.saving() && !self.extras.queued.is_empty() {
            let (key, path) = self.extras.queued.remove(0);
            let Some(field) = self.state.field_mut(key) else {
                continue;
            };
            field.draft = path;
            field.save = Save::Idle;
            if field.changed() {
                self.save(cx, key);
            }
        }
    }

    /// Whether the field of `key` is being saved, or waits to be.
    fn being_saved(&self, key: Key) -> bool {
        self.state
            .field(key)
            .is_some_and(|f| f.save == Save::Saving)
            || self.extras.queued.iter().any(|(k, _)| *k == key)
    }

    fn find(&mut self, cx: &mut PageCx<'_>, key: Key) {
        match start(cx, &detect_command()) {
            Ok(id) => {
                self.pending.add(Job::Find(key), id);
                self.state.finding = Some(key);
                self.state.found = None;
                self.state.find_failed = None;
            }
            Err(e) => self.state.find_failed = Some(e.what.to_owned()),
        }
    }

    /// Opens the system dialog for `key`'s row; the answer comes back through [`Setup::take_picked`].
    fn browse(&mut self, cx: &mut PageCx<'_>, key: Key) {
        match key {
            Key::NewVegas | Key::Fallout3 => self.disks.read_copies(cx),
            Key::TtwPackage | Key::Instance => {
                if self.disks.ttw_files.is_none() {
                    self.disks.ttw_files = ttw_rows(cx);
                }
            }
            Key::StorageRoot => {}
        }
        let dialog = self.picker_dialog(cx, key, None);
        cx.dialogs.open(dialog);
    }

    /// Takes the answer of the scan for game copies: an open picker that showed the loading row is drawn again with
    /// what was found. A scan that ended without an answer is started again by the next picker.
    fn take_copies(&mut self, cx: &mut PageCx<'_>) {
        let Copies::Reading(rx) = &self.disks.copies else {
            return;
        };
        self.disks.copies = match rx.try_recv() {
            Ok(found) => Copies::Read(found),
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => Copies::Unread,
        };
        for key in [Key::NewVegas, Key::Fallout3] {
            let Some(list) = cx
                .dialogs
                .current()
                .filter(|d| d.id == tag_of(key))
                .and_then(|d| d.picks.clone())
            else {
                continue;
            };
            let picked = list
                .selected
                .and_then(|i| list.rows.get(i))
                .map(|r| r.path.clone());
            let mut dialog = self.picker_dialog(cx, key, None);
            if let Some(new) = &mut dialog.picks {
                // A folder chosen with "Other" while the scan ran stays, and so does the pick.
                for row in list.rows {
                    if !new.rows.iter().any(|r| r.path == row.path) {
                        new.rows.push(row);
                    }
                }
                new.selected = picked.and_then(|p| new.rows.iter().position(|r| r.path == p));
            }
            cx.dialogs.open(dialog);
            // The dialog it replaced counts as closed; nobody waits for that.
            let _ = cx.dialogs.take_answer(tag_of(key));
        }
    }

    /// The system dialog for `key`, for the "Other" row of the picker: it starts where the field's folder is.
    fn native_ask(&self, cx: &PageCx<'_>, key: Key) -> Ask {
        let current = self
            .state
            .field(key)
            .map(|f| f.draft.trim().to_owned())
            .filter(|d| !d.is_empty());
        let start_in = current.map(PathBuf::from).and_then(|p| {
            if p.is_dir() {
                Some(p)
            } else {
                p.parent().map(Path::to_path_buf)
            }
        });
        match key {
            Key::NewVegas => Ask::folder(DIALOG_GAME, start_in),
            Key::StorageRoot => Ask::folder(DIALOG_STORAGE, start_in),
            Key::Fallout3 => Ask::folder(DIALOG_FALLOUT3, start_in),
            Key::TtwPackage | Key::Instance => Ask::file(
                DIALOG_PACKAGE,
                &["7z", "zip", "rar", "mpi", "ttw"],
                start_in.or_else(|| cx.shell.home.as_ref().map(|h| h.join("Downloads"))),
            ),
        }
    }

    /// The picker for `key` (the demo's "Pick the game folder" and its siblings): the rows the machine offers, with
    /// `picked` (a folder the person chose with "Other") added and selected.
    fn picker_dialog(&self, cx: &PageCx<'_>, key: Key, picked: Option<PathBuf>) -> Dialog {
        let (title, action, other) = match key {
            Key::NewVegas => (PICK_GAME, USE_FOLDER, OTHER_FOLDER),
            Key::Fallout3 => (PICK_FALLOUT3, USE_FOLDER, OTHER_FOLDER),
            Key::StorageRoot => (PICK_STORAGE, USE_FOLDER, OTHER_FOLDER),
            Key::TtwPackage | Key::Instance => (PICK_TTW, USE_FILE, OTHER_FILE),
        };
        let mut rows = match key {
            Key::NewVegas => self.disks.copy_rows(Game::NewVegas, "Fallout: New Vegas"),
            Key::Fallout3 => self.disks.copy_rows(Game::Fallout3, "Fallout 3"),
            Key::StorageRoot => self.storage_rows(cx),
            Key::TtwPackage | Key::Instance => self.disks.ttw_files.clone().unwrap_or_default(),
        };
        let mut selected = None;
        if let Some(path) = picked {
            let name = path.file_name().map_or_else(
                || path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            );
            rows.push(PickRow {
                name,
                path,
                free: None,
            });
            selected = Some(rows.len() - 1);
        }
        let looking = matches!(key, Key::NewVegas | Key::Fallout3)
            && matches!(self.disks.copies, Copies::Reading(_));
        let body = looking.then(|| LOOKING_IN.to_owned()).into_iter().collect();
        let mut dialog = Dialog::info(tag_of(key), title, body);
        dialog.action = Some(action.to_owned());
        dialog.picks = Some(PickList {
            rows,
            selected,
            other: Some(other.to_owned()),
        });
        dialog
    }

    /// The storage rows: the storage folder in use, then each volume's folder for mods (`RaulsToolbox`), with its
    /// free space.
    fn storage_rows(&self, cx: &PageCx<'_>) -> Vec<PickRow> {
        let mut rows = Vec::new();
        if let Some(saved) = self.state.storage.saved.as_deref() {
            rows.push(PickRow {
                name: STORAGE_IN_USE.to_owned(),
                path: PathBuf::from(saved),
                free: None,
            });
        }
        for volume in cx.jobs.context().volumes() {
            rows.push(PickRow {
                name: volume.name,
                path: volume.mount.join("RaulsToolbox"),
                free: Some(free_gb(volume.free_bytes)),
            });
        }
        rows
    }

    /// Takes the answers of the dialogs: a chosen path is saved as if it had been typed; Cancel changes nothing; a
    /// machine that cannot open a dialog shows the field to type in.
    fn take_picked(&mut self, cx: &mut PageCx<'_>) {
        for key in [
            Key::NewVegas,
            Key::StorageRoot,
            Key::Fallout3,
            Key::TtwPackage,
        ] {
            match cx.dialogs.take_pick(tag_of(key)) {
                Some(PickOutcome::Chosen(path)) => self.use_path(cx, key, &path.to_string_lossy()),
                // "Other": the system dialog opens; what it answers goes back into the picker, selected.
                Some(PickOutcome::Other) => {
                    let ask = self.native_ask(cx, key);
                    cx.shell.picker.ask(tag_of(key), ask, cx.repaint.clone());
                }
                None => {}
            }
            match cx.shell.picker.take(tag_of(key)) {
                Some(Reply::Chosen(path)) => {
                    let dialog = self.picker_dialog(cx, key, Some(path));
                    cx.dialogs.open(dialog);
                }
                Some(Reply::Unavailable) if !self.extras.typed.contains(&key) => {
                    self.extras.typed.push(key);
                }
                Some(Reply::Unavailable | Reply::Cancelled) | None => {}
            }
        }
    }

    /// Puts `path` in the field of `key` and saves it, the way leaving the typed field does.
    fn use_path(&mut self, cx: &mut PageCx<'_>, key: Key, path: &str) {
        if let Some(f) = self.state.field_mut(key) {
            path.clone_into(&mut f.draft);
            // A save of this field that runs keeps running; the new path waits for it.
            if f.save != Save::Saving {
                f.save = Save::Idle;
            }
        }
        if key == Key::NewVegas {
            self.state.game_info = None;
            self.extras.info_for = None;
        }
        self.save(cx, key);
    }

    /// Reads the version and the DLC of the saved game folder, once per folder.
    fn read_game_info(&mut self, cx: &mut PageCx<'_>) {
        let Some(folder) = self.state.game.saved.clone() else {
            return;
        };
        if self.extras.info_for.as_deref() == Some(folder.as_str()) {
            return;
        }
        self.extras.info_for = Some(folder.clone());
        self.state.game_info = None;
        self.extras.info_error = false;
        if let Ok(id) = start(cx, &detect_folder_command(&folder)) {
            self.pending.add(Job::GameInfo, id);
        } else {
            // The read could not be started: it is tried again the next time the step is shown, and the row
            // says the version is not known instead of holding a folder that was never read.
            self.extras.info_for = None;
            self.extras.info_error = true;
        }
    }

    /// Looks for the TTW installer file in the usual download folders, off the UI thread.
    fn find_package(&mut self, cx: &PageCx<'_>) {
        if self.disks.package.is_some() {
            return;
        }
        let near_fallout3: Vec<PathBuf> = self
            .state
            .fallout3
            .draft
            .trim()
            .is_empty()
            .then(Vec::new)
            .unwrap_or_else(|| {
                Path::new(self.state.fallout3.draft.trim())
                    .parent()
                    .map(Path::to_path_buf)
                    .into_iter()
                    .collect()
            });
        let folders = usual_folders(cx.shell.home.as_deref(), &near_fallout3);
        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = cx.repaint.clone();
        let started = (self.disks.threads.0)(Box::new(move || {
            let found = raul_ui_service::download::find(&folders).map(|p| p.path);
            let _ = tx.send(found);
            if let Some(repaint) = repaint {
                repaint.request_repaint();
            }
        }));
        if started.is_err() {
            // Nothing was looked at: the next visit of the step, or Find, tries again.
            self.state.package_search = PackageSearch::Idle;
            return;
        }
        // Once per session: the step does not read the download folders again on every visit, and a person who
        // wants another look presses Find.
        self.disks.package_scanned = true;
        self.disks.package_missed = false;
        self.disks.package = Some(rx);
        self.state.package_search = PackageSearch::Looking;
    }

    /// Takes the answer of the TTW installer file's search: the path it found is filled in and saved, the way
    /// Find saves the copy it found.
    fn take_package_search(&mut self, cx: &mut PageCx<'_>) {
        // A search that outlived a visit is taken once the settings are read again: there is no field to fill before.
        let Some(rx) = &self.disks.package else {
            return;
        };
        if self.state.config.ready().is_none() {
            return;
        }
        let answer = package_answer(rx);
        if let PackageAnswer::Waiting = answer {
            return;
        }
        self.disks.package = None;
        self.state.package_search = PackageSearch::Idle;
        match answer {
            PackageAnswer::Found(path) => {
                let f = &mut self.state.ttw_package;
                if !f.changed() && f.save != Save::Saving {
                    f.draft = path.to_string_lossy().into_owned();
                    f.save = Save::Idle;
                    // The path is saved as it was found, so Install TTW can use it (the search fills the field
                    // only; a typed path is saved when its field is left).
                    self.save(cx, Key::TtwPackage);
                }
            }
            PackageAnswer::NotFound => {
                self.disks.package_missed = true;
                self.state.package_search = PackageSearch::NotFound;
            }
            PackageAnswer::Waiting => {}
        }
    }

    /// Reads the version of the installed TTW from its Mod folder, off the UI thread: the folder is large.
    fn read_ttw_version(&mut self, cx: &PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        self.extras.ttw_version_asked = true;
        let profile = cx.shell.active_profile.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = cx.repaint.clone();
        std::thread::spawn(move || {
            let version = mod_facts::read(Path::new(&instance), &profile, &[TTW_MOD.to_owned()])
                .remove(TTW_MOD)
                .and_then(|facts| facts.version);
            let _ = tx.send(version);
            if let Some(repaint) = repaint {
                repaint.request_repaint();
            }
        });
        self.extras.ttw_version_read = Some(rx);
    }

    fn take_ttw_version(&mut self) {
        let Some(rx) = &self.extras.ttw_version_read else {
            return;
        };
        match rx.try_recv() {
            Ok(version) => self.extras.ttw_version = version,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            // The version is extra to the banner: without it the banner says TTW is installed.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
        }
        self.extras.ttw_version_read = None;
    }

    /// Reads the free space where the storage folder is, or would be made.
    fn read_space(&mut self, cx: &mut PageCx<'_>) {
        let path =
            self.state.storage.saved.clone().or_else(|| {
                Some(self.state.storage.draft.trim().to_owned()).filter(|p| !p.is_empty())
            });
        let Some(path) = path else {
            return;
        };
        match start(cx, &space_command(&path)) {
            Ok(id) => {
                self.pending.add(Job::Space, id);
                self.state.space = Fetch::Loading;
            }
            Err(e) => self.state.space = Fetch::Failed(e.what.to_owned()),
        }
    }

    /// Set up: `raul init` first when there is no Instance yet, then the default profile, then `raul target nv-rs`,
    /// which points the Instance at the engine built into the Toolbox (nothing is installed). `made` says the init of
    /// this run already succeeded, so it is not run again whatever the folder looks like. The profile is made by the
    /// wizard itself, so no step ever asks for one.
    fn set_up(&mut self, cx: &mut PageCx<'_>, made: bool) {
        let (Some(instance), Some(game)) = (self.state.instance(), self.state.game.saved.clone())
        else {
            return;
        };
        let has_instance = made || std::path::Path::new(&instance).exists();
        // An Instance made earlier records its base copy for good: one made for another folder is not pointed at the engine.
        if !made
            && let Some(why) = raul_core::game_folder::mismatch(
                std::path::Path::new(&instance),
                std::path::Path::new(&game),
            )
        {
            self.state.instance_step = InstanceStep::Failed(why);
            return;
        }
        let (job, started, step) = if has_instance {
            (
                Job::Target,
                start(cx, &target_command(&instance)),
                InstanceStep::Targeting,
            )
        } else {
            let [init, profile] = init_and_profile_commands(&game, &instance);
            (
                Job::Init,
                start_then(cx, &init, Some(&profile)),
                InstanceStep::Initialising,
            )
        };
        match started {
            Ok(id) => {
                self.pending.add(job, id);
                self.state.instance_step = step;
            }
            Err(e) => self.state.instance_step = InstanceStep::Failed(e.what.to_owned()),
        }
    }

    /// The real TTW install: `raul ttw --instance <dir>`, the job of the TTW page, on the Instance the Engine step
    /// made. It needs the Fallout 3 folder and the installer file saved (`config set`), which Add TTW did first.
    fn start_ttw(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        match start(cx, &install_command(&instance, self.extras.ttw_resume)) {
            Ok(id) => {
                self.pending.add(Job::Ttw, id);
                self.ttw_job = Some(id);
                self.state.ttw_run = TtwRun::Installing(None, String::new());
            }
            Err(e) => self.state.ttw_run = TtwRun::Failed(e.what.to_owned()),
        }
    }

    fn stop_ttw(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.ttw_job {
            let _ = cx.jobs.cancel(id);
        }
    }

    fn track_ttw(&mut self, cx: &PageCx<'_>) {
        let Some(job) = self.ttw_job.and_then(|id| cx.jobs.table().get(id)) else {
            return;
        };
        if matches!(job.state, JobState::Running | JobState::Cancelling) {
            let progress = TtwProgress {
                phase: job.phase.clone(),
                done: job.done,
                total: job.total,
            };
            let percent = progress.fraction().map(|f| {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let p = (f.clamp(0.0, 1.0) * 100.0).round() as u8;
                p
            });
            self.state.ttw_run =
                TtwRun::Installing(percent, phase_words(&progress.phase).to_owned());
        }
    }

    /// The first far-view build: the LOD page's own job, `raul lod generate` on the Instance.
    fn build_far(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        match start(cx, &generate_command(&instance)) {
            Ok(id) => {
                self.pending.add(Job::Generate, id);
                self.generate = Some(id);
                self.state.far = Far::Building;
                self.state.far_percent = None;
                self.state.far_phase.clear();
            }
            Err(e) => self.state.far = Far::Failed(e.what.to_owned()),
        }
    }

    fn stop_far(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.generate {
            let _ = cx.jobs.cancel(id);
        }
    }

    fn track_far(&mut self, cx: &PageCx<'_>) {
        let Some(job) = self.generate.and_then(|id| cx.jobs.table().get(id)) else {
            return;
        };
        if matches!(job.state, JobState::Running | JobState::Cancelling) {
            let progress = LodProgress {
                phase: job.phase.clone(),
                done: job.done,
                total: job.total,
                minutes_left: job.minutes_left,
            };
            self.state.far_percent = progress.percent();
            self.state.far_phase = progress.phase;
        }
    }

    /// Reads the real quality setting and the estimate the build will have, from the Instance.
    fn read_quality(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        self.extras.quality_asked = true;
        if let Ok(id) = start(cx, &show_command(&instance)) {
            self.pending.add(Job::Quality, id);
        } else {
            // The read could not be started: the reason is said, and the read is asked again the next time the
            // step opens, instead of being asked again on every frame.
            self.extras.quality_error = true;
        }
        self.read_estimate(cx);
    }

    fn read_estimate(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        if let Ok(id) = start(cx, &estimate_command(&instance)) {
            self.pending.add(Job::Estimate, id);
        }
    }

    /// A preset was chosen: the texture size of every terrain level is written to the Instance's LOD settings, the
    /// same settings `raul lod generate` reads.
    fn choose_quality(&mut self, cx: &mut PageCx<'_>, preset: Preset) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        if self.extras.applying.is_some() || self.state.far == Far::Building {
            return;
        }
        self.extras.quality_failed = None;
        self.extras.queue = preset_commands(&instance, preset).into();
        self.extras.applying = Some(preset);
        self.next_apply(cx);
    }

    fn next_apply(&mut self, cx: &mut PageCx<'_>) {
        let Some(command) = self.extras.queue.pop_front() else {
            return;
        };
        match start(cx, &command) {
            Ok(id) => self.pending.add(Job::Apply, id),
            Err(e) => {
                self.extras.queue.clear();
                self.extras.applying = None;
                self.extras.quality_failed = Some(e.what.to_owned());
            }
        }
    }

    /// Chooses the starting profile: its name, and what the list would put in.
    fn choose_profile(&mut self, cx: &mut PageCx<'_>, starting: Starting) {
        if self.state.list_install == Fetch::Loading {
            return;
        }
        let active = cx.shell.active_profile.clone();
        self.state.choose_starting(starting, &active);
        // What the list comes to does not depend on the card pressed: a plan that was read stays on its card, so
        // pressing a card changes no card's words, and with them no card's height.
        if !matches!(self.state.list_plan, Fetch::Ready(_)) {
            self.read_list_plan(cx);
        }
    }

    /// Reads the Instance's Profile and its Mods, so the Mod list goes into the profile named, never another one.
    fn read_existing(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = self.state.instance() else {
            return;
        };
        match start(cx, &list_command(&instance)) {
            Ok(id) => {
                self.pending.add(Job::Existing, id);
                self.state.existing = Fetch::Loading;
            }
            Err(e) => self.state.existing = Fetch::Failed(e.what.to_owned()),
        }
    }

    fn read_list_plan(&mut self, cx: &mut PageCx<'_>) {
        let (Some(list), Some(instance)) = (self.state.starting.list(), self.state.instance())
        else {
            return;
        };
        let profile = self.state.target_profile().map(str::to_owned);
        let reads = [
            (
                Job::ListPlan,
                list_preview_command(list, &instance, profile.as_deref()),
            ),
            (Job::ListShow, lists_model::show_command(list)),
            (
                Job::ListPlanRead,
                lists_model::plan_command(list, &instance, profile.as_deref()),
            ),
        ];
        self.state.list_plan = Fetch::Loading;
        self.list.failed = None;
        for (job, command) in reads {
            match start(cx, &command) {
                Ok(id) => self.pending.add(job, id),
                Err(e) if job == Job::ListPlan => {
                    self.state.list_plan = Fetch::Failed(e.what.to_owned());
                    return;
                }
                Err(e) => self.list.failed = Some(e.what.to_owned()),
            }
        }
    }

    fn install_list(&mut self, cx: &mut PageCx<'_>) {
        let (Some(list), Some(instance)) = (self.state.starting.list(), self.state.instance())
        else {
            return;
        };
        // The install always names its profile: without one there is nothing to install into.
        let Some(profile) = self.state.target_profile().map(str::to_owned) else {
            self.state.list_install = Fetch::Failed("Choose a profile first.".to_owned());
            self.state.advancing = false;
            return;
        };
        match start(cx, &install_missing(list, &instance, &profile)) {
            Ok(id) => {
                self.list_job = Some(id);
                self.state.list_install = Fetch::Loading;
            }
            Err(e) => {
                self.state.list_install = Fetch::Failed(e.what.to_owned());
                self.state.advancing = false;
            }
        }
    }

    /// Cancel on the list's install: the job is asked to stop and the step is no longer held by it. What it put in
    /// until then is read once it has ended.
    fn cancel_list(&mut self, cx: &mut PageCx<'_>) {
        if let Some(id) = self.list_job.take() {
            // A job that cannot be stopped runs to its end; it is waited for the same way.
            let _ = cx.jobs.cancel(id);
            self.list_stopping = Some(id);
        }
        self.state.list_install = Fetch::Idle;
        self.state.advancing = false;
    }

    /// Takes the end of the list's install. A cancelled one is no answer: the list is read again after it.
    fn take_list_install(&mut self, cx: &PageCx<'_>) {
        if self.list_stopping.is_some_and(|id| cx.jobs.is_over(id)) {
            self.list_stopping = None;
            self.state.list_plan = Fetch::Idle;
        }
        let Some(id) = self.list_job else {
            return;
        };
        let result = if let Some(out) = cx.jobs.output(id) {
            Ok(out.clone())
        } else if let Some(why) = cx.jobs.failure(id) {
            Err(why.what.clone())
        } else {
            return;
        };
        self.list_job = None;
        self.state.list_install = match &result {
            Ok(out) if out.code == Some(0) => {
                let doc = raul_ui_model::pages::mod_lists::install_text(&out.stdout);
                parse_list_plan(&doc).map_or_else(Fetch::Failed, Fetch::Ready)
            }
            Ok(out) => Fetch::Failed(failure_of(out)),
            Err(why) => Fetch::Failed(why.clone()),
        };
        if matches!(self.state.list_install, Fetch::Failed(_)) {
            self.state.advancing = false;
        }
        // The Mods step reads the list again, so its rows show what the install left.
        if let Ok(out) = &result
            && out.code == Some(0)
            && let Ok(ran) = lists_model::parse_install(&lists_model::install_text(&out.stdout))
        {
            self.list.install = Some(ran);
            self.state.list_plan = Fetch::Idle;
        }
    }

    #[allow(clippy::too_many_lines)]
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        self.take_list_install(cx);
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Config => match read_config(&result) {
                    Ok(config) => {
                        let env = |k: &str| std::env::var(k).ok();
                        let suggestion = suggest_storage(
                            env("XDG_DATA_HOME").as_deref(),
                            env("HOME").as_deref(),
                            env("LOCALAPPDATA").as_deref(),
                        );
                        share_config(cx, &config);
                        let mut state = State::opened(config, suggestion.as_deref());
                        // An Instance that runs on the engine already is a step done.
                        if state.instance().is_some_and(|i| runs_on_engine(&i)) {
                            state.instance_step = InstanceStep::Made;
                        }
                        state.resume(&self.restored);
                        self.state = state;
                        self.extras.info_for = None;
                        self.entered_step(cx);
                    }
                    Err(why) => self.state.config = Fetch::Failed(why),
                },
                Job::Save(key) => {
                    let answer = config_answer(&result);
                    if let Some(f) = self.state.field_mut(key) {
                        match &answer {
                            Ok(a) => f.saved_as(a),
                            Err(why) => f.save = Save::Failed(why.clone()),
                        }
                    }
                    if !matches!(answer, Ok(Answer::Entries(_))) {
                        self.state.advancing = false;
                        self.state.adding = false;
                    }
                    if key == Key::NewVegas
                        && let Ok(Answer::Entries(c)) = &answer
                    {
                        cx.shell.new_vegas = c.get(Key::NewVegas).map(str::to_owned);
                        self.read_game_info(cx);
                    }
                    if key == Key::StorageRoot && matches!(answer, Ok(Answer::Entries(_))) {
                        self.read_space(cx);
                    }
                    self.save_queued(cx);
                }
                Job::GameInfo => {
                    if let Ok(out) = &result
                        && let Ok(info) = parse_game_info(&out.stdout)
                    {
                        self.state.game_info = info;
                        self.extras.info_error = false;
                    } else {
                        // The read failed: it is tried again the next time the step is shown, and the row says
                        // that the version is not known instead of leaving it out in silence.
                        self.extras.info_for = None;
                        self.extras.info_error = true;
                    }
                }
                Job::Find(key) => {
                    if self.state.finding == Some(key) {
                        self.state.finding = None;
                    }
                    // The answer is used whatever step the person is on now: a find that ended after they moved
                    // on still fills the field it was looking for.
                    let game = if key == Key::Fallout3 {
                        "fallout3"
                    } else {
                        "new-vegas"
                    };
                    match &result {
                        Ok(out) => match parse_detect(&out.stdout, game) {
                            Ok(found) => {
                                // Find fills the field only while it holds nothing typed.
                                let mut filled = false;
                                if let (Some(path), Some(f)) = (&found, self.state.field_mut(key))
                                    && !f.changed()
                                    && f.save != Save::Saving
                                {
                                    f.draft.clone_from(path);
                                    f.save = Save::Idle;
                                    filled = true;
                                }
                                self.state.found = Some(found);
                                // A copy found here is saved as it is found: the row reads Found and Next is enabled
                                // (the demo), instead of waiting for the field to lose focus, which Next cannot cause
                                // while it is disabled.
                                if filled {
                                    self.save(cx, key);
                                }
                            }
                            Err(_) => self.state.find_failed = Some(failure_of(out)),
                        },
                        Err(why) => self.state.find_failed = Some(why.clone()),
                    }
                }
                Job::Space => {
                    self.state.space = match result
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|o| free_bytes_of(&o.stdout))
                    {
                        Ok(free) => Fetch::Ready(free),
                        Err(why) => Fetch::Failed(why),
                    };
                }
                Job::Init => match &result {
                    Ok(out) if out.code == Some(0) => self.set_up(cx, true),
                    Ok(out) => self.state.instance_step = InstanceStep::Failed(failure_of(out)),
                    Err(why) => self.state.instance_step = InstanceStep::Failed(why.clone()),
                },
                Job::Target => {
                    self.state.instance_step = match &result {
                        Ok(out) if out.code == Some(0) => InstanceStep::Made,
                        Ok(out) => InstanceStep::Failed(failure_of(out)),
                        Err(why) => InstanceStep::Failed(why.clone()),
                    };
                }
                Job::Ttw => {
                    self.ttw_job = None;
                    self.take_ttw(cx, &result);
                }
                Job::Existing => {
                    let read = result.as_ref().map_err(Clone::clone).and_then(|o| {
                        if o.code == Some(0) {
                            parse_list(&o.stdout)
                        } else {
                            Err(failure_of(o))
                        }
                    });
                    match read {
                        Ok((profile, mods)) => {
                            // The TTW this setup installed is not a Mod the profile had before the wizard.
                            let added_here = self.state.want_ttw();
                            let mods = mods
                                .iter()
                                .filter(|m| !m.separator && m.installed)
                                .filter(|m| !(added_here && m.name == TTW_MOD))
                                .count();
                            let active = cx.shell.active_profile.clone();
                            self.state
                                .existing_read(Existing { profile, mods }, &active);
                        }
                        Err(why) => self.state.existing = Fetch::Failed(why),
                    }
                }
                Job::ListPlan => {
                    self.state.list_plan = match &result {
                        Ok(out) if out.code == Some(0) => {
                            parse_list_plan(&out.stdout).map_or_else(Fetch::Failed, Fetch::Ready)
                        }
                        Ok(out) => Fetch::Failed(failure_of(out)),
                        Err(why) => Fetch::Failed(why.clone()),
                    };
                    // The same answer read as an install preview marks the rows; it is extra to the step, as the list is.
                    if matches!(self.state.list_plan, Fetch::Ready(_)) {
                        match collections::read(&result, lists_model::parse_install) {
                            Ok(preview) => self.list.preview = Some(preview),
                            Err(why) => self.list.failed = Some(why),
                        }
                    }
                }
                Job::ListShow => match collections::read(&result, lists_model::parse_list) {
                    Ok(doc) => self.list.doc = Some(doc),
                    Err(why) => self.list.failed = Some(why),
                },
                Job::ListPlanRead => match collections::read(&result, lists_model::parse_plan) {
                    Ok(plan) => self.list.plan = Some(plan),
                    Err(why) => self.list.failed = Some(why),
                },
                Job::Quality => {
                    if let Ok(out) = &result
                        && let Ok(doc) = parse_settings(&out.stdout)
                        && doc.error.is_none()
                    {
                        self.extras.preset = Quality::of(preset_of(&doc));
                        self.extras.quality_error = false;
                    } else {
                        // The read failed: the reason is said where the choice would be, and the read is asked
                        // again the next time the step opens (entered_step), not on every frame.
                        self.extras.quality_error = true;
                    }
                }
                Job::Estimate => {
                    // A read that failed leaves the estimate there was: the line does not fall back to "No
                    // estimate yet".
                    if let Ok(out) = &result
                        && out.code == Some(0)
                        && let Ok(estimate) = parse_estimate(&out.stdout)
                    {
                        self.extras.estimate = Some(estimate);
                    }
                }
                Job::Apply => {
                    let wrote = matches!(&result, Ok(out) if out.code == Some(0));
                    if wrote && !self.extras.queue.is_empty() {
                        self.next_apply(cx);
                    } else {
                        let preset = self.extras.applying.take();
                        self.extras.queue.clear();
                        if wrote {
                            self.extras.preset = preset.map_or(Quality::Custom, Quality::Is);
                            // The estimate of the old preset is kept until the new one is read, so the line
                            // does not flicker to "No estimate yet" between the two.
                            self.read_estimate(cx);
                        } else {
                            self.extras.quality_failed = Some(match &result {
                                Ok(out) => failure_of(out),
                                Err(why) => why.clone(),
                            });
                        }
                    }
                }
                Job::Generate => {
                    self.generate = None;
                    self.state.far = far_outcome(&result);
                }
            }
        }
    }

    /// How the install of TTW ended: added, or why it was not.
    fn take_ttw(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        match report_of(result) {
            Ok(r) if r.status == Status::Success => {
                self.state.ttw = Choice::Chosen;
                self.state.ttw_run = TtwRun::Idle;
                self.extras.ttw_resume = false;
                self.extras.ttw_version_asked = false;
                cx.shell.status = Some(BAN_TTW_ADDED.to_owned());
            }
            Ok(r) => {
                self.extras.ttw_resume = r.resumable;
                self.state.ttw_run = TtwRun::Failed(if r.status == Status::Cancelled {
                    TTW_STOPPED.to_owned()
                } else {
                    r.message.unwrap_or_else(|| TTW_FAILED.what.to_owned())
                });
            }
            Err(why) => self.state.ttw_run = TtwRun::Failed(why),
        }
    }

    /// Next: saves what the step holds, one path at a time, then moves on. Add TTW saves the Fallout 3 folder and the
    /// installer file, then starts the install and stays.
    fn drive_next(&mut self, cx: &mut PageCx<'_>) {
        if !(self.state.advancing || self.state.adding) || self.state.saving() {
            return;
        }
        if let Some(key) = self.state.next_save() {
            self.save(cx, key);
            return;
        }
        if self.state.adding {
            self.state.adding = false;
            let refused =
                |f: &Field| f.changed() || matches!(f.save, Save::Refused(_) | Save::Failed(_));
            if !refused(&self.state.fallout3) && !refused(&self.state.ttw_package) {
                self.start_ttw(cx);
            }
            return;
        }
        let from = self.state.step;
        if self.state.advance() {
            if from == Step::Profile && self.state.renames_profile() {
                // The profile the wizard names is the active one; the shell renames it and keeps it in the store.
                // A profile that has Mods keeps its name.
                if let (Ok(name), Some(instance)) =
                    (self.state.profile_name(), self.state.instance())
                {
                    self.state.profile_renamed(&name);
                    cx.shell.rename_profile = Some((instance, name));
                    // The preview names the profile the list goes into, the one the wizard renamed it to.
                    if self.state.starting.list().is_some() {
                        self.read_list_plan(cx);
                    }
                }
            }
        } else {
            self.state.advancing = false;
        }
        self.entered_step(cx);
    }

    /// What a step does when it is shown: Game reads the version, Game and TTW look for the game and the installer
    /// on their own, Storage reads the free space, Engine notices an Instance that already runs on the engine (its
    /// capabilities are written when the target is set), Profile reads what the list would put in, LOD reads the
    /// quality and the estimate.
    fn entered_step(&mut self, cx: &mut PageCx<'_>) {
        let s = &self.state;
        let idle = s.finding.is_none() && s.found.is_none() && s.find_failed.is_none();
        // The Nexus key's status is read again when the Mods step opens: it may have changed on the Settings
        // page since the wizard read it, and a read that failed is tried again.
        if s.step == Step::Mods && self.nexus.status != Fetch::Loading {
            self.nexus.status = Fetch::Idle;
        }
        match s.step {
            Step::Game if idle && s.game.saved.is_none() && s.game.draft.is_empty() => {
                self.find(cx, Key::NewVegas);
            }
            Step::Game => self.read_game_info(cx),
            Step::Storage if s.space == Fetch::Idle || matches!(s.space, Fetch::Failed(_)) => {
                self.read_space(cx);
            }
            Step::Engine if s.instance_step == InstanceStep::Idle => {
                if s.instance().is_some_and(|i| runs_on_engine(&i)) {
                    self.state.instance_step = InstanceStep::Made;
                }
            }
            Step::Ttw => {
                // TTW checks the room the storage folder has, so it reads the space too: a person who resumes here
                // never saw the Storage step.
                let room_unread = s.space == Fetch::Idle;
                let looking = idle
                    && s.ttw == Choice::Undecided
                    && s.fallout3.saved.is_none()
                    && s.fallout3.draft.is_empty();
                let package = s.ttw == Choice::Undecided
                    && s.ttw_package.saved.is_none()
                    && s.ttw_package.draft.is_empty();
                if looking {
                    self.find(cx, Key::Fallout3);
                }
                if package {
                    if !self.disks.package_scanned {
                        self.find_package(cx);
                    } else if self.disks.package.is_some() {
                        self.state.package_search = PackageSearch::Looking;
                    } else if self.disks.package_missed {
                        self.state.package_search = PackageSearch::NotFound;
                    }
                }
                if room_unread {
                    self.read_space(cx);
                }
            }
            // The quality is read again when the LOD step opens: a read that failed this visit is not asked on
            // every frame while the step is shown.
            Step::Lod => self.extras.quality_asked = false,
            _ => {}
        }
    }

    /// What the Profile and LOD steps read when they are shown, also when the wizard resumed on them.
    fn read_what_the_step_shows(&mut self, cx: &mut PageCx<'_>) {
        if self.state.config.ready().is_none() || self.state.instance_step != InstanceStep::Made {
            return;
        }
        match self.state.step {
            Step::Ttw if self.state.ttw == Choice::Chosen && !self.extras.ttw_version_asked => {
                self.read_ttw_version(cx);
            }
            Step::Profile if self.state.existing == Fetch::Idle => self.read_existing(cx),
            Step::Profile
                if self.state.list_plan == Fetch::Idle
                    && matches!(self.state.existing, Fetch::Ready(_) | Fetch::Failed(_)) =>
            {
                self.read_list_plan(cx);
            }
            Step::Mods
                if self.state.list_plan == Fetch::Idle
                    && matches!(self.state.existing, Fetch::Ready(_) | Fetch::Failed(_)) =>
            {
                self.read_list_plan(cx);
            }
            Step::Lod if !self.extras.quality_asked => self.read_quality(cx),
            _ => {}
        }
    }

    fn busy(&self) -> bool {
        self.state.saving()
            || matches!(
                self.state.instance_step,
                InstanceStep::Initialising | InstanceStep::Targeting
            )
            || self.state.far == Far::Building
            || matches!(self.state.ttw_run, TtwRun::Installing(..))
            || self.state.list_install == Fetch::Loading
    }

    fn pending_is_empty(&mut self) -> bool {
        self.pending.is_empty() && !self.busy()
    }
}

impl Page for Setup {
    fn view(&self) -> View {
        View::Flow(Flow::Setup)
    }

    fn title(&self) -> &'static str {
        msg::FLOW_SETUP
    }

    fn state_line(&self) -> String {
        // Welcome has no count.
        if self.state.step == Step::Welcome {
            return String::new();
        }
        let steps = bar_steps(&self.state);
        let n = steps
            .iter()
            .position(|s| *s == self.state.step)
            .unwrap_or(0)
            + 1;
        STATE_STEP
            .replace("{n}", &n.to_string())
            .replace("{total}", &steps.len().to_string())
    }

    fn restore(&mut self, state: &crate::store::AppState) {
        self.restored.clone_from(&state.shared.setup);
    }

    fn capture(&self, state: &mut crate::store::AppState) {
        state.shared.setup = if self.state.config.ready().is_some() {
            self.state.progress()
        } else {
            self.restored.clone()
        };
    }

    fn pinned(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // The step bar stays under the top bar while the step scrolls.
        if self.state.config.ready().is_some() && self.state.step != Step::Welcome {
            let steps = bar_steps(&self.state);
            let names: Vec<&str> = steps.iter().map(|s| rail_name(*s)).collect();
            let at = steps
                .iter()
                .position(|s| *s == self.state.step)
                .unwrap_or(0);
            stepper::setup_bar(ui, cx.tokens, &names, at);
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.state.config.ready().is_none() {
            return;
        }
        self.buttons(ui, cx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        // Rows are `ROWS_GAP` apart and the shared blocks add the rest of `CARD_GAP` themselves.
        ui.spacing_mut().item_spacing.y = crate::layout::ROWS_GAP;
        let returned = self.visits.returned(ui.ctx());
        if std::mem::take(&mut cx.shell.restart_setup) {
            cx.shell.setup = super::SetupOffer::Open;
            // Run setup again forgets what the wizard remembered and starts at Welcome.
            self.restored = Progress::default();
            self.state = State::default();
            self.extras = Extras::default();
            self.disks.forget_package();
            // The key's row starts over too: its status is read again and nothing typed is kept.
            self.nexus = nexus::State::default();
            self.nexus_pending = Pending::default();
            self.nexus_replacing = false;
        } else if returned {
            // The key may have changed on the Settings page while the wizard was away: it is read again, also
            // when a job that still runs keeps the rest of the wizard as it was.
            if self.nexus.status != Fetch::Loading {
                self.nexus.status = Fetch::Idle;
            }
            if self.pending_is_empty() {
                // Opened again: start from what is saved, at the step it was left on unless it ran to its end.
                if self.state.config.ready().is_some() {
                    self.restored = self.state.progress();
                }
                self.state = State::default();
                self.extras = Extras::default();
            }
        }
        if self.state.config == Fetch::Idle {
            let first = !self.visits.loaded;
            self.visits.loaded = true;
            self.load(cx, first);
        }
        // The other profiles' names only grow while the wizard is open, so a name taken stays taken.
        for name in &cx.shell.profile_names {
            if *name != cx.shell.active_profile && !self.state.other_profiles.contains(name) {
                self.state.other_profiles.push(name.clone());
            }
        }
        self.take_answers(cx);
        // The state may have been started over (Run setup again) while the list's install runs: the job is still
        // there, so the step still says so, offers Cancel and no second install.
        if self.list_job.is_some() {
            self.state.list_install = Fetch::Loading;
        }
        self.take_picked(cx);
        self.take_copies(cx);
        self.take_package_search(cx);
        self.take_ttw_version();
        self.track_far(cx);
        self.track_ttw(cx);
        self.read_what_the_step_shows(cx);
        self.drive_next(cx);
        let t = *cx.tokens;
        match &self.state.config {
            Fetch::Idle | Fetch::Loading => {
                let _ = widgets::card(ui, |ui| mark(ui, &t, Mark::Working, READING));
                return;
            }
            Fetch::Failed(why) => {
                error_block(ui, &t, &UNREADABLE, Some(why));
                if ui.button(RETRY).clicked() {
                    self.state.config = Fetch::Idle;
                }
                return;
            }
            Fetch::Ready(_) => {}
        }
        // The page never asks for more than the window has, so a long line wraps instead of widening it.
        let room = (ui.ctx().content_rect().width() - 48.0).max(200.0);
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width().min(room).min(900.0));
            self.step_page(ui, cx);
        });
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

/// How a finished `raul lod generate` left the far view.
fn far_outcome(result: &Result<Output, String>) -> Far {
    // A run that was stopped on purpose is not a failure, whatever it exited with and even without a closing line:
    // the step is undecided again, with Later and Build now, as the demo's wizard is while nothing is built or put
    // off.
    if matches!(result, Ok(out) if says_cancelled(&out.stdout)) {
        return Far::Undecided;
    }
    let outcome = match result {
        Ok(out) => read_result(&out.stdout).map_err(|why| {
            if out.code == Some(0) {
                why
            } else {
                failure_of(out)
            }
        }),
        Err(why) => Err(why.clone()),
    };
    match outcome {
        Ok(o) if o.status == Status::Success => Far::Built,
        Ok(o) => Far::Failed(
            o.error
                .map_or_else(|| LOD_NOT_BUILT.to_owned(), |(_, message)| message),
        ),
        Err(why) => Far::Failed(why),
    }
}

/// Whether the stream of a `raul lod generate` has a result that says the run was cancelled.
fn says_cancelled(stdout: &str) -> bool {
    use raul_ui_model::events::{Event, parse_line};
    stdout
        .lines()
        .filter_map(|line| parse_line(line).ok())
        .any(|line| {
            matches!(
                line.event,
                Event::Result { result }
                    if result["contract"] == "raul-lod-result"
                        && result["schema_version"] == 1
                        && result["status"] == "cancelled"
            )
        })
}

impl Setup {
    fn step_page(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        match self.state.step {
            Step::Welcome => welcome(ui, &t),
            Step::Game => self.game(ui, cx),
            Step::Storage => self.storage(ui, cx),
            Step::Engine => self.engine(ui, cx),
            Step::Ttw => self.ttw(ui, cx),
            Step::Profile => self.profile(ui, cx),
            Step::Mods => self.mods(ui, cx),
            Step::Lod => self.lod(ui, cx),
            Step::Done => self.done(ui, cx),
        }
    }

    /// The typed path of a folder row, for a machine where no dialog opens: the same field Settings has.
    fn typed_field(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, key: Key) {
        let t = *cx.tokens;
        let (label, hint) = match key {
            Key::NewVegas => (LABEL_GAME, HINT_GAME),
            Key::Fallout3 => (LABEL_FALLOUT3, HINT_FALLOUT3),
            Key::TtwPackage | Key::Instance => (LABEL_PACKAGE, HINT_PACKAGE),
            Key::StorageRoot => (LABEL_STORAGE, HINT_STORAGE),
        };
        let left = self
            .state
            .field_mut(key)
            .is_some_and(|f| path_field(ui, &t, f, label, hint, key != Key::Fallout3));
        if left {
            self.save(cx, key);
        }
    }

    /// Whether the typed path of `key` shows: no dialog can open here, or one just said so.
    fn typing(&self, cx: &PageCx<'_>, key: Key) -> bool {
        self.extras.typed.contains(&key) || !cx.shell.picker.available()
    }

    /// One row of a folder or file: its name and path, then Find when it has one, Browse… and the status. One row
    /// only: the typed path shows under it when no dialog can open.
    #[allow(clippy::too_many_arguments)]
    fn path_row(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        key: Key,
        name: &str,
        sub: &str,
        status: (Mark, &str),
        find: Option<Finder>,
        locked: bool,
    ) {
        let t = *cx.tokens;
        let open = cx.shell.picker.is_open() || locked;
        let (mut browse, mut found) = (false, false);
        wrow(ui, &t, name, Some(sub), |ui| {
            if let Some(finder) = find {
                let mut button = ui
                    .add_enabled_ui(finder == Finder::On, |ui| {
                        widgets::button_icon(ui, ButtonKind::Quiet, Some(Icon::Search), FIND)
                    })
                    .inner;
                if let Finder::Off(Some(why)) = finder {
                    button = button.on_disabled_hover_text(why);
                }
                found = button.clicked();
            }
            browse = ui
                .add_enabled_ui(!open, |ui| {
                    widgets::button_icon(ui, ButtonKind::Quiet, Some(Icon::Folder), BROWSE)
                })
                .inner
                .clicked();
            mark(ui, &t, status.0, status.1);
        });
        if browse {
            self.browse(cx, key);
        }
        if found {
            match key {
                Key::TtwPackage => {
                    // Find is the person's own wish for another look: the picker lists the folder again too.
                    self.disks.ttw_files = None;
                    self.find_package(cx);
                }
                _ => self.find(cx, key),
            }
        }
        if self.typing(cx, key) {
            ui.label(RichText::new(NO_DIALOG).color(t.muted.color()));
            self.typed_field(ui, cx, key);
        }
    }

    /// The Find of a folder row, which asks `raul detect`.
    fn folder_finder(&self) -> Finder {
        if !available(&detect_command()) {
            Finder::Off(Some(FIND_WAITING))
        } else if self.state.finding.is_some() {
            Finder::Off(Some(FIND_RUNNING))
        } else {
            Finder::On
        }
    }

    fn game(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_GAME, None);
        let s = &self.state;
        let refused = matches!(s.game.save, Save::Refused(_) | Save::Failed(_));
        let looking = s.finding == Some(Key::NewVegas);
        let nothing = s.found == Some(None) && s.game.saved.is_none();
        let ok = s.game.saved.is_some() && !s.game.changed() && !refused;
        let (m, word) = if looking {
            (Mark::Working, ST_LOOKING)
        } else if self.being_saved(Key::NewVegas) {
            (Mark::Working, ST_SAVING)
        } else if ok {
            (Mark::Ok, ST_FOUND)
        } else if refused {
            (Mark::Problem, ST_WRONG)
        } else if nothing {
            (Mark::Problem, ST_NOT_FOUND)
        } else {
            (Mark::Unset, ST_NOT_CHECKED)
        };
        let sub = if looking {
            LOOKING_IN.to_owned()
        } else {
            path_or(&s.game, NO_FOLDER)
        };
        let finder = self.folder_finder();
        let info = ok
            .then(|| s.game_info.as_ref().map(GameInfo::line))
            .flatten();
        let find_failed = s.find_failed.clone();
        let wrong_path = !s.game.draft.trim().is_empty();
        let not_found = nothing && !s.game.changed();
        self.path_row(
            ui,
            cx,
            Key::NewVegas,
            ROW_GAME,
            &sub,
            (m, word),
            Some(finder),
            false,
        );
        if let Some(why) = find_failed.filter(|w| w != WAITING.what) {
            crate::widgets::copyable(ui, RichText::new(why).monospace().color(t.muted.color()));
        }
        if (refused && wrong_path) || (not_found && !looking) {
            let title = if refused { BAN_WRONG } else { BAN_NOT_FOUND };
            if setup_view::banner_with_button(
                ui,
                &t,
                Mark::Problem,
                title,
                BAN_FIND_BODY,
                (BROWSE, Some(Icon::Folder)),
                ButtonKind::Primary,
            ) && !cx.shell.picker.is_open()
            {
                self.browse(cx, Key::NewVegas);
            }
        }
        if let Some(line) = info {
            note(ui, &t, &line);
        } else if ok && self.extras.info_error {
            // The version read failed this visit: it is said, muted, so "Found" alone never hides it.
            note(ui, &t, INFO_FAILED);
        }
    }

    fn storage(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_STORAGE, None);
        let s = &self.state;
        let low = s.low_space();
        let free = s.free_gb();
        // While the folder is being saved, the row says so (the Game step does the same): the space of a folder
        // that is not there yet is not what the row stands for.
        let (m, word) = if self.being_saved(Key::StorageRoot) {
            (Mark::Working, ST_SAVING.to_owned())
        } else {
            match (&s.space, free) {
                (Fetch::Loading, _) => (Mark::Working, ST_READING.to_owned()),
                (_, Some(g)) if low => (Mark::Warning, ST_FREE.replace("{n}", &g.to_string())),
                (_, Some(g)) => (Mark::Ok, ST_FREE.replace("{n}", &g.to_string())),
                _ => (Mark::Unset, ST_FREE_UNKNOWN.to_owned()),
            }
        };
        let sub = path_or(&s.storage, NO_FOLDER);
        self.path_row(
            ui,
            cx,
            Key::StorageRoot,
            ROW_STORAGE,
            &sub,
            (m, &word),
            None,
            false,
        );
        // A path the configuration refused is said under the row, as the TTW step says its refusals.
        if let Some(why) = refusal_of(&self.state.storage) {
            crate::widgets::copyable(ui, RichText::new(why).color(t.err.color()));
        }
        let fraction = free.map(|g| {
            #[allow(clippy::cast_precision_loss)]
            let f = NEEDED_GB as f32 / g.max(1) as f32;
            f.min(1.0)
        });
        let tone = if low {
            widgets::Tone::Warn
        } else {
            widgets::Tone::Accent
        };
        space_row(ui, &t, fraction, tone);
        if low
            && setup_view::banner_with_button(
                ui,
                &t,
                Mark::Warning,
                BAN_LOW,
                BAN_LOW_BODY,
                (PICK_ANOTHER_DRIVE, None),
                ButtonKind::Ghost,
            )
            && !cx.shell.picker.is_open()
        {
            self.browse(cx, Key::StorageRoot);
        }
        note(ui, &t, STORAGE_NOTE);
    }

    fn engine(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_ENGINE, None);
        let title = cx
            .shell
            .engine_version
            .as_ref()
            .map_or_else(|| ROW_ENGINE.to_owned(), |v| format!("{ROW_ENGINE} {v}"));
        let (m, word) = match &self.state.instance_step {
            InstanceStep::Idle => (Mark::Unset, ST_ENGINE_NOT),
            InstanceStep::Initialising | InstanceStep::Targeting => {
                (Mark::Working, ST_ENGINE_WORKING)
            }
            InstanceStep::Made => (Mark::Ok, ST_ENGINE_READY),
            InstanceStep::Failed(_) => (Mark::Problem, ST_ENGINE_FAILED),
        };
        wrow(ui, &t, &title, Some(ENGINE_SUB), |ui| mark(ui, &t, m, word));
        match &self.state.instance_step {
            InstanceStep::Initialising | InstanceStep::Targeting => {
                let what = if self.state.instance_step == InstanceStep::Initialising {
                    INITIALISING
                } else {
                    TARGETING
                };
                crate::blocks::sunk_card(ui, &t, |ui| {
                    ui.label(name_text(ui, what));
                    ui.add_space(8.0);
                    widgets::job_progress_timed(ui, "instance", None, "", None);
                });
            }
            InstanceStep::Failed(why) => error_block(ui, &t, &SET_UP_FAILED, Some(why)),
            InstanceStep::Idle | InstanceStep::Made => {}
        }
        let (target, init) = self.engine_commands();
        if self.state.instance_step == InstanceStep::Idle
            && !(available(&target) && available(&init))
        {
            note(ui, &t, SET_UP_WAITING);
        }
    }

    /// The two commands the Engine step can run: pointing at the engine, and making the Instance first.
    fn engine_commands(&self) -> (Command, Command) {
        let instance = self.state.instance().unwrap_or_default();
        let game = self.state.game.saved.clone().unwrap_or_default();
        (
            target_command(&instance),
            init_and_profile_command(&game, &instance),
        )
    }

    /// Whether the storage folder has room for TTW; room that is not known is room.
    fn ttw_room(&self) -> bool {
        self.state
            .space
            .ready()
            .is_none_or(|free| *free >= DEFAULT_NEEDED_BYTES)
    }

    #[allow(clippy::too_many_lines)]
    fn ttw(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading_tagged(ui, &t, TITLE_TTW, Some(TAG_OPTIONAL), Some(SUB_TTW));
        let s = &self.state;
        // The Fallout 3 row.
        let looking = s.finding == Some(Key::Fallout3);
        let have = !s.fallout3.draft.trim().is_empty() || s.fallout3.saved.is_some();
        let refused = matches!(s.fallout3.save, Save::Refused(_) | Save::Failed(_));
        let (m, word) = if looking {
            (Mark::Working, ST_LOOKING)
        } else if refused {
            (Mark::Problem, ST_NOT_FOUND)
        } else if have {
            (Mark::Ok, ST_FOUND)
        } else if s.found == Some(None) {
            (Mark::Problem, ST_NOT_FOUND)
        } else {
            (Mark::Unset, ST_NOT_CHECKED)
        };
        let sub = if looking {
            ST_LOOKING.to_owned()
        } else {
            path_or(&s.fallout3, NO_FOLDER)
        };
        let fo3_refusal = refusal_of(&s.fallout3);
        let installing = matches!(self.state.ttw_run, TtwRun::Installing(..));
        let locked = self.state.ttw != Choice::Undecided || installing;
        // A choice that was made locks the rows without a word of its own; a running install says it runs.
        let lock = Finder::Off(installing.then_some(TTW_INSTALLING));
        let fallout3_finder = if locked { lock } else { self.folder_finder() };
        self.path_row(
            ui,
            cx,
            Key::Fallout3,
            ROW_FALLOUT3,
            &sub,
            (m, word),
            Some(fallout3_finder),
            locked,
        );
        if let Some(why) = fo3_refusal {
            crate::widgets::copyable(ui, RichText::new(why).color(t.err.color()));
        }
        // The installer file row.
        let s = &self.state;
        let have = !s.ttw_package.draft.trim().is_empty() || s.ttw_package.saved.is_some();
        let refused = matches!(s.ttw_package.save, Save::Refused(_) | Save::Failed(_));
        let (m, word) = if s.package_search == PackageSearch::Looking {
            (Mark::Working, ST_LOOKING)
        } else if refused {
            (Mark::Problem, ST_NOT_FOUND)
        } else if have {
            (Mark::Ok, ST_FOUND)
        } else if s.package_search == PackageSearch::NotFound {
            (Mark::Problem, ST_NOT_FOUND)
        } else {
            (Mark::Unset, ST_NOT_CHECKED)
        };
        let sub = if s.package_search == PackageSearch::Looking {
            ST_LOOKING.to_owned()
        } else {
            path_or(&s.ttw_package, NO_FILE)
        };
        let package_refusal = refusal_of(&s.ttw_package);
        let package_finder = if locked {
            lock
        } else if self.disks.package.is_some() {
            Finder::Off(Some(FIND_RUNNING))
        } else {
            Finder::On
        };
        self.path_row(
            ui,
            cx,
            Key::TtwPackage,
            ROW_PACKAGE,
            &sub,
            (m, word),
            Some(package_finder),
            locked,
        );
        if let Some(why) = package_refusal {
            crate::widgets::copyable(ui, RichText::new(why).color(t.err.color()));
        }
        match &self.state.ttw_run {
            TtwRun::Installing(percent, phase) => {
                let phase = if phase.is_empty() {
                    ST_ENGINE_WORKING
                } else {
                    phase.as_str()
                };
                ui.add_space(8.0);
                crate::blocks::sunk_card(ui, &t, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(name_text(ui, phase));
                        if let Some(p) = percent {
                            ui.label(RichText::new(format!("{p} %")).color(t.muted.color()));
                        }
                    });
                    ui.add_space(8.0);
                    widgets::job_progress_timed(
                        ui,
                        "ttw",
                        percent.map(|p| f32::from(p) / 100.0),
                        "",
                        None,
                    );
                });
            }
            TtwRun::Failed(why) => {
                ui.add_space(8.0);
                error_block(ui, &t, &TTW_FAILED, Some(why));
            }
            TtwRun::Idle => {}
        }
        match self.state.ttw {
            Choice::Chosen => {
                let title = self.extras.ttw_version.as_ref().map_or_else(
                    || BAN_TTW_ADDED.to_owned(),
                    |v| BAN_TTW_ADDED_VERSION.replace("{v}", v),
                );
                banner(ui, &t, Mark::Ok, &title, BAN_TTW_ADDED_BODY);
            }
            Choice::Skipped => banner(ui, &t, Mark::Info, BAN_TTW_SKIPPED, BAN_TTW_SKIPPED_BODY),
            Choice::Undecided if !self.ttw_room() => {
                let free = self.state.free_gb().unwrap_or(0);
                let body = BAN_TTW_SPACE_BODY
                    .replace("{need}", &(DEFAULT_NEEDED_BYTES / GB).to_string())
                    .replace("{free}", &free.to_string());
                banner(ui, &t, Mark::Warning, BAN_TTW_SPACE, &body);
            }
            Choice::Undecided => {}
        }
    }

    fn profile(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_PROFILE, Some(SUB_PROFILE));
        let ttw_added = self.state.ttw == Choice::Chosen;
        let mut offered = Vec::new();
        if self.state.profile_has_mods() {
            offered.push(Starting::Keep);
        }
        offered.extend(Starting::ALL);
        let cards: Vec<(Starting, String, String)> = offered
            .iter()
            .map(|s| {
                let (about, facts) = match s {
                    Starting::Keep => (PROFILE_KEEP_ABOUT.to_owned(), self.keep_facts()),
                    Starting::Beautiful => (
                        PROFILE_BEAUTIFUL_ABOUT.to_owned(),
                        self.beautiful_facts(ttw_added),
                    ),
                    Starting::Empty => (
                        PROFILE_EMPTY_ABOUT.to_owned(),
                        PROFILE_EMPTY_FACTS.to_owned(),
                    ),
                };
                (*s, about, facts)
            })
            .collect();
        let wide = ui.available_width() >= 560.0;
        let width = if wide {
            (ui.available_width() - 10.0) / 2.0
        } else {
            ui.available_width()
        };
        let mut chosen = None;
        let shown: Vec<Card<'_>> = cards
            .iter()
            .map(|(s, about, facts)| Card {
                title: s.card(),
                about,
                facts,
                chosen: self.state.starting == *s,
                empty: *s == Starting::Empty,
            })
            .collect();
        // Every card is as tall as the tallest, so the cards are one size whatever their words.
        let height = shown
            .iter()
            .map(|c| setup_view::card_height(ui, &t, c, width))
            .fold(0.0_f32, f32::max);
        // The cards take no press while the list's Mods are being put in: a choice mid-install would tear the
        // step apart, so the cards draw without their hover instead of staying clickable but inert.
        let installing = self.state.list_install == Fetch::Loading;
        let mut draw = |ui: &mut egui::Ui, (s, _, _): &(Starting, String, String)| {
            let at = cards.iter().position(|c| c.0 == *s).unwrap_or(0);
            if setup_view::profile_card(ui, &t, &shown[at], (width, height), !installing) {
                chosen = Some(*s);
            }
        };
        if wide {
            for row in cards.chunks(2) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for c in row {
                        draw(ui, c);
                    }
                });
                ui.add_space(10.0);
            }
        } else {
            for c in &cards {
                draw(ui, c);
                ui.add_space(10.0);
            }
        }
        if let Some(s) = chosen {
            self.choose_profile(cx, s);
        }
        match self.state.profile_name() {
            Err(NameError::Duplicate) => {
                if let Some(text) = NameError::Duplicate.text(Named::Profile) {
                    crate::widgets::copyable(ui, RichText::new(text).color(t.err.color()));
                }
            }
            Err(NameError::TooLong) => {
                // The name is too long, not taken: the error says what is wrong with it. The name dialog has no
                // words for it (the demo's name field takes no more than NAME_MAX characters), so the step says it.
                let text = PROFILE_TOO_LONG.replace("{n}", &NAME_MAX.to_string());
                crate::widgets::copyable(ui, RichText::new(text).color(t.err.color()));
            }
            Err(_) | Ok(_) => {}
        }
        if let Fetch::Failed(why) = &self.state.list_install {
            ui.add_space(8.0);
            error_block(ui, &t, &LIST_FAILED, Some(why));
        }
    }

    /// The Instance's profile with its name and Mods, for the cards that speak of it.
    fn existing_line(&self) -> (String, usize) {
        self.state.existing.ready().map_or_else(
            || (self.state.profile.clone(), 0),
            |e| (e.profile.clone(), e.mods),
        )
    }

    fn keep_facts(&self) -> String {
        let (name, mods) = self.existing_line();
        format!("{name} · {mods} mods on")
    }

    /// What the Beautiful card says it holds, from what `raul modlist install --dry-run` read.
    fn beautiful_facts(&self, ttw_added: bool) -> String {
        let mut line = match &self.state.list_plan {
            Fetch::Ready(p) => {
                let mut s = format!("{} mods", p.total());
                if p.installable > 0 {
                    let _ = write!(s, " · {} ready in your downloads", p.installable);
                }
                if p.to_download > 0 {
                    let _ = write!(s, " · {} to download", p.to_download);
                }
                s
            }
            Fetch::Failed(why) => why.clone(),
            Fetch::Idle | Fetch::Loading => PROFILE_READING.to_owned(),
        };
        line.push_str(" · ");
        line.push_str(PROFILE_NEEDS_TTW);
        if !ttw_added {
            line.push_str(", ");
            line.push_str(PROFILE_ADD_TTW_LATER);
        }
        line
    }

    /// What the list comes to in this Instance: the read of the install once it ran, else the dry run.
    fn mods_plan(&self) -> Option<&ListPlan> {
        match (&self.state.list_install, &self.state.list_plan) {
            (Fetch::Ready(p), _) | (_, Fetch::Ready(p)) => Some(p),
            _ => None,
        }
    }

    /// The Mods of a Mod list: the Nexus key, what the list comes to, and the install. Skip for now leaves them to the
    /// Mods page; LOD waits for them.
    fn mods(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        self.take_nexus_answers(cx);
        if self.nexus.status == Fetch::Idle {
            self.start_nexus(cx, nexus::Op::Idle);
        }
        let about = MODS_ABOUT.replace("{list}", self.state.starting.card());
        heading(ui, &t, TITLE_MODS, Some(&about));
        self.nexus_row(ui, cx);
        ui.add_space(10.0);
        if let Fetch::Failed(why) = &self.state.list_plan {
            error_block(ui, &t, &LIST_FAILED, Some(why));
        }
        if let Fetch::Failed(why) = &self.state.list_install {
            error_block(ui, &t, &LIST_FAILED, Some(why));
        }
        if self.state.list_install == Fetch::Loading {
            ui.label(RichText::new(MODS_INSTALLING).color(t.muted.color()));
            // What the install reports so far: the files it fetches, and its last line.
            if let Some(job) = self
                .list_job
                .and_then(|id| cx.jobs.table().get(id))
                .cloned()
            {
                let last = job.log_tail.last().cloned().unwrap_or_default();
                ui.label(
                    RichText::new(format!("{} · {last}", job.progress_text()))
                        .color(t.muted.color()),
                );
                #[allow(clippy::cast_precision_loss)] // counts of files, far below 2^24
                let fraction = job
                    .total
                    .map(|of| (job.done as f32 / of.max(1) as f32).min(1.0));
                widgets::job_progress_timed(ui, "list-install", fraction, "", None);
            }
        }
        let Some(p) = self.mods_plan().cloned() else {
            if self.state.list_plan == Fetch::Loading || self.state.list_plan == Fetch::Idle {
                ui.label(RichText::new(MODS_READING).color(t.muted.color()));
            }
            return;
        };
        let ready = match &self.state.list_install {
            Fetch::Ready(_) => 0,
            _ => p.installable,
        };
        let tiles = [
            (MODS_TILE_PRESENT, p.present, Some(t.ok)),
            (MODS_TILE_READY, ready, None),
            (MODS_TILE_DOWNLOAD, p.to_download, Some(t.warn)),
            (MODS_TILE_HELD, p.held, None),
        ];
        ui.columns(4, |cols| {
            for (col, (label, n, tone)) in cols.iter_mut().zip(tiles) {
                widgets::card(col, |ui| {
                    // The names wrap: four columns at the narrow window leave little room for one.
                    ui.add(egui::Label::new(RichText::new(label).color(t.muted.color())).wrap());
                    ui.label(
                        RichText::new(n.to_string())
                            .size(22.0)
                            .strong()
                            .color(tone.unwrap_or(t.text).color()),
                    );
                });
            }
        });
        self.list_of_mods(ui, cx, &t);
    }

    /// Every Mod of the list with where it stands, under the tiles: the search and the filter, then the groups, drawn
    /// by the Collections page's own list. A Mod's switch is not offered here; the Mods page has it.
    fn list_of_mods(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some((doc, rows)) = self.list.rows() else {
            if let Some(why) = &self.list.failed {
                ui.add_space(12.0);
                ui.label(
                    RichText::new(MODS_LIST_UNREAD.replace("{why}", why)).color(t.muted.color()),
                );
            }
            return;
        };
        let counts = Counts::of(&rows);
        ui.add_space(12.0);
        collections::filter_bar(ui, &mut self.list_view, &counts);
        let marks: Vec<RowMarks> = rows.iter().map(|_| RowMarks::default()).collect();
        self.list_view.scope = format!("setup-mods\u{1f}{}", doc.id);
        for (event, i) in collections::plan_groups(ui, &mut self.list_view, &doc, &rows, &marks) {
            match event {
                Event::Open => {
                    if let Some(url) = rows[i].page.as_deref().filter(|u| lists_model::openable(u))
                    {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                    }
                }
                Event::Answer => {
                    cx.shell.task = Some(Task::InstallMod);
                    cx.shell.go_to = Some(View::Page(PageId::Mods));
                }
                Event::Toggle
                | Event::Switch(_)
                | Event::ShowLog
                | Event::CopyReason
                | Event::Download
                | Event::Install => {}
            }
        }
    }

    /// The Nexus key row of the Mods step, as the demo draws it: the words, and at the end of the row the key's
    /// controls, the field taking the room they leave. Narrow, the words sit above the same controls across the card.
    /// The key is typed into a masked field and never drawn back; a saved key shows its mask.
    fn nexus_row(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        if cx.dialogs.take_answer(NEXUS_REMOVE_DIALOG) == Some(crate::dialog::Answer::Confirmed) {
            self.start_nexus(cx, nexus::Op::Clearing);
        }
        let busy = self.nexus.busy() || self.nexus.status == Fetch::Loading;
        let status = self.nexus.status.ready().cloned();
        let saved = status.as_ref().is_some_and(KeyStatus::key_set);
        let hint = if saved {
            NEXUS_HINT_SAVED
        } else {
            NEXUS_HINT_NEW
        };
        let mut press = KeyPress::default();
        let mut ask = None;
        widgets::card(ui, |ui| {
            if ui.available_width() >= NEXUS_WIDE_MIN {
                ui.horizontal(|ui| {
                    let words = (ui.available_width() * NEXUS_WORDS_SHARE)
                        .clamp(NEXUS_WORDS_MIN, NEXUS_WORDS_MAX);
                    ui.allocate_ui_with_layout(
                        egui::vec2(words, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| nexus_words(ui, &t, hint),
                    );
                    ui.add_space(NEXUS_ROW_GAP);
                    press = self.nexus_controls(ui, &t, busy, saved);
                });
            } else {
                ui.vertical(|ui| {
                    nexus_words(ui, &t, hint);
                    press = self.nexus_controls(ui, &t, busy, saved);
                });
            }
            // The account and what the key is kept in, under the key once one is saved and not being replaced.
            if let Some(status) = status.as_ref().filter(|_| saved && !self.nexus_replacing) {
                nexus_account_rows(
                    ui,
                    &t,
                    status,
                    busy,
                    self.nexus.op == Op::Checking,
                    self.nexus.failed.as_deref(),
                    &mut ask,
                );
            } else if let Some(why) = &self.nexus.failed {
                crate::widgets::copyable(ui, RichText::new(why).color(t.err.color()));
            } else if let Fetch::Failed(why) = &self.nexus.status {
                // A status read that failed is said too, so the row never looks like "no key" when the read
                // itself could not be made.
                crate::widgets::copyable(ui, RichText::new(why).color(t.err.color()));
            }
        });
        if press.remove {
            open_remove(cx);
        }
        if let Some(on) = press.replace {
            self.nexus_replacing = on;
            self.nexus.draft.0.clear();
        }
        if (press.save || press.enter) && !self.nexus.draft.is_empty() && !busy {
            self.start_nexus(cx, nexus::Op::Saving);
        }
        if let Some(op) = ask {
            self.start_nexus(cx, op);
        }
    }

    /// The key's controls at the end of the row, right to left: the buttons first, then the field takes what is left.
    /// A saved key that is not being replaced shows its mask with Replace and Remove… instead.
    fn nexus_controls(
        &mut self,
        ui: &mut egui::Ui,
        t: &Tokens,
        busy: bool,
        saved: bool,
    ) -> KeyPress {
        let mut press = KeyPress::default();
        let outside = self
            .nexus
            .status
            .ready()
            .is_some_and(|s| s.source == Some(Source::Env));
        let field = !saved || self.nexus_replacing;
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if self.nexus.op == Op::Saving {
                mark(ui, t, Mark::Working, NEXUS_SAVING);
            } else if field {
                if self.nexus_replacing
                    && widgets::small_button(ui, ButtonKind::Ghost, NEXUS_CANCEL).clicked()
                {
                    press.replace = Some(false);
                }
                press.save = nexus_buttons(ui, busy, self.nexus.draft.is_empty());
                let response = widgets::TextField::new(&mut self.nexus.draft.0, NEXUS_PASTE)
                    .password()
                    .enabled(!busy)
                    .show(ui)
                    .accessible_name(NEXUS_LABEL);
                press.enter =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            } else {
                let (replacing, removing) = saved_key(ui, t, outside, busy);
                press.replace = replacing.then_some(true);
                press.remove = removing;
            }
        });
        press
    }

    /// Starts `op` on the Nexus key: a read, a save or a check (docs/adr/0024). The same jobs the Settings page runs.
    fn start_nexus(&mut self, cx: &mut PageCx<'_>, op: nexus::Op) {
        use raul_ui_service::nexus::NexusOp;
        let job = match op {
            nexus::Op::Idle => NexusOp::Status,
            nexus::Op::Clearing => NexusOp::Clear,
            nexus::Op::Checking => NexusOp::Check,
            nexus::Op::Saving => {
                let to_file = self
                    .nexus
                    .status
                    .ready()
                    .is_some_and(KeyStatus::saves_to_file);
                match raul_core::nexus::Secret::new(&self.nexus.draft.0) {
                    Ok(secret) => {
                        self.nexus.draft.take();
                        NexusOp::Save { secret, to_file }
                    }
                    Err(why) => {
                        self.nexus.failed = Some(why.to_string());
                        return;
                    }
                }
            }
        };
        if let Ok(id) = cx.jobs.start_nexus(job) {
            self.nexus_pending.add(op, id);
            self.nexus.failed = None;
            if op == nexus::Op::Idle {
                self.nexus.status = Fetch::Loading;
            } else {
                self.nexus.op = op;
            }
        } else {
            let why = msg::JOB_NOT_STARTED.what.to_owned();
            if op == nexus::Op::Idle {
                self.nexus.status = Fetch::Failed(why);
            } else {
                self.nexus.failed = Some(why);
            }
        }
    }

    fn take_nexus_answers(&mut self, cx: &mut PageCx<'_>) {
        let mut saved = false;
        for (op, result) in self.nexus_pending.finished(cx.jobs) {
            let answer = result.and_then(|out| {
                if out.code == Some(0) {
                    nexus::parse(&out.stdout)
                } else {
                    Err(failure_of(&out))
                }
            });
            match answer {
                Ok(status) => {
                    self.nexus.failed = None;
                    self.nexus.status = Fetch::Ready(status);
                    if op == nexus::Op::Saving {
                        self.nexus_replacing = false;
                        saved = true;
                    }
                }
                Err(why) if op == nexus::Op::Idle => self.nexus.status = Fetch::Failed(why),
                Err(why) => self.nexus.failed = Some(why),
            }
            if op != nexus::Op::Idle {
                self.nexus.op = nexus::Op::Idle;
            }
        }
        // A saved key is checked at once, so the account and Premium show as they do on the Settings page.
        if saved {
            self.start_nexus(cx, nexus::Op::Checking);
        }
    }

    fn lod(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        heading(ui, &t, TITLE_LOD, Some(SUB_LOD));
        if self.state.mods_waiting() {
            // LOD is built from the Mods: nothing is built, and the choice waits with them. A list that could
            // not be read says so instead of a count of 0.
            let body = self
                .state
                .mods_left()
                .map_or(LOD_WAITS_UNREAD.to_owned(), |left| {
                    LOD_WAITS_BODY.replace("{n}", &left.to_string())
                });
            banner(ui, &t, Mark::Info, LOD_WAITS_TITLE, &body);
            return;
        }
        let far = self.state.far.clone();
        let picture = match far {
            Far::Building => FarState::Building,
            Far::Built => FarState::Done,
            _ => FarState::Never,
        };
        let estimate = self.extras.estimate.as_ref().map(estimate_words);
        let text = |ui: &mut egui::Ui| match &far {
            Far::Building => {
                let what = if self.state.far_phase.is_empty() {
                    ST_ENGINE_WORKING
                } else {
                    step_text(&self.state.far_phase)
                };
                ui.horizontal(|ui| {
                    ui.label(name_text(ui, what));
                    if let Some(p) = self.state.far_percent {
                        ui.label(RichText::new(format!("{p} %")).color(t.muted.color()));
                    }
                });
                ui.add_space(8.0);
                widgets::job_progress_timed(
                    ui,
                    "far",
                    self.state.far_percent.map(|p| f32::from(p) / 100.0),
                    "",
                    None,
                );
            }
            Far::Built => mark(ui, &t, Mark::Ok, ST_BUILT),
            Far::Later => mark(ui, &t, Mark::Unset, LOD_LATER),
            Far::Failed(why) => error_block(ui, &t, &LOD_FAILED, Some(why)),
            Far::Undecided => {
                let line = estimate.clone().unwrap_or_else(|| ESTIMATE_NONE.to_owned());
                ui.label(RichText::new(line).color(t.muted.color()))
                    .on_hover_text(ESTIMATE_HOVER);
            }
        };
        widgets::card(ui, |ui| {
            if ui.available_width() >= 560.0 {
                // `.farhero`: the picture and the words in 1.3fr and 1fr, 16 apart, the words level with the middle
                // of the picture.
                let total = ui.available_width();
                let picture_width = (total - layout::HERO_GAP) * 1.3 / 2.3;
                let words_width = total - layout::HERO_GAP - picture_width;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = layout::HERO_GAP;
                    let picture_height = ui
                        .allocate_ui(egui::vec2(picture_width, 0.0), |ui| hero(ui, &t, picture))
                        .response
                        .rect
                        .height();
                    ui.allocate_ui_with_layout(
                        egui::vec2(words_width, picture_height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| centred_vertically(ui, picture_height, text),
                    );
                });
            } else {
                hero(ui, &t, picture);
                ui.add_space(8.0);
                text(ui);
            }
        });
        if self.state.far == Far::Undecided
            && !available(&generate_command(
                &self.state.instance().unwrap_or_default(),
            ))
        {
            note(ui, &t, BUILD_WAITING);
        }
        self.quality(ui, cx);
    }

    /// The Quality row: the presets as the LOD page has them, writing the real texture-size settings.
    fn quality(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let known = self.extras.preset != Quality::Unknown;
        let at = match self.extras.preset {
            Quality::Is(p) => PRESETS.iter().position(|r| r.preset == p),
            Quality::Unknown | Quality::Custom => None,
        }
        .unwrap_or(usize::MAX);
        let enabled = known && self.extras.applying.is_none() && self.state.far != Far::Building;
        let labels: Vec<String> = PRESETS.iter().map(|r| r.name.to_owned()).collect();
        let clicked = widgets::card(ui, |ui| {
            // `.sech` keeps `SECTION_HEADER_GAP` between itself and what follows.
            ui.spacing_mut().item_spacing.y = 0.0;
            widgets::section_header(ui, SECTION_QUALITY);
            ui.add_space(layout::SECTION_HEADER_GAP);
            ui.horizontal_wrapped(|ui| {
                let c = ui
                    .add_enabled_ui(enabled, |ui| widgets::segmented(ui, &labels, at))
                    .inner;
                let blurb = match self.extras.preset {
                    Quality::Unknown if self.extras.quality_error => QUALITY_READ_FAILED,
                    Quality::Unknown => QUALITY_UNKNOWN,
                    Quality::Custom => QUALITY_CUSTOM,
                    Quality::Is(Preset::Performance) => super::lod::QUALITY_PERFORMANCE,
                    Quality::Is(Preset::Balanced) => super::lod::QUALITY_BALANCED,
                    Quality::Is(Preset::High) => super::lod::QUALITY_HIGH,
                };
                ui.label(RichText::new(blurb).color(t.muted.color()));
                c
            })
            .inner
        })
        .inner;
        if let Some(why) = &self.extras.quality_failed {
            error_block(ui, &t, &QUALITY_FAILED, Some(why));
        }
        if let Some(i) = clicked
            && let Some(row) = PRESETS.get(i)
            && self.extras.preset != Quality::Is(row.preset)
        {
            self.choose_quality(cx, row.preset);
        }
    }

    fn done(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let s = &self.state;
        // `.rows` keeps 6 between its rows.
        ui.spacing_mut().item_spacing.y = 6.0;
        egui::Frame::new()
            .fill(t.raise.color())
            .corner_radius(20)
            .inner_margin(egui::Margin::same(28))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 18.0;
                    setup_view::big_tick(ui, &t, 56.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(DONE_TITLE)
                                .text_style(theme::title_style())
                                .size(theme::base(ui.ctx()) * layout::REM * layout::HERO_TITLE_REM),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(DONE_LEAD)
                                    .size(
                                        theme::base(ui.ctx()) * layout::REM * layout::HERO_LEAD_REM,
                                    )
                                    .color(t.muted.color()),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        ui.add_space(12.0);
        done_row(ui, &t, ROW_DONE_GAME, |ui| {
            mark(ui, &t, Mark::Ok, ST_FOUND);
        });
        let (m, word) = match (s.free_gb(), s.low_space()) {
            (Some(g), true) => (Mark::Warning, ST_FREE.replace("{n}", &g.to_string())),
            (Some(g), false) => (Mark::Ok, ST_FREE.replace("{n}", &g.to_string())),
            // A space that was not read is not a green "Found": the row says it is being read, or not known.
            (None, _) if s.space == Fetch::Loading => (Mark::Working, ST_READING.to_owned()),
            (None, _) => (Mark::Unset, ST_FREE_UNKNOWN.to_owned()),
        };
        done_row(ui, &t, ROW_DONE_STORAGE, |ui| mark(ui, &t, m, &word));
        let engine =
            cx.shell.engine_version.clone().unwrap_or_else(|| {
                engine_built_in(raul_core::build_info::development()).to_owned()
            });
        done_row(ui, &t, ROW_ENGINE, |ui| {
            mark(ui, &t, Mark::Ok, &engine);
        });
        let (m, word) = if s.want_ttw() {
            (Mark::Ok, ST_ADDED)
        } else {
            (Mark::Unset, ST_NOT_ADDED)
        };
        done_row(ui, &t, ROW_DONE_TTW, |ui| mark(ui, &t, m, word));
        let name = s.named_profile(&cx.shell.active_profile);
        done_row(ui, &t, ROW_DONE_PROFILE, |ui| {
            let _ = widgets::tag_icon(ui, widgets::Tone::Neutral, Some(Icon::User), &name);
        });
        let (m, word) = if s.far == Far::Built {
            (Mark::Ok, ST_BUILT)
        } else {
            (Mark::Unset, ST_NOT_BUILT)
        };
        done_row(ui, &t, ROW_DONE_LOD, |ui| mark(ui, &t, m, word));
    }

    /// What a disabled Next waits for, in one line: shown on hover, since the demo shows none under the step.
    fn waits(&self) -> Option<&'static str> {
        // Next waits for the search of the game, as the demo's does: the folder it finds belongs to this step.
        if self.state.step == Step::Game && self.state.finding == Some(Key::NewVegas) {
            return Some(ST_LOOKING);
        }
        match self.state.missing() {
            Some(Missing::Game) => Some("Next needs the game folder."),
            Some(Missing::Storage) => Some("Next needs a storage folder."),
            Some(Missing::Saving) => Some("Saving the folders."),
            Some(Missing::Instance) => Some("Next needs the engine installed."),
            Some(Missing::Ttw) => Some("Install TTW or skip it to go on."),
            Some(Missing::ProfileName) => Some("Next needs a free name for the profile."),
            Some(Missing::Far) => Some("Build the far view now, or choose Later."),
            Some(Missing::Building) => Some("The far view is being built."),
            Some(Missing::TtwInstalling) => Some(TTW_INSTALLING),
            Some(Missing::ModsInstalling) => Some(MODS_INSTALLING),
            Some(Missing::ModsLeft) if matches!(self.state.list_plan, Fetch::Failed(_)) => {
                Some(MODS_UNREAD_WAIT)
            }
            Some(Missing::ModsLeft) => Some(MODS_WAIT),
            None => None,
        }
    }

    /// Next and Back with the step's own buttons between them, for the floating action bar; drawn right to left.
    #[allow(clippy::too_many_lines)]
    fn buttons(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let step = self.state.step;
        let why = self.waits();
        let left = self.state.mods_left().unwrap_or(0);
        let next_to_go = NEXT_TO_GO.replace("{n}", &left.to_string());
        let label = match step {
            Step::Welcome => START,
            Step::Done => FINISH,
            Step::Ttw if self.state.ttw == Choice::Skipped => NEXT_NO_TTW,
            Step::Mods if left > 0 && !self.state.mods_later => next_to_go.as_str(),
            _ => NEXT,
        };
        let mut go = widgets::bar_button(
            ui,
            why.is_none() && !self.state.advancing && !self.state.adding,
            ButtonKind::Primary,
            None,
            label,
        );
        if let Some(why) = why {
            go = go.on_disabled_hover_text(why);
        }
        if go.clicked() {
            if step == Step::Done {
                self.state.finished = true;
                cx.shell.go_to = Some(View::Page(PageId::Home));
            } else {
                if step == Step::Profile && matches!(self.state.list_install, Fetch::Failed(_)) {
                    self.state.list_install = Fetch::Idle;
                }
                self.state.advancing = true;
            }
        }
        match step {
            Step::Engine => {
                let failed = matches!(self.state.instance_step, InstanceStep::Failed(_));
                if failed || self.state.instance_step == InstanceStep::Idle {
                    let (target, init) = self.engine_commands();
                    let has =
                        std::path::Path::new(&self.state.instance().unwrap_or_default()).exists();
                    let can = available(&target) && (has || available(&init));
                    let label = if failed { TRY_AGAIN } else { SET_UP_ENGINE };
                    let icon = if failed { Icon::Refresh } else { Icon::Dl };
                    if widgets::bar_button(ui, can, ButtonKind::Ghost, Some(icon), label).clicked()
                    {
                        self.set_up(cx, false);
                    }
                }
            }
            Step::Ttw => match (&self.state.ttw, &self.state.ttw_run) {
                (_, TtwRun::Installing(..)) => {
                    if widgets::bar_button(
                        ui,
                        true,
                        ButtonKind::Ghost,
                        Some(Icon::Stop),
                        TTW_CANCEL,
                    )
                    .clicked()
                    {
                        self.stop_ttw(cx);
                    }
                }
                (Choice::Undecided, run) => {
                    let have = |f: &Field| !f.draft.trim().is_empty();
                    // A path the configuration refused is not installed from: the save said why already.
                    let settled = |f: &Field| {
                        !f.changed() && !matches!(f.save, Save::Refused(_) | Save::Failed(_))
                    };
                    let can = have(&self.state.fallout3)
                        && have(&self.state.ttw_package)
                        && self.ttw_room()
                        && !self.state.adding
                        && !self.state.saving()
                        && settled(&self.state.fallout3)
                        && settled(&self.state.ttw_package);
                    let label = if matches!(run, TtwRun::Failed(_)) {
                        TTW_TRY_AGAIN
                    } else {
                        TTW_ADD
                    };
                    let icon = if matches!(run, TtwRun::Failed(_)) {
                        Icon::Refresh
                    } else {
                        Icon::Plus
                    };
                    if widgets::bar_button(ui, can, ButtonKind::Ghost, Some(icon), label).clicked()
                    {
                        self.state.adding = true;
                    }
                    if widgets::bar_button(ui, true, ButtonKind::Quiet, None, TTW_SKIP).clicked() {
                        self.state.ttw = Choice::Skipped;
                        self.state.ttw_run = TtwRun::Idle;
                    }
                }
                (Choice::Skipped, _) => {
                    if widgets::bar_button(ui, true, ButtonKind::Quiet, None, TTW_ADD_INSTEAD)
                        .clicked()
                    {
                        self.state.ask_ttw_again();
                    }
                }
                (Choice::Chosen, _) => {}
            },
            Step::Mods => {
                // The bar reads left to right as the demo's does: Skip for now, Cancel while the install runs,
                // then Install, then Next. Install is added first, so it sits left of Next.
                let busy = self.state.list_install == Fetch::Loading;
                // Once the install ran, nothing is left to put in from the dry run.
                let ready = match &self.state.list_install {
                    Fetch::Ready(_) => 0,
                    _ => self.mods_plan().map_or(0, |p| p.installable),
                };
                let install = if ready > 0 {
                    MODS_INSTALL.replace("{n}", &ready.to_string())
                } else {
                    MODS_INSTALL_NONE.to_owned()
                };
                if widgets::bar_button(ui, !busy, ButtonKind::Ghost, None, MODS_SKIP).clicked() {
                    self.state.skip_mods();
                    self.state.advancing = true;
                }
                // A run that cannot be stopped is a run the step cannot be left: Cancel asks the job to end.
                if busy
                    && widgets::bar_button(
                        ui,
                        true,
                        ButtonKind::Ghost,
                        Some(Icon::Stop),
                        MODS_CANCEL,
                    )
                    .clicked()
                {
                    self.cancel_list(cx);
                }
                // A list with TTW in it waits for TTW, which this setup installs on its own step.
                let needs_ttw = !self.state.want_ttw()
                    && self.list.rows().is_some_and(|(_, rows)| {
                        rows.iter()
                            .any(|r| r.item.from == Where::Tool && r.row != Row::Present)
                    });
                // A cancelled install that has not ended still puts Mods in.
                let busy = busy || self.list_stopping.is_some();
                let can_install = ready > 0 && !busy && !needs_ttw;
                let mut go_install = widgets::bar_button(
                    ui,
                    can_install,
                    ButtonKind::Ghost,
                    Some(Icon::Dl),
                    &install,
                );
                if !can_install {
                    go_install = go_install.on_disabled_hover_text(if busy {
                        MODS_INSTALLING_HOVER
                    } else if needs_ttw {
                        MODS_TTW_FIRST
                    } else {
                        MODS_INSTALL_NONE_YET
                    });
                }
                if go_install.clicked() {
                    self.install_list(cx);
                }
            }
            Step::Lod if self.state.mods_waiting() => {}
            Step::Lod => match self.state.far {
                Far::Undecided | Far::Failed(_) => {
                    let can = available(&generate_command(
                        &self.state.instance().unwrap_or_default(),
                    )) && self.extras.applying.is_none();
                    if widgets::bar_button(ui, can, ButtonKind::Ghost, Some(Icon::Play), BUILD_NOW)
                        .clicked()
                    {
                        self.build_far(cx);
                    }
                    if widgets::bar_button(ui, true, ButtonKind::Quiet, None, LATER).clicked() {
                        self.state.far = Far::Later;
                    }
                }
                Far::Later => {
                    if widgets::bar_button(ui, true, ButtonKind::Quiet, None, BUILD_NOW_INSTEAD)
                        .clicked()
                    {
                        self.state.far = Far::Undecided;
                        self.build_far(cx);
                    }
                }
                Far::Building => {
                    if widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::Stop), STOP)
                        .clicked()
                    {
                        self.stop_far(cx);
                    }
                }
                Far::Built => {}
            },
            _ => {}
        }
        // Back waits for a running install, save or build, so it never runs against a changed folder.
        if step != Step::Welcome
            && widgets::bar_button(ui, !self.busy(), ButtonKind::Quiet, None, BACK).clicked()
        {
            self.state.back();
            self.entered_step(cx);
        }
    }
}

/// The Space row of the Storage step: the bar of what is needed, and the words for it at the end of the row.
fn space_row(ui: &mut egui::Ui, t: &Tokens, fraction: Option<f32>, tone: widgets::Tone) {
    widgets::row_frame(ui, false, |ui| {
        ui.set_min_height(layout::WIZARD_ROW_HEIGHT - 2.0 * widgets::sizes::ROW_FRAME_PADDING_Y);
        let needed = RichText::new(SPACE_NEEDED).color(t.muted.color());
        let bar = |ui: &mut egui::Ui| {
            let _ = widgets::progress_toned(ui, fraction, tone);
        };
        // The bar takes what the words at the end of the row leave.
        let words = ui
            .painter()
            .layout_no_wrap(
                SPACE_NEEDED.to_owned(),
                egui::TextStyle::Body.resolve(ui.style()),
                t.muted.color(),
            )
            .size()
            .x;
        let room = ui.available_width() - words - ui.spacing().item_spacing.x;
        if ui.available_width() < 520.0 || room < NAME_ROOM {
            ui.vertical(|ui| {
                ui.label(name_text(ui, ROW_SPACE));
                ui.add_space(6.0);
                bar(ui);
                ui.add(egui::Label::new(needed).wrap());
            });
        } else {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(room);
                    ui.label(name_text(ui, ROW_SPACE));
                    ui.add_space(6.0);
                    bar(ui);
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(needed);
                });
            });
        }
    });
}

/// The estimate in the demo's words: `About 15 min · 2.2 GB`.
fn estimate_words(e: &Estimate) -> String {
    format!(
        "About {} min · {}",
        e.expected_seconds.div_ceil(60).max(1),
        size_words(e.output_bytes).trim_start_matches("about ")
    )
}

/// What the command said when it refused the path of `f`, to show under its row.
fn refusal_of(f: &Field) -> Option<String> {
    match &f.save {
        Save::Refused(why) | Save::Failed(why) => Some(why.clone()),
        _ => None,
    }
}

/// Whether the Instance in `instance` is set to run on the engine. An Instance file that cannot be read says no.
fn runs_on_engine(instance: &str) -> bool {
    std::fs::read_to_string(std::path::Path::new(instance).join("nvmod-instance.json"))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .is_some_and(|record| record["target"] == "nv-rs")
}

/// The key field of the wide Nexus row.
/// Where the wide Nexus row starts: narrower, the words sit above the controls.
const NEXUS_WIDE_MIN: f32 = 560.0;
/// The share of the wide Nexus row the words take, within [`NEXUS_WORDS_MIN`] and [`NEXUS_WORDS_MAX`]; the controls
/// take the rest.
const NEXUS_WORDS_SHARE: f32 = 0.4;
const NEXUS_WORDS_MAX: f32 = 320.0;
/// The room between the words and the controls of the wide Nexus row.
const NEXUS_ROW_GAP: f32 = 16.0;
/// The least room the words of the wide Nexus row get.
const NEXUS_WORDS_MIN: f32 = 200.0;

/// What the key's controls were asked to do this frame.
#[derive(Debug, Default)]
struct KeyPress {
    /// Save was pressed.
    save: bool,
    /// Enter was pressed in the field.
    enter: bool,
    /// Replace (true) or Cancel (false) was pressed.
    replace: Option<bool>,
    /// Remove… was pressed.
    remove: bool,
}

/// The Save and Get buttons of the Nexus key row, in the order a right-to-left row takes them; true when Save was
/// pressed.
fn nexus_buttons(ui: &mut egui::Ui, busy: bool, empty: bool) -> bool {
    let mut save = false;
    if widgets::bar_button(ui, !busy && !empty, ButtonKind::Primary, None, NEXUS_SAVE).clicked() {
        save = true;
    }
    if widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::Ext), NEXUS_GET).clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(NEXUS_KEY_PAGE));
    }
    save
}

/// The label and the hint of the Nexus key row.
fn nexus_words(ui: &mut egui::Ui, t: &Tokens, hint: &str) {
    ui.vertical(|ui| {
        ui.label(RichText::new(NEXUS_LABEL).strong());
        ui.label(RichText::new(hint).color(t.muted.color()));
    });
}

/// The name of a step in the step bar.
fn rail_name(step: Step) -> &'static str {
    match step {
        Step::Welcome => RAIL_WELCOME,
        Step::Game => RAIL_GAME,
        Step::Storage => RAIL_STORAGE,
        Step::Engine => RAIL_ENGINE,
        Step::Ttw => RAIL_TTW,
        Step::Profile => RAIL_PROFILE,
        Step::Mods => RAIL_MODS,
        Step::Lod => RAIL_LOD,
        Step::Done => RAIL_DONE,
    }
}

/// The saved path of a field, else what is typed, else `none`.
fn path_or(f: &Field, none: &str) -> String {
    f.saved
        .clone()
        .filter(|_| !f.changed())
        .or_else(|| Some(f.draft.trim().to_owned()).filter(|d| !d.is_empty()))
        .unwrap_or_else(|| none.to_owned())
}

/// A step's heading (`h2`), with a muted line under it when the step has one.
fn heading(ui: &mut egui::Ui, t: &Tokens, title: &str, sub: Option<&str>) {
    heading_tagged(ui, t, title, None, sub);
}

/// [`heading`] with a tag after the title (`Optional`).
fn heading_tagged(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    tag: Option<&str>,
    sub: Option<&str>,
) {
    ui.add_space(layout::TITLE_MARGIN_TOP);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .text_style(theme::title_style())
                .size(theme::base(ui.ctx()) * layout::TITLE_SCALE),
        );
        if let Some(tag) = tag {
            let _ = widgets::tag(ui, widgets::Tone::Neutral, tag);
        }
    });
    if let Some(sub) = sub {
        ui.add_space(layout::TITLE_DESC_GAP);
        ui.add(egui::Label::new(RichText::new(sub).color(t.muted.color())).wrap());
        ui.add_space(layout::DESC_MARGIN_BOTTOM - layout::TITLE_MARGIN_BOTTOM);
    }
    ui.add_space(layout::TITLE_MARGIN_BOTTOM);
}

/// A muted line under a step's content.
fn note(ui: &mut egui::Ui, t: &Tokens, text: &str) {
    ui.add_space(4.0);
    ui.horizontal_top(|ui| {
        ui.add_space(layout::NOTE_INDENT);
        ui.add(egui::Label::new(RichText::new(text).color(t.muted.color())).wrap());
    });
}

/// What `add` draws, level with the middle of a block `height` high: it is drawn once unseen to measure, then in
/// place.
fn centred_vertically(ui: &mut egui::Ui, height: f32, add: impl Fn(&mut egui::Ui)) {
    let mut unseen = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(ui.available_rect_before_wrap())
            .layout(egui::Layout::top_down(egui::Align::Min))
            .invisible()
            .sizing_pass(),
    );
    add(&mut unseen);
    let used = unseen.min_rect().height();
    ui.add_space(((height - used) / 2.0).max(0.0));
    add(ui);
}

/// A row's name (`.r .nm`): semibold, the nearest face to the demo's 500.
fn name_text(ui: &egui::Ui, name: &str) -> RichText {
    RichText::new(name).font(egui::FontId::new(
        theme::base(ui.ctx()),
        egui::FontFamily::Name(theme::SEMIBOLD.into()),
    ))
}

/// A row of the step (`.r`): a name with its path under it, and what the step says about it at the right end,
/// drawn right to left. In a narrow window the status goes under the name.
fn wrow(
    ui: &mut egui::Ui,
    t: &Tokens,
    name: &str,
    sub: Option<&str>,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    wrow_high(ui, t, layout::WIZARD_ROW_HEIGHT, name, sub, trailing);
}

/// A plain row of the Done step (`.r`): 48 high, the name level with what is at the right.
fn done_row(ui: &mut egui::Ui, t: &Tokens, name: &str, trailing: impl FnOnce(&mut egui::Ui)) {
    wrow_high(ui, t, layout::ROW_MIN_HEIGHT, name, None, trailing);
}

/// [`wrow`] at a height of its own: the steps' rows are 64 high, the Done step's plain rows 48.
fn wrow_high(
    ui: &mut egui::Ui,
    t: &Tokens,
    height: f32,
    name: &str,
    sub: Option<&str>,
    trailing: impl FnOnce(&mut egui::Ui),
) {
    let inner = height - 2.0 * widgets::sizes::ROW_FRAME_PADDING_Y;
    widgets::row_frame(ui, false, |ui| {
        ui.set_min_height(inner);
        // The name and path take what the controls at the end leave, by the width those took when last drawn;
        // before they were drawn, half of the row.
        let id = ui.make_persistent_id(("setup-row-end", name));
        let measured: Option<f32> = ui.data(|d| d.get_temp(id));
        let end = measured.unwrap_or(ui.available_width() / 2.0);
        let room = ui.available_width() - end - ui.spacing().item_spacing.x;
        let narrow = ui.available_width() < 520.0 || room < NAME_ROOM;
        let left = |ui: &mut egui::Ui| {
            if sub.is_none() {
                // A row with no path under its name keeps the name level with what is at the right.
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), inner),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| ui.label(name_text(ui, name)),
                );
            } else {
                ui.label(name_text(ui, name));
            }
            if let Some(sub) = sub {
                ui.add(
                    egui::Label::new(RichText::new(sub).monospace().color(t.muted.color()))
                        .truncate(),
                )
                .on_hover_text(sub);
            }
        };
        let at_end = egui::Layout::right_to_left(egui::Align::Center);
        let drawn = if narrow {
            ui.vertical(|ui| {
                left(ui);
                ui.with_layout(at_end, trailing).response.rect.width()
            })
            .inner
        } else {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(room);
                    left(ui);
                });
                ui.with_layout(at_end, trailing).response.rect.width()
            })
            .inner
        };
        if measured.is_none_or(|was| (was - drawn).abs() > 0.5) {
            ui.data_mut(|d| d.insert_temp(id, drawn));
            ui.ctx().request_repaint();
        }
    });
}

/// The least room a row's name and path take beside the controls; with less, the controls go under them.
const NAME_ROOM: f32 = 160.0;

/// A status card (`.banner`): a mark, a semibold title and a muted line under it.
fn banner(ui: &mut egui::Ui, t: &Tokens, m: Mark, title: &str, body: &str) {
    ui.add_space(layout::CARD_GAP - layout::ROWS_GAP);
    crate::blocks::notice_card(ui, t, m, title, body, |_| ());
}

/// The Welcome card (`.hero`): the art of the Toolbox, then the greeting and how long the setup takes.
fn welcome(ui: &mut egui::Ui, t: &Tokens) {
    egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(20)
        .inner_margin(egui::Margin::same(28))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let narrow = ui.available_width() < 560.0;
            let art = if narrow { 120.0 } else { 180.0 };
            let text = |ui: &mut egui::Ui| {
                ui.label(
                    RichText::new(WELCOME_TITLE)
                        .text_style(theme::title_style())
                        .size(theme::base(ui.ctx()) * layout::REM * layout::HERO_TITLE_REM),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(WELCOME_LEAD)
                            .size(theme::base(ui.ctx()) * layout::REM * layout::HERO_LEAD_REM)
                            .color(t.muted.color()),
                    )
                    .wrap(),
                );
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new(WELCOME_TIME).color(t.muted.color())).wrap());
            };
            if narrow {
                ui.vertical(|ui| {
                    setup_view::welcome_art(ui, t, art);
                    ui.add_space(8.0);
                    text(ui);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 28.0;
                    setup_view::welcome_art(ui, t, art);
                    ui.vertical(|ui| {
                        ui.set_max_width(520.0);
                        text(ui);
                    });
                });
            }
        });
}

/// A fixture whose window can open a dialog, so Browse shows as the demo draws it.
fn fx(name: &'static str, page: Setup) -> Fixture {
    let mut fixture = Fixture::new(name, page);
    fixture.shell.picker = crate::picker::Picker::with(std::sync::Arc::new(
        crate::picker::fake::Answers::new(Reply::Cancelled),
    ));
    fixture
}

/// What the Beautiful list comes to in a fixture's Instance: its Mods all still to download, but two built here.
fn beautiful_plan() -> ListPlan {
    ListPlan {
        installable: 0,
        to_download: 330,
        present: 0,
        elsewhere: 2,
        held: 0,
    }
}

/// The estimate the LOD step shows in a fixture.
fn fixture_estimate() -> Option<Estimate> {
    parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":1500,"threads":8}"#).ok()
}

/// The setup wizard's fixtures: every step in its states, which the fit and layout tests cover.
#[allow(clippy::too_many_lines)]
pub fn fixtures() -> Vec<Fixture> {
    let nv = "/games/steamapps/common/Fallout New Vegas";
    let fo3 = "/games/steamapps/common/Fallout 3 goty";
    let package = "/users/player/Downloads/TTW_3.4.7z";
    let storage = "/users/player/raul-storage";
    let file = "/users/player/.config/raul/config.toml";
    let config = Config::with(
        file,
        &[
            (Key::NewVegas, nv),
            (Key::StorageRoot, storage),
            (Key::Instance, "/users/player/raul-storage/instance"),
        ],
    );
    let empty = || {
        State::opened(
            Config::with(file, &[]),
            Some("/users/player/.local/share/raul"),
        )
    };
    let base = State {
        game_info: Some(GameInfo {
            version: Some("1.4.0.525".into()),
            missing_dlc: Vec::new(),
        }),
        ..State::opened(config, None)
    };
    let made = State {
        instance_step: InstanceStep::Made,
        space: Fetch::Ready(180 * GB),
        list_plan: Fetch::Ready(beautiful_plan()),
        ..base.clone()
    };
    let at = |step: Step, s: &State| Setup::with(State { step, ..s.clone() });
    let lod_at = |s: &State| {
        Setup::with(State {
            step: Step::Lod,
            ..s.clone()
        })
        .with_quality(Some(Preset::High), fixture_estimate())
    };
    let with_ttw_files = State {
        fallout3: Field::new(Key::Fallout3, Some(fo3)),
        ttw_package: Field::new(Key::TtwPackage, Some(package)),
        ..made.clone()
    };
    let mut wrong = empty();
    wrong.step = Step::Game;
    wrong.game = Field::typed(
        Key::NewVegas,
        None,
        "/users/player/Downloads",
        Save::Refused(
            "/users/player/Downloads is not a Fallout: New Vegas folder: no FalloutNV.exe in it"
                .into(),
        ),
    );
    let mut missing = empty();
    missing.step = Step::Game;
    missing.found = Some(None);
    let mut looking = empty();
    looking.step = Step::Game;
    looking.finding = Some(Key::NewVegas);
    let taken = State {
        step: Step::Profile,
        starting: Starting::Empty,
        profile: FIRST_PROFILE.into(),
        other_profiles: vec![FIRST_PROFILE.into()],
        ..made.clone()
    };
    let mut no_fo3 = made.clone();
    no_fo3.step = Step::Ttw;
    no_fo3.found = Some(None);
    no_fo3.package_search = PackageSearch::NotFound;
    let done = State {
        step: Step::Done,
        ttw: Choice::Chosen,
        far: Far::Built,
        list_install: Fetch::Ready(beautiful_plan()),
        ..made.clone()
    };
    let ttw_at = |ttw: Choice, run: TtwRun| {
        at(
            Step::Ttw,
            &State {
                ttw,
                ttw_run: run,
                ..with_ttw_files.clone()
            },
        )
    };
    vec![
        fx(
            "reading",
            Setup::with(State {
                config: Fetch::Loading,
                ..State::default()
            }),
        ),
        fx("welcome", Setup::with(base.clone())),
        fx("game-looking", Setup::with(looking)),
        // Empty: eight steps, as the demo's default wizard shows (the Beautiful card adds the Mods step).
        fx(
            "game-found",
            at(
                Step::Game,
                &State {
                    starting: Starting::Empty,
                    ..base.clone()
                },
            ),
        ),
        fx(
            "game-found-unknown-version",
            at(
                Step::Game,
                &State {
                    game_info: Some(GameInfo::default()),
                    ..base.clone()
                },
            ),
        ),
        fx("game-not-found", Setup::with(missing)),
        fx("game-wrong-folder", Setup::with(wrong)),
        fx(
            "game-no-dialog",
            at(Step::Game, &base).typing_in(Key::NewVegas),
        ),
        fx("storage", at(Step::Storage, &made)),
        fx(
            "storage-low",
            at(
                Step::Storage,
                &State {
                    space: Fetch::Ready(12 * GB),
                    ..made.clone()
                },
            ),
        ),
        fx("engine", at(Step::Engine, &base)),
        fx(
            "engine-working",
            at(
                Step::Engine,
                &State {
                    instance_step: InstanceStep::Targeting,
                    ..base.clone()
                },
            ),
        ),
        fx(
            "engine-failed",
            at(
                Step::Engine,
                &State {
                    instance_step: InstanceStep::Failed(
                        "The Instance folder could not be written: permission denied.".into(),
                    ),
                    ..base.clone()
                },
            ),
        ),
        fx("engine-made", at(Step::Engine, &made)),
        fx("ttw", Setup::with(no_fo3)),
        fx("ttw-found", at(Step::Ttw, &with_ttw_files)),
        fx(
            "ttw-installing",
            ttw_at(
                Choice::Undecided,
                TtwRun::Installing(Some(45), "Building archives".into()),
            ),
        ),
        fx("ttw-added", ttw_at(Choice::Chosen, TtwRun::Idle)),
        fx(
            "ttw-failed",
            ttw_at(
                Choice::Undecided,
                TtwRun::Failed("The installer file is not a TTW package".into()),
            ),
        ),
        fx(
            "ttw-skipped",
            at(
                Step::Ttw,
                &State {
                    ttw: Choice::Skipped,
                    ..made.clone()
                },
            ),
        ),
        fx(
            "ttw-no-space",
            at(
                Step::Ttw,
                &State {
                    space: Fetch::Ready(12 * GB),
                    ..with_ttw_files.clone()
                },
            ),
        ),
        fx("profile", at(Step::Profile, &made)),
        fx(
            "profile-empty",
            at(
                Step::Profile,
                &State {
                    starting: Starting::Empty,
                    profile: FIRST_PROFILE.into(),
                    ..made.clone()
                },
            ),
        ),
        fx(
            "profile-ttw-added",
            at(
                Step::Profile,
                &State {
                    ttw: Choice::Chosen,
                    ..made.clone()
                },
            ),
        ),
        fx(
            "profile-keep",
            at(
                Step::Profile,
                &State {
                    starting: Starting::Keep,
                    existing: Fetch::Ready(Existing {
                        profile: "Default".into(),
                        mods: 12,
                    }),
                    ..made.clone()
                },
            ),
        ),
        fx("profile-taken", Setup::with(taken)),
        fx("lod", lod_at(&made)),
        fx(
            "lod-building",
            lod_at(&State {
                far: Far::Building,
                far_percent: Some(40),
                far_phase: "terrain".into(),
                ..made.clone()
            }),
        ),
        fx(
            "lod-failed",
            lod_at(&State {
                far: Far::Failed("Could not read a terrain record of a synthetic plugin".into()),
                ..made.clone()
            }),
        ),
        fx(
            "lod-built",
            lod_at(&State {
                far: Far::Built,
                ..made.clone()
            }),
        ),
        fx(
            "lod-later",
            lod_at(&State {
                far: Far::Later,
                ..made.clone()
            }),
        ),
        fx("mods", at(Step::Mods, &made)),
        fx(
            "mods-installing",
            at(
                Step::Mods,
                &State {
                    list_install: Fetch::Loading,
                    ..made.clone()
                },
            ),
        ),
        fx(
            "lod-mods-later",
            lod_at(&State {
                mods_later: true,
                far: Far::Later,
                ..made.clone()
            }),
        ),
        fx("done", Setup::with(done)),
        fx(
            "done-skipped",
            at(
                Step::Done,
                &State {
                    ttw: Choice::Skipped,
                    far: Far::Later,
                    space: Fetch::Ready(12 * GB),
                    starting: Starting::Empty,
                    profile: FIRST_PROFILE.into(),
                    ..made
                },
            ),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_engine_that_runs_without_a_package_is_built_in_or_built_from_source() {
        assert_eq!(engine_built_in(false), "Built in");
        assert_eq!(engine_built_in(true), "Built from source");
    }
    use crate::jobs::Jobs;
    use crate::picker::{Picker, fake::Answers};
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use nvmod_instance::NvmodInstance;
    use raul_ui_service::Exec;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    /// A finished `raul ttw` stream that succeeded.
    const TTW_OK: &str = concat!(
        r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"success","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":["TaleOfTwoWastelands.esm"],"files":3,"staging":"/i/s","resumable":false,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":null}}"#,
        "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"success\",\"exit_code\":0,\"code\":null,\"message\":null,\"resumable\":false,\"changed\":true}"
    );

    /// A `raul ttw` stream the installer refused.
    const TTW_REFUSED: &str = concat!(
        r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"ttw","event":"result","result":{"schema_version":1,"contract":"raul-ttw-result","status":"refused","dry_run":false,"resumed":false,"instance":"/i","profile":"Default","mod":null,"plugins_enabled":[],"files":null,"staging":"/i/s","resumable":false,"tool":{"name":"ttwright","path":"/t","sha256":"00","version":"0.3.0"},"ttwright":null,"error":{"code":"refused","message":"The installer file is not a TTW package","ttwright_code":"refused"}}}"#,
        "\n{\"schema_version\":1,\"contract\":\"raul-events\",\"seq\":2,\"command\":\"ttw\",\"event\":\"finished\",\"status\":\"refused\",\"exit_code\":2,\"code\":\"refused\",\"message\":\"The installer file is not a TTW package\",\"resumable\":false,\"changed\":false}"
    );

    /// The answer of `raul modlist install --dry-run --json` for a list of three Mods: one ready, two to download.
    /// What the install run answers once the Mods are in.
    const LIST_INSTALLED: &str = r#"{"list":"beautiful","profile":"Default","dry_run":false,"present":1,"steps":[{"position":0,"id":"a","name":"A","archive":"a.7z","place":"top","enabled":true,"result":"installed","why":null}],"missing":[],"elsewhere":[],"sort":null}"#;
    /// `raul modlist show`: three Mods, the first two from Nexus and the third by hand.
    const LIST_DOC: &str = r#"{"id":"beautiful","name":"Beautiful","description":"A test collection","requires":[],"groups":[],"mods":[{"id":"a","name":"Alpha Mod","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":1,"file":2,"file_name":"a.7z","size":100}},{"id":"b","name":"Bravo Mod","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":2,"file":3,"file_name":"b.7z","size":200}},{"id":"c","name":"Charlie Mod","enabled":true,"source":{"type":"manual","url":"https://example.org/c","file_name":"c.7z"}}]}"#;
    /// `raul modlist plan`: Alpha and Bravo are missing, Charlie is present.
    const LIST_STATE: &str = r#"{"items":[{"position":1,"id":"a","state":"missing","acquire":null},{"position":2,"id":"b","state":"missing","acquire":null},{"position":3,"id":"c","state":"present","acquire":null}]}"#;
    const LIST_PLAN: &str = r#"{"list":"beautiful","profile":"Default","dry_run":true,"present":0,"steps":[{"position":0,"id":"a","name":"A","archive":"a.7z","place":"top","enabled":true,"result":"would-install","why":null}],"missing":[{"id":"b"},{"id":"c"}],"elsewhere":[],"sort":null}"#;

    /// Answers each command as `raul` does on success and records them.
    #[derive(Default)]
    struct Script {
        calls: Mutex<Vec<Vec<String>>>,
        /// What `raul ttw` prints; the success stream when empty.
        ttw: &'static str,
        /// The version `raul detect --folder` reads from the game, if any.
        version: Option<&'static str>,
        /// The Mods the Instance's profile has, and its name (Default when empty).
        mods: usize,
        profile: &'static str,
        /// The list has Tale of Two Wastelands among its Mods.
        list_needs_ttw: bool,
        /// The list sorts its Mods into two groups.
        list_grouped: bool,
    }

    impl Script {
        fn config(args: &[String]) -> String {
            let (key, value) = match args.get(1).map(String::as_str) {
                Some("set") => (args.get(2).cloned(), args.get(3).cloned()),
                _ => (None, None),
            };
            // A list answers with the folders the wizard needs, so Home does not send the player back to setup.
            let entries = key.map_or_else(
                || {
                    r#"{"key":"game.newvegas","value":"/games/nv"},{"key":"storage.root","value":"/s"}"#
                        .to_owned()
                },
                |k| format!(r#"{{"key":"{k}","value":"{}"}}"#, value.unwrap_or_default()),
            );
            format!(
                r#"{{"schema_version":1,"contract":"raul-config","file":"/c","entries":[{entries}]}}"#
            )
        }
    }

    impl Exec for Script {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.to_vec());
            let mut code = 0;
            let stdout = match args.first().map(String::as_str) {
                // `raul profile create` prints its profile as JSON.
                Some("profile") => {
                    r#"{"schema_version":1,"name":"Default","instance":"/i","created":true}"#
                        .to_owned()
                }
                Some("detect") if args.iter().any(|a| a == "--folder") => {
                    let version = self
                        .version
                        .map_or_else(|| "null".to_owned(), |v| format!("\"{v}\""));
                    format!(
                        r#"[{{"game":"new-vegas","path":"/games/new","storefront":"Steam","version":{version},"supported_version":true,"missing_dlc":[]}}]"#
                    )
                }
                Some("detect") => "[]".to_owned(),
                Some("config") => Self::config(args),
                Some("space") => {
                    r#"{"folder":"/s","free_bytes":150000000000,"total_bytes":500000000000}"#
                        .to_owned()
                }
                Some("modlist") if args.get(1).map(String::as_str) == Some("show") => {
                    if self.list_needs_ttw {
                        LIST_DOC.replace(
                            r#""mods":["#,
                            r#""mods":[{"id":"t","name":"Wasteland Tool","enabled":true,"source":{"type":"tool","tool":"ttw"}},"#,
                        )
                    } else if self.list_grouped {
                        LIST_DOC
                            .replace(
                                r#""groups":[]"#,
                                r#""groups":[{"id":"f","title":"Foundations"},{"id":"v","title":"Visuals"}]"#,
                            )
                            .replace(r#"{"id":"a","#, r#"{"id":"a","group":"f","#)
                            .replace(r#"{"id":"b","#, r#"{"id":"b","group":"v","#)
                            .replace(r#"{"id":"c","#, r#"{"id":"c","group":"v","#)
                    } else {
                        LIST_DOC.to_owned()
                    }
                }
                Some("modlist") if args.get(1).map(String::as_str) == Some("plan") => {
                    LIST_STATE.to_owned()
                }
                Some("modlist") if args.iter().any(|a| a == "--dry-run") => LIST_PLAN.to_owned(),
                Some("modlist") => LIST_INSTALLED.to_owned(),
                Some("mods") => {
                    let rows: Vec<String> = (0..self.mods)
                        .map(|i| {
                            format!(
                                r#"{{"position":{i},"name":"M{i}","state":"enabled","kind":"mod","installed":true}}"#
                            )
                        })
                        .collect();
                    let profile = if self.profile.is_empty() {
                        "Default"
                    } else {
                        self.profile
                    };
                    format!(r#"{{"profile":"{profile}","mods":[{}]}}"#, rows.join(","))
                }
                Some("lod") if args.get(1).map(String::as_str) == Some("estimate") => {
                    r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#.to_owned()
                }
                Some("ttw") => {
                    let stream = if self.ttw.is_empty() {
                        TTW_OK
                    } else {
                        self.ttw
                    };
                    if stream == TTW_REFUSED {
                        code = 2;
                    }
                    stream.to_owned()
                }
                _ => String::new(),
            };
            Ok(Output {
                code: Some(code),
                stdout,
                stderr: String::new(),
            })
        }
    }

    /// Nexus with no key stored and no network: the wizard checks the Nexus key, and a test never reaches the real
    /// keyring (which can block on a keychain) or the network.
    /// A Nexus whose keyring keeps the key it is given, and whose account answers as a Premium member.
    fn keyed_nexus(key: Option<&str>) -> raul_ui_service::nexus::NexusDeps {
        struct KeyRing(std::sync::Mutex<Option<String>>);
        impl raul_core::nexus::KeyStore for KeyRing {
            fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
                let kept = self.0.lock().unwrap().clone();
                Ok(kept.map(|k| raul_core::nexus::Secret::new(&k).unwrap()))
            }
            fn set(
                &self,
                key: &raul_core::nexus::Secret,
            ) -> Result<(), raul_core::nexus::KeyError> {
                *self.0.lock().unwrap() = Some(key.expose().to_owned());
                Ok(())
            }
            fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
                *self.0.lock().unwrap() = None;
                Ok(())
            }
        }
        struct Premium;
        impl raul_core::nexus::Transport for Premium {
            fn send(
                &self,
                _: &raul_core::nexus::Request,
            ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
                Ok(raul_core::nexus::Response {
                    status: 200,
                    headers: Vec::new(),
                    body: r#"{"user_id":7,"name":"Courier Six","is_premium":true,"is_supporter":false}"#
                        .to_owned(),
                })
            }
        }
        raul_ui_service::nexus::NexusDeps {
            keyring: Arc::new(KeyRing(std::sync::Mutex::new(key.map(str::to_owned)))),
            transport: Arc::new(Premium),
            env: None,
        }
    }

    fn no_nexus() -> raul_ui_service::nexus::NexusDeps {
        struct NoKey;
        impl raul_core::nexus::KeyStore for NoKey {
            fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
                Ok(None)
            }
            fn set(&self, _: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
                Err(raul_core::nexus::KeyError::Unavailable(
                    "no keyring in tests".into(),
                ))
            }
            fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
                Ok(())
            }
        }
        struct Offline;
        impl raul_core::nexus::Transport for Offline {
            fn send(
                &self,
                _: &raul_core::nexus::Request,
            ) -> Result<raul_core::nexus::Response, raul_core::nexus::TransportError> {
                Err(raul_core::nexus::TransportError("offline in tests".into()))
            }
        }
        raul_ui_service::nexus::NexusDeps {
            keyring: Arc::new(NoKey),
            transport: Arc::new(Offline),
            env: None,
        }
    }

    const SCRIPTED: &[&str] = &[
        "init",
        "target-nv-rs",
        "config-list",
        "config-get",
        "config-set",
        "config-unset",
        "detect",
        "space",
        "ttw",
        "mods-list",
        "modlist-preview",
        "modlist-install",
        "lod-estimate",
        "lod-settings-set",
        "lod-settings-show",
    ];

    fn harness_with(state: State, exec: &Arc<Script>, picker: Picker) -> Harness<'static, App> {
        harness_nexus(state, exec, picker, no_nexus())
    }

    /// A window whose Nexus answers with `nexus`.
    fn harness_nexus(
        state: State,
        exec: &Arc<Script>,
        picker: Picker,
        nexus: raul_ui_service::nexus::NexusDeps,
    ) -> Harness<'static, App> {
        let mut app = App::fixture(
            Fixture::new("flow", Setup::with(state)),
            Jobs::new(exec.clone()).scripted(SCRIPTED).with_nexus(nexus),
        );
        app.shell_mut().picker = picker;
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        // The scripted jobs answer on their own threads and repaint when they do: wait on that, not on a step count.
        settle(&mut h);
        h
    }

    /// A window whose dialog answers `reply` at once.
    fn harness(state: State, exec: &Arc<Script>) -> Harness<'static, App> {
        harness_with(
            state,
            exec,
            Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
        )
    }

    /// Runs frames until the jobs have ended and the page has taken their answers.
    fn settle(h: &mut Harness<'static, App>) {
        for _ in 0..4 {
            h.run_steps(4);
            assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
        }
        h.run_steps(4);
    }

    /// Presses `label` and lets what it started finish.
    fn press(h: &mut Harness<'static, App>, label: &str) {
        h.run_steps(2);
        h.get_by_label(label).click();
        settle(h);
    }

    /// Presses Browse and waits for the dialog's answer, which comes from a thread of its own and is no job, so
    /// [`settle`] does not wait for it; then lets what the answer started finish.
    /// Browse opens the picker dialog; its "Other folder…" row opens the system dialog, and a folder it answers is
    /// selected in the picker dialog again, where "Use this folder" saves it.
    fn browse(h: &mut Harness<'static, App>) {
        h.run_steps(2);
        h.get_by_label(BROWSE).click();
        h.run_steps(2);
        h.get_by_label(OTHER_FOLDER).click();
        h.run_steps(2);
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(h);
        if h.query_by_label(USE_FOLDER).is_some() {
            h.get_by_label(USE_FOLDER).click();
        }
        settle(h);
    }

    fn configured(storage: &str) -> State {
        State::opened(
            Config::with(
                "/c",
                &[(Key::NewVegas, "/games/nv"), (Key::StorageRoot, storage)],
            ),
            None,
        )
    }

    /// Whether a recorded command line starts with these words.
    fn starts(call: &[String], words: &[&str]) -> bool {
        call.len() >= words.len() && call.iter().zip(words).all(|(a, b)| a == b)
    }

    fn calls(exec: &Arc<Script>) -> Vec<Vec<String>> {
        exec.calls.lock().unwrap().clone()
    }

    fn made(step: Step) -> State {
        State {
            step,
            instance_step: InstanceStep::Made,
            ..configured("/s")
        }
    }

    #[test]
    fn a_failed_build_says_why_and_a_missing_result_is_not_a_success() {
        let failed = far_outcome(&Ok(Output {
            code: Some(1),
            stdout: String::new(),
            stderr: "lodwright stopped\n".into(),
        }));
        assert_eq!(failed, Far::Failed("lodwright stopped".into()));
        assert_eq!(
            far_outcome(&Err("not started".into())),
            Far::Failed("not started".into())
        );
        assert!(matches!(
            far_outcome(&Ok(Output {
                code: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })),
            Far::Failed(_)
        ));
    }

    #[test]
    fn a_stopped_build_leaves_the_step_undecided() {
        let stopped = far_outcome(&Ok(Output {
            code: Some(4),
            stdout: r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"result","result":{"schema_version":1,"contract":"raul-lod-result","status":"cancelled","up_to_date":false,"dry_run":false,"mod":null,"files":null,"worlds":[],"lodwright":null,"error":{"code":"cancelled","message":"stopped"}}}"#
                .into(),
            stderr: String::new(),
        }));
        assert_eq!(
            stopped,
            Far::Undecided,
            "Later and Build now are offered again"
        );
    }

    #[test]
    fn what_the_wizard_remembers_goes_to_the_state_file_and_comes_back() {
        let mut stored = crate::store::AppState::default();
        stored.shared.setup = Progress {
            step: Step::Lod,
            ttw: Choice::Skipped,
            lod: Choice::Undecided,
            profile: Some("Mine".into()),
            starting: Some(Starting::Empty),
            started: true,
            left: false,
            finished: false,
            mods_later: false,
        };
        let mut page = Setup::default();
        page.restore(&stored);
        // Before the settings are read the wizard keeps what it was given, so a save never wipes it.
        let mut out = crate::store::AppState::default();
        page.capture(&mut out);
        assert_eq!(out.shared.setup, stored.shared.setup);
        // Once it runs it saves where it stands.
        page.state = State {
            step: Step::Done,
            ttw: Choice::Skipped,
            far: Far::Later,
            starting: Starting::Empty,
            ..configured("/s")
        };
        page.capture(&mut out);
        assert_eq!(out.shared.setup.step, Step::Done);
        assert_eq!(out.shared.setup.ttw, Choice::Skipped);
        assert_eq!(out.shared.setup.lod, Choice::Skipped);
        assert_eq!(out.shared.setup.starting, Some(Starting::Empty));
        let json = serde_json::to_string(&out).unwrap();
        let read: crate::store::AppState = serde_json::from_str(&json).unwrap();
        assert_eq!(read.shared.setup, out.shared.setup);
    }

    /// The row of the Mod called `name`: its button, as the name is said again in the row's text.
    fn row_of(h: &Harness<'static, crate::shell::App>, name: &str) -> Option<()> {
        h.query_all_by_label(name)
            .any(|n| n.accesskit_node().role() == eframe::egui::accesskit::Role::Button)
            .then_some(())
    }

    /// The Mods step of a profile that was read, so the list of its Mods is read as it is in the wizard.
    fn listed() -> State {
        State {
            existing: Fetch::Ready(Existing {
                profile: "Default".to_owned(),
                mods: 0,
            }),
            ..made(Step::Mods)
        }
    }

    #[test]
    fn the_mods_step_lists_every_mod_of_the_collection_with_its_state() {
        let exec = Arc::new(Script::default());
        let mut h = harness(listed(), &exec);
        h.run_steps(4);
        settle(&mut h);
        for name in ["Alpha Mod", "Bravo Mod", "Charlie Mod"] {
            assert!(
                row_of(&h, name).is_some(),
                "{name} is listed on the Mods step"
            );
        }
        assert!(
            h.query_all_by_label_contains("1 of 3").next().is_some(),
            "the group counts the Mods the Profile has"
        );
    }

    #[test]
    fn the_mods_step_filters_its_list_like_the_collections_page() {
        let exec = Arc::new(Script::default());
        let mut h = harness(listed(), &exec);
        h.run_steps(4);
        settle(&mut h);
        h.get_by_label("Present 1").click();
        settle(&mut h);
        assert!(row_of(&h, "Charlie Mod").is_some());
        assert!(
            row_of(&h, "Bravo Mod").is_none(),
            "a Mod that is not present is filtered out"
        );
    }

    #[test]
    fn a_saved_key_shows_a_mask_with_replace_and_remove_and_no_empty_field() {
        let exec = Arc::new(Script::default());
        let mut h = harness_nexus(
            made(Step::Mods),
            &exec,
            Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
            keyed_nexus(Some("saved-test-key-123456")),
        );
        h.run_steps(4);
        settle(&mut h);
        assert!(
            h.query_by_role(eframe::egui::accesskit::Role::PasswordInput)
                .is_none(),
            "no empty key field while a key is saved"
        );
        assert!(h.query_by_label("Replace").is_some());
        assert!(h.query_by_label("Remove…").is_some());
    }

    #[test]
    fn replacing_a_saved_key_shows_the_field_and_cancel_brings_the_mask_back() {
        let exec = Arc::new(Script::default());
        let mut h = harness_nexus(
            made(Step::Mods),
            &exec,
            Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
            keyed_nexus(Some("saved-test-key-123456")),
        );
        h.run_steps(4);
        settle(&mut h);
        h.get_by_label("Replace").click();
        settle(&mut h);
        assert!(
            h.query_by_role(eframe::egui::accesskit::Role::PasswordInput)
                .is_some(),
            "Replace shows the field"
        );
        h.get_by_label("Cancel").click();
        settle(&mut h);
        assert!(
            h.query_by_role(eframe::egui::accesskit::Role::PasswordInput)
                .is_none(),
            "Cancel shows the mask again"
        );
    }

    #[test]
    fn the_key_field_takes_the_rest_of_the_row_and_the_buttons_sit_at_its_end() {
        let exec = Arc::new(Script::default());
        let mut h = harness(made(Step::Mods), &exec);
        h.run_steps(4);
        settle(&mut h);
        let field = h
            .get_by_role(eframe::egui::accesskit::Role::PasswordInput)
            .rect();
        let save = h.get_by_label("Save").rect();
        let get = h.get_by_label("Get your key").rect();
        // The accessible rect is the text area inside the field's padding, so it stops that padding short of the
        // buttons.
        assert!(
            field.width() >= 250.0,
            "the field is {} points wide, not the old fixed width",
            field.width()
        );
        assert!(
            get.left() >= field.right(),
            "the buttons are at the right of the field"
        );
        assert!(
            get.left() - field.right() <= widgets::FIELD_PADDING_X + 12.0,
            "the field reaches the buttons: a gap of {}",
            get.left() - field.right()
        );
        assert!(save.right() >= get.right(), "Save is the last button");
    }

    #[test]
    fn saving_a_key_checks_the_account_so_premium_shows() {
        let exec = Arc::new(Script::default());
        let mut h = harness_nexus(
            made(Step::Mods),
            &exec,
            Picker::with(Arc::new(Answers::new(Reply::Cancelled))),
            keyed_nexus(None),
        );
        h.run_steps(4);
        settle(&mut h);
        h.get_by_role(eframe::egui::accesskit::Role::PasswordInput)
            .click();
        h.get_by_role(eframe::egui::accesskit::Role::PasswordInput)
            .type_text("typed-test-key-123456");
        press(&mut h, "Save");
        assert!(
            h.query_by_label("Replace").is_some(),
            "after the save the key is shown as saved"
        );
        assert!(
            h.query_by_label_contains("Courier Six").is_some(),
            "the account of the key is checked after the save"
        );
        assert!(h.query_by_label("Premium").is_some());
    }

    #[test]
    fn the_mods_page_says_why_the_list_could_not_be_read() {
        let exec = Arc::new(Script::default());
        let state = State {
            list_plan: Fetch::Failed("the list is not in this Instance".to_owned()),
            ..made(Step::Mods)
        };
        let mut h = harness(state, &exec);
        h.run_steps(4);
        settle(&mut h);
        assert!(
            h.query_by_label_contains("the list is not in this Instance")
                .is_some()
        );
    }

    #[test]
    fn the_mods_page_reads_the_list_and_says_so_until_it_has_it() {
        let exec = Arc::new(Script::default());
        let state = State {
            list_plan: Fetch::Loading,
            ..made(Step::Mods)
        };
        let mut h = harness(state, &exec);
        h.run_steps(4);
        settle(&mut h);
        assert!(h.query_by_label_contains("Reading the list").is_some());
    }

    #[test]
    fn the_mods_page_says_the_mods_are_being_put_in_while_the_install_runs() {
        let exec = Arc::new(Script::default());
        let state = State {
            list_install: Fetch::Loading,
            ..made(Step::Mods)
        };
        let mut h = harness(state, &exec);
        h.run_steps(4);
        settle(&mut h);
        assert!(
            h.query_by_label_contains("The Mods are being put in")
                .is_some()
        );
    }

    #[test]
    fn the_wizard_walks_its_steps_names_the_profile_and_opens_home() {
        let storage = std::env::temp_dir().join("raul-setup-test-does-not-exist");
        let storage = storage.to_string_lossy().into_owned();
        let exec = Arc::new(Script::default());
        let mut h = harness(configured(&storage), &exec);
        press(&mut h, START);
        // The step bar carries the step; the page has no header of its own.
        assert!(
            h.query_by_label_contains("Setup steps, step 1 of 8")
                .is_some()
        );
        press(&mut h, NEXT);
        // Storage: the free space was read, and the step goes on.
        press(&mut h, NEXT);
        press(&mut h, SET_UP_ENGINE);
        for _ in 0..200 {
            if calls(&exec).len() >= 5 {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            h.run_steps(2);
        }
        settle(&mut h);
        press(&mut h, NEXT);
        // TTW: skip it, and Next without it.
        press(&mut h, TTW_SKIP);
        press(&mut h, NEXT_NO_TTW);
        // Profile: the Beautiful list is chosen from the start; Next puts in what is in the downloads folder.
        press(&mut h, NEXT);
        // The Beautiful card goes on to its Mods step: the list is installed there.
        if h.query_by_label_contains("Raul gets the mods of").is_some() {
            h.query_by_label_contains("Install 1 mods")
                .expect("the Install button of the Mods step")
                .click();
            settle(&mut h);
            press(&mut h, NEXT);
        }
        assert_eq!(h.state().profiles().active().name, "Beautiful");
        // LOD: later, then the summary.
        press(&mut h, LATER);
        press(&mut h, NEXT);
        press(&mut h, FINISH);
        assert_eq!(h.state().view(), View::Page(PageId::Home));
        let calls = calls(&exec);
        let instance = format!("{storage}/instance");
        let ran: Vec<&Vec<String>> = calls
            .iter()
            .filter(|c| matches!(c[0].as_str(), "init" | "profile" | "target"))
            .collect();
        assert_eq!(
            ran[0],
            &[
                "init",
                "--base",
                "/games/nv",
                "--instance",
                instance.as_str()
            ]
        );
        assert_eq!(
            ran[1],
            &[
                "profile",
                "create",
                "--name",
                "Default",
                "--instance",
                instance.as_str()
            ]
        );
        assert_eq!(
            ran[2],
            &["target", "nv-rs", "--instance", instance.as_str()]
        );
        assert!(
            calls.iter().any(|c| c[0] == "space"),
            "the Storage step read the free space: {calls:?}"
        );
        assert!(
            calls.iter().any(|c| c[0] == "detect"),
            "the TTW step looked for Fallout 3: {calls:?}"
        );
        assert!(
            calls
                .iter()
                .any(|c| starts(c, &["modlist", "fill", "beautiful"])
                    && c.contains(&"--profile".to_owned())
                    && !c.contains(&"--dry-run".to_owned())),
            "the Mod list was put in: {calls:?}"
        );
    }

    #[test]
    fn setup_has_no_skip_button_and_can_still_be_left() {
        let exec = Arc::new(Script::default());
        let mut h = harness(configured("/s"), &exec);
        h.run_steps(4);
        assert!(h.query_by_label("Skip setup").is_none());
        // The demo has no way out but its Reset; here the number keys and the palette stay, and Home opens.
        h.key_press(egui::Key::Num1);
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Home));
    }

    #[test]
    fn welcome_has_no_step_bar_and_the_top_bar_says_only_setup() {
        let exec = Arc::new(Script::default());
        let h = harness(configured("/s"), &exec);
        assert!(h.query_by_label_contains("Setup steps").is_none());
        assert!(h.query_by_label_contains("Setup · step").is_none());
        assert!(h.query_all_by_label("Setup").next().is_some());
    }

    #[test]
    fn the_step_bar_names_the_visible_steps_and_counts_them_without_welcome() {
        let exec = Arc::new(Script::default());
        // The Beautiful list has mods: the Mods step is one of the eight after Welcome.
        let mut h = harness(made(Step::Game), &exec);
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("Setup steps, step 1 of 8: Game")
                .is_some()
        );
        // An Empty profile has no mods: no Mods step, so seven steps and the Profile step is number five.
        let state = State {
            starting: Starting::Empty,
            ..made(Step::Profile)
        };
        let mut h = harness(state, &exec);
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("Setup steps, step 5 of 7: Profile")
                .is_some()
        );
    }

    #[test]
    fn the_wizards_bars_are_the_demos_logo_and_setup_chip_and_setup_or_working() {
        let exec = Arc::new(Script::default());
        let mut h = harness(made(Step::Game), &exec);
        h.run_steps(4);
        // The demo's top bar during setup: the brand and a Setup chip, no step line.
        assert!(h.query_by_label_contains("Setup · step").is_none());
        for gone in [
            "Play",
            "About",
            "Search (Ctrl K)",
            "Engine",
            "Back (Alt+Left)",
        ] {
            assert!(
                h.query_by_label(gone).is_none(),
                "{gone} is not in the top or status bar during setup"
            );
        }
        assert!(
            h.query_all_by_role_and_label(egui::accesskit::Role::Label, crate::ui::top_bar::SETUP)
                .any(|n| n.rect().bottom() <= crate::ui::top_bar::ROW_H),
            "the Setup chip in the top bar"
        );
        assert!(
            h.query_by_role_and_label(egui::accesskit::Role::Main, "Setup")
                .is_some(),
            "the page area is called Setup"
        );
    }

    #[test]
    fn browse_saves_the_folder_picked_and_a_cancelled_dialog_changes_nothing() {
        let exec = Arc::new(Script::default());
        let asked = Arc::new(Answers::new(Reply::Chosen("/games/new".into())));
        let mut h = harness_with(
            State {
                step: Step::Game,
                ..State::opened(Config::with("/c", &[]), None)
            },
            &exec,
            Picker::with(asked.clone()),
        );
        browse(&mut h);
        let sent = calls(&exec);
        assert!(
            sent.iter()
                .any(|c| starts(c, &["config", "set", "game.newvegas", "/games/new"])),
            "the folder is saved like a typed one: {sent:?}"
        );
        assert_eq!(asked.asked.lock().unwrap()[0].title, DIALOG_GAME);
        assert!(
            h.query_by_label(LABEL_GAME).is_none(),
            "one row, no typed field"
        );

        let exec = Arc::new(Script::default());
        let mut h = harness(
            State {
                step: Step::Game,
                ..State::opened(Config::with("/c", &[]), None)
            },
            &exec,
        );
        browse(&mut h);
        assert!(
            !calls(&exec).iter().any(|c| c[0] == "config"),
            "Cancel changes nothing"
        );
    }

    #[test]
    fn without_a_dialog_the_path_is_typed() {
        let exec = Arc::new(Script::default());
        let mut h = harness_with(
            State {
                step: Step::Game,
                ..State::opened(Config::with("/c", &[]), None)
            },
            &exec,
            Picker::default(),
        );
        h.run_steps(4);
        assert!(h.query_by_label(LABEL_GAME).is_some());
        assert!(h.query_by_label_contains(NO_DIALOG).is_some());
        // A dialog that says it cannot open at the click also shows the field.
        let mut h = harness_with(
            State {
                step: Step::Game,
                ..State::opened(Config::with("/c", &[]), None)
            },
            &Arc::new(Script::default()),
            Picker::with(Arc::new(Answers::new(Reply::Unavailable))),
        );
        browse(&mut h);
        assert!(h.query_by_label(LABEL_GAME).is_some());
    }

    #[test]
    fn the_game_row_says_the_version_read_from_the_game_and_leaves_it_out_when_unknown() {
        for (version, line) in [
            (Some("1.4.0.525"), Some("Version 1.4.0.525 · all DLC found")),
            (None, Some("All DLC found")),
        ] {
            let exec = Arc::new(Script {
                version,
                ..Script::default()
            });
            let mut h = harness_with(
                State {
                    step: Step::Game,
                    ..State::opened(Config::with("/c", &[]), None)
                },
                &exec,
                Picker::with(Arc::new(Answers::new(Reply::Chosen("/games/new".into())))),
            );
            browse(&mut h);
            settle(&mut h);
            let sent = calls(&exec);
            assert!(
                sent.iter()
                    .any(|c| c[0] == "detect" && c.contains(&"--folder".to_owned())),
                "{sent:?}"
            );
            assert!(line.is_some_and(|l| h.query_by_label_contains(l).is_some()));
            if version.is_none() {
                assert!(h.query_by_label_contains("Version").is_none());
            }
        }
    }

    fn ttw_state() -> State {
        State {
            ttw_package: Field::new(Key::TtwPackage, Some("/downloads/ttw.7z")),
            fallout3: Field::new(Key::Fallout3, Some("/games/fo3")),
            space: Fetch::Ready(150 * GB),
            ..made(Step::Ttw)
        }
    }

    #[test]
    fn add_ttw_runs_the_install_on_the_instance_and_ends_in_ttw_added() {
        let exec = Arc::new(Script::default());
        let mut h = harness(ttw_state(), &exec);
        press(&mut h, TTW_ADD);
        let sent = calls(&exec);
        assert!(
            sent.iter().any(|c| c[0] == "ttw"
                && c.contains(&"--instance".to_owned())
                && !c.contains(&"--dry-run".to_owned())),
            "the real install ran: {sent:?}"
        );
        assert!(h.query_by_label_contains(BAN_TTW_ADDED).is_some());
        assert_eq!(
            h.state_mut().shell_mut().status.as_deref(),
            Some(BAN_TTW_ADDED)
        );
        // The step can go on: Next, with TTW.
        assert!(h.query_by_label(NEXT).is_some());
    }

    #[test]
    fn a_refused_ttw_install_says_why_and_leaves_the_choice_open_with_skip_still_there() {
        let exec = Arc::new(Script {
            ttw: TTW_REFUSED,
            ..Script::default()
        });
        let mut h = harness(ttw_state(), &exec);
        press(&mut h, TTW_ADD);
        assert!(
            h.query_by_label_contains("The installer file is not a TTW package")
                .is_some()
        );
        assert!(h.query_by_label(TTW_TRY_AGAIN).is_some());
        press(&mut h, TTW_SKIP);
        assert!(h.query_by_label(NEXT_NO_TTW).is_some());
    }

    #[test]
    fn the_ttw_page_progress_and_cancel_are_shared_with_the_wizard() {
        let mut page = Setup::with(ttw_state());
        page.state.ttw_run = TtwRun::Installing(Some(40), "Building archives".into());
        assert!(page.busy());
        assert_eq!(page.state.missing(), Some(Missing::TtwInstalling));
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                App::fixture(
                    Fixture::new("ttw-installing", page),
                    Jobs::new(Arc::new(Script::default())),
                )
            });
        h.run_steps(4);
        assert!(h.query_by_label_contains("Building archives").is_some());
        assert!(h.query_by_label(TTW_CANCEL).is_some());
        assert!(h.get_by_label(BACK).accesskit_node().is_disabled());
    }

    #[test]
    fn an_empty_profile_puts_nothing_in_and_the_list_card_says_what_is_left_to_download() {
        let exec = Arc::new(Script::default());
        let mut h = harness(made(Step::Profile), &exec);
        h.run_steps(4);
        settle(&mut h);
        // 3 Mods: one with an archive ready, two to download from Nexus; the card says exactly that.
        assert!(
            h.query_by_label_contains("3 mods · 1 ready in your downloads · 2 to download")
                .is_some()
        );
        assert!(
            h.query_by_label_contains("Tested stable").is_none(),
            "no test result says it is stable"
        );
        h.get_by_role_and_label(egui::accesskit::Role::RadioButton, "Empty")
            .click();
        settle(&mut h);
        press(&mut h, NEXT);
        assert!(
            !calls(&exec)
                .iter()
                .any(|c| c[0] == "modlist" && !is_read(c) && !c.contains(&"--dry-run".to_owned())),
            "nothing is put in for Empty"
        );
        assert_eq!(h.state().profiles().active().name, FIRST_PROFILE);
    }

    #[test]
    fn the_quality_choice_writes_the_real_setting_and_reads_the_estimate_again() {
        let exec = Arc::new(Script::default());
        let page = Setup::with(made(Step::Lod)).with_quality(
            Some(Preset::Balanced),
            parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#)
                .ok(),
        );
        let app = App::fixture(
            Fixture::new("lod", page),
            Jobs::new(exec.clone())
                .scripted(SCRIPTED)
                .with_nexus(no_nexus()),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        assert!(h.query_by_label_contains("About 15 min · 2.2 GB").is_some());
        press(&mut h, "High");
        // The eight writes follow one another, one frame apart; the estimate is read after the last.
        for _ in 0..200 {
            if calls(&exec).iter().any(|c| starts(c, &["lod", "estimate"])) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            h.run_steps(2);
        }
        settle(&mut h);
        let sent = calls(&exec);
        assert!(
            sent.iter().any(|c| starts(
                c,
                &["lod", "settings", "set", "levels.4.diffuse_size", "1024"]
            )),
            "the texture size the build reads was set: {sent:?}"
        );
        assert!(
            sent.iter().any(|c| starts(c, &["lod", "estimate"])),
            "the estimate was read again: {sent:?}"
        );
    }

    #[test]
    fn pressing_a_profile_card_keeps_the_list_that_was_read() {
        let exec = Arc::new(Script::default());
        let state = State {
            list_plan: Fetch::Ready(beautiful_plan()),
            ..made(Step::Profile)
        };
        let mut h = harness(state, &exec);
        for card in ["Empty", "Beautiful"] {
            h.get_by_role_and_label(egui::accesskit::Role::RadioButton, card)
                .click();
            settle(&mut h);
        }
        assert!(
            h.query_by_label_contains("332 mods · 330 to download")
                .is_some(),
            "the Beautiful card says what it said before"
        );
        assert!(
            !calls(&exec).iter().any(|c| c[0] == "modlist"),
            "the list was not read again: {:?}",
            calls(&exec)
        );
    }

    #[test]
    fn a_taken_profile_name_holds_next_and_says_so() {
        let exec = Arc::new(Script::default());
        let mut taken = State {
            starting: Starting::Empty,
            profile: FIRST_PROFILE.into(),
            ..made(Step::Profile)
        };
        taken.other_profiles = vec![FIRST_PROFILE.into()];
        let mut h = harness(taken, &exec);
        h.run_steps(4);
        assert!(
            h.query_by_label_contains("A profile with that name exists.")
                .is_some()
        );
        assert!(h.get_by_label(NEXT).accesskit_node().is_disabled());
    }

    #[test]
    fn an_instance_left_on_the_games_own_extender_is_pointed_at_the_engine() {
        // A storage folder whose Instance exists but never had its target set.
        let storage = nvmod_testkit::TempDir::new("gui-setup-vanilla-engine");
        let instance = storage.path().join("instance");
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(
            instance.join("nvmod-instance.json"),
            r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"vanilla"}"#,
        )
        .unwrap();
        let storage = storage.path().to_string_lossy().into_owned();
        let exec = Arc::new(Script::default());
        let mut h = harness(configured(&storage), &exec);
        for label in [START, NEXT, NEXT] {
            press(&mut h, label);
        }
        h.get_by_label(SET_UP_ENGINE).click();
        for _ in 0..200 {
            let done = calls(&exec).iter().any(|c| c[0] == "target");
            if done {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
            h.run_steps(2);
        }
        let calls = calls(&exec);
        let writes: Vec<_> = calls
            .iter()
            .filter(|c| matches!(c[0].as_str(), "init" | "profile" | "target"))
            .collect();
        assert_eq!(
            writes,
            [&vec![
                "target".to_owned(),
                "nv-rs".into(),
                "--instance".into(),
                format!("{storage}/instance")
            ]],
            "only the target is set: the Instance exists already"
        );
    }

    #[test]
    fn an_instance_made_for_another_folder_is_reported_and_not_pointed_at_the_engine() {
        // An Instance whose record names a base copy other than the game folder: it is shown, and left alone.
        let storage = nvmod_testkit::TempDir::new("gui-setup-other-folder");
        let instance = storage.path().join("instance");
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(
            instance.join("nvmod-instance.json"),
            r#"{"schema_version":2,"base":"/games/old","storefront":"steam","target":"vanilla"}"#,
        )
        .unwrap();
        let storage = storage.path().to_string_lossy().into_owned();
        let exec = Arc::new(Script::default());
        let mut h = harness(configured(&storage), &exec);
        for label in [START, NEXT, NEXT] {
            press(&mut h, label);
        }
        h.get_by_label(SET_UP_ENGINE).click();
        settle(&mut h);
        assert!(
            !calls(&exec).iter().any(|c| c[0] == "target"),
            "the Instance is not pointed at the engine"
        );
        assert!(
            h.query_by_label_contains("was made for /games/old")
                .is_some()
        );
    }

    /// The Profile step, walked to the end with `choose` pressed first; the commands it ran.
    /// The first line of the Mods step of a Mod list.
    const MODS_HEAD: &str = "Raul gets the mods of";

    fn profile_walk(exec: &Arc<Script>, choose: Option<&str>) -> (Vec<Vec<String>>, String) {
        let mut h = harness(made(Step::Profile), exec);
        h.run_steps(4);
        settle(&mut h);
        if let Some(card) = choose {
            h.get_by_role_and_label(egui::accesskit::Role::RadioButton, card)
                .click();
            settle(&mut h);
        }
        press(&mut h, NEXT);
        // The Beautiful card goes on to its Mods step: the list is installed there.
        if h.query_by_label_contains(MODS_HEAD).is_some() {
            h.query_by_label_contains("Install 1 mods")
                .expect("the Install button of the Mods step")
                .click();
            settle(&mut h);
            press(&mut h, NEXT);
        }
        let name = h.state().profiles().active().name.clone();
        (calls(exec), name)
    }

    fn list_runs(calls: &[Vec<String>]) -> Vec<&Vec<String>> {
        calls
            .iter()
            .filter(|c| c[0] == "modlist" && !is_read(c))
            .collect()
    }

    /// The reads of a list (its text and its plan), which put nothing in.
    fn is_read(c: &[String]) -> bool {
        matches!(c.get(1).map(String::as_str), Some("show" | "plan"))
    }

    #[test]
    fn a_first_run_puts_the_list_into_the_one_profile_and_names_it() {
        let exec = Arc::new(Script::default());
        let (calls, name) = profile_walk(&exec, None);
        let runs = list_runs(&calls);
        let (preview, install): (Vec<&Vec<String>>, Vec<&Vec<String>>) = runs
            .iter()
            .partition(|c| c.contains(&"--dry-run".to_owned()));
        assert!(!preview.is_empty() && install.len() == 1, "{runs:?}");
        // The preview of the choice reads the profile the Instance had; the install, after the wizard named the
        // profile, goes into the name it has now.
        for c in &preview {
            assert!(
                c.windows(2).any(|w| w == ["--profile", "Default"])
                    || c.windows(2).any(|w| w == ["--profile", "Beautiful"]),
                "{c:?}"
            );
        }
        for c in &install {
            assert!(
                c.windows(2).any(|w| w == ["--profile", "Beautiful"]),
                "the install names the profile the wizard named: {c:?}"
            );
        }
        assert_eq!(name, "Beautiful");
    }

    #[test]
    fn a_rerun_on_a_profile_with_mods_keeps_its_mods_and_its_name() {
        let exec = Arc::new(Script {
            mods: 3,
            ..Script::default()
        });
        let mut h = harness(made(Step::Profile), &exec);
        h.run_steps(4);
        settle(&mut h);
        assert!(
            h.query_by_label_contains("keeps its").is_none(),
            "the demo's step has no note about what Next will do"
        );
        assert!(
            h.query_by_label_contains("Default · 3 mods on").is_some(),
            "the Keep card says what the profile holds"
        );
        press(&mut h, NEXT);
        let calls = calls(&exec);
        assert!(
            !calls
                .iter()
                .any(|c| c[0] == "modlist" && !is_read(c) && !c.contains(&"--dry-run".to_owned())),
            "no install ran: {calls:?}"
        );
        assert_eq!(h.state().profiles().active().name, "Default");
    }

    #[test]
    fn choosing_the_list_on_a_profile_with_mods_installs_into_it_and_still_keeps_its_name() {
        let exec = Arc::new(Script {
            mods: 3,
            ..Script::default()
        });
        let (calls, name) = profile_walk(&exec, Some("Beautiful"));
        let installs: Vec<_> = list_runs(&calls)
            .into_iter()
            .filter(|c| !c.contains(&"--dry-run".to_owned()))
            .collect();
        assert_eq!(installs.len(), 1, "{calls:?}");
        assert!(
            installs[0]
                .windows(2)
                .any(|w| w == ["--profile", "Default"])
        );
        assert_eq!(name, "Default");
    }

    #[test]
    fn with_several_profiles_the_list_goes_into_the_one_the_instance_resolved() {
        let exec = Arc::new(Script {
            profile: "Hardcore",
            ..Script::default()
        });
        let (calls, _) = profile_walk(&exec, None);
        let runs = list_runs(&calls);
        assert!(runs.len() >= 2, "{runs:?}");
        // The preview of the choice reads the profile the Instance resolved; once the wizard has named that profile,
        // the Mod list goes into the name it has now.
        assert!(
            runs[0].windows(2).any(|w| w == ["--profile", "Hardcore"]),
            "{:?}",
            runs[0]
        );
        for c in &runs[1..] {
            assert!(
                c.windows(2).any(|w| w == ["--profile", "Beautiful"]),
                "{c:?}"
            );
        }
    }

    /// `raul ttw` that does not answer until the test lets it.
    struct Gate {
        inner: Script,
        open: Mutex<bool>,
        opened: std::sync::Condvar,
    }

    impl Exec for Gate {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if args[0] == "ttw" {
                let mut open = self.open.lock().unwrap();
                while !*open {
                    open = self.opened.wait(open).unwrap();
                }
            }
            self.inner.run(args)
        }
    }

    #[test]
    fn the_logo_leaves_setup_for_home_by_mouse_and_keyboard_and_a_running_job_is_not_lost() {
        let gate = Arc::new(Gate {
            inner: Script::default(),
            open: Mutex::new(false),
            opened: std::sync::Condvar::new(),
        });
        let mut app = App::fixture(
            Fixture::new("flow", Setup::with(ttw_state())),
            Jobs::new(gate.clone())
                .scripted(SCRIPTED)
                .with_nexus(no_nexus()),
        );
        app.shell_mut().picker = Picker::default();
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h.get_by_label(TTW_ADD).click();
        h.run_steps(8);
        assert!(h.query_by_label(TTW_CANCEL).is_some(), "the install runs");
        // By mouse.
        h.get_by_label(msg::LEAVE_SETUP).click();
        h.run_steps(8);
        assert_eq!(h.state().view(), View::Page(PageId::Home));
        for _ in 0..20 {
            h.run_steps(2);
        }
        assert_eq!(
            h.state().view(),
            View::Page(PageId::Home),
            "Home does not send the player back into setup"
        );
        // The install finishes while Home shows; coming back, its result is there.
        *gate.open.lock().unwrap() = true;
        gate.opened.notify_all();
        assert!(h.state_mut().wait_for_jobs(Duration::from_secs(30)));
        h.state_mut().open(View::Flow(Flow::Setup));
        h.run_steps(8);
        assert!(h.query_by_label_contains(BAN_TTW_ADDED).is_some());
    }

    #[test]
    fn the_logo_is_a_focusable_button_the_keyboard_can_press() {
        let exec = Arc::new(Script::default());
        let mut h = harness(configured("/s"), &exec);
        h.run_steps(4);
        let logo = h.get_by_label(msg::LEAVE_SETUP);
        assert!(!logo.accesskit_node().is_disabled());
        logo.focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(8);
        assert_eq!(h.state().view(), View::Page(PageId::Home));
    }

    // ---- regression tests of this round ----

    /// `raul` as [`Script`] answers it, but a command that starts with `held` does not answer until the test lets
    /// it, `lod generate` runs until it is stopped, and `detect` and `config list` answer what the test gives.
    #[derive(Default)]
    struct Staged {
        inner: Script,
        held: &'static [&'static str],
        open: Mutex<bool>,
        opened: std::sync::Condvar,
        /// What `raul detect` finds, when the test says.
        detect: Option<&'static str>,
        /// The storage folder `raul config list` names, when the test says.
        storage: Option<String>,
    }

    /// The line a `raul lod generate` run opens its stream with, before it builds anything.
    const LOD_STARTED: &str = r#"{"schema_version":1,"contract":"raul-events","seq":1,"command":"lod","event":"started","dry_run":false,"resume":false,"instance":"/s/instance","profile":"Default","tool":{"name":"lodwright","path":"/s/lodwright","sha256":"00","version":null}}"#;

    /// What that stream goes on with when the run is stopped.
    const LOD_STOPPED: &str = concat!(
        r#"{"schema_version":1,"contract":"raul-events","seq":2,"command":"lod","event":"result","result":{"schema_version":1,"contract":"raul-lod-result","status":"cancelled","up_to_date":false,"dry_run":false,"mod":null,"files":null,"worlds":[],"lodwright":null,"error":{"code":"cancelled","message":"the build was halted"}}}"#,
        "\n",
        r#"{"schema_version":1,"contract":"raul-events","seq":3,"command":"lod","event":"finished","status":"cancelled","exit_code":4,"code":"cancelled","message":"the build was halted","resumable":false,"changed":false}"#,
    );

    impl Staged {
        fn holding(held: &'static [&'static str]) -> Arc<Staged> {
            Arc::new(Staged {
                held,
                ..Staged::default()
            })
        }

        fn release(&self) {
            *self.open.lock().unwrap() = true;
            self.opened.notify_all();
        }

        fn record(&self, args: &[String]) {
            self.inner.calls.lock().unwrap().push(args.to_vec());
        }

        /// The values `config set <key>` was given, in order.
        fn saved(&self, key: &str) -> Vec<String> {
            self.inner
                .calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| starts(c, &["config", "set", key]))
                .map(|c| c[3].clone())
                .collect()
        }
    }

    fn said(stdout: String, code: i64) -> Output {
        Output {
            code: Some(code),
            stdout,
            stderr: String::new(),
        }
    }

    impl Exec for Staged {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            if !self.held.is_empty() && starts(args, self.held) {
                let mut open = self.open.lock().unwrap();
                while !*open {
                    open = self.opened.wait(open).unwrap();
                }
            }
            if let Some(found) = self.detect
                && starts(args, &["detect"])
                && !args.iter().any(|a| a == "--folder")
            {
                self.record(args);
                return Ok(said(found.to_owned(), 0));
            }
            if let Some(storage) = &self.storage
                && starts(args, &["config", "list"])
            {
                self.record(args);
                let list = serde_json::json!({
                    "schema_version": 1,
                    "contract": "raul-config",
                    "file": "/c",
                    "entries": [
                        {"key": "game.newvegas", "value": "/games/nv"},
                        {"key": "storage.root", "value": storage},
                    ],
                });
                return Ok(said(list.to_string(), 0));
            }
            self.inner.run(args)
        }

        fn run_cancellable(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
            cancel: &raul_ui_service::CancelHandle,
        ) -> Result<Output, String> {
            if !starts(args, &["lod", "generate"]) {
                return self.run_streaming(args, on_line);
            }
            self.record(args);
            // The job table learns of the job, and that it can be cancelled, from this line.
            on_line(LOD_STARTED);
            let start = std::time::Instant::now();
            while !cancel.is_requested() {
                if start.elapsed() > Duration::from_secs(30) {
                    return Err("nobody stopped the build".to_owned());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            for line in LOD_STOPPED.lines() {
                on_line(line);
            }
            Ok(said(format!("{LOD_STARTED}\n{LOD_STOPPED}"), 4))
        }
    }

    /// A window on `state` that does not wait for its jobs, so a test acts while one is held.
    fn window(
        state: State,
        exec: Arc<Staged>,
        picker: Picker,
        nexus: raul_ui_service::nexus::NexusDeps,
    ) -> Harness<'static, App> {
        let mut app = App::fixture(
            Fixture::new("flow", Setup::with(state)),
            Jobs::new(exec)
                .scripted(SCRIPTED)
                .scripted(&["lod-generate"])
                .with_nexus(nexus),
        );
        app.shell_mut().picker = picker;
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(4);
        h
    }

    fn cancelling_picker() -> Picker {
        Picker::with(Arc::new(Answers::new(Reply::Cancelled)))
    }

    fn picking(path: &str) -> Picker {
        Picker::with(Arc::new(Answers::new(Reply::Chosen(path.into()))))
    }

    /// Runs frames until `ready`; what it waits for comes from threads of its own.
    fn wait_until(
        h: &mut Harness<'static, App>,
        what: &str,
        mut ready: impl FnMut(&Harness<'static, App>) -> bool,
    ) {
        let start = std::time::Instant::now();
        loop {
            h.step();
            if ready(h) {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "never happened: {what}"
            );
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    fn shows(h: &Harness<'static, App>, text: &str) -> bool {
        h.query_all_by_label_contains(text).next().is_some()
    }

    fn wait_for_label(h: &mut Harness<'static, App>, text: &str) {
        wait_until(h, text, |h| shows(h, text));
    }

    fn enabled(h: &Harness<'static, App>, label: &str) -> bool {
        h.query_all_by_label(label)
            .next()
            .is_some_and(|n| !n.accesskit_node().is_disabled())
    }

    /// Presses the `nth` node called `label`, without waiting for any job.
    fn click_nth(h: &mut Harness<'static, App>, label: &str, nth: usize) {
        h.run_steps(2);
        h.get_all_by_label(label).nth(nth).unwrap().click();
        h.run_steps(2);
    }

    /// [`browse`] on the `nth` Browse of the step, without waiting for any job.
    fn browse_nth(h: &mut Harness<'static, App>, nth: usize) {
        click_nth(h, BROWSE, nth);
        click_nth(h, OTHER_FOLDER, 0);
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        wait_for_label(h, USE_FOLDER);
        click_nth(h, USE_FOLDER, 0);
    }

    /// B51: a path the configuration refused is said on the Storage step, under its row.
    #[test]
    fn a_refused_storage_path_is_said_under_the_row() {
        let why = "/mnt/full is not a folder Toolbox can use";
        let state = State {
            storage: Field::typed(
                Key::StorageRoot,
                Some("/s"),
                "/mnt/full",
                Save::Refused(why.into()),
            ),
            space: Fetch::Ready(150 * GB),
            ..made(Step::Storage)
        };
        let exec = Arc::new(Script::default());
        let h = harness(state, &exec);
        let refusal = h.get_by_label(why).rect();
        let row = h.get_by_label(ROW_STORAGE).rect();
        assert!(
            refusal.top() >= row.bottom(),
            "the refusal is under the row"
        );
    }

    /// B52: a far-view build that was stopped shows no failure; the step is undecided again.
    #[test]
    fn a_stopped_far_view_shows_no_failure_and_offers_the_choice_again() {
        let state = State {
            starting: Starting::Empty,
            ..made(Step::Lod)
        };
        let exec = Arc::new(Staged::default());
        let mut h = window(state, exec, cancelling_picker(), no_nexus());
        wait_until(&mut h, BUILD_NOW, |h| enabled(h, BUILD_NOW));
        click_nth(&mut h, BUILD_NOW, 0);
        wait_until(&mut h, STOP, |h| enabled(h, STOP));
        assert!(!enabled(&h, NEXT), "Next waits for the build");
        click_nth(&mut h, STOP, 0);
        wait_until(&mut h, "the choice again", |h| enabled(h, BUILD_NOW));
        for failure in [LOD_FAILED.what, LOD_NOT_BUILT] {
            assert!(!shows(&h, failure), "no failure is shown: {failure}");
        }
        assert!(!enabled(&h, NEXT), "the far view is undecided");
        click_nth(&mut h, LATER, 0);
        assert!(enabled(&h, NEXT), "Later lets the step be left");
    }

    /// B63: while a find runs, the disabled Find says that, and not that this build cannot find.
    #[test]
    fn the_disabled_find_says_why_by_reason() {
        let state = State {
            step: Step::Game,
            ..configured("/s")
        };
        let exec = Staged::holding(&["detect"]);
        let mut h = window(state, exec.clone(), cancelling_picker(), no_nexus());
        click_nth(&mut h, FIND, 0);
        assert!(!enabled(&h, FIND), "a find that runs keeps Find off");
        // No hover shows after a click until the pointer moves: it leaves the button and comes back.
        h.get_by_label(TITLE_GAME).hover();
        h.run_steps(2);
        h.get_by_label(FIND).hover();
        wait_for_label(&mut h, FIND_RUNNING);
        assert!(!shows(&h, FIND_WAITING));
        exec.release();
    }

    /// B63: a Find that a running TTW install locks says that the install runs.
    #[test]
    fn a_find_locked_by_the_ttw_install_says_the_install_runs() {
        let state = State {
            ttw_run: TtwRun::Installing(Some(40), "Building archives".into()),
            ..ttw_state()
        };
        for row in 0..2 {
            let exec = Arc::new(Staged::default());
            let mut h = window(state.clone(), exec, cancelling_picker(), no_nexus());
            h.get_all_by_label(FIND).nth(row).unwrap().hover();
            wait_for_label(&mut h, TTW_INSTALLING);
            assert!(!shows(&h, FIND_WAITING), "row {row}");
        }
    }

    /// B64: Next waits while the game is looked for, and opens once the search ends.
    #[test]
    fn next_waits_while_the_game_is_looked_for() {
        let state = State {
            step: Step::Game,
            ..configured("/s")
        };
        let exec = Staged::holding(&["detect"]);
        let mut h = window(state, exec.clone(), cancelling_picker(), no_nexus());
        assert!(enabled(&h, NEXT), "a saved folder lets the step be left");
        click_nth(&mut h, FIND, 0);
        assert!(shows(&h, ST_LOOKING));
        assert!(!enabled(&h, NEXT), "Next waits while Looking");
        exec.release();
        wait_until(&mut h, "Next opens", |h| enabled(h, NEXT));
    }

    /// B64: a Fallout 3 folder found after the TTW step was left is still filled in and saved.
    #[test]
    fn a_find_that_ends_after_its_step_was_left_is_saved() {
        let exec = Arc::new(Staged {
            held: &["detect"],
            detect: Some(r#"[{"game":"fallout3","path":"/games/fo3"}]"#),
            ..Staged::default()
        });
        let state = State {
            space: Fetch::Ready(150 * GB),
            ..made(Step::Ttw)
        };
        let mut h = window(state, exec.clone(), cancelling_picker(), no_nexus());
        click_nth(&mut h, FIND, 0);
        click_nth(&mut h, TTW_SKIP, 0);
        click_nth(&mut h, NEXT_NO_TTW, 0);
        wait_for_label(&mut h, TITLE_PROFILE);
        assert_eq!(exec.saved("game.fallout3"), Vec::<String>::new());
        exec.release();
        wait_until(&mut h, "the found folder is saved", |_| {
            exec.saved("game.fallout3") == ["/games/fo3"]
        });
    }

    /// The TTW step with a synthetic installer file in the Downloads folder of `home`; the file's path.
    fn ttw_with_a_package(
        home: &Path,
        held: &'static [&'static str],
    ) -> (Harness<'static, App>, Arc<Staged>, String) {
        let downloads = home.join("Downloads");
        std::fs::create_dir_all(&downloads).unwrap();
        let mut bytes = vec![0_u8; 1_000_000];
        bytes[..4].copy_from_slice(b"BSA\0");
        let package = downloads.join("Example 3.4.0.mpi");
        std::fs::write(&package, bytes).unwrap();
        let exec = Staged::holding(held);
        let state = State {
            space: Fetch::Ready(150 * GB),
            ..made(Step::Ttw)
        };
        let mut h = window(state, exec.clone(), picking("/games/fo3-new"), no_nexus());
        h.state_mut().shell_mut().home = Some(home.to_path_buf());
        (h, exec, package.to_string_lossy().into_owned())
    }

    /// D7: the installer file a search found is saved, not only shown.
    #[test]
    fn the_installer_file_a_search_found_is_saved() {
        let home = nvmod_testkit::TempDir::new("gui-setup-package");
        let (mut h, exec, package) = ttw_with_a_package(home.path(), &[]);
        click_nth(&mut h, FIND, 1);
        wait_until(&mut h, "the package is saved", |_| {
            exec.saved("ttw.package") == [package.clone()]
        });
    }

    /// D7 and D8: a file found while another path is being saved waits its turn and is saved too.
    #[test]
    fn an_installer_file_found_during_another_save_is_saved_after_it() {
        let home = nvmod_testkit::TempDir::new("gui-setup-package-queued");
        let (mut h, exec, package) =
            ttw_with_a_package(home.path(), &["config", "set", "game.fallout3"]);
        browse_nth(&mut h, 0);
        click_nth(&mut h, FIND, 1);
        wait_for_label(&mut h, &package);
        exec.release();
        wait_until(&mut h, "the package is saved", |_| {
            exec.saved("ttw.package") == [package.clone()]
        });
        assert_eq!(exec.saved("game.fallout3"), ["/games/fo3-new"]);
    }

    /// D8 and D2: a folder picked while the one before is being saved is saved after it, and the row says Saving
    /// meanwhile.
    #[test]
    fn a_folder_picked_during_a_save_is_saved_after_it() {
        let state = State {
            step: Step::Game,
            ..State::opened(Config::with("/c", &[]), None)
        };
        let exec = Staged::holding(&["config", "set"]);
        let mut h = window(state, exec.clone(), picking("/games/new"), no_nexus());
        browse_nth(&mut h, 0);
        assert!(shows(&h, ST_SAVING), "the row says Saving");
        h.state_mut().shell_mut().picker = picking("/games/newer");
        browse_nth(&mut h, 0);
        assert!(shows(&h, ST_SAVING), "the row still says Saving");
        assert!(!shows(&h, ST_NOT_CHECKED));
        exec.release();
        wait_until(&mut h, "both picks are saved", |_| {
            exec.saved("game.newvegas") == ["/games/new", "/games/newer"]
        });
        wait_for_label(&mut h, ST_FOUND);
        assert!(shows(&h, "/games/newer"), "the last pick is the one shown");
    }

    /// D2: a Storage folder that waits behind another save says Saving too.
    #[test]
    fn a_storage_folder_that_waits_its_turn_says_saving() {
        let mut state = made(Step::Storage);
        state.game.save = Save::Saving;
        let exec = Arc::new(Staged::default());
        let mut h = window(state, exec, picking("/mnt/mods"), no_nexus());
        browse_nth(&mut h, 0);
        assert!(shows(&h, ST_SAVING));
    }

    /// A keyring that can be made to break or to hold its answer.
    #[derive(Default)]
    struct Ring {
        broken: std::sync::atomic::AtomicBool,
        held: Mutex<bool>,
        released: std::sync::Condvar,
    }

    impl raul_core::nexus::KeyStore for Ring {
        fn get(&self) -> Result<Option<raul_core::nexus::Secret>, raul_core::nexus::KeyError> {
            let mut held = self.held.lock().unwrap();
            while *held {
                held = self.released.wait(held).unwrap();
            }
            drop(held);
            assert!(
                !self.broken.load(std::sync::atomic::Ordering::SeqCst),
                "the keyring broke, as the test asked"
            );
            Ok(None)
        }
        fn set(&self, _: &raul_core::nexus::Secret) -> Result<(), raul_core::nexus::KeyError> {
            Ok(())
        }
        fn clear(&self) -> Result<(), raul_core::nexus::KeyError> {
            Ok(())
        }
    }

    fn ringed(ring: &Arc<Ring>) -> raul_ui_service::nexus::NexusDeps {
        raul_ui_service::nexus::NexusDeps {
            keyring: ring.clone(),
            ..no_nexus()
        }
    }

    /// B58: a status read that failed shows why, and the key is read again when the step is entered again.
    #[test]
    fn a_failed_key_status_is_said_and_read_again_on_reentry() {
        const WHY: &str = "the job stopped unexpectedly";
        let ring = Arc::new(Ring::default());
        ring.broken.store(true, std::sync::atomic::Ordering::SeqCst);
        let exec = Arc::new(Script::default());
        let mut h = harness_nexus(listed(), &exec, cancelling_picker(), ringed(&ring));
        assert!(shows(&h, WHY), "the key row says why");
        ring.broken
            .store(false, std::sync::atomic::Ordering::SeqCst);
        press(&mut h, BACK);
        press(&mut h, NEXT);
        assert!(shows(&h, NEXUS_LABEL), "back on the Mods step");
        assert!(!shows(&h, WHY), "the key was read again");
    }

    /// B59: while the status is read, Save is off even with a key typed: where it would be kept is not known.
    #[test]
    fn save_is_off_while_the_key_status_is_read() {
        let ring = Arc::new(Ring::default());
        let exec = Arc::new(Script::default());
        let mut h = harness_nexus(listed(), &exec, cancelling_picker(), ringed(&ring));
        let role = eframe::egui::accesskit::Role::PasswordInput;
        h.get_by_role(role).click();
        h.run_steps(2);
        h.get_by_role(role).type_text("typed-test-key-123456");
        h.run_steps(2);
        assert!(enabled(&h, NEXUS_SAVE), "a typed key can be saved");
        press(&mut h, BACK);
        *ring.held.lock().unwrap() = true;
        click_nth(&mut h, NEXT, 0);
        wait_for_label(&mut h, NEXUS_LABEL);
        assert!(!enabled(&h, NEXUS_SAVE), "Save waits for the status");
        *ring.held.lock().unwrap() = false;
        ring.released.notify_all();
        wait_until(&mut h, "Save is on again", |h| enabled(h, NEXUS_SAVE));
    }

    /// Saves a key the way the Settings page's job does: into the keyring.
    fn save_elsewhere(nexus: &raul_ui_service::nexus::NexusDeps) {
        nexus
            .keyring
            .set(&raul_core::nexus::Secret::new("saved-key-123456").unwrap())
            .unwrap();
    }

    /// D1: a key saved in Settings while the wizard was away shows when it is opened again.
    #[test]
    fn a_key_saved_in_settings_reaches_the_wizard() {
        let storage = nvmod_testkit::TempDir::new("gui-setup-settings-key");
        let instance = storage.path().join("instance");
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(
            instance.join("nvmod-instance.json"),
            r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
        )
        .unwrap();
        let folder = storage.path().to_string_lossy().into_owned();
        let exec = Arc::new(Staged {
            storage: Some(folder.clone()),
            ..Staged::default()
        });
        let state = State {
            instance_step: InstanceStep::Made,
            step: Step::Mods,
            ..configured(&folder)
        };
        let nexus = keyed_nexus(None);
        let mut h = window(state, exec, cancelling_picker(), nexus.clone());
        settle(&mut h);
        assert!(!shows(&h, "Replace"), "no key yet");
        press(&mut h, msg::LEAVE_SETUP);
        save_elsewhere(&nexus);
        h.state_mut().open(View::Flow(Flow::Setup));
        settle(&mut h);
        assert!(shows(&h, "Replace"), "the saved key shows");
    }

    /// D1: the same when a job that still runs keeps the wizard from starting over.
    #[test]
    fn a_key_saved_in_settings_reaches_a_wizard_that_is_busy() {
        let exec = Arc::new(Script::default());
        let state = State {
            list_install: Fetch::Loading,
            ..made(Step::Mods)
        };
        let nexus = keyed_nexus(None);
        let mut h = harness_nexus(state, &exec, cancelling_picker(), nexus.clone());
        assert!(!shows(&h, "Replace"), "no key yet");
        press(&mut h, msg::LEAVE_SETUP);
        save_elsewhere(&nexus);
        h.state_mut().open(View::Flow(Flow::Setup));
        settle(&mut h);
        assert!(shows(&h, "Replace"), "the saved key shows");
    }

    /// D1: Run setup again starts the key's row over: a Replace that was open is closed.
    #[test]
    fn run_setup_again_resets_the_key_row() {
        let exec = Arc::new(Script::default());
        let mut h = harness_nexus(
            listed(),
            &exec,
            cancelling_picker(),
            keyed_nexus(Some("saved-test-key-123456")),
        );
        let field = eframe::egui::accesskit::Role::PasswordInput;
        press(&mut h, "Replace");
        assert!(h.query_by_role(field).is_some(), "Replace shows the field");
        h.state_mut().shell_mut().restart_setup = true;
        settle(&mut h);
        for label in [
            START,
            NEXT,
            NEXT,
            SET_UP_ENGINE,
            NEXT,
            TTW_SKIP,
            NEXT_NO_TTW,
            NEXT,
        ] {
            press(&mut h, label);
        }
        assert!(shows(&h, MODS_HEAD), "on the Mods step again");
        assert!(h.query_by_role(field).is_none(), "the mask is back");
        assert!(shows(&h, "Replace"));
    }

    /// B56: a version read that failed is said under the row, and the read is asked again the next time the step
    /// opens. `raul detect --folder` answers nothing readable, so the read fails.
    #[test]
    fn a_failed_version_read_is_said_and_asked_again() {
        struct NoInfo(Arc<Script>);
        impl Exec for NoInfo {
            fn run(&self, args: &[String]) -> Result<Output, String> {
                if args.first().map(String::as_str) == Some("detect")
                    && args.iter().any(|a| a == "--folder")
                {
                    return Ok(Output {
                        code: Some(1),
                        stdout: String::new(),
                        stderr: "the version could not be read\n".into(),
                    });
                }
                self.0.run(args)
            }
        }
        let exec = Arc::new(NoInfo(Arc::new(Script::default())));
        let state = State {
            step: Step::Game,
            ..configured("/s")
        };
        let app = App::fixture(
            Fixture::new("flow", Setup::with(state)),
            Jobs::new(exec.clone())
                .scripted(SCRIPTED)
                .with_nexus(no_nexus()),
        );
        let mut h = Harness::builder()
            .with_size([1280.0, 800.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        // Leave the step and come back: the read is asked again, and it fails again, so the error is said.
        press(&mut h, BACK);
        press(&mut h, START);
        assert!(
            h.query_by_label_contains(INFO_FAILED).is_some(),
            "the row says the version could not be read"
        );
    }

    /// D5: a name that is too long says what is wrong with it, not that it is taken. The name dialog has no words
    /// for a too-long name (the demo's name field takes no more than `NAME_MAX` characters), so the step says it.
    #[test]
    fn a_name_that_is_too_long_says_so() {
        assert!(
            PROFILE_TOO_LONG.contains("too long"),
            "the error of a too-long name says the name is too long"
        );
        assert_eq!(
            PROFILE_TOO_LONG.replace("{n}", &NAME_MAX.to_string()),
            "The name is too long. A profile name holds up to 40 characters."
        );
        // What the person sees on the Profile step with such a name.
        let state = State {
            starting: Starting::Empty,
            profile: "x".repeat(NAME_MAX + 1),
            existing: Fetch::Ready(Existing {
                profile: "Default".to_owned(),
                mods: 0,
            }),
            ..made(Step::Profile)
        };
        let exec = Arc::new(Script::default());
        let h = harness(state, &exec);
        assert!(
            h.query_by_label("The name is too long. A profile name holds up to 40 characters.")
                .is_some(),
            "the step says the name is too long"
        );
        let taken = NameError::Duplicate.text(Named::Profile).unwrap();
        assert!(!shows(&h, taken), "a long name is not said to be taken");
        assert!(!enabled(&h, NEXT), "Next waits for a name that fits");
    }

    /// Run setup again while the list is put in keeps the install: the Mods step still says it runs and offers
    /// Cancel, no second one starts, and what it answers is taken.
    #[test]
    fn run_setup_again_keeps_the_list_install_that_runs() {
        let storage = nvmod_testkit::TempDir::new("gui-setup-restart-install");
        let instance = storage.path().join("instance");
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(
            instance.join("nvmod-instance.json"),
            r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
        )
        .unwrap();
        let exec = Arc::new(Staged {
            held: &["modlist", "fill"],
            storage: Some(storage.path().to_string_lossy().into_owned()),
            ..Staged::default()
        });
        let mut h = window(listed(), exec.clone(), cancelling_picker(), no_nexus());
        wait_until(&mut h, INSTALL_ONE, |h| enabled(h, INSTALL_ONE));
        click_nth(&mut h, INSTALL_ONE, 0);
        wait_for_label(&mut h, MODS_INSTALLING);

        h.state_mut().shell_mut().restart_setup = true;
        h.run_steps(2);
        for label in [START, NEXT, NEXT, NEXT, TTW_SKIP, NEXT_NO_TTW] {
            wait_until(&mut h, label, |h| enabled(h, label));
            click_nth(&mut h, label, 0);
        }
        wait_until(&mut h, "the Beautiful list is read", |h| {
            shows(h, "ready in your downloads") && enabled(h, NEXT)
        });
        click_nth(&mut h, NEXT, 0);

        wait_for_label(&mut h, MODS_INSTALLING);
        assert!(enabled(&h, MODS_CANCEL), "the install can still be stopped");
        assert!(!enabled(&h, BACK), "Back waits for it");
        assert!(!enabled(&h, INSTALL_ONE), "no second install is offered");
        exec.release();
        wait_until(&mut h, "the install's answer is taken", |h| {
            !shows(h, MODS_INSTALLING) && h.query_all_by_label(MODS_INSTALL_NONE).next().is_some()
        });
        let fills = calls_of(&exec.inner)
            .iter()
            .filter(|c| starts(c, &["modlist", "fill"]))
            .count();
        assert_eq!(fills, 1, "the list was put in once");
    }

    /// Leaving the wizard and opening it again keeps the list install that runs.
    #[test]
    fn opening_the_wizard_again_keeps_the_list_install_that_runs() {
        let (mut h, exec) = installing();
        click_nth(&mut h, msg::LEAVE_SETUP, 0);
        h.state_mut().open(View::Flow(Flow::Setup));
        h.run_steps(4);
        assert!(shows(&h, MODS_INSTALLING), "the install is still shown");
        assert!(enabled(&h, MODS_CANCEL), "and can be stopped");
        assert!(!enabled(&h, INSTALL_ONE), "no second install is offered");
        exec.release();
    }

    /// The Done step does not say Found for a space that is still being read.
    #[test]
    fn done_says_the_space_is_being_read_while_it_is() {
        let state = State {
            step: Step::Done,
            ttw: Choice::Chosen,
            far: Far::Built,
            space: Fetch::Loading,
            ..configured("/s")
        };
        let exec = Arc::new(Script::default());
        let h = harness(state, &exec);
        assert!(shows(&h, ST_READING), "the storage row says it is reading");
        assert_eq!(
            h.query_all_by_label_contains(ST_FOUND).count(),
            1,
            "only the game row says Found"
        );
    }

    /// The state line counts the steps; Welcome has no count.
    #[test]
    fn the_state_line_counts_the_steps_and_welcome_has_none() {
        let mut page = Setup::with(made(Step::Game));
        assert!(page.state_line().contains(" of "), "{}", page.state_line());
        page.state.step = Step::Welcome;
        assert_eq!(page.state_line(), String::new(), "Welcome has no count");
    }

    /// B54: a search whose thread is gone without an answer is not waited for — the channel is disconnected, so it
    /// says nothing was found and `Looking…` ends instead of holding the step forever.
    #[test]
    fn a_package_search_that_loses_its_thread_ends_as_not_found() {
        let (tx, rx) = std::sync::mpsc::channel::<Option<PathBuf>>();
        assert!(
            matches!(package_answer(&rx), PackageAnswer::Waiting),
            "an answer that is not there yet is waited for"
        );
        drop(tx);
        assert!(
            matches!(package_answer(&rx), PackageAnswer::NotFound),
            "a search whose channel is gone found nothing"
        );
        let (tx, rx) = std::sync::mpsc::channel::<Option<PathBuf>>();
        let found = PathBuf::from("/users/player/Downloads/TTW_3.4.7z");
        tx.send(Some(found.clone())).unwrap();
        assert_eq!(
            package_answer(&rx),
            PackageAnswer::Found(found),
            "the file is taken"
        );
    }

    /// The `raul lod settings …` calls the script has recorded so far.
    fn settings_calls(exec: &Arc<Script>) -> usize {
        calls(exec)
            .iter()
            .filter(|c| c.get(1).map(String::as_str) == Some("settings"))
            .count()
    }

    /// B50: a quality read that failed is said where the choice would be, and the read is asked again when the
    /// step opens again — not on every frame while the step is shown.
    #[test]
    fn a_failed_quality_read_is_said_and_read_again_when_the_step_reopens() {
        let exec = Arc::new(Script::default());
        // `raul lod settings show` answers nothing readable, so the read of the quality fails. The Profile is the
        // Empty one: it has no Mods step, so the LOD step never waits for Mods and always shows the quality.
        let empty = State {
            starting: Starting::Empty,
            profile: FIRST_PROFILE.into(),
            ..made(Step::Lod)
        };
        let mut h = harness(empty, &exec);
        assert!(
            h.query_by_label_contains(QUALITY_READ_FAILED).is_some(),
            "the step says the quality could not be read"
        );
        let after_first = settings_calls(&exec);
        // Leave the step and come back: Back goes to the Profile step, Next opens the LOD step, which reads again.
        press(&mut h, BACK);
        assert!(
            h.query_by_label_contains(QUALITY_READ_FAILED).is_none(),
            "the LOD step was left"
        );
        press(&mut h, NEXT);
        let after_reentry = settings_calls(&exec);
        assert!(
            after_reentry > after_first,
            "the read was asked again when the step opened: {:?}",
            calls(&exec)
        );
        h.run_steps(10);
        assert_eq!(
            settings_calls(&exec),
            after_reentry,
            "the read is not asked on every frame"
        );
        assert!(h.query_by_label_contains(QUALITY_READ_FAILED).is_some());
    }

    /// B55: while the list is being put in, the step has Cancel, and Back and Next wait.
    #[test]
    fn the_mods_step_can_be_stopped_while_its_install_runs() {
        let exec = Arc::new(Script::default());
        let state = State {
            list_install: Fetch::Loading,
            ..made(Step::Mods)
        };
        let h = harness(state, &exec);
        assert!(
            h.query_by_label(MODS_CANCEL).is_some(),
            "the install can be stopped"
        );
        assert!(
            h.get_by_label(BACK).accesskit_node().is_disabled(),
            "Back waits"
        );
        assert!(
            h.get_by_label(NEXT).accesskit_node().is_disabled(),
            "Next waits"
        );
    }

    /// B57: a free-space read that failed is read again when the Storage step shows, and Done does not say Found
    /// for a space it never read.
    #[test]
    fn a_failed_space_read_is_read_again_and_done_does_not_say_found() {
        let exec = Arc::new(Script::default());
        let state = State {
            step: Step::Engine,
            space: Fetch::Failed("the folder could not be read".into()),
            ..configured("/s")
        };
        let mut h = harness(state, &exec);
        assert!(
            !calls(&exec).iter().any(|c| c[0] == "space"),
            "nothing read the space yet: {:?}",
            calls(&exec)
        );
        press(&mut h, BACK);
        assert!(
            calls(&exec).iter().any(|c| c[0] == "space"),
            "the Storage step read the space again: {:?}",
            calls(&exec)
        );

        let exec = Arc::new(Script::default());
        let done = State {
            step: Step::Done,
            ttw: Choice::Chosen,
            far: Far::Built,
            space: Fetch::Failed("the folder could not be read".into()),
            ..configured("/s")
        };
        let mut h = harness(done, &exec);
        h.run_steps(4);
        assert!(
            h.query_by_label_contains(ST_FREE_UNKNOWN).is_some(),
            "the storage row does not say Found"
        );
    }

    /// D3: with nothing ready to install, Install is off and says why on hover.
    #[test]
    fn the_install_button_says_why_when_nothing_is_ready_to_install() {
        let state = State {
            list_plan: Fetch::Ready(beautiful_plan()),
            ..made(Step::Mods)
        };
        let exec = Arc::new(Script::default());
        let mut h = harness(state, &exec);
        h.run_steps(4);
        assert!(
            h.get_by_label(MODS_INSTALL_NONE)
                .accesskit_node()
                .is_disabled(),
            "Install is off while nothing is ready"
        );
        h.get_by_label(MODS_INSTALL_NONE).hover();
        wait_for_label(&mut h, "No downloaded files to install yet");
    }

    /// D3: a list with TTW in it is not installed before TTW is, and Install says so on hover.
    #[test]
    fn the_install_button_waits_for_ttw_and_says_so() {
        let exec = Arc::new(Script {
            list_needs_ttw: true,
            ..Script::default()
        });
        let mut h = harness(listed(), &exec);
        let install = "Install 1 mods…";
        assert!(!enabled(&h, install), "TTW is not installed");
        h.get_by_label(install).hover();
        wait_for_label(&mut h, "Install TTW first");

        let state = State {
            ttw: Choice::Chosen,
            ..listed()
        };
        let h = harness(state, &exec);
        assert!(enabled(&h, install), "with TTW the list can be installed");
    }

    /// D9: Install TTW is off while a path the configuration refused is on the step.
    #[test]
    fn install_ttw_waits_while_a_path_the_config_refused_is_on_the_step() {
        let mut state = ttw_state();
        state.ttw_package.save =
            Save::Refused("/users/player/Downloads is not a folder TTW can use".into());
        let exec = Arc::new(Script::default());
        let mut h = harness(state, &exec);
        h.run_steps(4);
        assert!(
            h.get_by_label(TTW_ADD).accesskit_node().is_disabled(),
            "Install TTW is off while the save was refused"
        );
    }

    /// The threads of the disks' scans, held until the test runs them, or refused.
    #[derive(Default)]
    struct Scans {
        held: Mutex<Vec<ScanJob>>,
        started: std::sync::atomic::AtomicUsize,
        refuse: std::sync::atomic::AtomicBool,
    }

    impl Scans {
        fn threads(self: &Arc<Self>) -> Threads {
            let scans = Arc::clone(self);
            Threads(Arc::new(move |job: ScanJob| {
                if scans.refuse.load(std::sync::atomic::Ordering::SeqCst) {
                    return Err(std::io::Error::other("no thread, as the test asked"));
                }
                scans
                    .started
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                scans.held.lock().unwrap().push(job);
                Ok(())
            }))
        }

        fn refusing(&self, refuse: bool) {
            self.refuse
                .store(refuse, std::sync::atomic::Ordering::SeqCst);
        }

        fn started(&self) -> usize {
            self.started.load(std::sync::atomic::Ordering::SeqCst)
        }

        fn run(&self) {
            let held = std::mem::take(&mut *self.held.lock().unwrap());
            for job in held {
                job();
            }
        }
    }

    /// A window of `size` on `page` with the jobs `jobs` and a dialog that is cancelled.
    fn page_window(page: Setup, jobs: Jobs, size: [f32; 2]) -> Harness<'static, App> {
        let mut app = App::fixture(
            Fixture::new("flow", page),
            jobs.scripted(SCRIPTED).with_nexus(no_nexus()),
        );
        app.shell_mut().picker = cancelling_picker();
        let mut h = Harness::builder().with_size(size).build_eframe(|cc| {
            crate::set_up(&cc.egui_ctx);
            app
        });
        settle(&mut h);
        h
    }

    fn escape(h: &mut Harness<'static, App>) {
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
    }

    /// The Game step on a machine whose home, a synthetic one, holds a game copy.
    fn game_step_with_a_copy(home: &Path, scans: &Arc<Scans>) -> Harness<'static, App> {
        let game = home.join("Games/Fallout New Vegas");
        std::fs::create_dir_all(&game).unwrap();
        nvmod_testkit::BaseBuilder::steam().write(&game);
        let mut page = Setup::with(made(Step::Game));
        page.disks.threads = scans.threads();
        let context = raul_core::context::Context::new()
            .with_search_home(home.to_path_buf())
            .without_run_log();
        let jobs = Jobs::new(Arc::new(Script::default())).with_context(context);
        page_window(page, jobs, [1280.0, 800.0])
    }

    /// B61: Browse opens at once with a loading row while the disks are scanned off the UI thread, the rows come
    /// when the scan ends, and the disks are scanned once per session.
    #[test]
    fn browse_shows_a_loading_row_while_the_disks_are_scanned_once() {
        let home = nvmod_testkit::TempDir::new("gui-setup-scan");
        let scans = Arc::new(Scans::default());
        let mut h = game_step_with_a_copy(home.path(), &scans);
        click_nth(&mut h, BROWSE, 0);
        assert!(shows(&h, PICK_GAME), "the picker is open");
        assert!(shows(&h, LOOKING_IN), "with its loading row");
        assert!(!shows(&h, "Fallout: New Vegas ·"), "nothing was found yet");
        assert_eq!(scans.started(), 1);
        escape(&mut h);
        click_nth(&mut h, BROWSE, 0);
        assert!(shows(&h, LOOKING_IN), "the same scan still runs");
        assert_eq!(scans.started(), 1);
        scans.run();
        wait_for_label(&mut h, "Fallout: New Vegas ·");
        assert!(!shows(&h, LOOKING_IN), "the loading row is gone");
        assert!(shows(&h, PICK_GAME), "the picker stays open");
        escape(&mut h);
        assert!(!shows(&h, PICK_GAME), "and one Escape closes it");
        click_nth(&mut h, BROWSE, 0);
        assert!(shows(&h, "Fallout: New Vegas ·"));
        assert_eq!(scans.started(), 1, "once per session");
    }

    /// B61: a scan whose thread cannot be started is started again by the next picker.
    #[test]
    fn a_scan_that_cannot_start_is_tried_again_by_the_next_picker() {
        let home = nvmod_testkit::TempDir::new("gui-setup-scan-refused");
        let scans = Arc::new(Scans::default());
        scans.refusing(true);
        let mut h = game_step_with_a_copy(home.path(), &scans);
        click_nth(&mut h, BROWSE, 0);
        assert!(shows(&h, PICK_GAME));
        assert!(!shows(&h, LOOKING_IN), "nothing is being looked for");
        escape(&mut h);
        scans.refusing(false);
        click_nth(&mut h, BROWSE, 0);
        assert_eq!(scans.started(), 1, "tried again");
        scans.run();
        wait_for_label(&mut h, "Fallout: New Vegas ·");
    }

    /// B60: the TTW step looks for the installer file once per session, also when the wizard is left and opened
    /// again, and a search that could not start is tried again.
    #[test]
    fn the_installer_file_is_searched_once_per_session() {
        let storage = nvmod_testkit::TempDir::new("gui-setup-scan-once");
        let instance = storage.path().join("instance");
        std::fs::create_dir_all(&instance).unwrap();
        std::fs::write(
            instance.join("nvmod-instance.json"),
            r#"{"schema_version":2,"base":"/games/nv","storefront":"steam","target":"nv-rs"}"#,
        )
        .unwrap();
        let folder = storage.path().to_string_lossy().into_owned();
        let exec = Arc::new(Staged {
            storage: Some(folder.clone()),
            ..Staged::default()
        });
        let scans = Arc::new(Scans::default());
        scans.refusing(true);
        let mut page = Setup::with(State {
            instance_step: InstanceStep::Made,
            step: Step::Ttw,
            space: Fetch::Ready(150 * GB),
            ..configured(&folder)
        });
        page.disks.threads = scans.threads();
        let mut h = page_window(page, Jobs::new(exec), [1280.0, 800.0]);
        h.state_mut().shell_mut().home = Some(storage.path().to_path_buf());
        press(&mut h, BACK);
        press(&mut h, NEXT);
        assert!(shows(&h, TITLE_TTW));
        scans.refusing(false);
        press(&mut h, BACK);
        press(&mut h, NEXT);
        assert_eq!(
            scans.started(),
            1,
            "a search that did not start is tried again"
        );
        scans.run();
        settle(&mut h);
        press(&mut h, BACK);
        press(&mut h, NEXT);
        assert_eq!(scans.started(), 1, "not on every visit of the step");
        press(&mut h, msg::LEAVE_SETUP);
        h.state_mut().open(View::Flow(Flow::Setup));
        settle(&mut h);
        assert!(shows(&h, TITLE_TTW), "the wizard resumed on TTW");
        assert_eq!(scans.started(), 1, "nor when the wizard is opened again");
    }

    /// B60: the TTW picker lists the Downloads folder once; Find asks for another look.
    #[test]
    fn the_ttw_picker_lists_the_downloads_once_until_find_asks_again() {
        let home = nvmod_testkit::TempDir::new("gui-setup-downloads-once");
        let downloads = home.path().join("Downloads");
        std::fs::create_dir_all(&downloads).unwrap();
        let (first, second) = (downloads.join("First.mpi"), downloads.join("Second.mpi"));
        std::fs::write(first, b"synthetic").unwrap();
        let state = State {
            space: Fetch::Ready(150 * GB),
            ..made(Step::Ttw)
        };
        let mut h = page_window(
            Setup::with(state),
            Jobs::new(Arc::new(Script::default())),
            [1280.0, 800.0],
        );
        h.state_mut().shell_mut().home = Some(home.path().to_path_buf());
        click_nth(&mut h, BROWSE, 1);
        assert!(shows(&h, "First.mpi"));
        escape(&mut h);
        std::fs::write(second, b"synthetic").unwrap();
        click_nth(&mut h, BROWSE, 1);
        assert!(shows(&h, "First.mpi"));
        assert!(!shows(&h, "Second.mpi"), "the folder is not read again");
        escape(&mut h);
        click_nth(&mut h, FIND, 1);
        wait_until(&mut h, "the search ends", |h| {
            enabled(h, BROWSE) && !shows(h, ST_LOOKING)
        });
        click_nth(&mut h, BROWSE, 1);
        assert!(shows(&h, "Second.mpi"), "Find asked for another look");
    }

    const INSTALL_ONE: &str = "Install 1 mods…";

    /// The Mods step with its install running and held.
    fn installing() -> (Harness<'static, App>, Arc<Staged>) {
        let exec = Staged::holding(&["modlist", "fill"]);
        let mut h = window(listed(), exec.clone(), cancelling_picker(), no_nexus());
        wait_until(&mut h, INSTALL_ONE, |h| enabled(h, INSTALL_ONE));
        click_nth(&mut h, INSTALL_ONE, 0);
        wait_for_label(&mut h, MODS_INSTALLING);
        (h, exec)
    }

    /// B55: Cancel takes the step out of the install, and Skip for now then leaves it.
    #[test]
    fn cancel_on_the_list_install_lets_the_step_be_skipped() {
        let (mut h, exec) = installing();
        click_nth(&mut h, MODS_CANCEL, 0);
        assert!(!shows(&h, MODS_INSTALLING), "the step no longer waits");
        assert!(enabled(&h, BACK), "Back is on again");
        assert!(enabled(&h, MODS_SKIP), "so is Skip for now");
        assert!(
            !enabled(&h, INSTALL_ONE),
            "no second install while the first one stops"
        );
        click_nth(&mut h, MODS_SKIP, 0);
        wait_for_label(&mut h, TITLE_LOD);
        exec.release();
    }

    /// B55: once the cancelled run has ended the list is read again, and its end is not shown as a failure.
    #[test]
    fn a_cancelled_install_that_ends_reads_the_list_again() {
        let (mut h, exec) = installing();
        let reads = |exec: &Staged| {
            calls_of(&exec.inner)
                .iter()
                .filter(|c| starts(c, &["modlist", "show"]))
                .count()
        };
        click_nth(&mut h, MODS_CANCEL, 0);
        let before = reads(&exec);
        exec.release();
        wait_until(&mut h, "the list is read again", |h| {
            reads(&exec) > before && enabled(h, INSTALL_ONE)
        });
        assert!(!shows(&h, LIST_FAILED.what));
    }

    fn calls_of(script: &Script) -> Vec<Vec<String>> {
        script.calls.lock().unwrap().clone()
    }

    /// B65: while the list is put in, the profile cards are disabled, not only deaf.
    #[test]
    fn the_profile_cards_are_disabled_while_the_list_installs() {
        for (install, disabled) in [(Fetch::Loading, true), (Fetch::Idle, false)] {
            let state = State {
                list_install: install,
                ..made(Step::Profile)
            };
            let exec = Arc::new(Script::default());
            let h = harness(state, &exec);
            for card in ["Beautiful", "Empty"] {
                assert_eq!(
                    h.get_by_role_and_label(egui::accesskit::Role::RadioButton, card)
                        .accesskit_node()
                        .is_disabled(),
                    disabled,
                    "{card}"
                );
            }
        }
    }

    /// B67: the estimate there was stays after a preset, also when it cannot be read again.
    #[test]
    fn the_estimate_keeps_its_value_after_a_preset() {
        struct NoEstimate(Arc<Script>);
        impl Exec for NoEstimate {
            fn run(&self, args: &[String]) -> Result<Output, String> {
                let out = self.0.run(args)?;
                if starts(args, &["lod", "estimate"]) {
                    return Ok(said(String::new(), 1));
                }
                Ok(out)
            }
        }
        let script = Arc::new(Script::default());
        let page = Setup::with(made(Step::Lod)).with_quality(
            Some(Preset::Balanced),
            parse_estimate(r#"{"output_bytes":2200000000,"expected_seconds":900,"threads":8}"#)
                .ok(),
        );
        let mut h = page_window(
            page,
            Jobs::new(Arc::new(NoEstimate(script.clone()))),
            [1280.0, 800.0],
        );
        press(&mut h, "High");
        wait_until(&mut h, "the estimate is read again", |_| {
            calls(&script)
                .iter()
                .any(|c| starts(c, &["lod", "estimate"]))
        });
        settle(&mut h);
        assert!(shows(&h, "About 15 min · 2.2 GB"), "the value stays");
        assert!(!shows(&h, ESTIMATE_NONE));
    }

    /// D4: after a failed dry run the disabled Next says why, and the LOD step counts no Mods it does not know.
    #[test]
    fn a_failed_dry_run_says_why_next_waits_and_lod_counts_nothing() {
        let failed = State {
            list_plan: Fetch::Failed("the list is not in this Instance".to_owned()),
            ..made(Step::Mods)
        };
        let exec = Arc::new(Script::default());
        let mut h = harness(failed.clone(), &exec);
        assert!(!enabled(&h, NEXT));
        h.get_by_label(NEXT).hover();
        wait_for_label(&mut h, MODS_UNREAD_WAIT);

        let skipped = State {
            step: Step::Lod,
            mods_later: true,
            ..failed
        };
        let h = harness(skipped, &exec);
        assert!(shows(&h, LOD_WAITS_UNREAD));
        assert!(!shows(&h, "0 mods still to install"));
    }

    /// D6: the facts of a card are a chip that wraps and stays inside its card, at a narrow and a wide window.
    #[test]
    fn the_facts_chip_stays_inside_its_card() {
        const WHY: &str = "the downloads folder of this synthetic Instance could not be read because the drive \
                           that holds it is not connected to this computer any more";
        for width in [640.0, 1280.0] {
            let state = State {
                existing: Fetch::Ready(Existing {
                    profile: "Default".to_owned(),
                    mods: 0,
                }),
                list_plan: Fetch::Failed(WHY.to_owned()),
                ..made(Step::Profile)
            };
            let h = page_window(
                Setup::with(state),
                Jobs::new(Arc::new(Script::default())),
                [width, 1200.0],
            );
            for (name, facts) in [("Beautiful", WHY), ("Empty", PROFILE_EMPTY_FACTS)] {
                let card = h
                    .get_by_role_and_label(egui::accesskit::Role::RadioButton, name)
                    .rect();
                let chip = h.get_by_label_contains(facts).rect();
                assert!(card.contains_rect(chip), "{width}: {chip:?} in {card:?}");
                assert!(chip.left() >= card.left() + 15.0, "{width}: {chip:?}");
                assert!(chip.right() <= card.right() - 15.0, "{width}: {chip:?}");
                assert!(
                    chip.height() >= widgets::sizes::TAG_HEIGHT - 0.5,
                    "{width}: a chip, not a bare line: {chip:?}"
                );
            }
            let card = h
                .get_by_role_and_label(egui::accesskit::Role::RadioButton, "Empty")
                .rect();
            let chip = h.get_by_label(PROFILE_EMPTY_FACTS).rect();
            assert!(
                chip.width() < card.width() / 2.0,
                "{width}: the chip is as wide as its words: {chip:?}"
            );
        }
    }

    /// B62: a row's name and path take what its controls leave, and never run under them.
    #[test]
    fn a_rows_path_takes_what_its_controls_leave() {
        const LONG: &str = "/mnt/a-synthetic-drive/with/a/very/long/path/that/never/fits/beside/the/controls/\
                            of/its/row/at/any/window/width/RaulsToolbox/storage";
        for width in [640.0, 1280.0] {
            let state = State {
                step: Step::Storage,
                instance_step: InstanceStep::Made,
                space: Fetch::Ready(150 * GB),
                ..configured(LONG)
            };
            let h = page_window(
                Setup::with(state),
                Jobs::new(Arc::new(Script::default())),
                [width, 800.0],
            );
            let name = h.get_by_label(ROW_STORAGE).rect();
            let path = h.get_by_label(LONG).rect();
            let browse = h.get_by_label(BROWSE).rect();
            let status = h.get_by_label_contains("GB free").rect();
            let controls = browse.left().min(status.left());
            for text in [name, path] {
                assert!(
                    text.right() <= controls + 0.5,
                    "{width}: {text:?} runs under the controls at {controls}"
                );
            }
            assert!(
                controls - path.right() <= 40.0,
                "{width}: the path stops far short of the controls: {path:?}, {controls}"
            );
            let space = h.get_by_label(ROW_SPACE).rect();
            let needed = h.get_by_label(SPACE_NEEDED).rect();
            assert!(
                space.right() <= needed.left() + 0.5 || space.bottom() <= needed.top() + 0.5,
                "{width}: {space:?} and {needed:?}"
            );
        }
    }

    /// B68: the banner of an installed TTW names the version its Mod folder says, as the demo's does.
    #[test]
    fn the_ttw_banner_names_the_installed_version() {
        let base = nvmod_testkit::TempDir::new("gui-setup-ttw-version-base");
        nvmod_testkit::BaseBuilder::steam().write(base.path());
        let storage = nvmod_testkit::TempDir::new("gui-setup-ttw-version");
        let instance = storage.path().join("instance");
        NvmodInstance::create(&instance, base.path()).unwrap();
        let folder = instance.join("mods").join(TTW_MOD);
        std::fs::create_dir_all(&folder).unwrap();
        let meta = b"[General]\r\nversion=3.4.0\r\n";
        std::fs::write(folder.join("meta.ini"), meta).unwrap();
        let state = State {
            step: Step::Ttw,
            instance_step: InstanceStep::Made,
            ttw: Choice::Chosen,
            space: Fetch::Ready(150 * GB),
            ..configured(&storage.path().to_string_lossy())
        };
        let exec = Arc::new(Script::default());
        let mut h = harness(state, &exec);
        wait_for_label(&mut h, "TTW 3.4.0 installed");
    }

    /// B68: the Mods step sorts the list into the sections of its groups, the first one open.
    #[test]
    fn the_mods_step_shows_the_lists_sections() {
        let exec = Arc::new(Script {
            list_grouped: true,
            ..Script::default()
        });
        let mut h = page_window(Setup::with(listed()), Jobs::new(exec), [1280.0, 2000.0]);
        wait_for_label(&mut h, "Foundations");
        assert!(shows(&h, "Visuals"));
        assert!(shows(&h, "Alpha Mod"), "the first section is open");
        assert!(!shows(&h, "Bravo Mod"), "the others are folded");
        h.get_by_label("Visuals").click();
        wait_for_label(&mut h, "Bravo Mod");
    }

    /// D2: the Storage row says Saving while the folder is being saved, not "Not checked".
    #[test]
    fn the_storage_row_says_saving_while_the_folder_is_saved() {
        let mut state = made(Step::Storage);
        state.storage.save = Save::Saving;
        let exec = Arc::new(Script::default());
        let h = harness(state, &exec);
        assert!(
            h.query_by_label(ST_SAVING).is_some(),
            "the row says Saving while the save runs"
        );
    }

    /// A job of the wizard shows the shared bar and no other: one progress indicator, the time left at its right end.
    #[test]
    fn the_distant_land_build_shows_the_shared_bar_and_no_other() {
        let mut state = made(Step::Lod);
        state.far = Far::Building;
        state.far_percent = Some(40);
        state.far_phase = "terrain".into();
        let exec = Arc::new(Script::default());
        let mut h = harness(state, &exec);
        h.run_steps(4);
        assert_eq!(
            h.query_all_by_role(egui::accesskit::Role::ProgressIndicator)
                .count(),
            1
        );
        // The time spent at the left end and the time left at the right end of the bar.
        assert!(
            h.query_all_by_label_contains("0:0").count() >= 2,
            "the times of the shared bar"
        );
    }
}
