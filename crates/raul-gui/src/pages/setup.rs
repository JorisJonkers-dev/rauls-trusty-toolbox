// SPDX-License-Identifier: GPL-3.0-only
//! The setup wizard on the shell (UI-RULES P2, G3, G5), as the demo draws it with `UiSetupLayout`: eight steps
//! (Welcome, Game, Storage, Engine, TTW, Profile, LOD, Done), the stepper under the top bar, the step's panel, and Back
//! and Next under the step. `view.rs` holds the data of a frame, `snapshot.rs` builds it from the state and `slots.rs`
//! draws it with the `ui` components; this file keeps the state, the jobs and what the person's acts do. The step and what was skipped are kept in the state file, so the wizard resumes where it was left. Nothing
//! changes in a game folder.
//!
//! What the steps really do: Game and Storage save the folders with `raul config set` (Browse opens the system dialog,
//! see [`crate::picker`]); Engine makes the Instance; TTW runs the real `raul ttw` install on that Instance, with its
//! progress and Cancel; Profile puts the Mods of the chosen Mod list that are in the downloads folder into the
//! Instance and says how many still need a download; LOD sets the real texture-size setting the build uses and builds.

use super::mod_lists::{self as collections, PlanView};
use super::parts::nexus_row;
use super::shared::{
    Pending, Visits, available, config_answer, failure_of, phase_words, read_config, report_of,
    settle, share_config, start, start_then,
};
use super::{Fixture, Page, PageCx, Task};
use crate::catalogue::{self as msg, ErrorText};
use crate::dialog::{Dialog, PickList, PickOutcome, PickRow};
use crate::picker::{Ask, Reply};
use eframe::egui;
use raul_core::detect::Game;
use raul_ui_model::events::Status;
use raul_ui_model::job::{JobId, JobState};
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::lod::{
    Estimate, Progress as LodProgress, estimate_command, generate_command, parse_estimate,
    read_result, size_words,
};
use raul_ui_model::pages::lod_quality::{Preset, preset_commands, preset_of};
use raul_ui_model::pages::lod_settings::{parse as parse_settings, show_command};
use raul_ui_model::pages::mod_lists::{
    self as lists_model, Install, ListDoc, Overlay, Plan, PlanRow,
};
use raul_ui_model::pages::mods::{list_command, parse_list};
use raul_ui_model::pages::nexus::{self, KeyStatus};
use raul_ui_model::pages::settings::{Answer, Command, Config, Fetch, Field, Key, Save};
use raul_ui_model::pages::setup::{
    Choice, Existing, FIRST_PROFILE, Far, GB, GameInfo, InstanceStep, ListPlan, PackageSearch,
    Progress, Starting, State, Step, TtwRun, detect_command, detect_folder_command,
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
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use view::{Act, FolderAct, Snapshot};

mod slots;
mod snapshot;
mod view;

crate::texts!(TEXTS {
    STATE_STEP = "step {n} of {total}";
    START = "Start";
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
    LABEL_GAME_FIND = "Fallout: New Vegas · Steam or GOG, any drive";
    LABEL_STORAGE_FIND = "Storage folder · Mods, LOD and backups, never the game folder";
    LABEL_FALLOUT3_FIND = "Fallout 3 · Game of the Year Edition, any drive";
    LABEL_PACKAGE_FIND = "TTW installer · from the TTW site, free";
    LABEL_PROFILES = "Starting profiles";
    NOTE_REQUIRED = "Required";
    NO_FOLDER = "No folder yet";
    NO_FILE = "No file yet";
    STORAGE_HINT = "Type a folder, or Browse for one.";
    SPACE_READING_WHY = "Checking the free space…";
    LOW_SPACE = "Low on space. TTW and a High LOD may not fit.";
    BAN_GAME_FOUND = "Found Fallout: New Vegas in {where}";
    BAN_FALLOUT3_FOUND = "Found Fallout 3";
    FIND_FILE_FOUND = "Found the TTW installer";
    FIND_FAIL_GAME = "Not found in Steam, GOG, Epic or on your drives. Browse for the folder.";
    FIND_FAIL_WRONG = "No FalloutNV.exe in that folder. Pick the folder that holds it.";
    FIND_FAIL_FALLOUT3 = "Not found. Browse for the Fallout 3 folder.";
    FIND_FAIL_FALLOUT3_REQUIRED = "Required for TTW. Browse for the Fallout 3 folder.";
    FIND_FAIL_FILE = "Not found. Download it from the TTW site.";
    FIND_FAIL_FILE_REQUIRED = "Required for TTW. Download it from the TTW site.";
    FIND_BUSY = "Another search is running. Wait for it to end.";
    FIND_WAITING = "Find is not in this build yet. Browse for the folder instead.";
    GET_THE_FILE = "Get the file";
    TTW_SITE_HOVER = "Open the TTW site, where the installer file is";
    TTW_TITLE = "Tale of Two Wastelands";
    TTW_ROW_SUB = "Fallout 3 inside New Vegas · you can install it later from Installed";
    TTW_SKIPPED = "Skipped";
    TTW_ADD = "Install";
    TTW_TRY_AGAIN = "Try again";
    TTW_CANCEL = "Cancel";
    TTW_HOLD = "TTW is installing";
    ST_TTW_INSTALLING = "Installing";
    ST_TTW_FAILED = "Install failed";
    BAN_TTW_ADDED_VERSION = "Tale of Two Wastelands {v}";
    BAN_TTW_SPACE_TITLE = "Not enough space for TTW";
    BAN_TTW_SPACE_BODY = "TTW requires {need} GB; the storage folder has {free} GB free. Skip it, or install it later from Installed.";
    ROW_ENGINE = "Engine";
    ENGINE_SUB = "Runs the game · script extenders built in · no download";
    ENGINE_SUB_FAILED = "The engine was not installed";
    SET_UP_ENGINE = "Install engine";
    SET_UP_ENGINE_AGAIN = "Try again";
    SET_UP_ENGINE_WAITING = "This build cannot set up from the window yet.";
    INITIALISING = "Making the Instance in the storage folder";
    TARGETING = "Pointing the Instance at the built-in engine";
    ST_ENGINE_READY = "Installed";
    ST_ENGINE_NOT = "Not installed";
    ST_ENGINE_WORKING = "Working";
    ST_ENGINE_FAILED = "Install failed";
    ST_ENGINE_BUILT_IN = "Built in";
    ST_ENGINE_FROM_SOURCE = "Built from source";
    ST_LOOKING = "Looking…";
    ST_SAVING = "Saving…";
    ST_FOUND = "Found";
    ST_NOT_FOUND = "Not found";
    ST_WRONG = "No game in this folder";
    ST_FREE = "{n} GB free";
    ST_FREE_UNKNOWN = "Free space unknown";
    ST_READING = "Reading";
    ST_BUILT = "Built";
    ST_NOT_BUILT = "Not built";
    ST_ADDED = "Installed";
    ST_NOT_ADDED = "Not installed";
    ST_BUILDING = "Building";
    ST_LATER = "Later";
    ST_BUILD_FAILED = "Build failed";
    ST_NONE = "None";
    ST_NOT_YET = "Not yet";
    INFO_FAILED = "The version could not be read.";
    PROFILE_EMPTY_ABOUT = "Every mod off. Build your own setup.";
    PROFILE_EMPTY_FACTS = "0 mods on";
    PROFILE_BEAUTIFUL_ABOUT = "The bundled Beautiful list: TTW with new textures, lighting, flora and a generated LOD.";
    PROFILE_READING = "Reading the list…";
    PROFILE_NEEDS_TTW = "Requires TTW";
    PROFILE_ADD_TTW_LATER = "install it later";
    PROFILE_TOO_LONG = "The name is too long. A profile name holds up to {n} characters.";
    PROFILE_KEEP_ABOUT = "The profile you have: its Mods, load order and name stay as they are.";
    MODS_READING = "Reading the list…";
    MODS_INSTALLING = "The Mods are being put in.";
    ROW_MODS_PRESENT = "In your profile";
    ROW_MODS_READY = "Ready to install";
    ROW_MODS_DOWNLOAD = "To download";
    ROW_MODS_HELD = "Needs a choice";
    ROW_MODS_INSTALL = "Install";
    ROW_MODS_TTW = "Tale of Two Wastelands";
    SUB_MODS_PRESENT = "Installed already";
    SUB_MODS_READY = "Downloaded, not in the profile yet";
    SUB_MODS_DOWNLOAD = "Not here yet: download them, the Toolbox picks them up";
    SUB_MODS_HELD = "Their installer asks questions: answer them on the Mods page";
    SUB_MODS_INSTALL = "Puts the downloaded mods in the profile, in order";
    MODS_NEEDS_TTW = "{list} requires it";
    REQUIRED_FOR = "Required: {list} needs it";
    MODS_INSTALL_TTW = "Install TTW";
    MODS_INSTALL = "Install {n} mods…";
    MODS_INSTALL_NONE = "Install";
    MODS_INSTALL_NONE_YET = "No downloaded files to install yet";
    MODS_TTW_FIRST = "Install TTW first";
    MODS_INSTALLING_HOVER = "The mods are being installed.";
    MODS_LIST_UNREAD = "The list of Mods could not be read: {why}";
    MODS_STOP = "Cancel";
    MODS_NEXT_HOLD = "Install the mods first, or press Skip";
    MODS_UNREAD_WAIT = "The list of Mods could not be read. Skip for now, or try again.";
    LOD_WAITS_BODY = "{n} mods are still to install. LOD is built from your mods: build it from the LOD page once they are in.";
    LOD_WAITS_UNREAD = "The list of Mods could not be read. LOD is built from your mods: build it from the LOD page once they are in.";
    LOD_HERO_HEAD = "Distant land";
    LOD_SUB = "What you see far away. ";
    LOD_ROW_NAME = "LOD";
    LOD_BUILD = "Build";
    LOD_STOP = "Stop";
    LOD_HOLD = "LOD is building";
    LOD_LATER_SUB = "Left for later: the LOD page builds it";
    SECTION_QUALITY_ROW = "Quality";
    QUALITY_LABEL = "LOD quality";
    QUALITY_UNKNOWN = "The quality is read once the Instance is.";
    QUALITY_READ_FAILED = "The quality could not be read. It is read again the next time this step opens.";
    QUALITY_CUSTOM = "Your own texture sizes; pick a preset to replace them.";
    BUILD_WAITING = "This build cannot build the far view from the window yet.";
    ESTIMATE_NONE = "No estimate yet";
    ROW_DONE_GAME = "Fallout: New Vegas";
    ROW_DONE_STORAGE = "Toolbox storage";
    ROW_DONE_TTW = "Tale of Two Wastelands";
    ROW_DONE_PROFILE = "Profile";
    ROW_DONE_LOD = "LOD";
    DONE_NOT_BUILT = "Not built";
    READING = "Reading the settings";
    RETRY = "Try again";
    DIALOG_GAME = "Pick the Fallout: New Vegas folder";
    DIALOG_STORAGE = "Pick the Toolbox storage folder";
    DIALOG_FALLOUT3 = "Pick the Fallout 3 folder";
    DIALOG_PACKAGE = "Pick the TTW installer file";
    LOOKING_IN = "Looking for copies on your drives…";
    BAN_TTW_ADDED = "TTW installed";
    TTW_STOPPED = "Stopped. Nothing was installed; Install TTW starts again where it stopped.";
    LOD_NOT_BUILT = "The far view was not built.";
    NEXUS_REMOVE_TITLE = "Remove the Nexus key?";
    NEXUS_REMOVE_BODY = "The Toolbox forgets the key. Files you downloaded stay.";
    NEXUS_REMOVE_ACTION = "Remove key";
});

/// The question that asks whether to remove the Nexus key.
fn remove_key_dialog() -> super::parts::confirm::Confirm {
    super::parts::confirm::Confirm {
        title: NEXUS_REMOVE_TITLE.to_owned(),
        text: NEXUS_REMOVE_BODY.to_owned(),
        more: Vec::new(),
        ok: NEXUS_REMOVE_ACTION.to_owned(),
        danger: true,
    }
}

/// Where the TTW installer file is downloaded.
const TTW_SITE: &str = "https://taleoftwowastelands.com";

/// The places the search for New Vegas goes through, in order (the demo's `PLACES`).
const FIND_PLACES_GAME: [&str; 5] = [
    "Steam library",
    "GOG Galaxy",
    "Epic Games",
    "other folders on your drives",
    "the places the Toolbox knows",
];
/// The places the search for Fallout 3 goes through.
const FIND_PLACES_FO3: [&str; 4] = [
    "Steam library",
    "GOG Galaxy",
    "Epic Games",
    "other folders on your drives",
];
/// The places the search for the installer file goes through.
const FIND_PLACES_FILE: [&str; 3] = ["Downloads", "Desktop", "the folder of Fallout 3"];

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

/// The wizard's own state beside [`State`]: what only the window knows.
// The flags are separate because each is set by its own read or step, and none can stand for another.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Default)]
struct Extras {
    /// The step Next was pressed on while it could not go on: what it lacks says Required, until the step changes.
    pressed: Option<Step>,
    /// The searches that run, with the time each started, which the bar of a search is told by.
    looks: Vec<(Key, f64)>,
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
pub(super) fn rail_steps(state: &State) -> Vec<Step> {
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
    /// The confirmation to remove the Nexus key is asked.
    remove_key: bool,
    /// What the frame in progress draws.
    frame: Option<Snapshot>,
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
                // The folder's field is on the step already: the path is typed there.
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

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.draw(ui, shell, cx)
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

impl Setup {
    /// What the wizard does before it draws: reads what is not read, takes in the answers that landed and builds the
    /// frame's snapshot.
    fn update(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>) {
        let returned = self.visits.returned(ctx);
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
            self.remove_key = false;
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
        if self.state.step == Step::Mods && self.state.config.ready().is_some() {
            self.take_nexus_answers(cx);
            if self.nexus.status == Fetch::Idle {
                self.start_nexus(cx, nexus::Op::Idle);
            }
        }
        // The searches the wizard waits for have no progress of their own: the bar is told how long they have run.
        let now = ctx.input(|i| i.time);
        let mut running = Vec::new();
        if let Some(key) = self.state.finding {
            running.push(key);
        }
        if self.state.package_search == PackageSearch::Looking {
            running.push(Key::TtwPackage);
        }
        self.extras.looks.retain(|(key, _)| running.contains(key));
        for key in running {
            if !self.extras.looks.iter().any(|(k, _)| *k == key) {
                self.extras.looks.push((key, now));
            }
            ctx.request_repaint();
        }
        self.frame = Some(self.snapshot(cx, now));
    }

    /// Draws the wizard in the frame's slots: what happened since the last frame is taken in, the snapshot is built
    /// once, and the slots draw it and act on what the person pressed.
    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> crate::shell::frame::FrameEvents {
        self.update(&ui.ctx().clone(), cx);
        crate::shell::frame::show(ui, shell, &mut Slots { page: self, cx })
    }

    /// Does what the person did.
    #[allow(clippy::too_many_lines)] // one arm per act
    fn apply(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, acts: Vec<Act>) {
        for act in acts {
            match act {
                Act::Start => self.state.advancing = true,
                Act::Back => self.back(cx),
                Act::Go(at) => {
                    let steps = bar_steps(&self.state);
                    while !self.busy()
                        && steps
                            .iter()
                            .position(|s| *s == self.state.step)
                            .is_some_and(|now| now > at)
                    {
                        self.back(cx);
                    }
                }
                Act::Skip => {
                    match self.state.step {
                        Step::Ttw => {
                            self.state.ttw = Choice::Skipped;
                            self.state.ttw_run = TtwRun::Idle;
                        }
                        Step::Mods => self.state.skip_mods(),
                        Step::Lod => self.state.far = Far::Later,
                        _ => return,
                    }
                    self.state.advancing = true;
                }
                Act::Next => {
                    if self.state.step == Step::Done {
                        self.state.finished = true;
                        cx.shell.go_to = Some(View::Page(PageId::Home));
                    } else {
                        if self.state.step == Step::Profile
                            && matches!(self.state.list_install, Fetch::Failed(_))
                        {
                            self.state.list_install = Fetch::Idle;
                        }
                        self.state.advancing = true;
                    }
                }
                Act::Blocked => self.extras.pressed = Some(self.state.step),
                Act::Folder(key, act) => match act {
                    FolderAct::Commit(path) => self.use_path(cx, key, &path),
                    FolderAct::Browse => {
                        if !cx.shell.picker.is_open() {
                            self.browse(cx, key);
                        }
                    }
                    FolderAct::Find => self.find_for(cx, key),
                    FolderAct::Open => {
                        if let Some(path) = self
                            .state
                            .field(key)
                            .map(|f| f.draft.trim().to_owned())
                            .filter(|p| !p.is_empty())
                        {
                            super::bug_report::open_folder(ctx, Path::new(&path));
                        }
                    }
                },
                Act::GetTtwFile => ctx.open_url(egui::OpenUrl::new_tab(TTW_SITE)),
                Act::SetUpEngine => self.set_up(cx, false),
                Act::InstallTtw => {
                    if self.state.ttw == Choice::Skipped {
                        self.state.ask_ttw_again();
                    }
                    self.state.adding = true;
                }
                Act::StopTtw => self.stop_ttw(cx),
                Act::Profile(starting) => self.choose_profile(cx, starting),
                Act::Nexus(act) => self.apply_nexus(ctx, cx, act),
                Act::RemoveKey(yes) => {
                    self.remove_key = false;
                    if yes {
                        self.start_nexus(cx, nexus::Op::Clearing);
                    }
                }
                Act::InstallList => self.install_list(cx),
                Act::CancelList => self.cancel_list(cx),
                Act::ToTtw => {
                    self.state.step = Step::Ttw;
                    self.state.found = None;
                    self.state.find_failed = None;
                    self.entered_step(cx);
                }
                Act::OpenUrl(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
                Act::AnswerOptions => {
                    cx.shell.task = Some(Task::InstallMod);
                    cx.shell.go_to = Some(View::Page(PageId::Mods));
                }
                Act::Retry => self.state.config = Fetch::Idle,
                Act::Build => {
                    if self.state.far == Far::Later {
                        self.state.far = Far::Undecided;
                    }
                    self.build_far(cx);
                }
                Act::StopBuild => self.stop_far(cx),
                Act::Quality(preset) => {
                    if self.extras.preset != Quality::Is(preset) {
                        self.choose_quality(cx, preset);
                    }
                }
            }
        }
    }

    /// Back waits for a running install, save or build, so it never runs against a changed folder.
    fn back(&mut self, cx: &mut PageCx<'_>) {
        if self.state.step == Step::Welcome || self.busy() {
            return;
        }
        self.state.back();
        self.entered_step(cx);
    }

    /// The Find of a folder: it asks `raul detect`, or looks in the usual download folders for the installer file.
    fn find_for(&mut self, cx: &mut PageCx<'_>, key: Key) {
        match key {
            Key::TtwPackage => {
                // Find is the person's own wish for another look: the picker lists the folder again too.
                self.disks.ttw_files = None;
                self.find_package(cx);
            }
            _ if self.state.finding.is_some() || !available(&detect_command()) => {}
            _ => self.find(cx, key),
        }
    }

    /// What was done in the Nexus row.
    fn apply_nexus(&mut self, ctx: &egui::Context, cx: &mut PageCx<'_>, act: nexus_row::Act) {
        use nexus_row::Act as N;
        match act {
            N::Save => {
                if !self.nexus.draft.is_empty() && !self.nexus.busy() {
                    self.start_nexus(cx, nexus::Op::Saving);
                }
            }
            N::Replace(on) => {
                self.nexus_replacing = on;
                self.nexus.draft.0.clear();
            }
            N::Check => self.start_nexus(cx, nexus::Op::Checking),
            N::Remove => self.remove_key = true,
            N::GetKey => ctx.open_url(egui::OpenUrl::new_tab(NEXUS_KEY_PAGE)),
            N::Retry => self.nexus.status = Fetch::Idle,
        }
    }
}

/// The wizard in the frame's slots.
struct Slots<'a, 'b> {
    page: &'a mut Setup,
    cx: &'a mut PageCx<'b>,
}

impl Slots<'_, '_> {
    /// Draws what `draw` makes of the snapshot, and acts on what was done.
    fn with(
        &mut self,
        ui: &mut egui::Ui,
        draw: impl FnOnce(&mut egui::Ui, &Snapshot, &mut slots::Edits<'_>, &slots::Acts),
    ) {
        let Some(snap) = self.page.frame.take() else {
            return;
        };
        let acts = slots::Acts::default();
        let mut edits = slots::Edits {
            draft: &mut self.page.nexus.draft.0,
            list: &mut self.page.list_view,
        };
        draw(ui, &snap, &mut edits, &acts);
        self.page.frame = Some(snap);
        self.page.apply(&ui.ctx().clone(), self.cx, acts.take());
    }
}

impl crate::shell::frame::PageSlots for Slots<'_, '_> {
    fn bar(&mut self, ui: &mut egui::Ui) {
        self.with(ui, |ui, snap, _, acts| slots::bar(ui, snap, acts));
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        self.with(ui, |ui, snap, edits, acts| {
            slots::body(ui, snap, edits, acts);
        });
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        self.with(ui, |ui, snap, _, acts| {
            if let Some(nav) = &snap.nav {
                slots::nav(ui, nav, acts);
            }
        });
    }

    fn over(&mut self, ui: &mut egui::Ui) {
        self.with(ui, |ui, snap, _, acts| slots::over(ui, snap, acts));
    }

    fn setup_screen(&self) -> Option<(bool, String)> {
        let snap = self.page.frame.as_ref();
        Some((
            snap.is_none_or(|snap| snap.welcome),
            snap.map_or_else(String::new, |snap| snap.key.clone()),
        ))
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

    /// What the list comes to in this Instance: the read of the install once it ran, else the dry run.
    fn mods_plan(&self) -> Option<&ListPlan> {
        match (&self.state.list_install, &self.state.list_plan) {
            (Fetch::Ready(p), _) | (_, Fetch::Ready(p)) => Some(p),
            _ => None,
        }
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
        fx("game-no-dialog", at(Step::Game, &base)),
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
mod tests;
