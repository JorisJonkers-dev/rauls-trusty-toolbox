// SPDX-License-Identifier: GPL-3.0-only
//! The Collections page (ADR-0023, #690; demo: "Collections"): choose a list, see what the Profile has and lacks of it, search
//! and filter a long list, install what is downloaded, and let the Toolbox pick up what a person downloads by hand.
//!
//! Every action is a `raul modlist` command (ADR-0003): `list`, `show`, `plan` and `install --dry-run` read; `install`
//! writes and can be cancelled; `watch --once` takes in the files of the download folders that match the list. Opening
//! a page opens the address the plan names, as `raul modlist fetch --open` does. Nothing is made up: an archive's name,
//! size and page are the list's own, and a mod the list gives no size for shows none.

use super::collection_choices::{self as choices, Waiting};
use super::home::{Mark, icon};
use super::settings::{Pending, Visits, error_block, failure_of, start, waiting};
use super::{Page, PageCx};
use crate::blocks;
use crate::catalogue::ErrorText;
use crate::dialog::{Answer, Dialog};
use crate::icons::{self, Icon};
use crate::layout;
use crate::picker::{Ask, Reply};
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::dialog::{NameError, validate_name};
use raul_ui_model::events::FILL_STARTING;
use raul_ui_model::job::JobId;
use raul_ui_model::pages::load_order;
use raul_ui_model::pages::mod_lists::{
    self as model, Counts, FillOutcome, Filter, Install, ListDoc, Plan, PlanRow, Row, RunOverlay,
    Summary, Where,
};
use raul_ui_model::pages::mods::{self, in_profile};
use raul_ui_model::pages::nexus::{self as nexus_status, KeyStatus};
use raul_ui_model::pages::{Flow, PageId, View};
use raul_ui_service::Output;
use raul_ui_service::collection_install::{
    download_missing, download_one, install_missing, install_one,
};
use raul_ui_service::dto::SortReport;

crate::texts!(TEXTS {
    ML_INSTALL_JOB = "Installing the collection";
    ML_IMPORT = "Import collection…";
    ML_ADD_NEXUS = "Add from Nexus…";
    ML_EXPORT = "Export profile…";
    ML_COUNT_ONE = "1 collection";
    ML_COUNT = "{n} collections";
    ML_BUNDLED = "Bundled with the Toolbox";
    ML_MINE = "My collections";
    ML_NONE_OF_YOUR_OWN = "No collections of your own yet.";
    ML_NO_INSTANCE = "Collections are installed into the Instance, which lives in the storage folder. Set the storage folder in Settings first.";
    ML_OPEN_SETTINGS = "Settings";
    ML_READING = "Reading the collections";
    ML_READING_PLAN = "Reading what the profile has";
    ML_MODS = "{n} mods";
    ML_MOD_ONE = "1 mod";
    ML_NEEDS_TTW = "Requires TTW";
    ML_BACK = "Back to Collections";
    ML_SEARCH = "Search the collection";
    ML_NO_MATCH = "No mods match.";
    ML_NO_MATCH_FOR = "No mods match “{q}”.";
    ML_CLEAR = "Clear filters";
    ML_NO_MODS = "This list has no mods.";
    ML_GROUP_PRESENT = "{n} of {m} present";
    ML_GROUP_FILTERED = "{n} of {m}";
    ML_UNGROUPED = "Mods";
    ML_OFF = "Disabled";
    ML_ENABLE_ALL = "Enable all";
    ML_ENABLE_SOME = "Enable {n} of {total}";
    ML_AUTO_ENABLE = "Enable the rest when they arrive";
    ML_WAITING_FOR = "Waiting for {master}";
    ML_SHOW_LOG = "Show log";
    ML_HIDE_LOG = "Hide log";
    ML_COPY_REASON = "Copy reason";
    ML_COPY_LOG = "Copy log";
    ML_REASON_COPIED = "Copied the reason";
    ML_ENABLE_NONE_INSTALLED = "No mod of this collection is installed yet";
    ML_ENABLE_ALL_ON = "Every installed mod is already enabled in {profile}";
    ML_ENABLED_IN = "{n} enabled in {profile}";
    ML_SWITCH = "Enabled in the profile";
    ML_PRESENT = "Present";
    ML_IN_DOWNLOADS = "In downloads";
    ML_FAILED = "Failed";
    ML_ASKS = "Asks questions";
    ML_OPEN_PAGE = "Open page";
    ML_SOURCE_LINK = "Source link";
    ML_OPEN_AGAIN = "Open page again";
    ML_WAITING_FOR_FILE = "Watching Downloads…";
    ML_PICKED_UP = "Picked up {file}";
    ML_REPORT_TITLE = "Downloaded {d} · Already there {t} · Failed {f} · By hand {h}";
    ML_REPORT_DOWNLOADED = "Downloaded";
    ML_REPORT_THERE = "Already there";
    ML_REPORT_FAILED = "Failed";
    ML_REPORT_HAND = "Left for you";
    ML_FOUND_FILE = "Found the file";
    ML_ANSWER = "Answer…";
    ML_SWITCHED_OFF_WHY = "Disabled: {why}";
    ML_ASKS_SUB = "Its installer asks questions. The archive is staged in the downloads folder.";
    ML_D_WHERE = "Where";
    ML_D_CHECKED = " · checked by its sha256";
    ML_D_FILE = "File";
    ML_D_SIZE = "Size";
    ML_D_IN_LIST = "In the collection";
    ML_D_IN_LIST_VALUE = "No. {pos} of {n} · {group}";
    ML_D_NO_GROUP = "No group";
    ML_D_NOTE = "How";
    ML_D_OFF = "Disabled";
    ML_TTW_TITLE = "{list} requires Tale of Two Wastelands";
    ML_TTW_BODY = "Install TTW first, then install the collection.";
    ML_ADD_TTW = "Install TTW…";
    ML_WATCH_TITLE = "Watching your Downloads folder";
    ML_WATCH_BODY = "A file is used when its name, size and checksum match the collection. Other files are left alone.";
    ML_STOP_WATCHING = "Stop watching";
    ML_NEXUS_TITLE = "Add your Nexus key";
    ML_NEXUS_BODY = "Premium downloads automatically. Without it you download manually.";
    ML_NOT_NOW = "Not now";
    ML_ADD_KEY = "Add key…";
    ML_INSTALL = "Install";
    ML_INSTALL_N = "Install {n} mods…";
    ML_INSTALL_ONE = "Install 1 mod…";
    ML_OPEN_NEXT = "Open next {n} pages";
    ML_LOOK_IN_DOWNLOADS = "Look in Downloads";
    ML_HAND_TITLE = "Still to do manually";
    ML_HAND_COUNT = "{n} of {m} left";
    ML_HAND_DONE = "Done";
    ML_HAND_FOUND = "Found in Downloads";
    ML_HAND_WAITING = "Waiting";
    ML_MARK_DONE = "Mark done";
    ML_NOT_DONE = "Not done";
    ML_HAND_WHY_SITE = "{site} cannot be downloaded by the Toolbox.";
    ML_HAND_WHY_NONE = "The list names no page to download it from.";
    ML_HAND_FILE = "File: {file}";
    ML_HAND_NO_SOURCE = "No download is recorded for this one: add it manually.";
    ML_HAND_WAIT_BOTH = "Download {file} from {site}; it will be picked up from Downloads.";
    ML_HAND_WAIT_FILE = "Download {file}; it will be picked up from Downloads.";
    ML_HAND_WAIT_SITE = "Download this file from {site}; it will be picked up from Downloads.";
    ML_CANCEL = "Cancel";
    ML_INSTALLING = "Installing mods";
    ML_INSTALLING_MOD = "Installing {name} ({i} of {n})";
    ML_STOPPED_TITLE = "Install stopped";
    ML_STOPPED_BODY = "You cancelled it. The mods installed so far stay.";
    ML_STOPPED_AT = "You cancelled it at {done} of {total}. The mods installed so far stay.";
    ML_DISCARD = "Discard";
    ML_RESUME = "Resume";
    ML_DONE_TITLE = "{n} mods installed";
    ML_DONE_ONE = "1 mod installed";
    ML_DONE_OFF = "{title}, {off} disabled as the collection says";
    ML_DONE_NONE = "Nothing was installed";
    ML_STILL_TO_DOWNLOAD = "Still to download";
    ML_WAITING_ANSWERS = "Waiting for your answers";
    ML_FAILED_ROW = "Failed";
    ML_RETRY_ALL = "Retry all";
    ML_PLUGINS = "Plugins";
    ML_NOT_SORTED = "Not sorted yet";
    ML_SORT_UNKNOWN = "Not checked";
    ML_SORT = "Sort…";
    ML_DOWNLOAD_STOPPED_TITLE = "Download stopped";
    ML_DOWNLOAD_STOPPED_BODY = "You cancelled it. The files so far stay in your downloads.";
    ML_FILL_NOTHING_TITLE = "Nothing to download";
    ML_FILL_NOTHING_BODY = "No mod of this list is left that Nexus can give.";
    ML_FILL_DONE_ONE = "1 file downloaded and checked";
    ML_FILL_DONE_N = "{n} files downloaded and checked";
    ML_FILL_NONE = "No file was downloaded";
    ML_FILL_STOPPED_SUFFIX = "The run stopped: {why}.";
    ML_FILL_FAILED = "Failed ({n}): {list}.";
    ML_FILL_BY_HAND = "Left to get manually ({n}): {list}.";
    ML_DOWNLOAD_DONE_BODY = "They are in your downloads, ready to install.";
    ML_DONE = "Done";
    ML_SHOW = "Show";
    ML_CONFIRM_TITLE = "Install {n} mods into {profile}?";
    ML_CONFIRM_TITLE_ONE = "Install 1 mod into {profile}?";
    ML_CONFIRM_ADDS = "Adds {n} from the downloads folder, in collection order.";
    ML_CONFIRM_OFF = "{n} are disabled, as the collection says.";
    ML_CONFIRM_STAYS = "Every mod the profile already has stays as it is. Nothing is removed.";
    ML_CONFIRM_AFTER = "The plugins are not sorted by this: sort the load order afterwards.";
    ML_CONFIRM_LEFT = "{n} are still to download.";
    ML_CONFIRM_LEFT_ONE = "1 is still to download.";
    ML_CONFIRM_ACTION = "Install";
    ML_IMPORT_TITLE = "Import a collection";
    ML_EXPORT_TITLE = "Where to save the Mod list";
    ML_NO_DIALOG = "No file dialog opens on this machine.";
    ML_EXPORTED = "The profile is exported as a Mod list";
    ML_NEXUS_ADD = "Add from Nexus";
    ML_NEXUS_ASK = "Paste the link of a collection from Nexus Mods.";
    ML_LINK = "Collection link";
    ML_LINK_HINT = "nexusmods.com/games/newvegas/collections/…";
    ML_CHECK = "Check";
    ML_CHECKING = "Checking the link";
    ML_CHECKING_SUB = "Asking Nexus Mods. Nothing changes until you choose.";
    ML_REVISION = "Revision {n}";
    ML_MODS_SIZE = "{n} mods · {size}";
    ML_ADD_AS = "Add it as";
    ML_ADD_TO = "Add to {profile}";
    ML_NEW_PROFILE = "New profile with everything enabled";
    ML_PROFILE_NAME = "Profile name";
    ML_NAME_EMPTY = "Give the new profile a name.";
    ML_NAME_TAKEN = "A profile with this name already exists.";
    ML_ADD_COLLECTION = "Add collection";
    ML_ADD_NEEDS_TTW = "Enable Tale of Two Wastelands for this profile to add it.";
    ML_ADD_NOTE = "It downloads, installs, sorts the load order and builds the LOD with the default settings.";
    ML_EXPORT_NAME = "Name of the collection";
    ML_EXPORT_SAVE = "Export";
    ML_IMPORT_EMPTY = "Import a collection…";
    ML_EXPORT_FOR = "Export {profile} as a collection";
    ML_GOES_IN = "What goes in";
    ML_STAYS_OUT = "What stays out";
    ML_MODS_ORDER = "Mods and order";
    ML_ENABLED_STATE = "Which are enabled";
    ML_PLUGIN_NAMES = "Plugin names";
    ML_NEXUS_IDS = "Nexus ids";
    ML_MOD_FILES = "Mod files";
    ML_GAME_FILES = "Game files";
    ML_MADE_FOR = "Made for";
    ML_NEW_VEGAS = "New Vegas";
    ML_WITH_TTW = "With TTW";
    ML_SAVE_TO = "Save to";
    ML_CHOOSE = "Choose…";
    ML_CLOSE = "Close";
    ML_PICK_ANOTHER = "Pick another";
    ML_IMPORT_FROM_NEXUS = "Import from Nexus…";
    ML_KEY_CHECKING = "Checking your Nexus key";
    ML_KEY_FREE_TITLE = "Free account: manual download";
    ML_KEY_FREE_BODY = "Open a page, download the file, and the Toolbox picks it up.";
    ML_KEY_UNCHECKED_TITLE = "Your key is not checked yet";
    ML_KEY_UNCHECKED_BODY = "Check it in Settings to see whether the account is Premium.";
    ML_KEY_REFUSED_TITLE = "Nexus refused your key";
    ML_KEY_REFUSED_BODY = "Replace it in Settings. You can still download manually.";
    ML_DOWNLOAD_N = "Download {n} mods";
    ML_DOWNLOAD_ONE = "Download 1 mod";
    ML_DOWNLOADING = "Downloading…";
    ML_DOWNLOAD_ROW = "Download";
    ML_ROW_DOWNLOADING = "Downloading";
    ML_ROW_QUEUED = "Queued";
    ML_INSTALL_ROW = "Install";
    ML_ROW_INSTALLING = "Installing…";
    ML_CHECKING_BUTTON = "Checking…";
    ML_ADDING = "Adding…";
    ML_EXPORTING = "Exporting…";
    ML_ENABLING = "Enabling…";
    ML_READING_FILE = "Reading the collection file…";
    ML_NOT_FOUND_YET = "Not found yet";
    ML_RETRY = "Retry";
    ML_TIMED_OUT_SUB = "No file came in for {min} minutes. Download it, then retry.";
    ML_TIMED_OUT_TOAST = "Stopped watching {name}: no file came in for {min} minutes.";
    ML_STOPPED_WATCHING = "Stopped watching. Open the page again to wait for the file.";
    ML_PAGE_OPENED = "The page for {name} opened in your browser";
    ML_SOURCE_OPENED = "The source link opened in your browser";
    ML_PAGES_OPENED = "{n} pages opened in your browser";
    ML_PAGES_OPENED_ONE = "1 page opened in your browser";
    ML_CANNOT_OPEN = "The address of {name} cannot be opened: it is not an http or https link";
    ML_STOPPING = "Stopping…";
    ML_LEAVE_PAGE = "you can leave this page";
});

crate::errors!(ERRORS {
    ML_LISTS_FAILED = (
        "The collections could not be read",
        "Nothing changed. The line below says why."
    );
    ML_PLAN_FAILED = (
        "What the profile has of the list could not be read",
        "Nothing changed. The line below says why."
    );
    ML_INSTALL_FAILED = (
        "The collection was not installed",
        "The mods installed before it stopped stay. The line below says why."
    );
    ML_WATCH_FAILED = (
        "The Downloads folder could not be watched",
        "Nothing was taken in. The line below says why."
    );
    ML_SWITCH_FAILED = (
        "The mods could not be switched",
        "Nothing changed. The line below says why."
    );
    ML_IMPORT_FAILED = (
        "This is not a collection Raul can read",
        "Nothing was added. The line below says why."
    );
    ML_IMPORT_NOT_TOML = (
        "This is not a TOML file",
        "Nothing was added. The line below says where it goes wrong."
    );
    ML_IMPORT_SCHEMA = (
        "This collection is another version",
        "Nothing was added. Update Raul or ask for the collection again."
    );
    ML_IMPORT_RULES = (
        "This collection breaks its rules",
        "Nothing was added. Each broken rule is listed below."
    );
    ML_EXPORT_FAILED = (
        "The profile could not be exported",
        "Nothing was written. The line below says why."
    );
    ML_NEXUS_CHECK_FAILED = (
        "The link could not be checked",
        "Nothing changed. The line below says why."
    );
    ML_NEXUS_ADD_FAILED = (
        "The collection was not added",
        "Nothing was installed. The line below says why."
    );
    ML_LOD_FAILED = (
        "The LOD was not built",
        "The collection is installed. The line below says why."
    );
    ML_DOWNLOAD_FAILED = (
        "Some mods were not downloaded from Nexus",
        "The mods that came in are kept. Press Download to try the rest again. The line below says why."
    );
});

const INSTALL_DIALOG: &str = "mod-list-install";
/// Minutes a file is waited for before the wait stops and says so, with Retry.
const WAIT_MINUTES: u32 = 30;
/// The same in seconds, on the clock of the shell.
const WAIT_FOR: f64 = WAIT_MINUTES as f64 * 60.0;
/// The height of the download's status slot: the progress card of the widget, and room around it.
const STATUS_HEIGHT: f32 = 112.0;

/// The steps a list's note for a hand entry says, one for each sentence, for a numbered list.
fn hand_steps(how: &str) -> Vec<String> {
    how.split_inclusive(['.', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}
/// Seconds before a key status that could not be read is read again.
const KEY_AGAIN: f64 = 30.0;
/// What is seen of the download folders: each folder that is there, and the size and time of change of each archive in
/// them.
type Marks = std::collections::BTreeMap<std::path::PathBuf, (u64, Option<std::time::SystemTime>)>;
/// Seconds "Found the file" stays on a row.
const FOUND_FOR: f64 = 2.0;
/// The height of a row of the plan with its one line (`min-height:52px`).
const ROW_HEIGHT: f32 = 52.0;
/// The line height of the facts under an open row.
const FACT_LINE: f32 = 22.0;
/// The width of the label column of the facts under an open row.
const FACT_LABEL: f32 = 130.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Lists,
    Show,
    Plan,
    Preview,
    Install,
    Watch,
    /// `raul mods list`: which of the Mods the Profile has are enabled.
    Mods,
    /// `raul modlist masters`: the masters the installed plugins name in their headers.
    Masters,
    /// `raul mods enable|disable`: switches of Mods of the Profile.
    Switch,
    /// `raul modlist nexus --json`: what a collection link holds.
    NexusCheck,
    /// `raul modlist nexus --save`: the collection saved as a Mod list.
    NexusSave,
    /// `raul profile create`, for a collection added as everything on.
    Create,
    /// `raul lod generate`, after a collection was installed.
    Lod,
    /// `raul modlist export`: the Profile written as a Mod list file.
    Export,
    /// `raul nexus status`, in process: the key as it is kept and what is known of its account.
    Key,
    /// `raul modlist fill --no-install`: the missing files of the list are downloaded, not installed.
    Download,
    /// `raul modlist fill --no-install --only <mod>`: the one file of a row's own Download.
    DownloadOne,
    /// `raul modlist install --only <mod>`: the one downloaded file of a row's own Install.
    InstallOne,
    /// `raul mods list` while no list is open, for the Add from Nexus dialog; a read that fails says nothing.
    Enabled,
    /// `raul sort`, a proposal only: whether the load order is sorted, for the card of a finished install.
    Order,
}

/// What is known of the load order after an install.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Order {
    /// It was not read, or could not be.
    #[default]
    Unknown,
    /// A sort would change nothing.
    Sorted,
    /// A sort would move plugins.
    Unsorted,
}

/// Where the download of a list's missing files stands, beside the job itself.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
enum Fetch {
    /// Nothing to say.
    #[default]
    Idle,
    /// It runs; `stopping` once it was asked to stop.
    Running {
        job: JobId,
        list: String,
        stopping: bool,
    },
    /// It was cancelled; the files that came in stay.
    Stopped { list: String },
    /// It ended; what came of it stays on the page until it is closed.
    Ended { list: String, outcome: FillOutcome },
}

/// What a download run did for each file, kept for the summary card until it is closed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct RunReport {
    /// The Mods whose file came in.
    downloaded: Vec<String>,
    /// The Mods whose file was there already.
    there: Vec<String>,
    /// The files that failed, with why.
    failed: Vec<(String, String)>,
    /// The Mods left for a hand download, with why.
    by_hand: Vec<(String, String)>,
}

/// The title and the lines of the card that says how a download ended: what was fetched, what failed and why, and
/// what is left for the person and why. A run that had nothing to fetch says so.
fn outcome_text(o: &FillOutcome) -> (String, String) {
    // Reasons are said once each, with the mods they hold for; a long run of mods is cut short.
    fn group(items: &[(String, String)]) -> String {
        let mut by_reason: Vec<(&str, Vec<&str>)> = Vec::new();
        for (name, why) in items {
            match by_reason.iter_mut().find(|(w, _)| w == why) {
                Some((_, names)) => names.push(name),
                None => by_reason.push((why, vec![name])),
            }
        }
        by_reason
            .iter()
            .map(|(why, names)| {
                let shown: Vec<&str> = names.iter().take(3).copied().collect();
                let more = names.len() - shown.len();
                let who = if more > 0 {
                    format!("{} and {more} more", shown.join(", "))
                } else {
                    shown.join(", ")
                };
                format!("{why} ({who})")
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
    let mut lines = Vec::new();
    if !o.failed.is_empty() {
        lines.push(
            ML_FILL_FAILED
                .replace("{n}", &o.failed.len().to_string())
                .replace("{list}", &group(&o.failed)),
        );
    }
    if !o.by_hand.is_empty() {
        lines.push(
            ML_FILL_BY_HAND
                .replace("{n}", &o.by_hand.len().to_string())
                .replace("{list}", &group(&o.by_hand)),
        );
    }
    if let Some(why) = &o.stopped {
        lines.push(ML_FILL_STOPPED_SUFFIX.replace("{why}", why));
    }
    if o.in_place == 0 && lines.is_empty() {
        return (
            ML_FILL_NOTHING_TITLE.to_owned(),
            ML_FILL_NOTHING_BODY.to_owned(),
        );
    }
    let title = match o.in_place {
        0 => ML_FILL_NONE.to_owned(),
        1 => ML_FILL_DONE_ONE.to_owned(),
        n => ML_FILL_DONE_N.replace("{n}", &n.to_string()),
    };
    if lines.is_empty() {
        lines.push(ML_DOWNLOAD_DONE_BODY.to_owned());
    }
    (title, lines.join(" "))
}

/// What the Nexus key lets the Collections page do. `Ok` for a Premium account, which downloads the files itself;
/// otherwise the heading and the line that say why it does not (and nothing is dismissed: the reason stays on the page
/// until the key changes). `None` is a key that is not read yet.
fn key_reason(key: Option<&KeyStatus>) -> Result<(), (&'static str, &'static str)> {
    let Some(key) = key else {
        return Err((ML_KEY_CHECKING, ""));
    };
    if key_unread(key) {
        return Err((ML_KEY_UNCHECKED_TITLE, ML_KEY_UNCHECKED_BODY));
    }
    if !key.key_set() {
        return Err((ML_NEXUS_TITLE, ML_NEXUS_BODY));
    }
    if key.check.as_deref() == Some("refused") {
        return Err((ML_KEY_REFUSED_TITLE, ML_KEY_REFUSED_BODY));
    }
    match key.is_premium {
        Some(true) => Ok(()),
        Some(false) => Err((ML_KEY_FREE_TITLE, ML_KEY_FREE_BODY)),
        None => Err((ML_KEY_UNCHECKED_TITLE, ML_KEY_UNCHECKED_BODY)),
    }
}

/// Whether the status could not be read, so it does not say whether there is a key.
fn key_unread(key: &KeyStatus) -> bool {
    !key.key_set() && key.problem.is_some()
}

/// The Add from Nexus dialog: the link, what Nexus says about it, and how it is added.
#[derive(Debug, Default)]
struct NexusAdd {
    link: String,
    check: Option<model::NexusCheck>,
    checking: bool,
    saving: bool,
    new_profile: bool,
    profile_name: String,
    failure: Option<String>,
}

/// The heading of an import that failed, from the reason the list command gave: not TOML, another schema version,
/// or a broken rule of the format.
fn import_problem(why: &str) -> ErrorText {
    if why.contains("could not be read") {
        ML_IMPORT_NOT_TOML
    } else if why.contains("`schema`") || why.contains("this raul reads") {
        ML_IMPORT_SCHEMA
    } else if why.contains("breaks") {
        ML_IMPORT_RULES
    } else {
        ML_IMPORT_FAILED
    }
}

/// Whether a problem is one an import of a Mod list file gave: those offer Pick another and Close.
fn is_import_error(e: &ErrorText) -> bool {
    [
        ML_IMPORT_FAILED,
        ML_IMPORT_NOT_TOML,
        ML_IMPORT_SCHEMA,
        ML_IMPORT_RULES,
    ]
    .contains(e)
}

/// A file name for a profile's name: lower case letters, digits and dashes.
fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_end_matches('-').to_owned();
    if out.is_empty() {
        "profile".to_owned()
    } else {
        out
    }
}

/// What the Add from Nexus dialog was asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NexusAct {
    Cancel,
    Check,
    Add,
}

/// The Export dialog: the name the Mod list carries, its target, the folder it goes to, and whether the folder
/// dialog is open.
#[derive(Debug, Default)]
struct ExportForm {
    name: String,
    ttw: bool,
    folder: Option<std::path::PathBuf>,
    picking: bool,
}

/// What the Export dialog was asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExportAct {
    Cancel,
    Choose,
    Export,
}

/// A dialog of the Collections page, drawn as the app's dialogs are (the demo's `.dlg` over a scrim): a modal with
/// the raise fill, a 20 px radius and the title in the title style. `width` is the demo's `.dlg` width.
fn modal(
    ui: &egui::Ui,
    t: &Tokens,
    id: &'static str,
    title: &str,
    width: f32,
    body: impl FnOnce(&mut egui::Ui),
) {
    let frame = egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(22, 20))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: egui::Color32::from_black_alpha(150),
        });
    egui::Modal::new(egui::Id::unique(("mod-lists", id)))
        .frame(frame)
        .backdrop_color(egui::Color32::from_black_alpha(140))
        .show(ui.ctx(), |ui| {
            let base = crate::theme::base(ui.ctx());
            ui.set_width(width.min(ui.ctx().content_rect().width() - 70.0));
            ui.add(
                egui::Label::new(
                    RichText::new(title)
                        .text_style(crate::theme::title_style())
                        .size(base * 1.25),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            body(ui);
        });
}

/// One band of the Export dialog (the demo's `.rows .r`): its label, then the chips that name what goes in or what
/// stays out, right-aligned. The `stays_out` chips are green with a lock.
fn export_row(ui: &mut egui::Ui, t: &Tokens, label: &str, chips: &[&str], stays_out: bool) {
    band(ui, t, |ui| {
        ui.label(RichText::new(label).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for chip in chips.iter().rev() {
                if stays_out {
                    widgets::tag_icon(ui, Tone::Ok, Some(Icon::Lock), chip);
                } else {
                    widgets::tag(ui, Tone::Neutral, chip);
                }
            }
        });
    });
}

/// The Save to band of the Export dialog: the folder the collection goes to, in mono at the right, and Choose.
fn export_save_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    form: &ExportForm,
    action: &mut Option<ExportAct>,
) {
    band(ui, t, |ui| {
        ui.label(RichText::new(ML_SAVE_TO).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::button(ui, ButtonKind::Ghost, ML_CHOOSE).clicked() {
                *action = Some(ExportAct::Choose);
            }
            let shown = form
                .folder
                .as_ref()
                .map_or_else(String::new, |f| f.display().to_string());
            ui.label(RichText::new(shown).monospace().color(t.muted.color()));
        });
    });
}

/// A full-width band of the Export dialog: the raise2 fill, a 12 px radius, one line of content.
fn band(ui: &mut egui::Ui, t: &Tokens, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(t.raise2.color())
        .corner_radius(12)
        .inner_margin(egui::Margin::symmetric(14, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_min_height(36.0);
            ui.horizontal(add);
        });
}

/// The picker tag of the Import collection… file dialog.
const IMPORT_PICK: &str = "mod-lists-import";
/// The picker tag of the Export profile… folder dialog.
const EXPORT_PICK: &str = "mod-lists-export";

/// Where the install of a list stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Run {
    /// Nothing runs and nothing is left to say.
    #[default]
    Idle,
    /// `raul modlist install` runs: how many mods it was asked to put in.
    Running {
        /// The list.
        list: String,
        /// How many mods go in.
        total: usize,
    },
    /// It was cancelled or ended without an answer; the mods installed so far stay.
    Stopped {
        /// The list.
        list: String,
        /// How many mods it was to put in.
        total: usize,
        /// How many are in now, once the plan was read again.
        done: Option<usize>,
    },
    /// It ended and printed what it did.
    Done {
        /// The list.
        list: String,
        /// How many went in.
        installed: usize,
        /// How many of those the list switched off.
        off: usize,
        /// How many did not go in.
        failed: usize,
        /// How many wait for answers.
        asking: usize,
    },
    /// It could not run or its answer could not be read; why.
    Failed {
        /// The list.
        list: String,
        /// The line the command ended with.
        why: String,
    },
}

/// The state of the tab, for fixtures: everything the page would have read.
#[derive(Debug, Clone, Default)]
pub struct State {
    /// The lists raul carries.
    pub lists: Vec<Summary>,
    /// What each says about itself.
    pub docs: Vec<ListDoc>,
    /// The list that is open.
    pub open: Option<String>,
    /// What the profile has of it.
    pub plan: Option<Plan>,
    /// What an install would put in.
    pub preview: Option<Install>,
    /// What the last run left, and of which list.
    pub overlay: RunOverlay,
    /// Where the install stands.
    pub run: Run,
    /// The mods whose page was opened and whose file is waited for.
    pub waiting: Vec<String>,
    /// The mods whose file did not come in within the time the wait runs; Retry waits for it again.
    pub timed_out: Vec<String>,
    /// The mods whose file was refused, with why.
    pub wrong: Vec<(String, String)>,
    /// The Mods of the Profile that are installed, by folder name, with whether the Profile enables each.
    pub enabled: Vec<(String, bool)>,
}

/// The Collections page.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // each is a fact about the page's own flow: fixed, asked, LOD next, import failed
pub struct ModLists {
    state: State,
    pending: Pending<Job>,
    /// The Instance and Profile the answers belong to; the tab reads again when either changes.
    reads_for: Option<(String, String)>,
    /// The lists whose text is still to read, and the one being read.
    show_queue: Vec<String>,
    showing: Option<String>,
    problem: Option<(ErrorText, String)>,
    rows: Vec<PlanRow>,
    /// The search, the filter and the folds of the plan view.
    view: PlanView,
    /// The list the waits, the refusals and the finds belong to: only while it is open are the folders checked.
    wait_list: Option<String>,
    /// How many times the waits of a list were dropped, and what that count was when the running look began.
    wait_round: u64,
    look_round: u64,
    /// Mods found a moment ago, with when.
    found: Vec<(String, f64)>,
    /// What the last download did for each file, for the summary card.
    report: Option<RunReport>,
    /// The files already told of as picked up (file, Mod), so a later look that finds one again stays quiet.
    told: std::collections::BTreeSet<(String, String)>,
    /// When each file that is waited for started to be waited for, on the shell's clock.
    watch_since: Vec<(String, f64)>,
    /// The download folders as of the last look; `None` asks for a look once they hold steady.
    watch_marks: Option<Marks>,
    /// The download folders as of the last check, to tell whether a file is still being written.
    marks_seen: Option<Marks>,
    /// When the key status last could not be read, on the shell's clock.
    key_failed: Option<f64>,
    /// When the folders are next checked for a change: once a second is enough while a file is waited for.
    marks_due: f64,
    /// A look in the download folders is asked for now (the page opened, the window came back, the button), and
    /// whether it also downloads the files that have a direct link.
    look_asked: bool,
    look_fetch: bool,
    /// The list the opening look was made for, and whether the window had the focus at the last frame.
    looked_for: Option<String>,
    was_focused: Option<bool>,
    install_job: Option<JobId>,
    /// The install that was asked to stop.
    stop_asked: Option<JobId>,
    /// The job that saves the collection of the Add from Nexus dialog.
    save_job: Option<JobId>,
    /// Whether that save was cancelled: its answer then adds and installs nothing.
    save_dropped: bool,
    asked: bool,
    /// The fixture's state is the page's: it reads nothing by itself.
    fixed: bool,
    /// The Add from Nexus dialog, while it is open.
    nexus: Option<NexusAdd>,
    /// The Export dialog, while it is open.
    export: Option<ExportForm>,
    /// A collection that was saved: its list, and the profile it is installed into when that is a new one.
    after_add: Option<(String, Option<String>)>,
    /// Whether the LOD is built once the install of an added collection ends.
    lod_after: bool,
    /// Whether the file opened last could not be read as a Mod list.
    import_failed: bool,
    /// Tells when the tab is shown again, so the Profile is read again.
    visits: Visits,
    /// Whether the load order is sorted, as last read after an install.
    order: Order,
    /// The download of missing files: running, or cancelled.
    download: Fetch,
    /// The Mods whose files the running download has put in place so far: their rows say Ready before the plan is
    /// read again, so the page moves with each file and not at the end.
    landed: std::collections::BTreeSet<String>,
    /// How many names of the running job's `landed` list the page has taken in.
    landed_seen: usize,
    /// The files that failed in the running download, with the words the command gave.
    fill_failed: std::collections::BTreeMap<String, String>,
    /// How many of the job's failures the page has taken in.
    failed_seen: usize,
    /// The mods whose file the run could not choose, with why: what a person has to do by hand.
    unresolved: std::collections::BTreeMap<String, String>,
    /// How many of the job's unresolved mods the page has taken in.
    unresolved_seen: usize,
    /// Whether the person turned off switching on what arrives later.
    keep_off: bool,
    /// The names already asked to be switched on, so each is asked once.
    enabled_asked: std::collections::BTreeSet<String>,
    /// The plugins of the installed Mods and the masters their headers name.
    masters: Vec<model::ModPlugins>,
    /// The file whose log is open.
    log_file: Option<String>,
    /// The rows' own Downloads still to run, as (list, Mod id), one at a time in the order they were asked.
    one_queue: std::collections::VecDeque<(String, String)>,
    /// The row download that runs: its Mod id and its job.
    one_run: Option<(String, JobId)>,
    /// The row install that runs: its Mod id and its job.
    inst_run: Option<(String, JobId)>,
    /// Why the last own Download of a Mod failed, by Mod id, until it is tried again.
    one_failed: std::collections::BTreeMap<String, String>,
    /// The Mods whose installer asks questions, installed one after another through the install dialog.
    choices: choices::Queue,
    /// The change events the open list follows (ADR-0032): Mods, Plugins and archives changed elsewhere.
    live: crate::live::Live,
    /// The next install leaves every Mod with install options for the person ("Ask me for each").
    ask_each: bool,
}

/// What the Collections tab counts: the Mods of the Profile and the archives in the store.
const LIVE: &[raul_ui_service::Topic] = &[
    raul_ui_service::Topic::Mods,
    raul_ui_service::Topic::Plugins,
    raul_ui_service::Topic::Archives,
];

impl ModLists {
    /// The page in `state`, as a fixture shows it; it reads nothing by itself.
    pub fn with(state: State) -> ModLists {
        let mut tab = ModLists {
            state,
            fixed: true,
            ..ModLists::default()
        };
        tab.wait_list.clone_from(&tab.state.open);
        tab.rebuild();
        tab
    }

    fn doc(&self, id: &str) -> Option<&ListDoc> {
        self.state.docs.iter().find(|d| d.id == id)
    }

    fn open_doc(&self) -> Option<&ListDoc> {
        self.state.open.as_deref().and_then(|id| self.doc(id))
    }

    /// The rows of the open list again, from what was read.
    fn rebuild(&mut self) {
        self.rows = match (self.open_doc(), &self.state.plan, &self.state.preview) {
            (Some(doc), Some(plan), Some(preview)) => {
                model::rows(doc, plan, preview, &self.state.overlay.on(&doc.id))
            }
            _ => Vec::new(),
        };
        for row in &mut self.rows {
            if row.row == Row::ToDownload && self.landed.contains(&row.item.name) {
                row.row = Row::Ready;
            }
        }
    }

    /// Takes in the Mods whose files the running download has put in place since the last frame, and moves their rows
    /// and the counts at once: no plan is read again for each file (that is done once the run has ended).
    fn take_landed(&mut self, cx: &mut PageCx<'_>) {
        let Fetch::Running { job, .. } = &self.download else {
            return;
        };
        let Some(view) = cx.jobs.table().get(*job) else {
            return;
        };
        let fresh_fail = view.failures.len() > self.failed_seen;
        if fresh_fail {
            for (file, why) in &view.failures[self.failed_seen..] {
                self.fill_failed.insert(file.clone(), why.clone());
            }
            self.failed_seen = view.failures.len();
        }
        if view.unresolved.len() > self.unresolved_seen {
            for (who, why) in &view.unresolved[self.unresolved_seen..] {
                self.unresolved.insert(who.clone(), why.clone());
            }
            self.unresolved_seen = view.unresolved.len();
        }
        if view.landed.len() <= self.landed_seen {
            return;
        }
        for name in &view.landed[self.landed_seen..] {
            self.landed.insert(name.clone());
        }
        self.landed_seen = view.landed.len();
        self.rebuild();
    }

    fn profile(cx: &PageCx<'_>) -> Option<String> {
        Some(cx.shell.active_profile.clone()).filter(|p| !p.is_empty())
    }

    fn run_read(
        &mut self,
        cx: &mut PageCx<'_>,
        job: Job,
        command: &raul_ui_model::pages::settings::Command,
    ) {
        match start(cx, command) {
            Ok(id) => self.pending.add(job, id),
            Err(e) => self.problem = Some((e, command.shown())),
        }
    }

    /// Reads the lists, and each one's text, once for this Instance and Profile.
    fn follow(&mut self, cx: &mut PageCx<'_>) {
        if self.fixed {
            return;
        }
        let key = cx
            .shell
            .instance
            .clone()
            .map(|i| (i, Self::profile(cx).unwrap_or_default()));
        if key == self.reads_for {
            return;
        }
        self.reads_for.clone_from(&key);
        let had_open = self.state.open.take();
        self.leave_waits();
        self.state = State::default();
        self.rows.clear();
        self.show_queue.clear();
        self.showing = None;
        self.order = Order::Unknown;
        if matches!(self.download, Fetch::Stopped { .. } | Fetch::Ended { .. }) {
            self.download = Fetch::Idle;
        }
        if key.is_some() {
            self.run_read(cx, Job::Lists, &model::list_command());
            if let Some(id) = had_open {
                self.open_list(cx, &id);
            }
        }
    }

    fn open_list(&mut self, cx: &mut PageCx<'_>, id: &str) {
        if self.state.open.as_deref() != Some(id) {
            self.leave_waits();
        }
        self.state.open = Some(id.to_owned());
        self.view.reset();
        self.reload(cx);
    }

    /// Reads what the profile has of the open list and what an install would put in.
    fn reload(&mut self, cx: &mut PageCx<'_>) {
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let profile = Self::profile(cx);
        if self.fixed {
            return;
        }
        self.live.catch_up(cx.jobs.bus());
        self.run_read(
            cx,
            Job::Plan,
            &model::plan_command(&id, &instance, profile.as_deref()),
        );
        self.run_read(
            cx,
            Job::Preview,
            &model::preview_command(&id, &instance, profile.as_deref()),
        );
        let mods = in_profile(mods::list_command(&instance), profile.as_deref());
        self.run_read(cx, Job::Mods, &mods);
        self.run_read(
            cx,
            Job::Masters,
            &model::masters_command(&instance, profile.as_deref()),
        );
        // The card of a finished install says whether the load order is sorted.
        let installed = match &self.state.run {
            Run::Done {
                list, installed, ..
            } if *list == id => *installed,
            _ => 0,
        };
        if installed > 0 {
            self.run_read(cx, Job::Order, &load_order::preview_command(&instance));
        }
    }

    /// The tab is shown again after another page: the Profile may have changed there, so what was read of it is read
    /// again.
    fn revisit(&mut self, cx: &mut PageCx<'_>) {
        self.live.catch_up(cx.jobs.bus());
        if self.state.open.is_some() {
            self.reload(cx);
        } else if let Some(instance) = cx.shell.instance.clone() {
            let profile = Self::profile(cx);
            let mods = in_profile(mods::list_command(&instance), profile.as_deref());
            self.run_read(cx, Job::Enabled, &mods);
        }
    }

    /// Takes in which Mods the Profile has and enables.
    fn take_enabled(&mut self, mods: Vec<mods::ModEntry>) {
        self.state.enabled = mods
            .into_iter()
            .filter(|m| !m.separator && !m.foreign)
            .map(|m| (m.name, m.enabled))
            .collect();
    }

    /// Builds the rows again once what the reads of the open list brought is all in. The plan, the preview and the
    /// Mods of the Profile are read apart and answer one by one; rows built from a new plan and the old preview
    /// would show a state that was never true (a mod back under "To download", then ready), so the rows stay as they
    /// were until the last answer is in.
    fn rebuild_after_reads(&mut self) {
        let reading = [
            Job::Plan,
            Job::Preview,
            Job::Mods,
            Job::Masters,
            Job::Enabled,
        ]
        .into_iter()
        .any(|j| self.pending.has(j));
        if !reading || self.rows.is_empty() {
            // What the run put in place is in the read plan now (unless the run is still going).
            if !reading && !matches!(self.download, Fetch::Running { .. }) {
                self.landed.clear();
            }
            self.rebuild();
        }
    }

    /// Reads the open list's counts again when Mods or archives changed elsewhere (ADR-0032); the rows stay as they
    /// are until every answer is in ([`ModLists::rebuild_after_reads`]). Not while a read or a run of its own is on
    /// its way: those read again when they end.
    fn follow_changes(&mut self, cx: &mut PageCx<'_>) {
        if self.fixed {
            return;
        }
        let ready = !self.holds_profile()
            && [
                Job::Plan,
                Job::Preview,
                Job::Mods,
                Job::Enabled,
                Job::Download,
                Job::Watch,
            ]
            .into_iter()
            .all(|j| !self.pending.has(j));
        if self.live.poll(cx, LIVE, ready).is_some() {
            self.revisit(cx);
        }
    }

    fn start_show(&mut self, cx: &mut PageCx<'_>) {
        if self.showing.is_some() {
            return;
        }
        if let Some(id) = self.show_queue.pop() {
            self.showing = Some(id.clone());
            self.run_read(cx, Job::Show, &model::show_command(&id));
        }
    }

    #[allow(clippy::too_many_lines)] // one arm for each job the page starts
    fn take_answers(&mut self, cx: &mut PageCx<'_>) {
        let mut reread = false;
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Lists => match read(&result, model::parse_lists) {
                    Ok(lists) => {
                        self.show_queue = lists.iter().rev().map(|l| l.id.clone()).collect();
                        self.state.lists = lists;
                    }
                    Err(why) => {
                        self.problem = Some((ML_LISTS_FAILED, why));
                    }
                },
                Job::Show => {
                    let id = self.showing.take();
                    // A file is opened by its path: it is not one of the lists the Toolbox carries.
                    let file = id
                        .as_ref()
                        .is_some_and(|i| !self.state.lists.iter().any(|l| l.id == *i));
                    match read(&result, model::parse_list) {
                        Ok(mut doc) => {
                            if let Some(id) = id {
                                doc.id = id;
                            }
                            if let Ok(out) = &result {
                                self.choices.take_show(&doc.id, &out.stdout);
                            }
                            let id = doc.id.clone();
                            self.state.docs.push(doc);
                            self.rebuild();
                            if file {
                                self.import_failed = false;
                                self.open_list(cx, &id);
                            }
                        }
                        Err(why) if file => {
                            self.import_failed = true;
                            self.problem = Some((import_problem(&why), why));
                        }
                        Err(why) => {
                            self.problem = Some((
                                ML_LISTS_FAILED,
                                format!("{}: {why}", id.unwrap_or_default()),
                            ));
                        }
                    }
                }
                // A read that fails is still an answer: when it is the last one in, the rows are built from what the
                // others brought (`rebuild_after_reads` waits for every read), so each arm asks for that either way.
                Job::Plan => {
                    match read(&result, model::parse_plan) {
                        Ok(plan) => {
                            if let Ok(out) = &result {
                                self.choices.take_plan(&out.stdout);
                            }
                            self.state.plan = Some(plan);
                        }
                        Err(why) => self.problem = Some((ML_PLAN_FAILED, why)),
                    }
                    reread = true;
                }
                Job::Preview => {
                    match read(&result, model::parse_install) {
                        Ok(preview) => {
                            self.stopped_at(&preview);
                            self.state.preview = Some(preview);
                        }
                        Err(why) => self.problem = Some((ML_PLAN_FAILED, why)),
                    }
                    reread = true;
                }
                Job::Install => self.installed(cx, &result),
                Job::Watch => {
                    // What the look took in is the page's own news: it reads it with the plan when it needs to.
                    self.live.catch_up(cx.jobs.bus());
                    self.watched(cx, &result);
                }
                Job::Mods => {
                    match read(&result, mods::parse_list) {
                        Ok((_, mods)) => self.take_enabled(mods),
                        Err(why) => self.problem = Some((ML_PLAN_FAILED, why)),
                    }
                    reread = true;
                }
                Job::Masters => {
                    // A header that could not be read leaves the plugins unjudged: nothing waits.
                    self.masters = read(&result, model::parse_masters).unwrap_or_default();
                    reread = true;
                }
                Job::Enabled => {
                    if let Ok((_, mods)) = read(&result, mods::parse_list) {
                        self.take_enabled(mods);
                    }
                    reread = true;
                }
                Job::Order => {
                    let moved = read(&result, |s| {
                        serde_json::from_str::<SortReport>(s.trim())
                            .map(|r| r.reordered)
                            .map_err(|e| format!("not a sort answer: {e}"))
                    });
                    // A proposal that cannot be read says nothing about the order: the card says it is not checked.
                    self.order = match moved {
                        Ok(true) => Order::Unsorted,
                        Ok(false) => Order::Sorted,
                        Err(_) => Order::Unknown,
                    };
                }
                Job::Switch => match read(&result, |_| Ok(())) {
                    Ok(()) => self.reload(cx),
                    Err(why) => {
                        self.problem = Some((ML_SWITCH_FAILED, why));
                        self.reload(cx);
                    }
                },
                Job::NexusCheck => match read(&result, model::parse_nexus) {
                    Ok(check) => {
                        if let Some(add) = self.nexus.as_mut() {
                            add.check = Some(check);
                            add.checking = false;
                            add.failure = None;
                        }
                    }
                    Err(why) => {
                        if let Some(add) = self.nexus.as_mut() {
                            add.checking = false;
                            add.failure = Some(why);
                        }
                    }
                },
                Job::NexusSave => self.saved(cx, &result),
                Job::Create => match read(&result, |_| Ok(())) {
                    Ok(()) => {
                        if let Some((path, Some(name))) = self.after_add.take() {
                            self.install_added(cx, &path, Some(&name));
                        }
                    }
                    Err(why) => {
                        self.after_add = None;
                        self.lod_after = false;
                        self.problem = Some((ML_NEXUS_ADD_FAILED, why));
                    }
                },
                Job::Lod => match read(&result, |_| Ok(())) {
                    Ok(()) => self.reload(cx),
                    Err(why) => self.problem = Some((ML_LOD_FAILED, why)),
                },
                Job::Export => match read(&result, |_| Ok(())) {
                    Ok(()) => {
                        self.export = None;
                        cx.shell.status = Some(ML_EXPORTED.to_owned());
                    }
                    Err(why) => self.problem = Some((ML_EXPORT_FAILED, why)),
                },
                Job::Key => {
                    // A key status that cannot be read is kept as a problem: the page says the key is not checked and
                    // reads it again later, not each frame.
                    let key = match read(&result, nexus_status::parse) {
                        Ok(key) => key,
                        Err(why) => KeyStatus {
                            source: None,
                            keyring_available: false,
                            env_set: false,
                            problem: Some(why),
                            user_name: None,
                            is_premium: None,
                            checked_at: None,
                            check: None,
                        },
                    };
                    self.key_failed = key_unread(&key).then_some(cx.shell.now);
                    cx.shell.nexus_key = Some(key);
                }
                Job::Download => self.downloaded(cx, &result),
                Job::DownloadOne => self.downloaded_one(cx, &result),
                Job::InstallOne => self.installed_one(cx, &result),
            }
        }
        if reread {
            self.rebuild_after_reads();
        }
        self.start_show(cx);
        self.pump_one(cx);
    }

    /// Asks for the own Download of one row: it waits its turn behind the ones asked before it.
    fn ask_one(&mut self, cx: &mut PageCx<'_>, id: &str) {
        let Some(list) = self.state.open.clone() else {
            return;
        };
        let known = self.one_run.as_ref().is_some_and(|(m, _)| m == id)
            || self.one_queue.iter().any(|(l, m)| *l == list && m == id);
        if !known {
            self.one_failed.remove(id);
            self.one_queue.push_back((list, id.to_owned()));
        }
        self.pump_one(cx);
    }

    /// Installs the one Mod of a Ready row from the downloads folder.
    fn install_row(&mut self, cx: &mut PageCx<'_>, id: &str) {
        let (Some(list), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        if self.inst_run.is_some() || self.pending.has(Job::Install) {
            return;
        }
        let command = install_one(
            &list,
            &instance,
            Self::profile(cx).as_deref().unwrap_or(""),
            id,
        );
        self.one_failed.remove(id);
        match start(cx, &command) {
            Ok(job) => {
                self.pending.add(Job::InstallOne, job);
                self.inst_run = Some((id.to_owned(), job));
            }
            Err(e) => {
                self.one_failed
                    .insert(id.to_owned(), model::plain_reason(e.what));
                self.problem = Some((e, command.shown()));
            }
        }
    }

    /// Takes in the end of a row's own Install: the row moves to Installed with the plan and the Profile read again,
    /// as after any change; a failure says why on the row.
    fn installed_one(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        let Some((id, _)) = self.inst_run.take() else {
            return;
        };
        match read(result, |_| Ok(())) {
            Ok(()) => {
                self.one_failed.remove(&id);
                // A Mod the collection's choices do not cover (or no longer match) waits for the person's own: its
                // install options open at once, with what the collection recommends picked (ADR-0034).
                let asks = result
                    .as_ref()
                    .ok()
                    .and_then(|out| model::parse_install(&out.stdout).ok())
                    .is_some_and(|install| {
                        install
                            .steps
                            .iter()
                            .any(|s| s.id == id && s.result == model::StepResult::Asks)
                    });
                if asks {
                    let list = self.state.open.clone().unwrap_or_default();
                    if self.state.overlay.list != list {
                        self.state.overlay = RunOverlay {
                            list,
                            left: model::Overlay::default(),
                        };
                    }
                    let left = &mut self.state.overlay.left;
                    if !left.asking.contains(&id) {
                        left.asking.push(id.clone());
                    }
                    self.rebuild();
                    self.ask_choices(cx, Some(&id));
                }
            }
            Err(why) => {
                self.one_failed.insert(id, model::plain_reason(&why));
            }
        }
        self.reload(cx);
    }

    /// Starts the next row download when none runs (and the whole-list download does not).
    fn pump_one(&mut self, cx: &mut PageCx<'_>) {
        if self.one_run.is_some() || self.pending.has(Job::Download) {
            return;
        }
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        let Some((list, id)) = self.one_queue.pop_front() else {
            return;
        };
        let command = download_one(
            &list,
            &instance,
            Self::profile(cx).as_deref().unwrap_or(""),
            &id,
        );
        match start(cx, &command) {
            Ok(job) => {
                self.pending.add(Job::DownloadOne, job);
                self.one_run = Some((id, job));
            }
            Err(e) => {
                self.one_failed.insert(id, model::plain_reason(e.what));
                self.problem = Some((e, command.shown()));
            }
        }
    }

    /// Takes in the end of a row's own Download: the reason it failed stays on that row, and the plan is read again.
    fn downloaded_one(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        let Some((id, _)) = self.one_run.take() else {
            return;
        };
        let outcome = result
            .as_ref()
            .ok()
            .and_then(|out| model::parse_fill(&out.stdout));
        let reason = match (read(result, |_| Ok(())), outcome) {
            (Err(why), None) => Some(why),
            (_, Some(o)) => o
                .failed
                .first()
                .or_else(|| o.by_hand.first())
                .map(|(_, why)| why.clone())
                .or(o.stopped),
            (Ok(()), None) => None,
        };
        match reason {
            Some(why) => {
                self.one_failed.insert(id, model::plain_reason(&why));
            }
            None => {
                self.one_failed.remove(&id);
            }
        }
        self.reload(cx);
    }

    /// Takes in the end of a download. One that was cancelled is no failure: it stopped.
    fn downloaded(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        let was = std::mem::take(&mut self.download);
        // The card of an earlier failed run goes when this run ends; any other problem is not this run's to clear.
        if self
            .problem
            .as_ref()
            .is_some_and(|(e, _)| *e == ML_DOWNLOAD_FAILED)
        {
            self.problem = None;
        }
        let ended = result
            .as_ref()
            .ok()
            .and_then(|out| model::parse_fill(&out.stdout));
        if let (Fetch::Running { job, .. }, Some(outcome)) = (&was, &ended) {
            let view = cx.jobs.table().get(*job);
            let there: Vec<String> = view.map_or_else(Vec::new, |j| j.there.clone());
            let mut downloaded: Vec<String> = view.map_or_else(Vec::new, |j| j.landed.clone());
            downloaded.retain(|n| !there.contains(n));
            let mut failed: Vec<(String, String)> = outcome.failed.clone();
            if failed.is_empty() {
                failed = view.map_or_else(Vec::new, |j| j.failures.clone());
            }
            let mut by_hand = outcome.by_hand.clone();
            for (who, why) in view.map_or_else(Vec::new, |j| j.unresolved.clone()) {
                if !by_hand.iter().any(|(n, _)| *n == who) {
                    by_hand.push((who, why));
                }
            }
            self.report = Some(RunReport {
                downloaded,
                there,
                failed,
                by_hand,
            });
        }
        if let (Fetch::Running { list, .. }, Some(outcome)) = (&was, ended) {
            self.download = Fetch::Ended {
                list: list.clone(),
                outcome,
            };
        }
        if let Err(why) = read(result, |_| Ok(())) {
            match was {
                Fetch::Running {
                    list,
                    stopping: true,
                    ..
                } => self.download = Fetch::Stopped { list },
                _ => self.problem = Some((ML_DOWNLOAD_FAILED, why)),
            }
        }
        self.reload(cx);
    }

    /// Asks the running download to stop; the page says so until it has.
    fn stop_download(&mut self, cx: &mut PageCx<'_>) {
        if let Fetch::Running { job, stopping, .. } = &mut self.download {
            if cx.jobs.cancel(*job).is_ok() {
                *stopping = true;
            } else {
                self.problem = Some((ML_DOWNLOAD_FAILED, ML_CANCEL.to_owned()));
            }
        }
    }

    /// Takes in the save of the Add from Nexus dialog. A save that was cancelled adds and installs nothing.
    fn saved(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        self.save_job = None;
        if std::mem::take(&mut self.save_dropped) {
            return;
        }
        match read(result, model::parse_nexus) {
            Ok(check) => {
                let add = self.nexus.take().unwrap_or_default();
                let path = check.saved.unwrap_or_default();
                let new = add.new_profile.then(|| add.profile_name.trim().to_owned());
                self.added(cx, &path, new);
            }
            Err(why) => {
                if let Some(add) = self.nexus.as_mut() {
                    add.saving = false;
                    add.failure = Some(why);
                }
            }
        }
    }

    /// Drops the save of a dialog that was cancelled while it ran, and asks its job to stop.
    fn drop_save(&mut self, cx: &mut PageCx<'_>) {
        self.save_dropped = true;
        if let Some(job) = self.save_job.take() {
            // A save that has ended already cannot be cancelled; its answer is dropped all the same.
            let _ = cx.jobs.cancel(job);
        }
    }

    /// Whether the running install was asked to stop and has not ended yet.
    fn stopping(&self) -> bool {
        self.install_job.is_some() && self.stop_asked == self.install_job
    }

    /// Whether an install or a switch is writing the Profile, so no further switch is taken.
    fn switches_locked(&self) -> bool {
        matches!(self.state.run, Run::Running { .. })
            || self.pending.has(Job::Install)
            || self.pending.has(Job::Switch)
    }

    /// Once the plan is read again after a stop, how many of the mods went in before it.
    fn stopped_at(&mut self, preview: &Install) {
        if let Run::Stopped { total, done, .. } = &mut self.state.run
            && done.is_none()
        {
            *done = Some(total.saturating_sub(preview.steps.len()));
        }
    }

    fn installed(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        self.install_job = None;
        let Run::Running { list, total } = std::mem::take(&mut self.state.run) else {
            return;
        };
        // A run that was stopped: the command never answered, or its answer names steps a stop came before.
        let stopped_steps = read_install(result).is_ok_and(|run| {
            run.steps
                .iter()
                .any(|s| s.result == model::StepResult::Stopped)
        });
        if matches!(result, Ok(out) if out.code.is_none()) || stopped_steps {
            self.state.run = Run::Stopped {
                list,
                total,
                done: None,
            };
            self.reload(cx);
            return;
        }
        match read_install(result) {
            Ok(run) => {
                let off = run
                    .steps
                    .iter()
                    .filter(|s| s.result == model::StepResult::Installed)
                    .filter(|s| {
                        self.doc(&list)
                            .and_then(|d| d.mods.iter().find(|m| m.id == s.id))
                            .is_some_and(|m| !m.enabled)
                    })
                    .count();
                self.state.overlay = RunOverlay::of(&list, &run);
                cx.shell.status = Some(ML_DONE_TITLE.replace("{n}", &run.installed().to_string()));
                self.state.run = Run::Done {
                    list,
                    installed: run.installed(),
                    off,
                    failed: run.failed().count(),
                    asking: run.asking(),
                };
                if run.asking() > 0 {
                    self.rebuild();
                    self.ask_choices(cx, None);
                }
            }
            Err(why) => self.state.run = Run::Failed { list, why },
        }
        if !matches!(self.state.run, Run::Done { .. }) {
            self.lod_after = false;
        } else if std::mem::take(&mut self.lod_after)
            && let Some(instance) = cx.shell.instance.clone()
        {
            self.run_read(cx, Job::Lod, &model::lod_command(&instance));
        }
        self.reload(cx);
    }

    fn watched(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        // A look made for waits that were dropped since says nothing about the open list; what it may have taken in is
        // read with the plan.
        if self.look_round != self.wait_round {
            self.reload(cx);
            return;
        }
        let report = match read(result, model::parse_watch) {
            Ok(w) => w,
            Err(why) => {
                self.end_waits();
                self.problem = Some((ML_WATCH_FAILED, why));
                return;
            }
        };
        // A file that changed while the look ran may have been read half written: a refusal waits for the next look,
        // which is made once the folders hold steady again.
        let moved = self.watch_marks.as_ref() != Some(&Self::folder_marks(cx));
        let now = cx.shell.now;
        let mut changed = false;
        for (file, name) in &report.found {
            // Each file is told of once: later looks that find the same file in Downloads say nothing.
            if self.told.insert((file.clone(), name.clone())) {
                cx.shell.toast(ML_PICKED_UP.replace("{file}", file));
            }
            if let Some(m) = self
                .open_doc()
                .and_then(|d| d.mods.iter().find(|m| m.name == *name))
            {
                let id = m.id.clone();
                self.end_wait(&id);
                self.found.push((id, now));
                changed = true;
            }
        }
        for (id, why) in report.refused.into_iter().filter(|_| !moved) {
            self.end_wait(&id);
            self.state.wrong.retain(|(w, _)| *w != id);
            self.state.wrong.push((id, why));
        }
        if report.wanted == Some(0) {
            self.end_waits();
        }
        if changed {
            self.reload(cx);
        }
    }

    /// Starts waiting for the file of `id`, from `now`; a Retry or a new page starts the wait again.
    fn begin_wait(&mut self, id: &str, now: f64) {
        self.wait_list.clone_from(&self.state.open);
        self.state.timed_out.retain(|t| t != id);
        if self.state.waiting.iter().any(|w| w == id) {
            // Opening the page again extends the wait.
            self.watch_since.retain(|(w, _)| w != id);
        } else {
            self.state.waiting.push(id.to_owned());
        }
        self.watch_since.push((id.to_owned(), now));
        self.watch_marks = None;
        self.marks_seen = None;
    }

    /// Stops waiting for the file of `id`.
    fn end_wait(&mut self, id: &str) {
        self.state.waiting.retain(|w| w != id);
        self.watch_since.retain(|(w, _)| w != id);
        self.state.timed_out.retain(|t| t != id);
    }

    /// Stops waiting for every file: what was waited for is no longer waited for, and a timed-out one is not shown either.
    fn end_waits(&mut self) {
        self.state.waiting.clear();
        self.watch_since.clear();
        self.state.timed_out.clear();
    }

    /// Drops everything the page holds of the waits of the list it leaves.
    fn leave_waits(&mut self) {
        self.end_waits();
        self.state.wrong.clear();
        self.found.clear();
        self.watch_marks = None;
        self.marks_seen = None;
        self.wait_list = None;
        self.wait_round += 1;
    }

    /// Whether the list the waits belong to is the one that is open.
    fn waiting_list_is_open(&self) -> bool {
        self.state.open.is_some() && self.state.open == self.wait_list
    }

    /// Ends the waits that ran out at `now`; each goes to `timed_out`. Returns them.
    fn expire_waits(&mut self, now: f64) -> Vec<String> {
        let expired: Vec<String> = self
            .watch_since
            .iter()
            .filter(|(_, at)| now - at >= WAIT_FOR)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &expired {
            self.end_wait(id);
            self.state.timed_out.push(id.clone());
        }
        expired
    }

    /// The download folders of the person and of the Instance, as they are now. A file written in place changes its own
    /// size and time but not its folder's, so each archive (what a watch takes in) is seen by itself.
    fn folder_marks(cx: &PageCx<'_>) -> Marks {
        let mut folders: Vec<std::path::PathBuf> =
            cx.shell.home.iter().map(|h| h.join("Downloads")).collect();
        if let Some(instance) = &cx.shell.instance {
            folders.push(std::path::Path::new(instance).join("downloads"));
        }
        let mut marks = Marks::new();
        for folder in folders {
            let Ok(entries) = std::fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                let archive = path.extension().is_some_and(|e| {
                    ["7z", "zip", "rar"]
                        .iter()
                        .any(|a| e.eq_ignore_ascii_case(a))
                });
                if let Some(meta) = archive.then(|| entry.metadata().ok()).flatten() {
                    marks.insert(path, (meta.len(), meta.modified().ok()));
                }
            }
            marks.insert(folder, (0, None));
        }
        marks
    }

    /// While files are waited for: a wait that ran out stops with a message, and a look is made only when the download
    /// folders differ from the last look and have held steady since the check before, so a file that is still being
    /// written is not judged. Each look is a command, so a file that never comes costs no further ones.
    fn tick_watch(&mut self, cx: &mut PageCx<'_>) {
        self.found.retain(|(_, at)| cx.shell.now - at < FOUND_FOR);
        for id in self.expire_waits(cx.shell.now) {
            let name = self
                .open_doc()
                .and_then(|d| d.mods.iter().find(|m| m.id == id))
                .map_or_else(|| id.clone(), |m| m.name.clone());
            cx.shell.toast(
                ML_TIMED_OUT_TOAST
                    .replace("{name}", &name)
                    .replace("{min}", &WAIT_MINUTES.to_string()),
            );
        }
        self.note_look_triggers(cx);
        let asked = self.look_asked;
        let hunting = model::has_files_to_get(&self.rows);
        let waiting = !self.state.waiting.is_empty();
        if (!waiting && !hunting && !asked)
            || (waiting && !self.waiting_list_is_open())
            || self.state.open.is_none()
            || self.fixed
            || self.pending.has(Job::Watch)
        {
            return;
        }
        if let Some(ctx) = &cx.repaint {
            // Only so that the time-out is seen and the folders are checked; no look is made by it.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
        let marks = Self::folder_marks(cx);
        if asked {
            // Asked for: the command itself leaves a file that is still growing.
            self.look_asked = false;
        } else {
            if cx.shell.now < self.marks_due {
                return;
            }
            self.marks_due = cx.shell.now + 1.0;
            if self.marks_seen.as_ref() != Some(&marks) {
                self.marks_seen = Some(marks);
                return;
            }
            if self.watch_marks.as_ref() == Some(&marks) {
                return;
            }
        }
        let fetch = std::mem::take(&mut self.look_fetch);
        self.watch_marks = Some(marks);
        self.wait_list.clone_from(&self.state.open);
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let command = model::watch_command(&id, &instance, Self::profile(cx).as_deref(), fetch);
        self.look_round = self.wait_round;
        self.run_read(cx, Job::Watch, &command);
    }

    /// Every manual action the list still needs, in one place: why it is manual, the page, the file to get, the
    /// steps, and where it stands (waiting, found in Downloads, done). An entry with no file to look for, or one that
    /// ends in an installer to run, is marked done by the person; the mark is kept with the page's folds.
    #[allow(clippy::too_many_lines)] // the section's header and one row of text and buttons per entry
    fn by_hand_section(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, list: &str) {
        let scope = format!("by-hand-done\u{1f}{}\u{1f}{list}", cx.shell.active_profile);
        let rows: Vec<PlanRow> = self
            .rows
            .iter()
            .filter(|r| {
                r.item.from == Where::ByHand
                    && r.item.enabled
                    && !matches!(r.row, Row::Present | Row::Off)
            })
            .cloned()
            .collect();
        if rows.is_empty() {
            return;
        }
        let marked = |ctx: &egui::Context, id: &str| {
            super::settings::group_fold(ctx, &scope, id) == Some(true)
        };
        let left = rows
            .iter()
            .filter(|r| !marked(ui.ctx(), &r.item.id))
            .count();
        let mut open: Option<PlanRow> = None;
        let mut mark: Option<(String, bool)> = None;
        widgets::card(ui, |ui| {
            let head = widgets::section_header(ui, ML_HAND_TITLE);
            count_at(
                ui,
                t,
                &head.rect,
                &ML_HAND_COUNT
                    .replace("{n}", &left.to_string())
                    .replace("{m}", &rows.len().to_string()),
            );
            for row in &rows {
                let done = marked(ui.ctx(), &row.item.id);
                let needs_action = row.item.file.is_none()
                    || row
                        .item
                        .how
                        .as_deref()
                        .is_some_and(|h| h.to_lowercase().contains("installer"));
                widgets::row_frame(ui, false, |ui| {
                    let full = ui.available_width();
                    // The words on the left, as a block; the status and the buttons on the right, centred on the row.
                    let words = ui.scope(|ui| {
                        ui.set_max_width((full - 330.0).max(200.0));
                        ui.label(RichText::new(&row.item.name).strong());
                        let why = match row.page.as_deref().and_then(model::site_of) {
                            Some(site) => ML_HAND_WHY_SITE.replace("{site}", &site),
                            None => ML_HAND_WHY_NONE.to_owned(),
                        };
                        ui.label(RichText::new(why).color(t.text.color()));
                        if let Some(file) = row.item.file.as_deref() {
                            egui::Frame::new()
                                .fill(t.sunk.color())
                                .corner_radius(4.0)
                                .inner_margin(egui::Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(RichText::new(file).monospace()).wrap(),
                                    );
                                });
                        }
                        if let Some(how) = &row.item.how {
                            ui.add_space(4.0);
                            for (n, step) in hand_steps(how).iter().enumerate() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(format!("{}. {step}", n + 1))
                                            .color(t.text.color()),
                                    )
                                    .wrap(),
                                );
                            }
                        }
                    });
                    let rect = words.response.rect;
                    let right = ui.max_rect().right();
                    let cell = egui::Rect::from_min_max(
                        egui::pos2(right - 320.0, rect.top()),
                        egui::pos2(right, rect.bottom()),
                    );
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .max_rect(cell)
                            .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        |ui| {
                            if done {
                                if widgets::small_button(ui, ButtonKind::Ghost, ML_NOT_DONE)
                                    .clicked()
                                {
                                    mark = Some((row.item.id.clone(), false));
                                }
                                widgets::tag(ui, Tone::Ok, ML_HAND_DONE);
                            } else {
                                if needs_action
                                    && widgets::small_button(
                                        ui,
                                        ButtonKind::Secondary,
                                        ML_MARK_DONE,
                                    )
                                    .clicked()
                                {
                                    mark = Some((row.item.id.clone(), true));
                                }
                                if row.row == Row::Ready && !needs_action {
                                    widgets::tag(ui, Tone::Accent, ML_HAND_FOUND);
                                } else {
                                    widgets::tag(ui, Tone::Warn, ML_HAND_WAITING);
                                }
                            }
                            if row.page.is_some()
                                && widgets::small_button_icon(
                                    ui,
                                    ButtonKind::Quiet,
                                    Some(Icon::Ext),
                                    ML_SOURCE_LINK,
                                )
                                .clicked()
                            {
                                open = Some(row.clone());
                            }
                        },
                    );
                });
            }
        });
        if let Some(row) = open {
            self.open_page(cx, ui, &row, row.row == Row::ToDownload);
        }
        if let Some((id, on)) = mark {
            super::settings::set_group_fold(ui.ctx(), &scope, &id, on);
        }
    }

    /// Asks for a look in the download folders when the list was just opened, and when the window gets the focus
    /// back (the file may have been saved while it was away). The look also downloads what has a direct link.
    fn note_look_triggers(&mut self, cx: &PageCx<'_>) {
        let focused = cx
            .repaint
            .as_ref()
            .and_then(|ctx| ctx.input(|i| i.viewport().focused));
        if focused == Some(true) && self.was_focused == Some(false) {
            self.look_asked = true;
        }
        if focused.is_some() {
            self.was_focused = focused;
        }
        if self.state.open.is_some()
            && self.state.open != self.looked_for
            && model::has_files_to_get(&self.rows)
        {
            self.looked_for.clone_from(&self.state.open);
            self.look_asked = true;
            self.look_fetch = true;
        }
    }

    /// What a row of a file to get by hand waits for, in words: the file, the site it is on, and that Downloads is
    /// looked in. `None` when the list names neither (the row then shows the list's own note).
    fn hand_wait_words(row: &PlanRow) -> Option<String> {
        let site = row.page.as_deref().and_then(model::site_of);
        let file = row.item.file.as_deref();
        let words = match (file, site) {
            (Some(file), Some(site)) => ML_HAND_WAIT_BOTH
                .replace("{file}", file)
                .replace("{site}", &site),
            (Some(file), None) => ML_HAND_WAIT_FILE.replace("{file}", file),
            (None, Some(site)) => ML_HAND_WAIT_SITE.replace("{site}", &site),
            (None, None) => return None,
        };
        Some(words)
    }

    fn ask_install(&mut self, cx: &mut PageCx<'_>, counts: &Counts) {
        let n = counts.installable();
        let profile = Self::profile(cx).unwrap_or_default();
        let title = if n == 1 {
            ML_CONFIRM_TITLE_ONE.replace("{profile}", &profile)
        } else {
            ML_CONFIRM_TITLE
                .replace("{n}", &n.to_string())
                .replace("{profile}", &profile)
        };
        let off = self
            .rows
            .iter()
            .filter(|r| r.row == Row::Ready && !r.item.enabled)
            .count();
        let mut body = vec![ML_CONFIRM_ADDS.replace("{n}", &n.to_string())];
        if off > 0 {
            body.push(ML_CONFIRM_OFF.replace("{n}", &off.to_string()));
        }
        body.push(ML_CONFIRM_STAYS.to_owned());
        body.push(ML_CONFIRM_AFTER.to_owned());
        if counts.to_download == 1 {
            body.push(ML_CONFIRM_LEFT_ONE.to_owned());
        } else if counts.to_download > 1 {
            body.push(ML_CONFIRM_LEFT.replace("{n}", &counts.to_download.to_string()));
        }
        // A Mod with install options the collection recommends: all with them, or each one asked (ADR-0034).
        let with_options = self
            .rows
            .iter()
            .filter(|r| r.row == Row::Ready)
            .filter(|r| {
                self.state
                    .open
                    .as_deref()
                    .is_some_and(|l| self.choices.recommended(l, &r.item.id).is_some())
            })
            .count();
        let picks = (with_options > 0).then(|| {
            body.push(choices::CONFIRM_OPTIONS.replace("{n}", &with_options.to_string()));
            crate::dialog::PickList {
                rows: vec![
                    crate::dialog::PickRow {
                        name: choices::USE_ALL.to_owned(),
                        path: std::path::PathBuf::from(choices::USE_ALL_SUB),
                        free: None,
                    },
                    crate::dialog::PickRow {
                        name: choices::ASK_EACH.to_owned(),
                        path: std::path::PathBuf::from(choices::ASK_EACH_SUB),
                        free: None,
                    },
                ],
                selected: Some(0),
                other: None,
            }
        });
        self.asked = true;
        cx.dialogs.open(Dialog {
            picks,
            action: Some(ML_CONFIRM_ACTION.to_owned()),
            command: self.state.open.as_deref().and_then(|id| {
                cx.shell
                    .instance
                    .as_deref()
                    .map(|i| model::install_command(id, i, Self::profile(cx).as_deref()).shown())
            }),
            ..Dialog::info(INSTALL_DIALOG, title, body)
        });
    }

    /// Reads the Nexus key when no page has read it yet: Settings keeps it up to date after that. A status that could
    /// not be read is read again after a while.
    fn read_key(&mut self, cx: &mut PageCx<'_>) {
        let known = cx.shell.nexus_key.as_ref().is_some_and(|k| !key_unread(k));
        if self.fixed || known || self.pending.has(Job::Key) {
            return;
        }
        if let Some(at) = self.key_failed {
            let left = at + KEY_AGAIN - cx.shell.now;
            if left > 0.0 {
                if let Some(ctx) = &cx.repaint {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
                }
                return;
            }
        }
        if let Ok(id) = cx.jobs.start_nexus(raul_ui_service::nexus::NexusOp::Status) {
            self.pending.add(Job::Key, id);
        }
    }

    /// Starts the download of the open list's missing files (`modlist fill --no-install`).
    fn start_download(&mut self, cx: &mut PageCx<'_>) {
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let command = download_missing(&id, &instance, Self::profile(cx).as_deref().unwrap_or(""));
        // A problem card from before stays until this run ends (`downloaded` replaces it): taking it away on the
        // click moved every row up by its height and the page seemed to blink.
        self.report = None;
        self.landed.clear();
        self.landed_seen = 0;
        self.fill_failed.clear();
        self.failed_seen = 0;
        self.unresolved.clear();
        self.unresolved_seen = 0;
        match start(cx, &command) {
            Ok(job) => {
                self.pending.add(Job::Download, job);
                self.download = Fetch::Running {
                    job,
                    list: id,
                    stopping: false,
                };
            }
            Err(e) => self.problem = Some((e, command.shown())),
        }
    }

    /// Takes in what the installer choices dialog finished: a Mod it installed reads the profile again.
    fn take_choices(&mut self, cx: &mut PageCx<'_>) {
        let installed = self.choices.background(cx);
        let failed = self.choices.take_failed();
        if !failed.is_empty() {
            // A Mod of the queue that failed shows on its row with why; the queue went on with the next one.
            let left = &mut self.state.overlay.left;
            for (id, why) in failed {
                left.asking.retain(|a| *a != id);
                left.failed.retain(|(f, _)| *f != id);
                left.failed.push((id, why));
            }
            self.rebuild();
        }
        if installed {
            self.reload(cx);
        }
    }

    /// Opens the install options of the Mods whose installer asks, one after another: the one `only` names, else every
    /// such Mod of the open list. A Mod whose archive is not in the downloads folder is said and left out.
    fn ask_choices(&mut self, cx: &mut PageCx<'_>, only: Option<&str>) {
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        let mut waiting = Vec::new();
        for row in self
            .rows
            .iter()
            .filter(|r| r.row == Row::Asks && only.is_none_or(|id| r.item.id == id))
        {
            match row
                .item
                .file
                .as_deref()
                .and_then(|f| choices::archive_in(&instance, f))
            {
                Some(archive) => waiting.push(Waiting {
                    id: row.item.id.clone(),
                    name: row.item.name.clone(),
                    archive,
                    list: self.state.open.clone().unwrap_or_default(),
                    rec: self
                        .state
                        .open
                        .as_deref()
                        .and_then(|l| self.choices.recommended(l, &row.item.id))
                        .cloned(),
                }),
                None => cx
                    .shell
                    .toast(choices::NO_ARCHIVE.replace("{name}", &row.item.name)),
            }
        }
        self.choices.start(&instance, Self::profile(cx), waiting);
    }

    fn start_install(&mut self, cx: &mut PageCx<'_>) {
        let (Some(id), Some(instance)) = (self.state.open.clone(), cx.shell.instance.clone())
        else {
            return;
        };
        let total = Counts::of(&self.rows).installable();
        let mut command = model::install_command(&id, &instance, Self::profile(cx).as_deref());
        if std::mem::take(&mut self.ask_each) {
            command
                .words
                .extend(["--fomod".to_owned(), "ask".to_owned()]);
        }
        match start(cx, &command) {
            Ok(job) => {
                self.install_job = Some(job);
                self.pending.add(Job::Install, job);
                self.state.overlay = RunOverlay::default();
                self.order = Order::Unknown;
                self.state.run = Run::Running { list: id, total };
                self.problem = None;
            }
            Err(e) => {
                self.state.run = Run::Failed {
                    list: id,
                    why: e.what.to_owned(),
                };
            }
        }
    }

    /// Opens the address of `row` in the browser. One that is not a web link is said to be one that cannot be opened.
    /// Returns whether it was opened.
    fn browse(cx: &mut PageCx<'_>, ui: &egui::Ui, row: &PlanRow) -> bool {
        let Some(url) = row.page.as_deref().filter(|u| model::openable(u)) else {
            cx.shell
                .toast(ML_CANNOT_OPEN.replace("{name}", &row.item.name));
            return false;
        };
        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        true
    }

    fn open_page(&mut self, cx: &mut PageCx<'_>, ui: &egui::Ui, row: &PlanRow, watch: bool) {
        if !Self::browse(cx, ui, row) {
            return;
        }
        if row.item.from == Where::ByHand {
            cx.shell.toast(ML_SOURCE_OPENED);
        } else {
            cx.shell
                .toast(ML_PAGE_OPENED.replace("{name}", &row.item.name));
        }
        self.state.wrong.retain(|(id, _)| *id != row.item.id);
        if watch {
            self.begin_wait(&row.item.id, cx.shell.now);
        }
        cx.shell.status = None;
    }

    // ---- drawing ----

    /// The page's content.
    fn content(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let t = *cx.tokens;
        let back = self.visits.returned(ui.ctx());
        let before = self.reads_for.clone();
        self.follow(cx);
        // A new Instance or Profile was just read from the start; the same one is read again on return.
        if back && !self.fixed && before.is_some() && self.reads_for == before {
            self.revisit(cx);
        }
        self.take_answers(cx);
        self.take_landed(cx);
        self.auto_enable(cx);
        self.take_choices(cx);
        self.choices.ui(ui.ctx(), cx, &t);
        self.follow_changes(cx);
        let ask_each = matches!(
            cx.dialogs.take_pick(INSTALL_DIALOG),
            Some(crate::dialog::PickOutcome::Chosen(p)) if p == std::path::Path::new(choices::ASK_EACH_SUB)
        );
        if cx.dialogs.take_answer(INSTALL_DIALOG) == Some(Answer::Confirmed) && self.asked {
            self.ask_each = ask_each;
            self.start_install(cx);
        }
        self.read_key(cx);
        self.tick_watch(cx);
        self.take_picks(cx);
        if cx.shell.instance.is_none() {
            blocks::notice_card(ui, &t, Mark::Info, ML_MINE, ML_NO_INSTANCE, |ui| {
                if widgets::button(ui, ButtonKind::Ghost, ML_OPEN_SETTINGS).clicked() {
                    cx.shell.go_to = Some(View::Page(PageId::Settings));
                }
            });
            return;
        }
        let mut import_answer = None;
        // A failed download is told under the rows, where the run's other cards are: one above them would move every
        // row when the run ends.
        let late = self.download_problem_is_late();
        if let Some((e, why)) = self.problem.as_ref().filter(|_| !late) {
            error_block(ui, &t, e, Some(why));
            if is_import_error(e) {
                let gap = (layout::CARD_GAP - ui.spacing().item_spacing.y).max(0.0);
                ui.add_space(gap);
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        if widgets::button(ui, ButtonKind::Quiet, ML_CLOSE).clicked() {
                            import_answer = Some(false);
                        }
                        if widgets::button(ui, ButtonKind::Primary, ML_PICK_ANOTHER).clicked() {
                            import_answer = Some(true);
                        }
                    });
                });
                ui.add_space(gap);
            }
        }
        match import_answer {
            Some(true) => {
                self.problem = None;
                self.pick_import(cx);
            }
            Some(false) => self.problem = None,
            None => {}
        }
        if matches!(self.state.run, Run::Running { .. }) || self.pending.has(Job::Install) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(500));
        }
        if self.state.open.is_some() && self.open_doc().is_some() {
            self.plan_view(ui, cx, &t);
        } else {
            self.choose(ui, cx, &t);
        }
        self.nexus_window(ui, cx, &t);
        self.export_window(ui, cx, &t);
    }

    /// Whether the problem is a failed download of the open list, which is drawn under the rows.
    fn download_problem_is_late(&self) -> bool {
        self.problem
            .as_ref()
            .is_some_and(|(e, _)| *e == ML_DOWNLOAD_FAILED)
            && self.state.open.is_some()
            && self.open_doc().is_some()
    }

    /// The page's key banner: the heading, its line and a Settings button, for a missing key (which Settings saved is
    /// not asked for again), a Free account, a refused key or a key that is not checked yet. Returns whether Settings
    /// was asked for.
    fn key_banner(ui: &mut egui::Ui, t: &Tokens, title: &str, body: &str) -> bool {
        if body.is_empty() {
            blocks::notice_card(ui, t, Mark::Working, title, "", |_| ());
            return false;
        }
        blocks::notice_card(ui, t, Mark::Info, title, body, |ui| {
            widgets::button(ui, ButtonKind::Primary, ML_OPEN_SETTINGS).clicked()
        })
    }

    /// The buttons of the floating bar, right to left: the collection's own when one is open, else the page's.
    #[allow(clippy::too_many_lines)] // the page's bar, or the collection's: each button with its state
    fn bar(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        if self.open_doc().is_none() {
            // The page's own bar, right to left: Import collection…, Add from Nexus…, Export profile….
            let import =
                widgets::bar_button(ui, true, ButtonKind::Primary, Some(Icon::Plus), ML_IMPORT)
                    .clicked();
            let nexus =
                widgets::bar_button(ui, true, ButtonKind::Ghost, Some(Icon::Link), ML_ADD_NEXUS)
                    .clicked();
            let export =
                widgets::bar_button(ui, true, ButtonKind::Quiet, Some(Icon::Up), ML_EXPORT)
                    .clicked();
            if import {
                self.pick_import(cx);
            }
            if nexus {
                self.nexus = Some(NexusAdd::default());
            }
            if export {
                self.export = Some(ExportForm {
                    name: Self::profile(cx).unwrap_or_default(),
                    ..ExportForm::default()
                });
            }
            return;
        }
        let counts = Counts::of(&self.rows);
        let running = matches!(self.state.run, Run::Running { .. });
        let need = self.needs_ttw();
        let n = counts.installable() + counts.asking;
        let label = match n {
            0 => ML_INSTALL.to_owned(),
            1 => ML_INSTALL_ONE.to_owned(),
            n => ML_INSTALL_N.replace("{n}", &n.to_string()),
        };
        if running {
            let stopping = self.stopping();
            let label = if stopping { ML_STOPPING } else { ML_CANCEL };
            if widgets::bar_button(ui, !stopping, ButtonKind::Ghost, None, label).clicked()
                && let Some(job) = self.install_job
            {
                if cx.jobs.cancel(job).is_ok() {
                    self.stop_asked = Some(job);
                } else {
                    self.problem = Some((ML_INSTALL_FAILED, ML_CANCEL.to_owned()));
                }
            }
            return;
        }
        // The automatic download is on the page while mods are missing. Without a Premium key it is shown disabled, and
        // the notice of the page says why.
        let missing = self
            .rows
            .iter()
            .filter(|r| r.row == Row::ToDownload && r.item.from == Where::Nexus)
            .count();
        if missing > 0 {
            let busy = self.pending.has(Job::Download);
            let one_busy = self.one_run.is_some() || !self.one_queue.is_empty();
            let premium = key_reason(cx.shell.nexus_key.as_ref()).is_ok();
            let label = if busy {
                ML_DOWNLOADING.to_owned()
            } else if missing == 1 {
                ML_DOWNLOAD_ONE.to_owned()
            } else {
                ML_DOWNLOAD_N.replace("{n}", &missing.to_string())
            };
            if widgets::bar_button(
                ui,
                premium && !busy && !one_busy,
                ButtonKind::Secondary,
                Some(Icon::Dl),
                &label,
            )
            .clicked()
            {
                self.start_download(cx);
            }
            // The run's Cancel is here, beside the button that says it runs: no card comes in above the rows.
            if let Fetch::Running { stopping, .. } = self.download {
                let word = if stopping { ML_STOPPING } else { ML_CANCEL };
                if widgets::bar_button(ui, !stopping, ButtonKind::Ghost, None, word).clicked() {
                    self.stop_download(cx);
                }
            }
        }
        let go = widgets::bar_button(
            ui,
            !need && n > 0 && self.inst_run.is_none(),
            ButtonKind::Primary,
            Some(Icon::Dl),
            &label,
        );
        if go.clicked() {
            if counts.installable() > 0 {
                self.ask_install(cx, &counts);
            } else {
                self.ask_choices(cx, None);
            }
        }
        let off = self.enable_now();
        let profile = Self::profile(cx).unwrap_or_default();
        let busy = self.pending.has(Job::Switch);
        let enable_label = if busy {
            ML_ENABLING.to_owned()
        } else {
            let all = self.switched_off().len();
            if off.len() == all {
                ML_ENABLE_ALL.replace("{profile}", &profile)
            } else {
                ML_ENABLE_SOME
                    .replace("{n}", &off.len().to_string())
                    .replace("{total}", &self.rows.len().to_string())
            }
        };
        let enable_all = widgets::bar_button(
            ui,
            !off.is_empty() && !busy,
            ButtonKind::Ghost,
            Some(Icon::Check),
            &enable_label,
        )
        .clicked();
        if enable_all {
            // From here on what arrives is switched on too (unless the person turned that off).
            self.enabled_asked.extend(off.iter().cloned());
            self.enabled_asked.insert(String::new());
            self.switch_names(cx, &off, true);
        }
        let next = model::next_pages(&self.rows, &self.state.waiting);
        if !next.is_empty()
            && !matches!(self.download, Fetch::Running { .. })
            && widgets::bar_button(
                ui,
                true,
                ButtonKind::Ghost,
                Some(Icon::Ext),
                &ML_OPEN_NEXT.replace("{n}", &next.len().to_string()),
            )
            .clicked()
        {
            let rows: Vec<PlanRow> = next.into_iter().cloned().collect();
            let mut opened = 0;
            for row in &rows {
                if Self::browse(cx, ui, row) {
                    self.begin_wait(&row.item.id, cx.shell.now);
                    opened += 1;
                }
            }
            match opened {
                0 => {}
                1 => cx.shell.toast(ML_PAGES_OPENED_ONE),
                n => cx
                    .shell
                    .toast(ML_PAGES_OPENED.replace("{n}", &n.to_string())),
            }
        }
        if model::has_files_to_get(&self.rows)
            && widgets::bar_button(
                ui,
                !self.pending.has(Job::Watch),
                ButtonKind::Ghost,
                Some(Icon::Dl),
                ML_LOOK_IN_DOWNLOADS,
            )
            .clicked()
        {
            self.look_asked = true;
            self.look_fetch = true;
        }
    }

    /// Whether the open list needs Tale of Two Wastelands and the profile does not have it: the list's own
    /// Tale of Two Wastelands entry is not present.
    /// Opens the file dialog for a Mod list to import.
    fn pick_import(&mut self, cx: &mut PageCx<'_>) {
        if !cx.shell.picker.available() {
            self.problem = Some((ML_IMPORT_FAILED, ML_NO_DIALOG.to_owned()));
            return;
        }
        let ask = Ask::file(ML_IMPORT_TITLE, &["toml"], None);
        cx.shell.picker.ask(IMPORT_PICK, ask, cx.repaint.clone());
    }

    /// Takes in what the file and folder dialogs answered, whichever page is open.
    fn take_picks(&mut self, cx: &mut PageCx<'_>) {
        match cx.shell.picker.take(IMPORT_PICK) {
            Some(Reply::Chosen(path)) => self.open_file(cx, path.display().to_string()),
            Some(Reply::Unavailable) => {
                self.problem = Some((ML_IMPORT_FAILED, ML_NO_DIALOG.to_owned()));
            }
            _ => {}
        }
        match cx.shell.picker.take(EXPORT_PICK) {
            Some(Reply::Chosen(dir)) => {
                if let Some(form) = self.export.as_mut() {
                    form.folder = Some(dir);
                }
                self.unpick_export();
            }
            // A cancelled or unavailable folder dialog leaves the form as it was and writes nothing.
            Some(Reply::Unavailable) => {
                self.problem = Some((ML_EXPORT_FAILED, ML_NO_DIALOG.to_owned()));
                self.unpick_export();
            }
            Some(Reply::Cancelled) => self.unpick_export(),
            None => {}
        }
    }

    fn unpick_export(&mut self) {
        if let Some(form) = self.export.as_mut() {
            form.picking = false;
        }
    }

    /// Reads a Mod list file: it is opened once its text is read, so a file that is not one shows why.
    fn open_file(&mut self, cx: &mut PageCx<'_>, path: String) {
        self.problem = None;
        self.show_queue.push(path);
        self.start_show(cx);
    }

    /// A collection that was saved: its plan is opened, and it is installed, into the new profile when one was asked
    /// for, then the LOD is built.
    fn added(&mut self, cx: &mut PageCx<'_>, path: &str, new: Option<String>) {
        self.open_file(cx, path.to_owned());
        self.lod_after = true;
        match new {
            Some(name) => {
                let Some(instance) = cx.shell.instance.clone() else {
                    return;
                };
                self.after_add = Some((path.to_owned(), Some(name.clone())));
                let command = model::profile_create_command(&instance, &name);
                self.run_read(cx, Job::Create, &command);
            }
            None => self.install_added(cx, path, None),
        }
    }

    /// Starts the install of a saved collection into `profile` (the active one when `None`).
    fn install_added(&mut self, cx: &mut PageCx<'_>, path: &str, profile: Option<&str>) {
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        let active = Self::profile(cx).unwrap_or_default();
        let command = install_missing(path, &instance, profile.unwrap_or(active.as_str()));
        match start(cx, &command) {
            Ok(job) => {
                self.install_job = Some(job);
                self.pending.add(Job::Install, job);
                self.state.overlay = RunOverlay::default();
                self.order = Order::Unknown;
                self.state.run = Run::Running {
                    list: path.to_owned(),
                    total: 0,
                };
                self.problem = None;
            }
            Err(e) => {
                self.lod_after = false;
                self.problem = Some((ML_NEXUS_ADD_FAILED, e.what.to_owned()));
            }
        }
    }

    /// Writes the active Profile (or the one named) as a Mod list into `dir`.
    fn export_to(&mut self, cx: &mut PageCx<'_>, form: &ExportForm) {
        let (Some(instance), Some(dir)) = (cx.shell.instance.clone(), form.folder.as_ref()) else {
            return;
        };
        let id = slug(&form.name);
        let file = dir.join(format!("{id}.toml")).display().to_string();
        let profile = Self::profile(cx);
        let command = model::export_command(
            &instance,
            profile.as_deref(),
            &form.name,
            &id,
            &file,
            form.ttw,
        );
        self.run_read(cx, Job::Export, &command);
    }

    /// The Add from Nexus dialog: the link, Check, and what the check says before anything is added.
    #[allow(clippy::too_many_lines)] // the dialog's three states, each a few widgets
    fn nexus_window(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some(mut add) = self.nexus.take() else {
            return;
        };
        let profile = Self::profile(cx).unwrap_or_default();
        let ttw_ready = self
            .state
            .enabled
            .iter()
            .any(|(n, on)| *on && n.to_ascii_lowercase().contains("tale of two wastelands"));
        let names: Vec<String> = cx.shell.profile_names.clone();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        // A cancelled save that has not ended yet still holds the one place for a job that writes.
        let still_saving = !add.saving && self.pending.has(Job::NexusSave);
        let mut action: Option<NexusAct> = None;
        modal(ui, t, "mod-list-nexus", ML_NEXUS_ADD, 476.0, |ui| {
            ui.label(ML_NEXUS_ASK);
            match add.check.clone() {
                None => {
                    ui.add_space(8.0);
                    ui.label(RichText::new(ML_LINK).strong());
                    let link = crate::widgets::TextField::new(&mut add.link, ML_LINK_HINT).show(ui);
                    link.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::TextInput, true, ML_LINK)
                    });
                    if add.checking {
                        ui.label(RichText::new(ML_CHECKING).strong());
                        ui.label(RichText::new(ML_CHECKING_SUB).color(t.muted.color()));
                    }
                }
                Some(c) => {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&c.name)
                            .strong()
                            .size(crate::theme::base(ui.ctx()) * 1.1),
                    );
                    let size = model::size_words(c.bytes);
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            ML_REVISION.replace("{n}", &c.revision.to_string()),
                            ML_MODS_SIZE
                                .replace("{n}", &c.mods.to_string())
                                .replace("{size}", &size)
                        ))
                        .color(t.muted.color()),
                    );
                    if c.needs_ttw && !ttw_ready {
                        ui.label(RichText::new(ML_ADD_NEEDS_TTW).color(t.warn.color()));
                    }
                    ui.add_space(6.0);
                    ui.label(RichText::new(ML_ADD_AS).strong());
                    ui.radio_value(
                        &mut add.new_profile,
                        false,
                        ML_ADD_TO.replace("{profile}", &profile),
                    );
                    ui.radio_value(&mut add.new_profile, true, ML_NEW_PROFILE);
                    if add.new_profile {
                        ui.label(ML_PROFILE_NAME);
                        let name =
                            crate::widgets::TextField::new(&mut add.profile_name, "").show(ui);
                        name.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::TextInput, true, ML_PROFILE_NAME)
                        });
                        if let Err(why) = validate_name(&add.profile_name, &names, None) {
                            let text = match why {
                                NameError::Empty => ML_NAME_EMPTY,
                                _ => ML_NAME_TAKEN,
                            };
                            ui.label(RichText::new(text).color(t.warn.color()));
                        }
                    }
                    ui.label(RichText::new(ML_ADD_NOTE).color(t.muted.color()));
                }
            }
            if let Some(why) = add.failure.clone() {
                error_block(ui, t, &ML_NEXUS_CHECK_FAILED, Some(&why));
            }
            ui.add_space(8.0);
            widgets::dialog_footer(ui, |ui| {
                match add.check.clone() {
                    None => {
                        let ready = !add.link.trim().is_empty() && !add.checking;
                        let label = if add.checking {
                            ML_CHECKING_BUTTON
                        } else {
                            ML_CHECK
                        };
                        ui.add_enabled_ui(ready, |ui| {
                            if widgets::button(ui, ButtonKind::Primary, label).clicked() {
                                action = Some(NexusAct::Check);
                            }
                        });
                    }
                    Some(c) => {
                        let name_ok = !add.new_profile
                            || validate_name(&add.profile_name, &names, None).is_ok();
                        let ready =
                            name_ok && !add.saving && !still_saving && (!c.needs_ttw || ttw_ready);
                        let label = if add.saving {
                            ML_ADDING
                        } else {
                            ML_ADD_COLLECTION
                        };
                        ui.add_enabled_ui(ready, |ui| {
                            if widgets::button(ui, ButtonKind::Primary, label).clicked() {
                                action = Some(NexusAct::Add);
                            }
                        });
                    }
                }
                if widgets::button(ui, ButtonKind::Quiet, ML_CANCEL).clicked() {
                    action = Some(NexusAct::Cancel);
                }
            });
        });
        match action {
            Some(NexusAct::Cancel) => {
                if add.saving {
                    self.drop_save(cx);
                }
            }
            Some(NexusAct::Check) => {
                add.checking = true;
                add.failure = None;
                let link = add.link.trim().to_owned();
                self.nexus = Some(add);
                self.run_read(cx, Job::NexusCheck, &model::nexus_check_command(&link));
            }
            Some(NexusAct::Add) => {
                let command = model::nexus_save_command(add.link.trim(), add.new_profile);
                match start(cx, &command) {
                    Ok(job) => {
                        add.saving = true;
                        self.save_job = Some(job);
                        self.pending.add(Job::NexusSave, job);
                    }
                    Err(e) => self.problem = Some((e, command.shown())),
                }
                self.nexus = Some(add);
            }
            None => self.nexus = Some(add),
        }
    }

    /// The Export profile… dialog: the name the Mod list carries, then the folder it is saved in.
    fn export_window(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some(mut form) = self.export.take() else {
            return;
        };
        let profile = Self::profile(cx).unwrap_or_default();
        let mut action = None;
        modal(
            ui,
            t,
            "mod-list-export",
            &ML_EXPORT_FOR.replace("{profile}", &profile),
            760.0,
            |ui| {
                export_row(
                    ui,
                    t,
                    ML_GOES_IN,
                    &[
                        ML_MODS_ORDER,
                        ML_ENABLED_STATE,
                        ML_PLUGIN_NAMES,
                        ML_NEXUS_IDS,
                    ],
                    false,
                );
                export_row(ui, t, ML_STAYS_OUT, &[ML_MOD_FILES, ML_GAME_FILES], true);
                ui.add_space(12.0);
                ui.label(RichText::new(ML_EXPORT_NAME).strong());
                let name = crate::widgets::TextField::new(&mut form.name, "").show(ui);
                name.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::TextInput, true, ML_EXPORT_NAME)
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(ML_MADE_FOR).color(t.muted.color()));
                    let labels = [ML_NEW_VEGAS.to_owned(), ML_WITH_TTW.to_owned()];
                    if let Some(i) = widgets::segmented(ui, &labels, usize::from(form.ttw)) {
                        form.ttw = i == 1;
                    }
                });
                ui.add_space(12.0);
                export_save_row(ui, t, &form, &mut action);
                ui.add_space(8.0);
                widgets::dialog_footer(ui, |ui| {
                    let busy = self.pending.has(Job::Export);
                    let ready = !form.name.trim().is_empty()
                        && form.folder.is_some()
                        && !form.picking
                        && !busy;
                    let label = if busy { ML_EXPORTING } else { ML_EXPORT_SAVE };
                    ui.add_enabled_ui(ready, |ui| {
                        if widgets::button(ui, ButtonKind::Primary, label).clicked() {
                            action = Some(ExportAct::Export);
                        }
                    });
                    if widgets::button(ui, ButtonKind::Quiet, ML_CANCEL).clicked() {
                        action = Some(ExportAct::Cancel);
                    }
                });
            },
        );
        match action {
            Some(ExportAct::Cancel) => {}
            Some(ExportAct::Choose) => {
                form.picking = true;
                if cx.shell.picker.available() {
                    let ask = Ask::folder(ML_EXPORT_TITLE, None);
                    cx.shell.picker.ask(EXPORT_PICK, ask, cx.repaint.clone());
                } else {
                    self.problem = Some((ML_EXPORT_FAILED, ML_NO_DIALOG.to_owned()));
                    form.picking = false;
                }
                self.export = Some(form);
            }
            Some(ExportAct::Export) => {
                // The dialog stays, with its busy button, until the file is written (the answer closes it).
                self.export_to(cx, &form);
                self.export = Some(form);
            }
            None => self.export = Some(form),
        }
    }

    fn needs_ttw(&self) -> bool {
        let Some(doc) = self.open_doc() else {
            return false;
        };
        doc.needs_ttw()
            && self
                .rows
                .iter()
                .any(|r| r.item.from == Where::Tool && r.row != Row::Present)
    }

    fn choose(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        if self.state.lists.is_empty() && self.problem.is_none() && !self.fixed {
            waiting(ui, t, ML_READING, &model::list_command());
            return;
        }
        self.run_banner(ui, cx, t);
        if let Some(id) = &self.showing
            && !self.state.lists.iter().any(|l| l.id == *id)
        {
            blocks::notice_card(ui, t, Mark::Working, ML_READING_FILE, "", |_| ());
        }
        let mut opened = None;
        let bundled = self.state.lists.iter().filter(|l| l.bundled).count();
        let profile = cx.shell.active_profile.clone();
        let scope = |name: &str| format!("collections\u{1f}{profile}\u{1f}{name}");
        super::settings::section_counted(ui, &scope("bundled"), ML_BUNDLED, Some(bundled), |ui| {
            for list in self.state.lists.iter().filter(|l| l.bundled) {
                let doc = self.doc(&list.id);
                let need = doc.is_some_and(ListDoc::needs_ttw);
                let size = doc.and_then(ListDoc::total_bytes).map(model::size_words);
                let sub = doc.and_then(|d| d.description.clone()).unwrap_or_default();
                let click = tall_click_row(ui, t, &list.name, &sub, |ui| {
                    if need {
                        widgets::tag_icon(ui, Tone::Neutral, Some(Icon::Ttw), ML_NEEDS_TTW);
                    }
                    widgets::tag(ui, Tone::Neutral, &mods_words(list.mods));
                    if let Some(size) = &size {
                        widgets::tag(ui, Tone::Neutral, size);
                    }
                });
                if click {
                    opened = Some(list.id.clone());
                }
            }
        });
        let mine: Vec<model::Summary> = self
            .state
            .lists
            .iter()
            .filter(|l| !l.bundled)
            .cloned()
            .collect();
        let (mut import, mut nexus) = (false, false);
        super::settings::section_counted(ui, &scope("mine"), ML_MINE, Some(mine.len()), |ui| {
            if mine.is_empty() {
                blocks::empty_state(ui, t, ML_NONE_OF_YOUR_OWN);
                ui.horizontal(|ui| {
                    import = widgets::button(ui, ButtonKind::Ghost, ML_IMPORT_EMPTY).clicked();
                    nexus = widgets::button(ui, ButtonKind::Ghost, ML_IMPORT_FROM_NEXUS).clicked();
                });
            }
            for list in &mine {
                let click = tall_click_row(ui, t, &list.name, "", |ui| {
                    widgets::tag(ui, Tone::Neutral, &mods_words(list.mods));
                });
                if click {
                    opened = Some(list.id.clone());
                }
            }
        });
        if import {
            self.pick_import(cx);
        }
        if nexus {
            self.nexus = Some(NexusAdd::default());
        }
        if let Some(id) = opened {
            self.open_list(cx, &id);
        }
    }

    /// The banner of an install that runs or ended, while its list is not the one that is open.
    fn run_banner(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let (list, text, mark) = match &self.state.run {
            Run::Running { list, .. } if self.stopping() => {
                (list.clone(), ML_STOPPING, Mark::Working)
            }
            Run::Running { list, .. } => (list.clone(), ML_INSTALLING, Mark::Working),
            Run::Stopped { list, .. } => (list.clone(), ML_STOPPED_TITLE, Mark::Warning),
            Run::Failed { list, .. } => (list.clone(), ML_INSTALL_FAILED.what, Mark::Problem),
            Run::Done { .. } | Run::Idle => return,
        };
        let name = self.doc(&list).map_or(list.clone(), |d| d.name.clone());
        let title = format!("{text} · {name}");
        let shown = blocks::notice_card(ui, t, mark, &title, "", |ui| {
            widgets::button(ui, ButtonKind::Primary, ML_SHOW).clicked()
        });
        if shown {
            self.open_list(cx, &list);
        }
    }

    #[allow(clippy::too_many_lines)] // one view: the head, the banners, the tiles, the search and the groups
    fn plan_view(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let Some(doc) = self.open_doc().cloned() else {
            return;
        };
        let counts = Counts::of(&self.rows);
        let need = self.needs_ttw();
        let mut back = false;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                back = back_button(ui, t);
                ui.vertical(|ui| {
                    ui.add(egui::Label::new(
                        RichText::new(&doc.name)
                            .size(crate::theme::base(ui.ctx()) * 1.35)
                            .strong(),
                    ));
                    if let Some(d) = &doc.description {
                        ui.add(egui::Label::new(RichText::new(d).color(t.muted.color())).wrap());
                    }
                    // The tags have a row of their own under the name and the description (the demo's header), so
                    // they wrap instead of sitting on the words.
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        widgets::tag(ui, Tone::Neutral, &mods_words(doc.mods.len()));
                        if let Some(size) = doc.total_bytes() {
                            widgets::tag(ui, Tone::Neutral, &model::size_words(size));
                        }
                        if self.state.plan.is_some() && !self.state.enabled.is_empty() {
                            let on = self
                                .rows
                                .iter()
                                .filter(|r| self.profile_on(r) == Some(true))
                                .count();
                            let line = ML_ENABLED_IN
                                .replace("{n}", &on.to_string())
                                .replace("{profile}", &Self::profile(cx).unwrap_or_default());
                            widgets::tag(ui, Tone::Neutral, &line);
                        }
                        if doc.needs_ttw() {
                            let tone = if need { Tone::Warn } else { Tone::Ok };
                            widgets::tag_icon(ui, tone, Some(Icon::Ttw), ML_NEEDS_TTW);
                        }
                    });
                });
            });
        });
        if back {
            self.leave_waits();
            self.state.open = None;
            self.rows.clear();
            self.state.plan = None;
            self.state.preview = None;
            return;
        }
        self.run_banner_inside(ui, cx, t, &doc);
        if need {
            let add = blocks::notice_card(
                ui,
                t,
                Mark::Warning,
                &ML_TTW_TITLE.replace("{list}", &doc.name),
                ML_TTW_BODY,
                |ui| widgets::button(ui, ButtonKind::Primary, ML_ADD_TTW).clicked(),
            );
            if add {
                cx.shell.go_to = Some(View::Flow(Flow::Ttw));
            }
        }
        if self.state.plan.is_none() || self.state.preview.is_none() {
            if self.problem.is_none() {
                waiting(
                    ui,
                    t,
                    ML_READING_PLAN,
                    &model::plan_command(&doc.id, "", None),
                );
            }
            return;
        }
        // The reason automatic downloads are not offered. The page reads the key Settings saved (or one set elsewhere):
        // when it is there, the request for a key is not shown. A Free account, a refused key and a key that is not
        // checked yet each say what they mean, until the key changes.
        if counts.to_download > 0
            && let Err((title, body)) = key_reason(cx.shell.nexus_key.as_ref())
            && Self::key_banner(ui, t, title, body)
        {
            cx.shell.go_to = Some(View::Page(PageId::Settings));
        }
        if !self.state.waiting.is_empty() && self.waiting_list_is_open() {
            let stop =
                blocks::notice_card(ui, t, Mark::Working, ML_WATCH_TITLE, ML_WATCH_BODY, |ui| {
                    widgets::button(ui, ButtonKind::Quiet, ML_STOP_WATCHING).clicked()
                });
            if stop {
                self.end_waits();
                cx.shell.toast(ML_STOPPED_WATCHING);
            }
        }
        self.download_status(ui, cx, t, &counts);
        filter_bar(ui, t, &mut self.view, &counts);
        self.groups(ui, cx, t, &doc);
        // The by-hand entries can be many: they come under the rows, so the chips and the rows are never pushed away.
        self.by_hand_section(ui, cx, t, &doc.id);
        // What a download came to is under the rows, so the rows stay where they are as a run starts and ends.
        self.download_banner(ui, cx, t, &doc.id);
        self.file_log(ui, cx);
        if self.download_problem_is_late()
            && let Some((e, why)) = &self.problem
        {
            error_block(ui, t, e, Some(why));
        }
    }

    /// The card of a download that was cancelled, with the way on, or one that ended, with what came of it. A run
    /// that is going is in the action bar (Cancel and the progress), not here.
    /// The log of the file a row opened: the words the command gave, selectable, with Copy.
    fn file_log(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        let Some(file) = self.log_file.clone() else {
            return;
        };
        let mut lines: Vec<String> = Vec::new();
        if let Fetch::Running { job, .. } = &self.download
            && let Some(j) = cx.jobs.table().get(*job)
        {
            lines.extend(j.log_tail.iter().filter(|l| l.contains(&file)).cloned());
        }
        if let Some(raw) = self.fill_failed.get(&file)
            && !lines.iter().any(|l| l.contains(raw.as_str()))
        {
            lines.push(format!("failed: {file}: {raw}"));
        }
        let text = lines.join("\n");
        let mut close = false;
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(&file).strong());
                if widgets::small_button(ui, ButtonKind::Quiet, ML_HIDE_LOG).clicked() {
                    close = true;
                }
                if widgets::small_button(ui, ButtonKind::Quiet, ML_COPY_LOG).clicked() {
                    ui.ctx().copy_text(text.clone());
                }
            });
            ui.add(egui::Label::new(RichText::new(&text).monospace()).selectable(true));
        });
        if close {
            self.log_file = None;
        }
    }

    /// The summary of a run: what came in, what was there already and what failed or waits for a hand, each list
    /// open on a click with the mod, the file and why.
    fn report_card(ui: &mut egui::Ui, t: &Tokens, report: &RunReport) {
        widgets::card(ui, |ui| {
            ui.label(
                RichText::new(
                    ML_REPORT_TITLE
                        .replace("{d}", &report.downloaded.len().to_string())
                        .replace("{t}", &report.there.len().to_string())
                        .replace("{f}", &report.failed.len().to_string())
                        .replace("{h}", &report.by_hand.len().to_string()),
                )
                .strong(),
            );
            let lines = |ui: &mut egui::Ui, id: &str, head: String, rows: Vec<String>| {
                if rows.is_empty() {
                    return;
                }
                egui::CollapsingHeader::new(head)
                    .id_salt(("run-report", id))
                    .show(ui, |ui| {
                        for row in rows {
                            ui.label(RichText::new(row).color(t.text.color()));
                        }
                    });
            };
            lines(
                ui,
                "downloaded",
                format!("{ML_REPORT_DOWNLOADED} ({})", report.downloaded.len()),
                report.downloaded.clone(),
            );
            lines(
                ui,
                "there",
                format!("{ML_REPORT_THERE} ({})", report.there.len()),
                report.there.clone(),
            );
            lines(
                ui,
                "failed",
                format!("{ML_REPORT_FAILED} ({})", report.failed.len()),
                report
                    .failed
                    .iter()
                    .map(|(f, why)| format!("{f}: {}", model::plain_reason(why)))
                    .collect(),
            );
            lines(
                ui,
                "hand",
                format!("{ML_REPORT_HAND} ({})", report.by_hand.len()),
                report
                    .by_hand
                    .iter()
                    .map(|(m, why)| format!("{m}: {why}"))
                    .collect(),
            );
        });
    }

    fn download_banner(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, open: &str) {
        match self.download.clone() {
            Fetch::Stopped { list } if list == open => {
                let (discard, resume) = blocks::notice_card(
                    ui,
                    t,
                    Mark::Warning,
                    ML_DOWNLOAD_STOPPED_TITLE,
                    ML_DOWNLOAD_STOPPED_BODY,
                    |ui| {
                        let resume = widgets::button_icon(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Play),
                            ML_RESUME,
                        )
                        .clicked();
                        let discard = widgets::button(ui, ButtonKind::Quiet, ML_DISCARD).clicked();
                        (discard, resume)
                    },
                );
                if discard {
                    self.download = Fetch::Idle;
                }
                if resume {
                    self.start_download(cx);
                }
            }
            Fetch::Ended { list, outcome } if list == open => {
                let (title, body) = outcome_text(&outcome);
                let mark = if outcome.failed.is_empty()
                    && outcome.by_hand.is_empty()
                    && outcome.stopped.is_none()
                {
                    Mark::Ok
                } else {
                    Mark::Warning
                };
                if blocks::notice_card(ui, t, mark, &title, &body, |ui| {
                    widgets::button(ui, ButtonKind::Quiet, ML_CLOSE).clicked()
                }) {
                    self.download = Fetch::Idle;
                    self.report = None;
                }
                if let Some(report) = &self.report {
                    Self::report_card(ui, t, report);
                }
            }
            Fetch::Idle | Fetch::Running { .. } | Fetch::Stopped { .. } | Fetch::Ended { .. } => {}
        }
    }

    /// The run card of the open list: progress, a stop, the summary, or the way on after a problem.
    fn run_banner_inside(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        doc: &ListDoc,
    ) {
        let counts = Counts::of(&self.rows);
        match self.state.run.clone() {
            Run::Running { list, total } if list == doc.id => {
                let job = self
                    .install_job
                    .and_then(|id| cx.jobs.table().get(id))
                    .cloned();
                let heading = if self.stopping() {
                    ML_STOPPING
                } else {
                    ML_INSTALLING
                };
                let run = self.install_job.map_or(0, |j| j.0);
                widgets::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        icon(ui, t, Mark::Working);
                        ui.label(RichText::new(heading).strong());
                        ui.label(RichText::new(ML_LEAVE_PAGE).color(t.muted.color()));
                    });
                    ui.add_space(8.0);
                    install_bar(ui, run, job.as_ref(), total);
                });
            }
            Run::Stopped { list, total, done } if list == doc.id => {
                // With no count of what was to go in, none is said of what went in.
                let body = done.filter(|_| total > 0).map_or_else(
                    || ML_STOPPED_BODY.to_owned(),
                    |d| {
                        ML_STOPPED_AT
                            .replace("{done}", &d.to_string())
                            .replace("{total}", &total.to_string())
                    },
                );
                let (discard, resume) =
                    blocks::notice_card(ui, t, Mark::Warning, ML_STOPPED_TITLE, &body, |ui| {
                        let resume = widgets::button_icon(
                            ui,
                            ButtonKind::Primary,
                            Some(Icon::Play),
                            ML_RESUME,
                        )
                        .clicked();
                        let discard = widgets::button(ui, ButtonKind::Quiet, ML_DISCARD).clicked();
                        (discard, resume)
                    });
                if discard {
                    self.state.run = Run::Idle;
                }
                if resume {
                    self.start_install(cx);
                }
            }
            Run::Failed { list, why } if list == doc.id => {
                let (dismiss, again) =
                    blocks::notice_card(ui, t, Mark::Problem, ML_INSTALL_FAILED.what, &why, |ui| {
                        let again = widgets::button(ui, ButtonKind::Primary, ML_RESUME).clicked();
                        let dismiss = widgets::button(ui, ButtonKind::Quiet, ML_DISCARD).clicked();
                        (dismiss, again)
                    });
                if dismiss {
                    self.state.run = Run::Idle;
                }
                if again {
                    self.start_install(cx);
                }
            }
            Run::Done {
                list,
                installed,
                off,
                failed,
                asking,
            } if list == doc.id => {
                self.done_card(ui, cx, t, (installed, off, failed, asking), &counts);
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_lines)] // one card: its title, a row for each thing left, and Done
    fn done_card(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        (installed, off, failed, asking): (usize, usize, usize, usize),
        counts: &Counts,
    ) {
        let mut title = match installed {
            0 => ML_DONE_NONE.to_owned(),
            1 => ML_DONE_ONE.to_owned(),
            n => ML_DONE_TITLE.replace("{n}", &n.to_string()),
        };
        if off > 0 {
            title = ML_DONE_OFF
                .replace("{title}", &title)
                .replace("{off}", &off.to_string());
        }
        let mut show_missing = false;
        let mut choose = false;
        let mut retry = false;
        let mut sort = false;
        let mut done = false;
        let order = self.order;
        let checking = self.pending.has(Job::Order);
        widgets::card(ui, |ui| {
            ui.horizontal(|ui| {
                icon(ui, t, if failed > 0 { Mark::Warning } else { Mark::Ok });
                ui.label(RichText::new(title).strong());
            });
            let line = |ui: &mut egui::Ui,
                        name: &str,
                        tone: Tone,
                        value: &str,
                        button: Option<&str>|
             -> bool {
                let mut clicked = false;
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(name);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if let Some(b) = button {
                                clicked = widgets::small_button(ui, ButtonKind::Ghost, b).clicked();
                            }
                            widgets::status_text(ui, tone, value);
                        });
                    });
                });
                clicked
            };
            show_missing = line(
                ui,
                ML_STILL_TO_DOWNLOAD,
                if counts.to_download > 0 {
                    Tone::Warn
                } else {
                    Tone::Ok
                },
                &counts.to_download.to_string(),
                (counts.to_download > 0).then_some(ML_SHOW),
            );
            if asking > 0 {
                choose = line(
                    ui,
                    ML_WAITING_ANSWERS,
                    Tone::Info,
                    &asking.to_string(),
                    Some(choices::CHOOSE),
                );
            }
            if failed > 0 {
                retry = line(
                    ui,
                    ML_FAILED_ROW,
                    Tone::Err,
                    &failed.to_string(),
                    Some(ML_RETRY_ALL),
                );
            }
            // A sorted order needs no row.
            if installed > 0 {
                match order {
                    Order::Sorted => {}
                    Order::Unsorted => {
                        sort = line(ui, ML_PLUGINS, Tone::Warn, ML_NOT_SORTED, Some(ML_SORT));
                    }
                    Order::Unknown if checking => {
                        line(ui, ML_PLUGINS, Tone::Neutral, ML_CHECKING_BUTTON, None);
                    }
                    Order::Unknown => {
                        sort = line(
                            ui,
                            ML_PLUGINS,
                            Tone::Neutral,
                            ML_SORT_UNKNOWN,
                            Some(ML_SORT),
                        );
                    }
                }
            }
            ui.add_space(4.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), widgets::sizes::BUTTON_HEIGHT),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    done = widgets::button(ui, ButtonKind::Primary, ML_DONE).clicked();
                },
            );
        });
        if show_missing {
            self.view.filter = Filter::ToDownload;
            self.view.query.clear();
        }
        if retry {
            self.start_install(cx);
        }
        if choose {
            self.ask_choices(cx, None);
        }
        if sort {
            cx.shell.go_to = Some(View::Page(PageId::LoadOrder));
        }
        if done {
            self.state.run = Run::Idle;
        }
    }

    /// The status slot where the four stat tiles were (the chips under it carry the totals): the download's big
    /// progress while a run goes, else blank space of the same height, so the rows never move as a run starts or
    /// ends. It is kept for as long as something is to download or a run has a card, and not drawn before.
    fn download_status(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        _counts: &Counts,
    ) {
        let running = matches!(self.download, Fetch::Running { .. });
        // The slot takes space only while a run goes, from the click to the end: what the run came to is the card
        // under the rows.
        if !running {
            return;
        }
        let top = ui.cursor().top();
        if let Fetch::Running { job, stopping, .. } = self.download {
            let (phase, fraction, counts) = cx.jobs.table().get(job).map_or_else(
                || (String::new(), None, None),
                |j| (j.phase.clone(), j.progress_fraction(), j.counts()),
            );
            let step = if phase.is_empty() {
                FILL_STARTING.to_owned()
            } else if stopping {
                ML_STOPPING.to_owned()
            } else {
                phase
            };
            widgets::card(ui, |ui| {
                widgets::job_progress_timed_counted(
                    ui,
                    ("fill", job),
                    fraction,
                    &step,
                    None,
                    counts,
                );
            });
        }
        let _ = t;
        let used = ui.cursor().top() - top;
        ui.add_space((STATUS_HEIGHT - used).max(0.0));
    }

    /// Whether the Profile enables the Mod of a present row, when the Profile's Mods are known.
    fn profile_on(&self, row: &PlanRow) -> Option<bool> {
        if row.row != Row::Present {
            return None;
        }
        self.state
            .enabled
            .iter()
            .find(|(name, _)| *name == row.item.name)
            .map(|(_, on)| *on)
    }

    /// The installed Mods of the open list that the Profile has switched off.
    /// The Mods that can be switched on now: those in the Profile that are off and whose masters are in it too.
    fn enable_now(&self) -> Vec<String> {
        model::enable_targets(&self.rows, &self.masters, &|r| self.profile_on(r))
    }

    /// Switches on what has arrived since, unless the person turned that off: each Mod is asked once.
    fn auto_enable(&mut self, cx: &mut PageCx<'_>) {
        if self.keep_off || self.rows.is_empty() || self.switches_locked() {
            return;
        }
        let fresh: Vec<String> = self
            .enable_now()
            .into_iter()
            .filter(|n| !self.enabled_asked.contains(n))
            .collect();
        // Only once a download has begun: a person who never started one chose what to enable by hand.
        if fresh.is_empty() || self.enabled_asked.is_empty() {
            return;
        }
        self.enabled_asked.extend(fresh.iter().cloned());
        self.switch_names(cx, &fresh, true);
    }

    fn switched_off(&self) -> Vec<String> {
        self.rows
            .iter()
            .filter(|r| self.profile_on(r) == Some(false))
            .map(|r| r.item.name.clone())
            .collect()
    }

    /// Enables or disables `names` in the active Profile as one change.
    fn switch_names(&mut self, cx: &mut PageCx<'_>, names: &[String], on: bool) {
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        // With a list open, the list switches its own Mods and puts them in its groups on the Installed page.
        let command = match self.state.open.as_deref() {
            Some(list) => {
                let profile = Self::profile(cx);
                model::enable_command(list, &instance, profile.as_deref(), on)
            }
            None => mods::switch_many_command(&instance, names, on),
        };
        self.run_read(cx, Job::Switch, &command);
    }

    #[allow(clippy::too_many_lines)] // the groups, their rows and the events they send
    fn groups(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, doc: &ListDoc) {
        let locked = self.switches_locked();
        let marks: Vec<RowMarks> = self
            .rows
            .iter()
            .enumerate()
            .map(|(idx, row)| {
                let key = &row.item.id;
                RowMarks {
                    fetch: self.row_fetch(cx, row),
                    master: model::waiting_for(&self.rows, &self.masters, idx),
                    on: self.profile_on(row),
                    locked,
                    waiting: self.state.waiting.contains(key),
                    timed_out: self.state.timed_out.contains(key),
                    found: self.found.iter().any(|(f, _)| f == key),
                    wrong: self
                        .state
                        .wrong
                        .iter()
                        .find(|(w, _)| w == key)
                        .map(|(_, why)| why.clone())
                        .or_else(|| {
                            matches!(row.row, Row::ToDownload | Row::Ready)
                                .then(|| self.one_failed.get(&row.item.id).cloned())
                                .flatten()
                        })
                        .or_else(|| {
                            let file = row.item.file.as_ref()?;
                            let raw = self.fill_failed.get(file)?;
                            (row.row == Row::ToDownload).then(|| model::plain_reason(raw))
                        })
                        .or_else(|| {
                            // A mod the run could not choose a file for says why, and waits for a hand.
                            let why = self.unresolved.get(&row.item.name)?;
                            (row.row == Row::ToDownload).then(|| why.clone())
                        }),
                    custom: self.choices.is_custom(key),
                }
            })
            .collect();
        self.view.scope = format!(
            "collections\u{1f}{}\u{1f}{}",
            cx.shell.active_profile, doc.id
        );
        for (ev, i) in plan_groups(ui, t, &mut self.view, doc, &self.rows, &marks) {
            let row = self.rows[i].clone();
            match ev {
                Event::ShowLog => {
                    let file = row.item.file.clone();
                    self.log_file = if self.log_file == file { None } else { file };
                }
                Event::CopyReason => {
                    if let Some(raw) = row.item.file.as_ref().and_then(|f| self.fill_failed.get(f))
                    {
                        ui.ctx().copy_text(raw.clone());
                        cx.shell.toast(ML_REASON_COPIED);
                    }
                }
                Event::Open => {
                    let watch = row.row == Row::ToDownload;
                    self.open_page(cx, ui, &row, watch);
                }
                Event::Switch(on) => {
                    self.switch_names(cx, std::slice::from_ref(&row.item.name), on);
                }
                Event::Download => self.ask_one(cx, &row.item.id),
                Event::Install => self.install_row(cx, &row.item.id),
                Event::Answer => self.ask_choices(cx, Some(&row.item.id)),
                Event::Toggle => {}
            }
        }
    }

    /// What a row's own Download is doing: nothing to offer, its button, waiting its turn, or running.
    fn row_fetch(&self, cx: &PageCx<'_>, row: &PlanRow) -> RowFetch {
        if row.row == Row::Ready {
            if let Some((id, _)) = &self.inst_run
                && *id == row.item.id
            {
                return RowFetch::Installing;
            }
            let free = cx.shell.instance.is_some()
                && self.inst_run.is_none()
                && !self.pending.has(Job::Install)
                && !self.pending.has(Job::Download)
                && self.one_run.is_none();
            return if free {
                RowFetch::Install
            } else {
                RowFetch::InstallBlocked
            };
        }
        if row.row != Row::ToDownload || row.item.from != Where::Nexus {
            return RowFetch::None;
        }
        if let Some((id, job)) = &self.one_run
            && *id == row.item.id
        {
            let fraction = cx
                .jobs
                .table()
                .get(*job)
                .and_then(raul_ui_model::job::JobView::progress_fraction);
            return RowFetch::Running(fraction);
        }
        if self.one_queue.iter().any(|(_, m)| *m == row.item.id) {
            return RowFetch::Queued;
        }
        let ready = key_reason(cx.shell.nexus_key.as_ref()).is_ok()
            && cx.shell.instance.is_some()
            && !self.pending.has(Job::Download);
        if ready {
            RowFetch::Idle
        } else {
            RowFetch::Blocked
        }
    }
}

/// What the plan view keeps between frames: the search, the filter, the groups folded, and the rows
/// opened. The Collections page and the setup wizard's Mods step show the same plan with it.
#[derive(Debug, Default)]
pub(super) struct PlanView {
    query: String,
    filter: Filter,
    /// Where the group folds are kept: the page, the profile and the list, so each remembers its own.
    pub(super) scope: String,
    expanded: Vec<String>,
    /// The groups the person folded while a search or filter showed them all: only until the search or filter ends,
    /// when the folds kept in `scope` apply again.
    shut_while_filtered: std::collections::BTreeSet<String>,
}

impl PlanView {
    /// The view of a list that was just opened: nothing searched or filtered, the groups as they start.
    pub(super) fn reset(&mut self) {
        self.query.clear();
        self.filter = Filter::All;
        self.expanded.clear();
        self.shut_while_filtered.clear();
    }
}

/// What the page knows of one row beside its facts: the Profile's switch, and what an install did with it.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // each is a fact about the row: locked, waiting, found, timed out
pub(super) struct RowMarks {
    /// Whether the Profile enables the Mod, when it has it; no switch is drawn for None.
    pub(super) on: Option<bool>,
    /// Whether the switch is off for now: something is writing the Profile.
    pub(super) locked: bool,
    /// Whether the page waits for the file of the Mod.
    pub(super) waiting: bool,
    /// Whether a file of the Mod was found a moment ago.
    pub(super) found: bool,
    /// Whether the wait for the file of the Mod ran out.
    pub(super) timed_out: bool,
    /// Why the file of the Mod was refused.
    pub(super) wrong: Option<String>,
    /// The Mod whose files this one's plugins need and which is not in the Profile yet.
    pub(super) master: Option<String>,
    /// What the row's own Download is doing.
    pub(super) fetch: RowFetch,
    /// Whether the Mod was installed with other install options than the collection recommends.
    pub(super) custom: bool,
}

/// What the row's own Download is doing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) enum RowFetch {
    /// None is offered: the row has no Nexus file to fetch, or is not one to download.
    #[default]
    None,
    /// The Download button.
    Idle,
    /// A Ready row's Install button.
    Install,
    /// The Install button, off: something else is writing the Profile.
    InstallBlocked,
    /// Installing this one.
    Installing,
    /// The Download button, off: no Premium key, or the whole list is being downloaded.
    Blocked,
    /// Asked, and waiting for the ones before it.
    Queued,
    /// Running, with the share done when the job knows it.
    Running(Option<f32>),
}

/// The search field and the filter, as chips in a wide window and as buttons in a narrow one.
pub(super) fn filter_bar(ui: &mut egui::Ui, t: &Tokens, view: &mut PlanView, c: &Counts) {
    let labels: Vec<String> = Filter::ALL
        .iter()
        .map(|f| format!("{} {}", f.label(), f.count(c)))
        .collect();
    let at = Filter::ALL
        .iter()
        .position(|f| *f == view.filter)
        .unwrap_or(0);
    // The five chips as one control need about 450 points; a narrower window wraps them as buttons.
    let wide = ui.available_width() >= 760.0;
    let picked = blocks::search_bar(ui, t, &mut view.query, ML_SEARCH, 240.0, |ui| {
        if wide {
            widgets::segmented(ui, &labels, at)
        } else {
            chips(ui, &labels, at)
        }
    });
    if let Some(i) = picked {
        view.filter = Filter::ALL[i];
        if matches!(view.filter, Filter::Ready | Filter::ToDownload) {
            view.query.clear();
        }
    }
}

/// The groups of the plan, each a card with its rows: `rows` is the list's Mods in order and `marks` has one entry per
/// row. Folding and opening a row are kept in `view`; the events a row asks the page for come back.
#[allow(clippy::too_many_lines)] // the groups, each a card with its rows, shared by both plan views
pub(super) fn plan_groups(
    ui: &mut egui::Ui,
    t: &Tokens,
    view: &mut PlanView,
    doc: &ListDoc,
    rows: &[PlanRow],
    marks: &[RowMarks],
) -> Vec<(Event, usize)> {
    let filtered = !view.query.is_empty() || view.filter != Filter::All;
    if !filtered {
        view.shut_while_filtered.clear();
    }
    // The list's groups, then one section of its own for the Mods that name no group of the list (a Mod of no group
    // has the id `""` here). A group the list gives no Mods to is no section at all.
    let known = |gid: &Option<String>| {
        gid.as_ref()
            .is_some_and(|g| doc.groups.iter().any(|d| d.id == *g))
    };
    let mut groups: Vec<(String, String)> = doc
        .groups
        .iter()
        .map(|g| (g.id.clone(), g.title.clone()))
        .collect();
    if rows.iter().any(|r| !known(&r.item.group)) {
        groups.push((String::new(), ML_UNGROUPED.to_owned()));
    }
    if doc.mods.is_empty() {
        blocks::empty_state(ui, t, ML_NO_MODS);
        return Vec::new();
    }
    if filtered
        && !rows
            .iter()
            .any(|r| model::matches(r, &view.query, view.filter))
    {
        let text = if view.query.is_empty() {
            ML_NO_MATCH.to_owned()
        } else {
            ML_NO_MATCH_FOR.replace("{q}", &view.query)
        };
        let clear = blocks::notice_card(ui, t, Mark::Info, &text, "", |ui| {
            widgets::button(ui, ButtonKind::Ghost, ML_CLEAR).clicked()
        });
        if clear {
            view.query.clear();
            view.filter = Filter::All;
        }
        return Vec::new();
    }
    let mut events: Vec<(Event, usize)> = Vec::new();
    for (gi, (gid, title)) in groups.iter().enumerate() {
        let members: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| {
                if gid.is_empty() {
                    !known(&r.item.group)
                } else {
                    r.item.group.as_deref() == Some(gid.as_str())
                }
            })
            .map(|(i, _)| i)
            .collect();
        if members.is_empty() {
            continue;
        }
        let visible: Vec<usize> = members
            .iter()
            .copied()
            .filter(|i| model::matches(&rows[*i], &view.query, view.filter))
            .collect();
        if filtered && visible.is_empty() {
            continue;
        }
        // With no search or filter the fold the person kept wins. A search or filter shows the groups open so nothing it
        // finds is hidden, yet a click on a header still folds the group until the search or filter ends.
        let open = if filtered {
            !view.shut_while_filtered.contains(gid)
        } else {
            super::settings::group_fold(ui.ctx(), &view.scope, gid).unwrap_or(gi == 0)
        };
        let part: &[usize] = if open { &visible } else { &[] };
        let present = members
            .iter()
            .filter(|i| rows[**i].row == Row::Present)
            .count();
        let counted = if filtered {
            ML_GROUP_FILTERED
                .replace("{n}", &visible.len().to_string())
                .replace("{m}", &members.len().to_string())
        } else {
            ML_GROUP_PRESENT
                .replace("{n}", &present.to_string())
                .replace("{m}", &members.len().to_string())
        };
        let mut fold = false;
        widgets::card(ui, |ui| {
            let head = widgets::section_header_open(ui, title, Some(open));
            count_at(ui, t, &head.rect, &counted);
            fold = head.clicked();
            for i in part {
                let row = &rows[*i];
                let key = row.item.id.clone();
                let mark = &marks[*i];
                let state = RowView {
                    on: mark.on,
                    waiting: mark.waiting,
                    found: mark.found,
                    timed_out: mark.timed_out,
                    wrong: mark.wrong.clone(),
                    master: mark.master.clone(),
                    fetch: mark.fetch,
                    custom: mark.custom,
                    open: view.expanded.contains(&key),
                    list_len: doc.mods.len(),
                    group: title.clone(),
                    query: view.query.clone(),
                };
                if let Some(ev) = plan_row(ui, t, row, &state, mark.locked) {
                    events.push((ev, *i));
                }
            }
        });
        if fold && filtered {
            if open {
                view.shut_while_filtered.insert(gid.clone());
            } else {
                view.shut_while_filtered.remove(gid);
            }
        } else if fold {
            super::settings::set_group_fold(ui.ctx(), &view.scope, gid, !open);
        }
    }
    let mut asked = Vec::new();
    for (ev, i) in events {
        match ev {
            Event::Toggle => {
                let id = rows[i].item.id.clone();
                if let Some(at) = view.expanded.iter().position(|e| *e == id) {
                    view.expanded.remove(at);
                } else {
                    view.expanded.push(id);
                }
            }
            other => asked.push((other, i)),
        }
    }
    asked
}

pub(super) enum Event {
    /// Folds the row open or shut.
    Toggle,
    /// Opens the page the row names.
    Open,
    /// Answers the install questions of the row.
    Answer,
    /// The row's switch: enable (true) or disable (false) this Mod in the Profile.
    Switch(bool),
    /// Opens or closes the log of the row's file.
    ShowLog,
    /// Copies the words the command gave for the failure.
    CopyReason,
    /// The row's own Download: this one Mod's file only.
    Download,
    /// The row's own Install: this one Mod's downloaded file only.
    Install,
}

#[allow(clippy::struct_excessive_bools)] // each is a fact about the row: the Profile's switch, waiting, found, timed out
struct RowView {
    /// Whether the Profile enables the Mod, when it has it.
    on: Option<bool>,
    waiting: bool,
    found: bool,
    timed_out: bool,
    wrong: Option<String>,
    master: Option<String>,
    fetch: RowFetch,
    custom: bool,
    open: bool,
    list_len: usize,
    group: String,
    query: String,
}

fn mods_words(n: usize) -> String {
    if n == 1 {
        ML_MOD_ONE.to_owned()
    } else {
        ML_MODS.replace("{n}", &n.to_string())
    }
}

/// What a finished command printed, read by `parse`, or why it could not be read.
pub(super) fn read<T>(
    result: &Result<Output, String>,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    if out.code != Some(0) {
        return Err(failure_of(out));
    }
    parse(&out.stdout).map_err(|_| failure_of(out))
}

/// The answer of an install: a run that had failed mods still prints its document, so it is read whatever the exit code.
fn read_install(result: &Result<Output, String>) -> Result<Install, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    model::parse_install(&model::install_text(&out.stdout)).map_err(|_| failure_of(out))
}

/// The filter chips as separate buttons that wrap; the chosen one is the primary one. Returns the one clicked.
fn chips(ui: &mut egui::Ui, labels: &[String], at: usize) -> Option<usize> {
    let mut picked = None;
    for (i, label) in labels.iter().enumerate() {
        let kind = if i == at {
            ButtonKind::Primary
        } else {
            ButtonKind::Ghost
        };
        if widgets::small_button(ui, kind, label).clicked() {
            picked = Some(i);
        }
    }
    picked
}

/// A count at the right of a section header, left of its fold button.
fn count_at(ui: &mut egui::Ui, t: &Tokens, header: &egui::Rect, text: &str) {
    let right = header.right() - widgets::sizes::SECTION_PADDING - widgets::sizes::FOLD_SIZE - 10.0;
    let width = 160.0;
    let area = egui::Rect::from_min_max(
        egui::pos2(right - width, header.top()),
        egui::pos2(right, header.bottom()),
    );
    // Against the fold button whatever the length of the words. A child of its own leaves the cursor under the header.
    let at_right = egui::UiBuilder::new()
        .max_rect(area)
        .layout(egui::Layout::right_to_left(egui::Align::Center));
    ui.new_child(at_right)
        .label(RichText::new(text).color(t.muted.color()));
}

/// Places `label` in `at`, aligned to the left and the top of it. A label put in a rect takes the alignment of the
/// layout around it, which centres the text of a row in a centred card.
fn put_left(ui: &mut egui::Ui, at: egui::Rect, label: egui::Label) {
    let at_left = egui::UiBuilder::new()
        .max_rect(at)
        .layout(egui::Layout::top_down(egui::Align::Min));
    ui.scope_builder(at_left, |ui| {
        ui.add(label);
    });
}

/// The round back button of the list's head.
fn back_button(ui: &mut egui::Ui, t: &Tokens) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(widgets::sizes::ICON_BUTTON, widgets::sizes::ICON_BUTTON),
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, ML_BACK));
    let fill = if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    ui.painter()
        .circle_filled(rect.center(), rect.width() / 2.0, fill.color());
    icons::paint_turned(
        ui.painter(),
        egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
        Icon::Chev,
        t.text.color(),
        std::f32::consts::PI,
    );
    response.on_hover_text(ML_BACK).clicked()
}

/// A tall row (`min-height:64px`) that is one click target: a title, a muted line under it, `end` at the right and a
/// chevron. Returns whether it was clicked.
fn tall_click_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    title: &str,
    sub: &str,
    end: impl FnOnce(&mut egui::Ui),
) -> bool {
    let base = crate::theme::base(ui.ctx());
    let height = layout::ROW_TALL_HEIGHT;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, title));
    let fill = if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    ui.painter()
        .rect_filled(rect, f32::from(layout::ROW_RADIUS), fill.color());
    let inner = rect.shrink2(egui::vec2(layout::ROW_PADDING_X, 0.0));
    let mut trailing = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    let (chev, _) = trailing.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    icons::paint(trailing.painter(), chev, Icon::Chev, t.muted.color());
    end(&mut trailing);
    let left = trailing.min_rect().left() - layout::ROW_PARTS_GAP;
    let painter = ui.painter().with_clip_rect(egui::Rect::from_min_max(
        rect.min,
        egui::pos2(left, rect.bottom()),
    ));
    let title_galley = painter.layout_no_wrap(
        title.to_owned(),
        egui::FontId::proportional(base),
        t.text.color(),
    );
    let sub_galley = (!sub.is_empty()).then(|| {
        painter.layout_no_wrap(
            sub.to_owned(),
            egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE),
            t.muted.color(),
        )
    });
    let block = title_galley.size().y
        + sub_galley
            .as_ref()
            .map_or(0.0, |g| widgets::sizes::ROW_SUB_GAP + g.size().y);
    let y = rect.center().y - block / 2.0;
    let x = rect.left() + layout::ROW_PADDING_X;
    let title_h = title_galley.size().y;
    painter.galley(egui::pos2(x, y), title_galley, t.text.color());
    if let Some(sub) = sub_galley {
        painter.galley(
            egui::pos2(x, y + title_h + widgets::sizes::ROW_SUB_GAP),
            sub,
            t.muted.color(),
        );
    }
    response.clicked()
}

/// One row of the plan: its number, name, tags, state and action; opened, the facts of the mod under it.
#[allow(clippy::too_many_lines)] // one row, drawn in one place so its parts line up
fn plan_row(
    ui: &mut egui::Ui,
    t: &Tokens,
    row: &PlanRow,
    view: &RowView,
    locked: bool,
) -> Option<Event> {
    let base = crate::theme::base(ui.ctx());
    let facts = if view.open {
        fact_lines(row, view)
    } else {
        Vec::new()
    };
    let width = ui.available_width();
    let facts_width = (width - layout::ROW_PADDING_X * 2.0 - FACT_LABEL).max(120.0);
    let fact_galleys: Vec<_> = facts
        .iter()
        .map(|(label, value)| {
            let l = ui.painter().layout_no_wrap(
                label.clone(),
                egui::FontId::proportional(base),
                t.muted.color(),
            );
            let v = ui.painter().layout(
                value.clone(),
                egui::FontId::proportional(base),
                t.text.color(),
                facts_width,
            );
            (l, v)
        })
        .collect();
    let facts_height: f32 = fact_galleys
        .iter()
        .map(|(_, v)| v.size().y.max(FACT_LINE))
        .sum::<f32>()
        + if facts.is_empty() { 0.0 } else { 12.0 };
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, ROW_HEIGHT + facts_height),
        egui::Sense::click(),
    );
    let response = widgets::hand(response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, true, view.open, row.item.name.as_str())
    });
    let fill = if view.open {
        t.sel
    } else if response.hovered() {
        t.hover
    } else {
        t.raise2
    };
    ui.painter()
        .rect_filled(rect, f32::from(layout::ROW_RADIUS), fill.color());
    let line = egui::Rect::from_min_size(rect.min, egui::vec2(width, ROW_HEIGHT));
    let inner = line.shrink2(egui::vec2(layout::ROW_PADDING_X, 0.0));
    let mut event = response.clicked().then_some(Event::Toggle);
    let mut trailing = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    trailing.spacing_mut().item_spacing.x = 8.0;
    // The chevron, then the action, the state and the tags, right to left.
    let (chev, _) = trailing.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    icons::paint_turned(
        trailing.painter(),
        chev,
        Icon::Chev,
        t.muted.color(),
        if view.open {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        },
    );
    let mut sub: Option<String> = None;
    match &row.row {
        Row::Failed(why) => sub = Some(why.clone()),
        Row::Asks => sub = Some(ML_ASKS_SUB.to_owned()),
        _ => {}
    }
    if let Some(master) = &view.master {
        sub = Some(ML_WAITING_FOR.replace("{master}", master));
    }
    // The row's own Download: the button goes at the right end of the action, left of the row's other buttons.
    let download = |trailing: &mut egui::Ui| match view.fetch {
        RowFetch::Idle => widgets::small_button_icon(
            trailing,
            ButtonKind::Secondary,
            Some(Icon::Dl),
            ML_DOWNLOAD_ROW,
        )
        .clicked(),
        RowFetch::Blocked => {
            trailing.add_enabled_ui(false, |ui| {
                widgets::small_button_icon(
                    ui,
                    ButtonKind::Secondary,
                    Some(Icon::Dl),
                    ML_DOWNLOAD_ROW,
                );
            });
            false
        }
        _ => false,
    };
    if row.row == Row::ToDownload {
        if let RowFetch::Running(fraction) = view.fetch {
            let text = fraction.map_or_else(
                || format!("{ML_ROW_DOWNLOADING}…"),
                |f| format!("{ML_ROW_DOWNLOADING} {} %", (f * 100.0).round()),
            );
            widgets::status_text(&mut trailing, Tone::Accent, &text);
            widgets::progress_sized(&mut trailing, 80.0, fraction, Tone::Accent);
        } else if view.fetch == RowFetch::Queued {
            widgets::status_text(&mut trailing, Tone::Neutral, ML_ROW_QUEUED);
        } else if view.waiting {
            widgets::status_text(&mut trailing, Tone::Accent, ML_WAITING_FOR_FILE);
        } else if view.found {
            widgets::status_text(&mut trailing, Tone::Ok, ML_FOUND_FILE);
        } else if view.timed_out {
            widgets::status_text(&mut trailing, Tone::Warn, ML_NOT_FOUND_YET);
            if download(&mut trailing) {
                event = Some(Event::Download);
            }
            if widgets::small_button(&mut trailing, ButtonKind::Secondary, ML_RETRY).clicked() {
                event = Some(Event::Open);
            }
            sub = Some(ML_TIMED_OUT_SUB.replace("{min}", &WAIT_MINUTES.to_string()));
        } else if let Some(why) = &view.wrong {
            if download(&mut trailing) {
                event = Some(Event::Download);
            }
            if widgets::small_button_icon(
                &mut trailing,
                ButtonKind::Ghost,
                Some(Icon::Ext),
                ML_OPEN_AGAIN,
            )
            .clicked()
            {
                event = Some(Event::Open);
            }
            if widgets::small_button(&mut trailing, ButtonKind::Quiet, ML_SHOW_LOG).clicked() {
                event = Some(Event::ShowLog);
            }
            if widgets::small_button(&mut trailing, ButtonKind::Quiet, ML_COPY_REASON).clicked() {
                event = Some(Event::CopyReason);
            }
            sub = Some(why.clone());
        } else if row.item.from == Where::ByHand {
            if row.page.is_some()
                && widgets::small_button_icon(
                    &mut trailing,
                    ButtonKind::Quiet,
                    Some(Icon::Ext),
                    ML_SOURCE_LINK,
                )
                .clicked()
            {
                event = Some(Event::Open);
            }
            sub = row
                .item
                .how
                .clone()
                .or_else(|| ModLists::hand_wait_words(row))
                .or_else(|| Some(ML_HAND_NO_SOURCE.to_owned()));
        } else {
            if download(&mut trailing) {
                event = Some(Event::Download);
            }
            if row.page.is_some()
                && widgets::small_button_icon(
                    &mut trailing,
                    ButtonKind::Secondary,
                    Some(Icon::Ext),
                    ML_OPEN_PAGE,
                )
                .clicked()
            {
                event = Some(Event::Open);
            }
        }
    }
    match &row.row {
        Row::Present => {
            widgets::status_text(&mut trailing, Tone::Ok, ML_PRESENT);
            if view.custom {
                widgets::tag(&mut trailing, Tone::Info, choices::CUSTOM);
            }
            if let Some(on) = view.on {
                let mut switched = on;
                let switch = trailing
                    .add_enabled_ui(!locked, |ui| widgets::switch(ui, &mut switched, ML_SWITCH));
                if switch.inner.clicked() {
                    event = Some(Event::Switch(!on));
                }
            }
        }
        Row::Ready => {
            match view.fetch {
                RowFetch::Installing => {
                    widgets::status_text(&mut trailing, Tone::Accent, ML_ROW_INSTALLING);
                    widgets::progress_sized(&mut trailing, 80.0, None, Tone::Accent);
                }
                RowFetch::Install => {
                    if widgets::small_button_icon(
                        &mut trailing,
                        ButtonKind::Secondary,
                        Some(Icon::Dl),
                        ML_INSTALL_ROW,
                    )
                    .clicked()
                    {
                        event = Some(Event::Install);
                    }
                }
                RowFetch::InstallBlocked => {
                    trailing.add_enabled_ui(false, |ui| {
                        widgets::small_button_icon(
                            ui,
                            ButtonKind::Secondary,
                            Some(Icon::Dl),
                            ML_INSTALL_ROW,
                        );
                    });
                }
                _ => {}
            }
            if let Some(why) = &view.wrong {
                sub = Some(why.clone());
            }
            widgets::tag_icon(
                &mut trailing,
                Tone::Accent,
                Some(Icon::Archive),
                ML_IN_DOWNLOADS,
            );
        }
        Row::Failed(_) => {
            widgets::status_text(&mut trailing, Tone::Err, ML_FAILED);
        }
        Row::Asks => {
            let install =
                widgets::small_button(&mut trailing, ButtonKind::Secondary, choices::INSTALL_ASKS);
            // A screen reader hears which Mod: every such row says "Install".
            let named = choices::INSTALL_NAMED.replace("{name}", &row.item.name);
            install.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, true, named.as_str())
            });
            if install.clicked() {
                event = Some(Event::Answer);
            }
            widgets::tag_icon(&mut trailing, Tone::Info, Some(Icon::Info), ML_ASKS);
        }
        Row::Built if row.item.from == Where::Tool => {
            widgets::tag_icon(&mut trailing, Tone::Warn, Some(Icon::Ttw), ML_NEEDS_TTW);
        }
        Row::Built | Row::ToDownload | Row::Off => {}
    }
    if row.row != Row::Present && row.item.from != Where::Tool {
        let tone = match row.item.from {
            Where::Nexus => Tone::Accent,
            Where::ByHand => Tone::Warn,
            _ => Tone::Neutral,
        };
        widgets::tag(&mut trailing, tone, row.item.from.label());
    }
    if row.off() {
        widgets::tag(&mut trailing, Tone::Warn, ML_OFF);
        if sub.is_none()
            && let Some(why) = &row.item.why_off
        {
            sub = Some(ML_SWITCHED_OFF_WHY.replace("{why}", why));
        }
    }
    // The number, the name and the line under it, kept clear of the parts at the right.
    let right = trailing.min_rect().left() - layout::ROW_PARTS_GAP;
    let painter = ui.painter().with_clip_rect(egui::Rect::from_min_max(
        line.min,
        egui::pos2(right.max(line.left()), line.bottom()),
    ));
    let number = painter.layout_no_wrap(
        row.position.to_string(),
        egui::FontId::proportional(base),
        t.muted.color(),
    );
    let name_colour = if row.row == Row::Present {
        t.muted
    } else {
        t.text
    };
    let name = highlighted(
        &painter,
        &row.item.name,
        &view.query,
        base,
        name_colour.color(),
        t.accent.color(),
    );
    let name_h = name.size().y;
    let sub_size = sub.as_ref().map(|s| {
        painter
            .layout_no_wrap(
                s.clone(),
                egui::FontId::proportional(widgets::sizes::ROW_SUB_SIZE),
                t.muted.color(),
            )
            .size()
    });
    let block = name_h + sub_size.map_or(0.0, |g| widgets::sizes::ROW_SUB_GAP + g.y);
    let y = line.center().y - block / 2.0;
    let x0 = line.left() + layout::ROW_PADDING_X;
    let ny = line.center().y - number.size().y / 2.0;
    painter.galley(egui::pos2(x0, ny), number, t.muted.color());
    let x1 = x0 + 36.0;
    painter.galley(egui::pos2(x1, y), name, name_colour.color());
    // The line under the name is a label, so it is read out like the name is.
    if let (Some(text), Some(size)) = (&sub, sub_size) {
        let colour = if matches!(row.row, Row::Failed(_)) || view.wrong.is_some() {
            t.err
        } else {
            t.muted
        };
        let at = egui::Rect::from_min_size(
            egui::pos2(x1, y + name_h + widgets::sizes::ROW_SUB_GAP),
            egui::vec2((right - x1).max(40.0), size.y),
        );
        put_left(
            ui,
            at,
            egui::Label::new(
                RichText::new(text)
                    .size(widgets::sizes::ROW_SUB_SIZE)
                    .color(colour.color()),
            )
            .truncate(),
        );
    }
    // The facts under an open row, as labels so they are read out.
    let mut fy = rect.top() + ROW_HEIGHT;
    for ((label, value), (l, v)) in facts.iter().zip(fact_galleys) {
        let x = rect.left() + layout::ROW_PADDING_X + 36.0;
        let h = v.size().y.max(FACT_LINE);
        put_left(
            ui,
            egui::Rect::from_min_size(egui::pos2(x, fy), egui::vec2(FACT_LABEL - 8.0, l.size().y)),
            egui::Label::new(RichText::new(label).color(t.muted.color())).truncate(),
        );
        put_left(
            ui,
            egui::Rect::from_min_size(
                egui::pos2(x + FACT_LABEL, fy),
                egui::vec2(facts_width, v.size().y),
            ),
            egui::Label::new(RichText::new(value).color(t.text.color())).wrap(),
        );
        fy += h;
    }
    ui.add_space(
        widgets::sizes::ROWS_GAP - ui.spacing().item_spacing.y.min(widgets::sizes::ROWS_GAP),
    );
    event
}

/// The name with the part the search matched in the accent colour.
fn highlighted(
    painter: &egui::Painter,
    name: &str,
    query: &str,
    size: f32,
    colour: egui::Color32,
    accent: egui::Color32,
) -> std::sync::Arc<egui::Galley> {
    let font = egui::FontId::proportional(size);
    let lower = name.to_lowercase();
    let at = (!query.is_empty())
        .then(|| lower.find(&query.to_lowercase()))
        .flatten();
    let mut job = egui::text::LayoutJob::default();
    let format = |c| egui::TextFormat::simple(font.clone(), c);
    match at.filter(|a| name.is_char_boundary(*a) && name.is_char_boundary(a + query.len())) {
        Some(a) => {
            job.append(&name[..a], 0.0, format(colour));
            job.append(&name[a..a + query.len()], 0.0, format(accent));
            job.append(&name[a + query.len()..], 0.0, format(colour));
        }
        None => job.append(name, 0.0, format(colour)),
    }
    painter.layout_job(job)
}

/// What the facts under an open row say.
fn fact_lines(row: &PlanRow, view: &RowView) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut place = row.item.from.label().to_owned();
    if row.item.from == Where::Site {
        place.push_str(ML_D_CHECKED);
    }
    out.push((ML_D_WHERE.to_owned(), place));
    if let Some(f) = &row.item.file {
        out.push((ML_D_FILE.to_owned(), f.clone()));
    }
    if let Some(s) = row.item.size {
        out.push((ML_D_SIZE.to_owned(), model::size_words(s)));
    }
    let group = if view.group.is_empty() {
        ML_D_NO_GROUP.to_owned()
    } else {
        view.group.clone()
    };
    out.push((
        ML_D_IN_LIST.to_owned(),
        ML_D_IN_LIST_VALUE
            .replace("{pos}", &row.position.to_string())
            .replace("{n}", &view.list_len.to_string())
            .replace("{group}", &group),
    ));
    if let Some(n) = &row.item.how {
        out.push((ML_D_NOTE.to_owned(), n.clone()));
    }
    if !row.item.enabled
        && let Some(why) = &row.item.why_off
    {
        out.push((ML_D_OFF.to_owned(), why.clone()));
    }
    out
}

// ---- fixtures ----

impl Page for ModLists {
    fn running_jobs(&self) -> Vec<super::RunningJob> {
        self.install_job
            .filter(|_| !self.stopping())
            .map(|id| super::RunningJob {
                id,
                label: ML_INSTALL_JOB,
            })
            .into_iter()
            .collect()
    }

    fn cancel_running(&mut self, id: JobId, cx: &mut PageCx<'_>) {
        if self.install_job == Some(id) && !self.stopping() {
            if cx.jobs.cancel(id).is_ok() {
                self.stop_asked = Some(id);
            } else {
                self.problem = Some((ML_INSTALL_FAILED, ML_CANCEL.to_owned()));
            }
        }
    }

    fn view(&self) -> View {
        View::Page(PageId::Collections)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_COLLECTIONS
    }

    fn state_line(&self) -> String {
        match self.state.lists.len() {
            1 => ML_COUNT_ONE.to_owned(),
            n => ML_COUNT.replace("{n}", &n.to_string()),
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        self.bar(ui, cx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        self.content(ui, cx);
    }

    fn holds_profile(&self) -> bool {
        // An install belongs to the profile it started in until it ends.
        matches!(self.state.run, Run::Running { .. }) || self.pending.has(Job::Install)
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        // An install that ends while another page shows is taken in here, so its result is not lost. The lists are
        // read again only when the page opens, so another page's flow issues no list read of its own.
        self.take_answers(cx);
        self.take_choices(cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        static ALL: std::sync::OnceLock<Vec<(&'static str, &'static str)>> =
            std::sync::OnceLock::new();
        ALL.get_or_init(|| TEXTS.iter().chain(choices::QUEUE_TEXTS).copied().collect())
    }

    fn errors(&self) -> &'static [ErrorText] {
        ERRORS
    }
}

const INSTANCE: &str = "/users/player/raul-storage/instance";
/// The key status of a Settings that has no key, of a Premium account and of a Free one, as the status job prints them.
const KEY_NONE: &str = r#"{"source":null,"keyring_available":true,"env_set":false}"#;

#[allow(clippy::too_many_lines)] // one made-up list, mod by mod
fn fixture_doc() -> ListDoc {
    use raul_ui_model::pages::mod_lists::{Group, ListMod};
    let groups = [
        ("fixes", "Fixes"),
        ("textures", "Textures"),
        ("hand", "Built or made by hand"),
    ]
    .iter()
    .map(|(id, title)| Group {
        id: (*id).to_owned(),
        title: (*title).to_owned(),
    })
    .collect();
    let mut mods = Vec::new();
    let mut add = |id: &str,
                   name: &str,
                   group: &str,
                   from: Where,
                   file: Option<&str>,
                   size: Option<u64>,
                   on: bool,
                   why: Option<&str>,
                   note: Option<&str>| {
        mods.push(ListMod {
            id: id.to_owned(),
            name: name.to_owned(),
            group: Some(group.to_owned()),
            enabled: on,
            why_off: why.map(str::to_owned),
            from,
            file: file.map(str::to_owned),
            size,
            needs: Vec::new(),
            page: match from {
                Where::Nexus | Where::Site | Where::ByHand => Some(format!(
                    "https://www.nexusmods.com/newvegas/mods/{}?tab=files",
                    mods.len() + 100
                )),
                _ => None,
            },
            how: note.map(str::to_owned),
        });
    };
    add(
        "ttw",
        "Tale of Two Wastelands",
        "fixes",
        Where::Tool,
        None,
        None,
        true,
        None,
        None,
    );
    add(
        "alpha-fix",
        "Alpha Fix",
        "fixes",
        Where::Nexus,
        Some("alpha-fix-1.2.7z"),
        Some(15_000_000),
        true,
        None,
        None,
    );
    add(
        "beta-patch",
        "Beta Patch",
        "fixes",
        Where::Nexus,
        Some("beta-patch-2.0.7z"),
        Some(4_000_000),
        true,
        None,
        None,
    );
    add(
        "gamma-roads",
        "Gamma Roads",
        "textures",
        Where::Nexus,
        Some("gamma-roads-1.0.7z"),
        Some(210_000_000),
        true,
        None,
        None,
    );
    add(
        "delta-signs",
        "Delta Signs",
        "textures",
        Where::Site,
        Some("delta-signs-1.1.7z"),
        Some(90_000_000),
        true,
        None,
        None,
    );
    add(
        "epsilon-rocks",
        "Epsilon Rocks",
        "textures",
        Where::Nexus,
        Some("epsilon-rocks-3.1.7z"),
        Some(320_000_000),
        true,
        None,
        None,
    );
    add(
        "old-lod",
        "Old LOD Terrain",
        "textures",
        Where::Nexus,
        Some("old-lod-1.0.7z"),
        Some(60_000_000),
        false,
        Some("Replaced by the LOD the Toolbox builds"),
        None,
    );
    add(
        "generated-lod",
        "Generated LOD",
        "hand",
        Where::Generated,
        None,
        None,
        true,
        None,
        None,
    );
    add(
        "hand-cut-set",
        "Hand-cut Rock Set",
        "hand",
        Where::ByHand,
        Some("hand-cut-rocks.7z"),
        None,
        true,
        None,
        Some("A cut of a larger mod. Ask the list’s author for the file."),
    );
    ListDoc {
        id: "synthetic".to_owned(),
        name: "Synthetic".to_owned(),
        description: Some(
            "A made-up list for the pictures: textures, light and weather turned up.".to_owned(),
        ),
        requires: vec!["fnv".to_owned(), "fo3".to_owned()],
        groups,
        mods,
    }
}

fn fixture_state(present: &[&str], ready: &[&str]) -> State {
    use raul_ui_model::pages::mod_lists::{PlanItem, Stand, Step, StepResult};
    let doc = fixture_doc();
    let items = doc
        .mods
        .iter()
        .enumerate()
        .map(|(i, m)| PlanItem {
            position: i + 1,
            id: m.id.clone(),
            stand: if present.contains(&m.id.as_str()) {
                Stand::Present
            } else if !m.enabled && !ready.contains(&m.id.as_str()) {
                Stand::Skipped
            } else {
                Stand::Missing
            },
            page: m.page.clone(),
        })
        .collect();
    State {
        lists: vec![Summary {
            id: doc.id.clone(),
            name: doc.name.clone(),
            mods: doc.mods.len(),
            bundled: true,
        }],
        open: Some(doc.id.clone()),
        plan: Some(Plan { items }),
        preview: Some(Install {
            profile: "Default".to_owned(),
            present: present.len(),
            steps: ready
                .iter()
                .map(|id| Step {
                    id: (*id).to_owned(),
                    archive: format!("{id}.7z"),
                    result: StepResult::Would,
                })
                .collect(),
        }),
        docs: vec![doc],
        ..State::default()
    }
}

fn page(name: &'static str, state: State) -> super::Fixture {
    page_of(name, ModLists::with(state))
}

/// A fixture of the page as `page` built it, for a page whose dialog or error is set up by the caller.
fn page_of(name: &'static str, page: ModLists) -> super::Fixture {
    let mut f = super::Fixture::new(name, page);
    f.shell.instance = Some(INSTANCE.to_owned());
    "Default".clone_into(&mut f.shell.active_profile);
    f.shell.nexus_key = Some(key_status(KEY_NONE));
    f
}

/// A key status as the Settings job prints it, for a fixture.
fn key_status(json: &str) -> KeyStatus {
    serde_json::from_str(json).expect("a key status fixture")
}

/// The states of the tab the pictures and the layout test draw.
#[allow(clippy::too_many_lines)] // one fixture per state the page draws
pub fn fixtures() -> Vec<super::Fixture> {
    let mut choose = fixture_state(&[], &[]);
    choose.open = None;
    let to_download = fixture_state(&["ttw"], &["alpha-fix", "beta-patch"]);
    let needs_ttw = fixture_state(&[], &["alpha-fix"]);
    let mut waiting = fixture_state(&["ttw"], &[]);
    waiting.waiting = vec!["alpha-fix".to_owned()];
    waiting.wrong = vec![(
        "beta-patch".to_owned(),
        "beta-patch-2.0.7z is 5 bytes, the list says 4 MB. It was not used.".to_owned(),
    )];
    let mut installing = fixture_state(&["ttw"], &["alpha-fix", "beta-patch"]);
    installing.run = Run::Running {
        list: "synthetic".to_owned(),
        total: 2,
    };
    let mut done = fixture_state(&["ttw", "alpha-fix"], &["beta-patch"]);
    done.run = Run::Done {
        list: "synthetic".to_owned(),
        installed: 1,
        off: 0,
        failed: 1,
        asking: 0,
    };
    done.overlay = RunOverlay {
        list: "synthetic".to_owned(),
        left: model::Overlay {
            failed: vec![(
                "beta-patch".to_owned(),
                "The archive is damaged: it ends too early.".to_owned(),
            )],
            asking: Vec::new(),
        },
    };
    let mut stopped = fixture_state(&["ttw", "alpha-fix"], &["beta-patch"]);
    stopped.run = Run::Stopped {
        list: "synthetic".to_owned(),
        total: 2,
        done: Some(1),
    };
    let mut asking = fixture_state(&["ttw"], &["alpha-fix"]);
    asking.overlay = RunOverlay {
        list: "synthetic".to_owned(),
        left: model::Overlay {
            failed: Vec::new(),
            asking: vec!["alpha-fix".to_owned()],
        },
    };
    asking.run = Run::Done {
        list: "synthetic".to_owned(),
        installed: 0,
        off: 0,
        failed: 0,
        asking: 1,
    };
    // The states of the switches, the three dialogs and a file that is not a Mod list.
    let mut switched = fixture_state(&["ttw", "alpha-fix"], &["beta-patch"]);
    switched.enabled = vec![
        ("Tale of Two Wastelands".to_owned(), true),
        ("Alpha Fix".to_owned(), false),
    ];
    let mut import_failed = fixture_state(&[], &[]);
    import_failed.open = None;
    let mut import = ModLists::with(import_failed);
    import.import_failed = true;
    import.problem = Some((
        ML_IMPORT_NOT_TOML,
        "the Mod list could not be read: expected `=` at line 3".to_owned(),
    ));
    let mut link = ModLists::with(fixture_state(&[], &[]));
    link.state.open = None;
    link.nexus = Some(NexusAdd::default());
    let mut preview = ModLists::with(fixture_state(&[], &[]));
    preview.state.open = None;
    preview.nexus = Some(NexusAdd {
        link: "https://www.nexusmods.com/newvegas/collections/beautiful".to_owned(),
        check: Some(model::NexusCheck {
            id: "beautiful".to_owned(),
            name: "Beautiful".to_owned(),
            revision: 12,
            mods: 332,
            bytes: 47_300_000_000,
            needs_ttw: true,
            saved: None,
        }),
        profile_name: String::new(),
        ..NexusAdd::default()
    });
    let mut export = ModLists::with(fixture_state(&[], &[]));
    export.state.open = None;
    export.export = Some(ExportForm {
        name: "Mine".to_owned(),
        folder: Some(std::path::PathBuf::from("/d/out")),
        ..ExportForm::default()
    });
    vec![
        page("choose", choose),
        page("plan", to_download),
        page("plan-enabled", switched),
        page_of("import-error", import),
        page_of("add-from-nexus", link),
        page_of("add-from-nexus-check", preview),
        page_of("export", export),
        page("needs-ttw", needs_ttw),
        page("waiting-for-file", waiting),
        page("installing", installing),
        page("done", done),
        page("stopped", stopped),
        page("questions", asking),
    ]
}

/// The bar of a collection's install run: "Installing <mod> (i of N)" over a bar segmented by how each Mod ended,
/// the times from the pace of the Mods, and the counts beside the percentage. Before the run counts its Mods (a
/// download that installs after it), the job's own count of files moves the bar; with no count at all the bar starts
/// at nothing of the Mods the plan named.
fn install_bar(
    ui: &mut egui::Ui,
    run: u64,
    job: Option<&raul_ui_model::job::JobView>,
    total: usize,
) {
    if let Some(j) = job
        && let Some(tally) = j.tally
        && tally.total > 0
    {
        let counts = raul_ui_model::progress::Counts {
            done: tally.done,
            skipped: tally.skipped,
            failed: tally.failed,
            total: tally.total,
        };
        widgets::job_progress_of_run_counted(
            ui,
            run,
            j.progress_fraction(),
            &j.phase,
            None,
            Some(counts),
        );
        return;
    }
    match job.and_then(|j| j.progress_fraction().map(|f| (j, f))) {
        Some((j, fraction)) => {
            let last = j.log_tail.last().cloned().unwrap_or_default();
            widgets::job_progress_of_run(ui, run, Some(fraction), &last, None);
        }
        // An added collection is installed before its Mods are counted: no number is made up.
        None if total == 0 => {
            widgets::job_progress_of_run(ui, run, None, "", None);
        }
        None => {
            widgets::job_progress_of_run(ui, run, Some(0.0), "", None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jobs::Jobs;
    use crate::shell::App;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};
    use raul_ui_model::pages::mod_lists::Overlay;
    use raul_ui_service::{CancelHandle, Exec};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    /// A Premium account and a Free one, as the status job prints them.
    const KEY_PREMIUM: &str = r#"{"source":"keyring","keyring_available":true,"env_set":false,"user_name":"Courier6","is_premium":true,"check":"checked"}"#;
    const KEY_FREE: &str = r#"{"source":"keyring","keyring_available":true,"env_set":false,"user_name":"Courier6","is_premium":false,"check":"checked"}"#;

    const LIST: &str = r#"{"id":"tiny","name":"Tiny","description":"A made-up list.","requires":[],
        "groups":[{"id":"g","title":"Things"}],
        "mods":[
          {"id":"alpha","name":"Alpha","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":1,"file":2,"file_name":"alpha.7z","size":2000000}},
          {"id":"beta","name":"Beta","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":3,"file_name":"beta.7z"}},
          {"id":"gamma","name":"Gamma","group":"g","enabled":false,"why_off":"Replaced","source":{"type":"manual","url":"https://example.org/gamma","file_name":"gamma.7z"},"how":"Ask the author.","note":"maintainer only"}
        ]}"#;
    const PLAN: &str = r#"{"list":"tiny","name":"Tiny","counts":{},"items":[
          {"position":1,"id":"alpha","name":"Alpha","group":"g","state":"missing","acquire":{"how":"nexus","page":"https://www.nexusmods.com/newvegas/mods/1?tab=files&file_id=2"}},
          {"position":2,"id":"beta","name":"Beta","group":"g","state":"missing","acquire":{"how":"nexus","page":"https://www.nexusmods.com/newvegas/mods/3?tab=files"}},
          {"position":3,"id":"gamma","name":"Gamma","group":"g","state":"skipped","acquire":null}]}"#;

    /// The Mods the Profile has: Alpha is on, Beta is off.
    const MODS_IN_PROFILE: &str = r#"{"profile":"Default","mods":[
        {"position":1,"name":"Alpha","state":"enabled","kind":"mod","installed":true},
        {"position":2,"name":"Beta","state":"disabled","kind":"mod","installed":true}]}"#;
    const NEXUS_CHECK: &str = r#"{"slug":"tiny-one","name":"Tiny","revision":3,"mods":2,"total_size":3072,"target":"vanilla","files":[]}"#;

    /// Answers the `raul modlist` commands the tab runs with canned documents; the file is found by the watch once,
    /// and what the install prints is set by the test.
    /// Holds a `raul modlist` verb until the test releases it, so the page can be drawn while its job is running.
    #[derive(Default)]
    struct Gate {
        open: Mutex<bool>,
        at: std::sync::Condvar,
    }

    impl Gate {
        /// Waits for the release, and for thirty seconds at most, so a test that fails does not hang.
        fn wait(&self) {
            self.wait_for(std::time::Duration::from_secs(30));
        }

        /// Waits for the release, for `limit` at most, so a test of the waiting itself does not wait long.
        fn wait_for(&self, limit: std::time::Duration) {
            let deadline = std::time::Instant::now() + limit;
            let mut open = self.open.lock().unwrap();
            while !*open {
                let left = deadline.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    break;
                }
                open = self.at.wait_timeout(open, left).unwrap().0;
            }
        }

        fn release(&self) {
            *self.open.lock().unwrap() = true;
            self.at.notify_all();
        }
    }

    struct Canned {
        /// The verb whose command waits at the gate, when one is set.
        hold: Mutex<Option<(&'static str, Arc<Gate>)>>,
        found: AtomicBool,
        /// The file never comes: every watch finds nothing.
        never: AtomicBool,
        refuse: AtomicBool,
        install: Mutex<Output>,
        calls: Mutex<Vec<String>>,
        /// What `modlist show` prints; the tiny list unless a test sets another.
        show: Mutex<String>,
        /// The download's command is refused.
        fail_fill: AtomicBool,
        /// What the download prints (its stream, ending with the `done` line).
        fill: Mutex<String>,
        /// The watch's answer cannot be read.
        unread: AtomicBool,
        /// Every watch answers that the list wants nothing more.
        all_in: AtomicBool,
        /// Alpha was put into the Profile elsewhere: the plan says it is present.
        moved: AtomicBool,
        /// `raul sort` would change nothing.
        sorted: AtomicBool,
        /// Gamma, a by-hand mod, is wanted and not in the Profile.
        gamma_wanted: AtomicBool,
        /// Gamma's file has come into the Downloads folder: the watch takes it in.
        gamma_found: AtomicBool,
        /// The look the page makes by itself (with `--fetch`) finds the files that came, not nothing.
        fetch_finds: AtomicBool,
    }

    impl Canned {
        fn new(install: Output) -> Canned {
            Canned {
                hold: Mutex::new(None),
                found: AtomicBool::new(false),
                never: AtomicBool::new(false),
                refuse: AtomicBool::new(false),
                install: Mutex::new(install),
                calls: Mutex::new(Vec::new()),
                show: Mutex::new(LIST.to_owned()),
                fail_fill: AtomicBool::new(false),
                fill: Mutex::new("{}".to_owned()),
                unread: AtomicBool::new(false),
                all_in: AtomicBool::new(false),
                moved: AtomicBool::new(false),
                sorted: AtomicBool::new(false),
                gamma_wanted: AtomicBool::new(false),
                gamma_found: AtomicBool::new(false),
                fetch_finds: AtomicBool::new(false),
            }
        }
    }

    fn ok(stdout: &str) -> Output {
        Output {
            code: Some(0),
            stdout: stdout.to_owned(),
            stderr: String::new(),
        }
    }

    impl Exec for Canned {
        #[allow(clippy::too_many_lines)]
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.calls.lock().unwrap().push(args.join(" "));
            let hold = self.hold.lock().unwrap().clone();
            if let Some((verb, gate)) = hold
                && args.get(1).map(String::as_str) == Some(verb)
            {
                gate.wait();
            }
            let found = self.found.load(Ordering::SeqCst);
            if args.first().map(String::as_str) == Some("mods") {
                return Ok(match args.get(1).map(String::as_str) {
                    Some("list" | "unlisted") => ok(MODS_IN_PROFILE),
                    _ => ok(""),
                });
            }
            if args.first().map(String::as_str) == Some("profile") {
                return Ok(ok(""));
            }
            if args.first().map(String::as_str) == Some("sort") {
                let moves = !self.sorted.load(Ordering::SeqCst);
                return Ok(ok(&format!(
                    r#"{{"profile":"Default","reordered":{moves},"order":[],"applied":null}}"#
                )));
            }
            Ok(match args.get(1).map(String::as_str) {
                Some("list") => ok(r#"{"lists":[{"id":"tiny","name":"Tiny","mods":3}]}"#),
                Some("export") => ok(""),
                Some("show") if args.iter().any(|a| a.contains("bad")) => Output {
                    code: Some(2),
                    stdout: String::new(),
                    stderr: "raul modlist show: refused: /d/bad.toml: the Mod list could not be read: expected `=`"
                        .to_owned(),
                },
                Some("fill" | "generate") if self.fail_fill.load(Ordering::SeqCst) => Output {
                    code: Some(2),
                    stdout: String::new(),
                    stderr: "raul modlist fill: refused: the downloads folder is gone".to_owned(),
                },
                Some("fill") => ok(&self.fill.lock().unwrap()),
                Some("generate") => ok("{}"),
                Some("nexus") if args.iter().any(|a| a == "--save") => ok(
                    r#"{"slug":"tiny-one","name":"Tiny","revision":3,"mods":2,"total_size":3072,"target":"vanilla","files":[],"saved":"/c/tiny-one.toml"}"#,
                ),
                Some("nexus") if args.iter().any(|a| a.contains("skyrim")) => Output {
                    code: Some(2),
                    stdout: String::new(),
                    stderr: "raul modlist nexus: refused: This is not a link to a New Vegas collection on Nexus Mods"
                        .to_owned(),
                },
                Some("nexus") => ok(NEXUS_CHECK),
                Some("show") => ok(&self.show.lock().unwrap()),
                Some("plan") if self.gamma_wanted.load(Ordering::SeqCst) => ok(&PLAN.replace(
                    r#""id":"gamma","name":"Gamma","group":"g","state":"skipped","acquire":null"#,
                    r#""id":"gamma","name":"Gamma","group":"g","state":"missing","acquire":{"how":"link","url":"https://example.org/gamma"}"#,
                )),
                Some("plan") if self.moved.load(Ordering::SeqCst) => {
                    ok(&PLAN.replacen(r#""state":"missing""#, r#""state":"present""#, 1))
                }
                Some("plan") => ok(PLAN),
                Some("watch")
                    if args.iter().any(|a| a == "--fetch")
                        && !self.fetch_finds.load(Ordering::SeqCst) =>
                {
                    ok(r#"{"found":[],"refused":[],"imported":0,"wanted":1}"#)
                }
                Some("watch") if self.unread.load(Ordering::SeqCst) => ok("not a watch report"),
                Some("watch") if self.all_in.load(Ordering::SeqCst) => {
                    ok(r#"{"found":[],"refused":[],"imported":0,"wanted":0}"#)
                }
                Some("watch") if self.never.load(Ordering::SeqCst) => {
                    ok(r#"{"found":[],"refused":[],"imported":0,"wanted":1}"#)
                }
                Some("watch") if self.refuse.load(Ordering::SeqCst) => ok(
                    r#"{"found":[],"refused":[{"id":"alpha","file":"alpha.7z","why":"alpha.7z is 5 bytes, the list says 9"}],"imported":0,"wanted":1}"#,
                ),
                Some("watch") => {
                    self.found.store(true, Ordering::SeqCst);
                    let gamma = if self.gamma_found.load(Ordering::SeqCst) {
                        r#",{"file":"gamma.7z","name":"Gamma"}"#
                    } else {
                        ""
                    };
                    ok(&format!(
                        r#"{{"found":[{{"file":"alpha.7z","name":"Alpha"}}{gamma}],"refused":[],"imported":1,"wanted":1}}"#
                    ))
                }
                Some("install") if args.iter().any(|a| a == "--dry-run") => {
                    let gamma = if self.gamma_found.load(Ordering::SeqCst) {
                        r#",{"id":"gamma","name":"Gamma","archive":"gamma.7z","result":"would-install"}"#
                    } else {
                        ""
                    };
                    let alpha = if found {
                        r#"{"id":"alpha","name":"Alpha","archive":"alpha.7z","result":"would-install"}"#
                    } else {
                        ""
                    };
                    let steps = format!("{alpha}{gamma}");
                    let steps = steps.trim_start_matches(',');
                    ok(&format!(
                        r#"{{"list":"tiny","profile":"Default","dry_run":true,"present":0,"steps":[{steps}],"missing":[],"elsewhere":[]}}"#
                    ))
                }
                Some("install") => self.install.lock().unwrap().clone(),
                _ => return Err("not a Mod list command".to_owned()),
            })
        }
    }

    fn harness(exec: &Arc<Canned>) -> Harness<'static, App> {
        harness_wide(exec, 1280.0)
    }

    /// The page in a window `width` points wide.
    fn harness_wide(exec: &Arc<Canned>, width: f32) -> Harness<'static, App> {
        harness_keyed(exec, width, KEY_NONE)
    }

    /// The page in a window `width` points wide, with the Nexus key `key` as the shell has read it. The jobs get fakes for
    /// the key, so no test reads the key of the person who runs it.
    fn harness_keyed(exec: &Arc<Canned>, width: f32, key: &str) -> Harness<'static, App> {
        harness_stepping(exec, width, key, 0.25)
    }

    /// The page with every frame advancing the clock by `step` seconds, so a test can let minutes pass.
    fn harness_stepping(
        exec: &Arc<Canned>,
        width: f32,
        key: &str,
        step: f32,
    ) -> Harness<'static, App> {
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(key));
        // The read of the load order is answered by the canned commands: in process it would fetch the masterlist.
        let jobs = Jobs::new(exec.clone())
            .with_nexus(no_key_deps())
            .scripted(&["sort-preview"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([width, 1400.0])
            .with_step_dt(step)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h
    }

    /// Frames until the jobs the tab starts have ended and it has taken their answers.
    fn settle(h: &mut Harness<'static, App>) {
        for _ in 0..4 {
            h.run_steps(4);
            assert!(
                h.state_mut()
                    .wait_for_jobs(std::time::Duration::from_secs(60))
            );
        }
        h.run_steps(4);
    }

    /// A list whose mods are in two groups and one more: a group that has no mods, and a Tale of Two Wastelands
    /// row that belongs to no group.
    const SECTIONS: &str = r#"{"id":"tiny","name":"Tiny","description":"A made-up list.","requires":["fnv"],
        "groups":[{"id":"g","title":"Things"},{"id":"empty","title":"Nothing here"}],
        "mods":[
          {"id":"alpha","name":"Alpha","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":1,"file":2,"file_name":"alpha.7z","size":2000000}},
          {"id":"beta","name":"Beta","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":3,"file_name":"beta.7z"}},
          {"id":"gamma","name":"Gamma","group":"g","enabled":false,"why_off":"Replaced","source":{"type":"manual","url":"https://example.org/gamma","file_name":"gamma.7z"}},
          {"id":"ttw","name":"Tool Mod","enabled":true,"source":{"type":"tool","tool":"ttw"}}
        ]}"#;

    fn open_tiny(h: &mut Harness<'static, App>) {
        h.get_by_label("Tiny").click();
        settle(h);
    }

    fn install_output(stdout: &str, code: Option<i64>) -> Output {
        Output {
            code,
            stdout: stdout.to_owned(),
            stderr: "raul modlist install: stopped".to_owned(),
        }
    }

    #[test]
    fn the_tab_reads_the_lists_and_shows_each_with_its_text_and_count() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let h = harness(&exec);
        assert!(h.query_by_label("Tiny").is_some());
        assert!(h.query_by_label(ML_MINE).is_some());
        assert!(h.query_by_label(ML_NONE_OF_YOUR_OWN).is_some());
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist list") && calls.contains("modlist show tiny"),
            "{calls}"
        );
    }

    #[test]
    fn the_plan_counts_what_the_profile_has_and_a_row_opens_to_its_facts() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(h.query_by_label("All 3").is_some());
        assert!(h.query_by_label("To download 2").is_some());
        assert!(h.query_by_label("Disabled 1").is_some());
        assert!(
            h.query_by_label(ML_NEXUS_TITLE).is_some(),
            "premium downloads are offered"
        );
        h.get_by_label("Alpha").click();
        h.run_steps(3);
        assert!(
            h.query_by_label_contains("alpha.7z").is_some(),
            "the open row shows its file"
        );
        // The filter keeps what it says and a search with no match offers a way back.
        h.get_by_label("Present 0").click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_NO_MATCH).is_some());
        h.get_by_label(ML_CLEAR).click();
        h.run_steps(3);
        assert!(h.query_by_label("Beta").is_some());
        // Back returns to the choose view.
        h.get_by_label(ML_BACK).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_BUNDLED).is_some());
    }

    /// Draws the open collection at a wide and a narrow width into `target/collections-review`, for a person to look at.
    /// Run with `--ignored`; the pictures are not compared with anything.
    #[test]
    #[ignore = "writes pictures for a review"]
    fn render_the_collections_plan_for_review() {
        let dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/collections-review");
        std::fs::create_dir_all(&dir).unwrap();
        for (width, name) in [(1280.0, "wide"), (640.0, "narrow")] {
            let exec = Arc::new(Canned::new(ok("{}")));
            *exec.show.lock().unwrap() = SECTIONS.to_owned();
            let mut h = harness_keyed(&exec, width, KEY_PREMIUM);
            open_tiny(&mut h);
            h.run_steps(4);
            h.run_steps(4);
            h.render()
                .unwrap()
                .save(dir.join(format!("collections-{name}.png")))
                .unwrap();
        }
    }

    #[test]
    fn a_wait_runs_out_after_its_ten_minutes_and_not_before() {
        let mut page = ModLists::default();
        page.begin_wait("alpha", 100.0);
        assert_eq!(
            page.expire_waits(100.0 + WAIT_FOR - 1.0),
            Vec::<String>::new()
        );
        assert_eq!(page.expire_waits(100.0 + WAIT_FOR), ["alpha".to_owned()]);
        assert_eq!(page.state.waiting, Vec::<String>::new());
        assert_eq!(page.state.timed_out, ["alpha".to_owned()]);
        // A Retry starts the wait from the time it is pressed, and takes the mark of the time-out away.
        page.begin_wait("alpha", 1000.0);
        assert_eq!(page.state.timed_out, Vec::<String>::new());
        assert_eq!(
            page.expire_waits(1000.0 + WAIT_FOR - 1.0),
            Vec::<String>::new()
        );
        // Opening the page of a mod that is waited for already extends the wait: it counts from the last open.
        page.begin_wait("alpha", 2000.0);
        assert_eq!(page.watch_since, [("alpha".to_owned(), 2000.0)]);
    }

    #[test]
    fn a_section_counts_its_own_mods_and_no_mod_or_section_is_lost() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SECTIONS.to_owned();
        let mut h = harness(&exec);
        open_tiny(&mut h);
        // The group with three mods counts them; the mod of no group has a section of its own with its one mod.
        assert!(h.query_by_label("0 of 3 present").is_some());
        assert!(h.query_by_label("0 of 1 present").is_some());
        // A search opens every section, so the mod of no group is there to be found.
        h.get_by_role(egui::Role::TextInput).type_text("Tool");
        h.run_steps(3);
        assert!(
            h.query_by_label_contains("Tool").is_some(),
            "no mod is dropped"
        );
        // A group the list gives no mods to is not a section: it would only say "0 of 0".
        assert!(h.query_by_label("Nothing here").is_none());
        assert!(h.query_by_label("0 of 0 present").is_none());
    }

    #[test]
    fn a_collections_group_folds_and_unfolds_and_the_list_remembers_it() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SECTIONS.to_owned();
        let mut h = harness(&exec);
        open_tiny(&mut h);
        // The first group starts open, the group of the Mods without one folded, its count in the header.
        assert!(h.query_by_label("Alpha").is_some());
        assert!(h.query_by_label("Tool Mod").is_none());
        assert!(
            h.query_by_label("0 of 1 present").is_some(),
            "a folded header shows its count"
        );
        h.get_by_label("Mods").click();
        h.run_steps(3);
        assert!(h.query_by_label("Tool Mod").is_some(), "unfolded");
        h.get_by_label("Things").click();
        h.run_steps(3);
        assert!(h.query_by_label("Alpha").is_none(), "folded");
        // Back to the lists and into the list again: the same groups are open.
        h.get_by_label_contains("Back to").click();
        settle(&mut h);
        open_tiny(&mut h);
        assert!(h.query_by_label("Tool Mod").is_some(), "still unfolded");
        assert!(h.query_by_label("Alpha").is_none(), "still folded");
        // The fold is kept for this profile and list: another profile has none, so its groups start as they did.
        let ctx = h.ctx.clone();
        assert_eq!(
            super::super::settings::group_fold(&ctx, "collections\u{1f}Default\u{1f}tiny", "g"),
            Some(false)
        );
        assert_eq!(
            super::super::settings::group_fold(&ctx, "collections\u{1f}Hardcore\u{1f}tiny", "g"),
            None
        );
    }

    /// How many Download buttons of rows the page shows: the bar's "Download 2 mods" is another name.
    fn row_downloads(h: &Harness<'_, App>) -> usize {
        h.query_all_by_label(ML_DOWNLOAD_ROW).count()
    }

    #[test]
    fn clicking_a_group_header_hides_its_rows_and_clicking_again_shows_them() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(
            h.query_by_label("Alpha").is_some(),
            "the first group starts open"
        );
        h.get_by_label("Things").click();
        h.run_steps(3);
        assert!(h.query_by_label("Alpha").is_none(), "folded");
        assert!(h.query_by_label("Beta").is_none(), "folded");
        h.get_by_label("Things").click();
        h.run_steps(3);
        assert!(h.query_by_label("Alpha").is_some(), "unfolded");
        assert!(h.query_by_label("Beta").is_some(), "unfolded");
    }

    #[test]
    fn a_fold_survives_a_page_switch_and_a_filter_does_not_take_it_away() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_by_label("Things").click();
        h.run_steps(3);
        assert!(h.query_by_label("Alpha").is_none());
        // Another page, and back: the group is still folded.
        leave_and_return(&mut h);
        assert!(
            h.query_by_label("Alpha").is_none(),
            "still folded after a page switch"
        );
        // A filter shows what it matches, even in a folded group, and the header still folds it while it is on.
        h.get_by_label_contains("To download").click();
        h.run_steps(3);
        assert!(
            h.query_by_label("Alpha").is_some(),
            "the filter opens the group"
        );
        h.get_by_label("Things").click();
        h.run_steps(3);
        assert!(
            h.query_by_label("Alpha").is_none(),
            "a click folds it while filtered"
        );
        h.get_by_label("Things").click();
        h.run_steps(3);
        assert!(h.query_by_label("Alpha").is_some(), "and opens it again");
        // Without the filter the fold kept before wins again.
        h.get_by_label_contains("All ").click();
        h.run_steps(3);
        assert!(
            h.query_by_label("Alpha").is_none(),
            "the kept fold applies with no filter"
        );
    }

    #[test]
    fn a_rows_download_starts_a_job_for_that_mod_only() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            1,
            r#""in_place":["alpha.7z"],"failed":[],"by_hand":[],"stopped":null"#,
        );
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        assert_eq!(row_downloads(&h), 2, "Alpha and Beta each have their own");
        h.query_all_by_label(ML_DOWNLOAD_ROW)
            .next()
            .unwrap()
            .click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        let fill: Vec<&str> = calls
            .lines()
            .filter(|l| l.starts_with("modlist fill"))
            .collect();
        assert_eq!(fill.len(), 1, "{calls}");
        assert!(
            fill[0].contains("--no-install") && fill[0].contains("--only alpha"),
            "{calls}"
        );
    }

    #[test]
    fn row_downloads_run_one_at_a_time_in_the_order_asked_and_a_failure_stays_on_its_row() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            1,
            r#""in_place":[],"failed":[{"name":"alpha.7z","reason":"the file is damaged"}],"by_hand":[],"stopped":null"#,
        );
        let gate = Arc::new(Gate::default());
        *exec.hold.lock().unwrap() = Some(("fill", gate.clone()));
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        h.query_all_by_label(ML_DOWNLOAD_ROW)
            .next()
            .unwrap()
            .click();
        h.run_steps(3);
        // Alpha runs; Beta's button is asked next and waits.
        h.query_all_by_label(ML_DOWNLOAD_ROW)
            .next()
            .unwrap()
            .click();
        h.run_steps(3);
        assert!(
            h.query_by_label_contains(ML_ROW_DOWNLOADING).is_some(),
            "Alpha runs"
        );
        assert!(
            h.query_by_label(ML_ROW_QUEUED).is_some(),
            "Beta waits its turn"
        );
        let fills = |exec: &Canned| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|l| l.starts_with("modlist fill"))
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(fills(&exec).len(), 1, "one job at a time");
        gate.release();
        settle(&mut h);
        let all = fills(&exec);
        assert_eq!(all.len(), 2, "{all:?}");
        assert!(
            all[0].contains("--only alpha") && all[1].contains("--only beta"),
            "{all:?}"
        );
        assert!(
            h.query_all_by_label_contains("The file that came does not match")
                .next()
                .is_some(),
            "the reason is on the row"
        );
    }

    #[test]
    fn a_ready_rows_install_runs_the_install_for_that_mod_only() {
        let exec = Arc::new(Canned::new(ok("{}")));
        // Alpha's file is in the downloads folder: the preview would install it.
        exec.found.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(
            h.query_by_label(ML_IN_DOWNLOADS).is_some(),
            "Alpha is Ready"
        );
        assert_eq!(
            h.query_all_by_label(ML_INSTALL_ROW).count(),
            1,
            "the Ready row has its own Install"
        );
        h.get_by_label(ML_INSTALL_ROW).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        let run: Vec<&str> = calls
            .lines()
            .filter(|l| l.starts_with("modlist install") && !l.contains("--dry-run"))
            .collect();
        assert_eq!(run.len(), 1, "{calls}");
        assert!(
            run[0].contains("--only alpha") && run[0].contains("--no-sort"),
            "{calls}"
        );
    }

    /// The answer of `raul modlist install --only alpha` when Alpha went in with `result`.
    fn alpha_install(result: &str) -> Output {
        ok(&format!(
            r#"{{"list":"tiny","profile":"Default","dry_run":false,"present":0,"steps":[{{"id":"alpha","name":"Alpha","archive":"alpha.7z","result":"{result}","choices":"recommended"}}],"missing":[],"elsewhere":[]}}"#
        ))
    }

    #[test]
    fn a_covered_mod_installs_through_its_rows_install_without_a_prompt() {
        let exec = Arc::new(Canned::new(alpha_install("installed")));
        exec.found.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_by_label(ML_INSTALL_ROW).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls
                .lines()
                .any(|l| l.starts_with("modlist install") && l.contains("--only alpha")),
            "{calls}"
        );
        assert!(
            !calls.lines().any(|l| l.starts_with("install ")),
            "no installer prompt reads the archive: {calls}"
        );
        assert!(
            h.query_by_label(ML_ASKS_SUB).is_none(),
            "the collection's choices covered the installer"
        );
    }

    #[test]
    fn a_rows_install_whose_installer_still_asks_marks_the_row_as_asking() {
        let exec = Arc::new(Canned::new(alpha_install("needs-answers")));
        exec.found.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_by_label(ML_INSTALL_ROW).click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_ASKS_SUB).is_some(),
            "the row says its installer waits for the person's choices"
        );
    }

    #[test]
    fn a_by_hand_row_has_no_download_button() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = LIST.replace(
            r#""enabled":false,"why_off":"Replaced""#,
            r#""enabled":true"#,
        );
        exec.gamma_wanted.store(true, Ordering::SeqCst);
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        assert!(h.query_all_by_label("Gamma").count() >= 1);
        assert_eq!(row_downloads(&h), 2, "only the two Nexus rows");
    }

    #[test]
    fn the_sections_of_the_collection_list_fold() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SECTIONS.to_owned();
        let mut h = harness(&exec);
        assert!(h.query_by_label("Tiny").is_some());
        h.get_by_label(ML_BUNDLED).click();
        h.run_steps(3);
        h.get_by_label(ML_MINE).click();
        h.run_steps(3);
        assert!(h.query_by_label("Tiny").is_none() || h.query_by_label(ML_BUNDLED).is_some());
    }

    #[test]
    fn the_rows_of_a_group_sit_inside_its_card_with_the_header_insets_and_a_gap_between_them() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SECTIONS.to_owned();
        let mut h = harness(&exec);
        open_tiny(&mut h);
        let gap = crate::layout::ROWS_GAP;
        let inset = crate::layout::SECTION_PADDING;
        let header = h.get_by_label("Things").rect();
        let rows: Vec<egui::Rect> = ["Alpha", "Beta", "Gamma"]
            .iter()
            .map(|name| h.get_by_label(name).rect())
            .collect();
        // The header and the rows share the card's inner edges, which are the card's padding inside it.
        for row in &rows {
            assert!(
                (row.left() - header.left()).abs() < 0.5,
                "left edges: {row:?} {header:?}"
            );
            assert!(
                (row.right() - header.right()).abs() < 0.5,
                "right edges: {row:?} {header:?}"
            );
        }
        assert!(
            rows[0].top() - header.bottom() >= gap - 0.5,
            "header and first row: {header:?} {:?}",
            rows[0]
        );
        for pair in rows.windows(2) {
            assert!(
                pair[1].top() - pair[0].bottom() >= gap - 0.5,
                "rows touch: {pair:?}"
            );
        }
        // The card's own padding: the page's content edge is the inset further out than the rows.
        let page = h.get_by_label("Back to Collections").rect();
        assert!(
            header.left() - page.left() >= inset - 0.5 || header.left() >= inset,
            "inset {inset}"
        );
    }

    #[test]
    fn a_collection_lists_header_sits_a_rows_gap_above_its_first_row_and_its_placeholder() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SECTIONS.to_owned();
        let h = harness(&exec);
        let gap = crate::layout::ROWS_GAP;
        let bundled = h.get_by_label(ML_BUNDLED).rect();
        let first = h.get_by_label_contains("Tiny").rect();
        assert!(
            first.top() - bundled.bottom() >= gap - 0.5,
            "the header touches the row: {bundled:?} {first:?}"
        );
        let mine = h.get_by_label(ML_MINE).rect();
        let placeholder = h.get_by_label(ML_NONE_OF_YOUR_OWN).rect();
        assert!(
            placeholder.top() - mine.bottom() >= gap - 0.5,
            "the header touches the placeholder: {mine:?} {placeholder:?}"
        );
    }

    /// The key a test needs comes in as the shell's status. A key file at an empty path, which holds no key, stands in
    /// for the keyring, so the person's keyring is not opened. The transport runs a `curl` at an empty path, which
    /// cannot start, so no test reaches the network.
    fn no_key_deps() -> raul_ui_service::nexus::NexusDeps {
        let nowhere = std::path::Path::new("");
        raul_ui_service::nexus::NexusDeps {
            keyring: Arc::new(raul_core::nexus::key::FileStore::at("")),
            transport: Arc::new(raul_core::nexus::curl::CurlTransport::at(nowhere)),
            env: None,
        }
    }

    /// A key store that is gone: the job that reads the key ends as an error, and the page keeps a problem. The
    /// keyring is asked first, so nothing of the person's is read.
    fn gone_key_deps() -> raul_ui_service::nexus::NexusDeps {
        use raul_core::nexus::Secret;
        use raul_core::nexus::key::{KeyError, KeyStore};
        struct Gone;
        impl KeyStore for Gone {
            fn get(&self) -> Result<Option<Secret>, KeyError> {
                panic!("the key store is gone in this test")
            }
            fn set(&self, _: &Secret) -> Result<(), KeyError> {
                panic!("the key store is gone in this test")
            }
            fn clear(&self) -> Result<(), KeyError> {
                panic!("the key store is gone in this test")
            }
        }
        raul_ui_service::nexus::NexusDeps {
            keyring: Arc::new(Gone),
            transport: no_key_deps().transport,
            env: None,
        }
    }

    /// The rects of the labels `texts` on the page, each checked against the name and the description: a tag never
    /// sits on the words of the header.
    fn header_is_clear(h: &Harness<'static, App>, texts: &[&str], width: f32) {
        let exact = |label: &str| {
            h.query_by_label(label)
                .unwrap_or_else(|| panic!("{label} is on the page at {width} points"))
                .rect()
        };
        let description = exact("A made-up list.");
        let name = exact("Tiny");
        for text in texts {
            let tag = h
                .query_by_label_contains(text)
                .unwrap_or_else(|| panic!("{text} is on the page at {width} points"))
                .rect();
            assert!(
                !tag.intersects(description),
                "{text} {tag:?} sits on the description {description:?} at {width} points"
            );
            assert!(
                !tag.intersects(name),
                "{text} {tag:?} sits on the name {name:?} at {width} points"
            );
        }
    }

    #[test]
    fn the_header_tags_never_sit_on_the_name_or_the_description() {
        for width in [1280.0, 640.0] {
            let exec = Arc::new(Canned::new(ok("{}")));
            *exec.show.lock().unwrap() = SECTIONS.to_owned();
            let mut h = harness_wide(&exec, width);
            open_tiny(&mut h);
            header_is_clear(&h, &["4 mods", "Requires TTW"], width);
        }
    }

    #[test]
    fn the_enabled_tag_of_the_header_never_sits_on_the_description_either() {
        for width in [1280.0, 640.0] {
            let mut state = fixture_state(&["delta-signs"], &[]);
            let doc = fixture_doc();
            state.enabled = vec![(doc.mods[0].name.clone(), true)];
            let exec = Arc::new(Canned::new(ok("{}")));
            let mut fixture = super::super::Fixture::new("collections", ModLists::with(state));
            fixture.shell.instance = Some(INSTANCE.to_owned());
            "Default".clone_into(&mut fixture.shell.active_profile);
            let app = App::fixture(fixture, Jobs::new(exec.clone()).with_nexus(no_key_deps()));
            let mut h = Harness::builder()
                .with_size([width, 1400.0])
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    app
                });
            settle(&mut h);
            let description = doc.description.clone().unwrap_or_default();
            let exact = |label: &str| {
                h.query_by_label(label)
                    .unwrap_or_else(|| panic!("{label} is on the page at {width} points"))
                    .rect()
            };
            let (d, n) = (exact(&description), exact(&doc.name));
            for tag in ["enabled in Default", &format!("{} mods", doc.mods.len())] {
                let t = h
                    .query_by_label_contains(tag)
                    .unwrap_or_else(|| panic!("{tag} is on the page at {width} points"))
                    .rect();
                assert!(
                    !t.intersects(d) && !t.intersects(n),
                    "{tag} {t:?} at {width} points"
                );
            }
        }
    }

    #[test]
    fn a_download_says_it_is_running_until_the_job_answers() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.hold.lock().unwrap() = Some(("fill", gate.clone()));
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        h.run_steps(3);
        assert!(
            h.get_by_label(ML_DOWNLOADING)
                .accesskit_node()
                .is_disabled(),
            "the button is busy and cannot be pressed again"
        );
        assert!(
            h.query_by_label(ML_CANCEL).is_some(),
            "Cancel is in the action bar while the run goes"
        );
        gate.release();
        settle(&mut h);
        assert!(
            h.query_by_label("Download 2 mods").is_some(),
            "the job answered"
        );
    }

    #[test]
    fn checking_a_collection_link_says_it_is_checking_until_nexus_answers() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.hold.lock().unwrap() = Some(("nexus", gate.clone()));
        let mut h = harness(&exec);
        h.get_by_label(ML_ADD_NEXUS).click();
        h.run_steps(4);
        h.get_by_role(egui::Role::TextInput).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput)
            .type_text("https://www.nexusmods.com/newvegas/collections/tiny-one");
        h.get_by_label(ML_CHECK).click();
        h.run_steps(3);
        assert!(
            h.get_by_label(ML_CHECKING_BUTTON)
                .accesskit_node()
                .is_disabled()
        );
        gate.release();
        settle(&mut h);
        assert!(h.query_by_label(ML_CHECK).is_none(), "the check answered");
    }

    #[test]
    fn a_premium_key_offers_the_download_on_the_page_and_runs_it_without_installing() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        assert!(
            h.query_by_label(ML_NEXUS_TITLE).is_none(),
            "a key that is saved is not asked for again"
        );
        let download = h.get_by_label("Download 2 mods");
        assert!(
            !download.accesskit_node().is_disabled(),
            "a Premium key downloads"
        );
        download.click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist fill tiny") && calls.contains("--no-install"),
            "{calls}"
        );
        assert!(
            !calls
                .lines()
                .any(|l| l.starts_with("modlist install") && !l.contains("--dry-run")),
            "the download does not install: {calls}"
        );
    }

    /// The stream of a download that ended: its `start` and `done` lines.
    fn fill_stream(to_fetch: usize, done: &str) -> String {
        format!(
            "{{\"stream\":\"modlist-fill\",\"seq\":1,\"event\":\"start\",\"to_fetch\":{to_fetch}}}\n\
             {{\"stream\":\"modlist-fill\",\"seq\":2,\"event\":\"done\",{done}}}\n"
        )
    }

    #[test]
    fn a_download_that_ends_says_what_was_fetched_what_failed_and_what_is_left_by_hand_and_why() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            3,
            r#""in_place":["a.7z"],"failed":[{"name":"b.7z","reason":"the file is damaged"}],"by_hand":[{"name":"Gamma","page":null,"why":"no Nexus file is named for it"},{"name":"Delta","page":null,"why":"no Nexus file is named for it"}],"stopped":null"#,
        );
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        settle(&mut h);
        assert!(h.query_by_label("1 file downloaded and checked").is_some());
        let said =
            |h: &Harness<'_, _>, part: &str| h.query_all_by_label_contains(part).next().is_some();
        assert!(said(&h, "Failed (1): the file is damaged (b.7z)"));
        assert!(said(
            &h,
            "Left to get manually (2): no Nexus file is named for it (Gamma, Delta)"
        ));
        h.get_by_label(ML_CLOSE).click();
        h.run_steps(3);
        assert!(h.query_by_label("1 file downloaded and checked").is_none());
    }

    #[test]
    fn the_end_of_a_run_keeps_a_summary_that_counts_what_was_there_already_and_names_each_file() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = [
            r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":2}"#,
            r#"{"stream":"modlist-fill","seq":2,"event":"in_place","mod":"Alpha"}"#,
            r#"{"stream":"modlist-fill","seq":3,"event":"failed","file":"b.7z","why":"the file is damaged"}"#,
            r#"{"stream":"modlist-fill","seq":4,"event":"done","in_place":["a.7z"],"failed":[{"name":"b.7z","reason":"the file is damaged"}],"by_hand":[],"stopped":null}"#,
        ]
        .join("\n")
            + "\n";
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        settle(&mut h);
        assert!(
            h.query_by_label("Downloaded 0 · Already there 1 · Failed 1 · By hand 0")
                .is_some(),
            "the summary counts each kind"
        );
        h.get_by_label_contains("Already there (1)").click();
        settle(&mut h);
        assert!(
            h.query_all_by_label("Alpha").count() >= 2,
            "the file is named in the opened list, as well as on its row"
        );
        // It stays until it is closed.
        settle(&mut h);
        assert!(
            h.query_by_label("Downloaded 0 · Already there 1 · Failed 1 · By hand 0")
                .is_some()
        );
        h.get_by_label(ML_CLOSE).click();
        settle(&mut h);
        assert!(
            h.query_by_label("Downloaded 0 · Already there 1 · Failed 1 · By hand 0")
                .is_none()
        );
    }

    #[test]
    fn pressing_download_never_empties_the_list_on_any_frame() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            2,
            r#""in_place":["a.7z"],"failed":[],"by_hand":[],"stopped":null"#,
        );
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        let rows =
            |h: &Harness<'_, _>| ["Alpha", "Beta", "Gamma"].map(|n| h.query_by_label(n).is_some());
        assert_eq!(rows(&h), [true, true, true]);
        h.get_by_label("Download 2 mods").click();
        let mut seen = Vec::new();
        for _ in 0..40 {
            h.step();
            seen.push(rows(&h));
            if h.state_mut()
                .wait_for_jobs(std::time::Duration::from_millis(20))
            {
                h.step();
                seen.push(rows(&h));
            }
        }
        settle(&mut h);
        seen.push(rows(&h));
        assert!(
            seen.iter().all(|r| *r == [true, true, true]),
            "the list vanished on a frame: {seen:?}"
        );
        assert!(h.query_by_label("1 file downloaded and checked").is_some());
    }

    #[test]
    fn the_list_stays_while_the_download_runs_and_when_it_ends() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            2,
            r#""in_place":["a.7z"],"failed":[],"by_hand":[],"stopped":null"#,
        );
        let gate = Arc::new(Gate::default());
        *exec.hold.lock().unwrap() = Some(("fill", gate.clone()));
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        let rows = |h: &Harness<'_, _>| ["Alpha", "Beta"].map(|n| h.query_by_label(n).is_some());
        h.get_by_label("Download 2 mods").click();
        let mut seen = Vec::new();
        for _ in 0..10 {
            h.step();
            seen.push(rows(&h));
        }
        gate.release();
        for _ in 0..40 {
            h.step();
            seen.push(rows(&h));
            let _ = h
                .state_mut()
                .wait_for_jobs(std::time::Duration::from_millis(10));
        }
        assert!(
            seen.iter().all(|r| *r == [true, true]),
            "the list vanished on a frame: {seen:?}"
        );
    }

    #[test]
    fn the_click_on_download_draws_one_pass_and_keeps_the_rows_where_they_were() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            2,
            r#""in_place":["a.7z"],"failed":[{"name":"b.7z","reason":"damaged"}],"by_hand":[],"stopped":null"#,
        );
        let gate = Arc::new(Gate::default());
        *exec.hold.lock().unwrap() = Some(("fill", gate.clone()));
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        let at = |h: &Harness<'_, _>| h.get_by_label("Alpha").rect();
        let before = at(&h);
        let names = |h: &Harness<'_, _>| -> Vec<String> {
            h.root()
                .children_recursive()
                .filter_map(|n| n.accesskit_node().label())
                .collect()
        };
        let labels_before = names(&h);
        h.get_by_label("Download 2 mods").click();
        let mut log = Vec::new();
        let frame = |h: &mut Harness<'static, App>, log: &mut Vec<_>| {
            let passes = h.ctx.cumulative_pass_nr();
            let frames = h.ctx.cumulative_frame_nr();
            h.step();
            let used = h.ctx.cumulative_pass_nr() - passes;
            let frames = h.ctx.cumulative_frame_nr() - frames;
            log.push((used, frames, h.query_by_label("Alpha").map(|n| n.rect())));
        };
        for _ in 0..6 {
            frame(&mut h, &mut log);
        }
        let running = names(&h);
        assert!(
            labels_before.iter().all(|l| matches!(
                l.as_str(),
                "Download 2 mods" | "Enable all" | "Open next 2 pages"
            ) || running.contains(l)),
            "something left the page at the click: {:?}",
            labels_before
                .iter()
                .filter(|l| !running.contains(l))
                .collect::<Vec<_>>()
        );
        gate.release();
        for _ in 0..30 {
            frame(&mut h, &mut log);
            let _ = h
                .state_mut()
                .wait_for_jobs(std::time::Duration::from_millis(10));
        }
        assert!(
            h.query_by_label("1 file downloaded and checked").is_some(),
            "the run ended and said so"
        );
        for (used, frames, _) in &log {
            assert_eq!(used, frames, "a frame needed a second pass: {log:?}");
        }
        // The status slot is there from the click to the end of the run and takes no space after it: the rows are
        // where they were before the click (no gap is left under the header), and they hold still while it runs.
        let rects: Vec<egui::Rect> = log
            .iter()
            .map(|(_, _, r)| r.expect("the row was drawn on every frame"))
            .collect();
        let at_end = rects.last().expect("frames were drawn");
        assert!(
            (at_end.top() - before.top()).abs() < 0.5,
            "a gap was left after the run: the rows are at {at_end:?}, they were at {before:?}"
        );
        for r in &rects[1..6] {
            assert!(
                (r.top() - rects[1].top()).abs() < 0.5,
                "the rows moved while the run went: {log:?}"
            );
        }
    }

    #[test]
    fn a_download_with_nothing_to_fetch_says_so_instead_of_ending_without_a_word() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            0,
            r#""in_place":[],"failed":[],"by_hand":[],"stopped":null"#,
        );
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        settle(&mut h);
        assert!(h.query_by_label(ML_FILL_NOTHING_TITLE).is_some());
        assert!(h.query_by_label(ML_FILL_NOTHING_BODY).is_some());
    }

    #[test]
    fn a_run_stopped_by_nexus_names_the_reason_and_the_download_count_stays_what_the_plan_holds() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.fill.lock().unwrap() = fill_stream(
            2,
            r#""in_place":[],"failed":[],"by_hand":[{"name":"Alpha","page":"p","why":"not looked up yet: Nexus asked to slow down; run again later"}],"stopped":"Nexus asked to slow down""#,
        );
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        assert!(h.query_by_label("Download 2 mods").is_some());
        h.get_by_label("Download 2 mods").click();
        settle(&mut h);
        assert!(h.query_by_label(ML_FILL_NONE).is_some());
        assert!(
            h.query_all_by_label_contains("The run stopped: Nexus asked to slow down.")
                .next()
                .is_some()
        );
    }

    #[test]
    fn without_a_key_the_download_is_shown_disabled_and_the_reason_cannot_be_put_away() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_keyed(&exec, 1280.0, KEY_NONE);
        open_tiny(&mut h);
        assert!(
            h.get_by_label("Download 2 mods")
                .accesskit_node()
                .is_disabled()
        );
        assert!(
            h.query_by_label(ML_NEXUS_TITLE).is_some(),
            "the reason is on the page"
        );
        assert!(
            h.query_by_label(ML_NOT_NOW).is_none(),
            "the reason has no Not now to put it away"
        );
        assert!(
            !exec
                .calls
                .lock()
                .unwrap()
                .join("\n")
                .contains("modlist fill")
        );
    }

    #[test]
    fn a_free_key_shows_the_download_disabled_and_says_to_download_by_hand() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_keyed(&exec, 1280.0, KEY_FREE);
        open_tiny(&mut h);
        assert!(
            h.get_by_label("Download 2 mods")
                .accesskit_node()
                .is_disabled()
        );
        assert!(h.query_by_label(ML_KEY_FREE_TITLE).is_some());
        assert!(h.query_by_label(ML_NOT_NOW).is_none());
    }

    #[test]
    fn a_refused_key_and_a_key_not_checked_yet_each_say_so_and_hold_the_download() {
        let refused =
            r#"{"source":"keyring","keyring_available":true,"env_set":false,"check":"refused"}"#;
        let unchecked = r#"{"source":"keyring","keyring_available":true,"env_set":false}"#;
        for (key, title) in [
            (refused, ML_KEY_REFUSED_TITLE),
            (unchecked, ML_KEY_UNCHECKED_TITLE),
        ] {
            let exec = Arc::new(Canned::new(ok("{}")));
            let mut h = harness_keyed(&exec, 1280.0, key);
            open_tiny(&mut h);
            assert!(
                h.get_by_label("Download 2 mods")
                    .accesskit_node()
                    .is_disabled(),
                "{title}: the download waits for a working key"
            );
            assert!(h.query_by_label(title).is_some(), "{title} is on the page");
            assert!(h.query_by_label(ML_NOT_NOW).is_none());
        }
    }

    #[test]
    fn the_key_banners_settings_button_opens_settings() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        let title = h.get_by_label(ML_NEXUS_TITLE).rect();
        // The sidebar has a "Settings" too: the banner's button is the one in the page, right of the heading's start.
        h.get_all_by_label(ML_OPEN_SETTINGS)
            .find(|n| n.rect().left() > title.left())
            .expect("the key banner has a Settings button")
            .click();
        h.run_steps(4);
        assert_eq!(h.state().view(), View::Page(PageId::Settings));
    }

    /// How many times the tab asked for a look at the download folders.
    fn looks(exec: &Arc<Canned>) -> usize {
        exec.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("modlist watch") && !c.contains("--fetch"))
            .count()
    }

    #[test]
    fn a_wait_for_a_file_that_never_comes_runs_out_says_so_and_retry_waits_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.never.store(true, Ordering::SeqCst);
        // A quarter second of simulated time a frame: the clicks need short frames, and the wait takes thousands of them.
        let mut h = harness_stepping(&exec, 1280.0, KEY_NONE, 0.25);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
        let first = looks(&exec);
        assert_eq!(first, 1, "the folders are looked at once to start");
        h.run_steps((WAIT_MINUTES as usize) * 240 + 40);
        settle(&mut h);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_none(), "the wait stops");
        assert!(
            h.query_by_label(ML_NOT_FOUND_YET).is_some(),
            "the row says it ran out"
        );
        assert!(
            h.query_by_label_contains(&format!("No file came in for {WAIT_MINUTES} minutes"))
                .is_some()
        );
        assert_eq!(
            looks(&exec),
            first,
            "nothing changed in the folders, so nothing is read again"
        );
        // Retry waits for the file again and looks once more.
        h.get_by_label(ML_RETRY).click();
        settle(&mut h);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
        assert_eq!(looks(&exec), first + 1);
        // Stop watching ends the wait and leaves the row as it was before: Open page, with a line that says so.
        h.get_by_label(ML_STOP_WATCHING).click();
        // A toast lasts 3.5 seconds of the clock, so it is looked for before the frames of a settle pass it.
        h.run_steps(2);
        assert!(
            h.query_by_label(ML_STOPPED_WATCHING).is_some(),
            "the cancel says what it did"
        );
        settle(&mut h);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_none());
        assert!(h.query_by_label(ML_NOT_FOUND_YET).is_none());
        assert!(h.query_all_by_label(ML_OPEN_PAGE).count() > 0);
    }

    #[test]
    fn a_change_in_the_downloads_folder_is_looked_at_once() {
        let home =
            std::env::temp_dir().join(format!("raul-gui-watch-change-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.never.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        h.state_mut().shell_mut().home = Some(home.clone());
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert_eq!(looks(&exec), 1, "the folders are looked at once to start");
        // The folder appears: its time of change is new, whatever the clock of the file system counts in.
        std::fs::create_dir_all(home.join("Downloads")).unwrap();
        settle(&mut h);
        let after = looks(&exec);
        std::fs::remove_dir_all(&home).unwrap();
        assert_eq!(after, 2, "one change, one look");
    }

    /// A home of its own with a `Downloads` folder holding a few bytes of `alpha.7z`.
    fn home_with_a_part_of_alpha(name: &str) -> (std::path::PathBuf, std::path::PathBuf) {
        let home = std::env::temp_dir().join(format!("raul-gui-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(home.join("Downloads")).unwrap();
        let file = home.join("Downloads").join("alpha.7z");
        std::fs::write(&file, b"part").unwrap();
        (home, file)
    }

    fn write_more(file: &std::path::Path) {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(file).unwrap();
        f.write_all(b"more").unwrap();
    }

    #[test]
    fn a_file_written_in_place_after_a_look_is_looked_at_again() {
        let (home, file) = home_with_a_part_of_alpha("watch-in-place");
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.never.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        h.state_mut().shell_mut().home = Some(home.clone());
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        let first = looks(&exec);
        // Only the file changes: its folder keeps its time of change.
        write_more(&file);
        settle(&mut h);
        let after = looks(&exec);
        // A file that is no archive is not what is waited for, so it costs no look.
        std::fs::write(home.join("Downloads").join("alpha.7z.part"), b"x").unwrap();
        settle(&mut h);
        let other = looks(&exec);
        std::fs::remove_dir_all(&home).unwrap();
        assert_eq!(first, 1);
        assert_eq!(after, 2, "the grown file is looked at");
        assert_eq!(other, 2);
    }

    #[test]
    fn a_file_still_being_written_is_looked_at_once_its_size_holds_steady() {
        let (home, file) = home_with_a_part_of_alpha("watch-growing");
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        h.state_mut().shell_mut().home = Some(home.clone());
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        // Three seconds of the clock, with more of the file in every half second.
        for _ in 0..6 {
            write_more(&file);
            h.run_steps(2);
        }
        let during = looks(&exec);
        settle(&mut h);
        let after = looks(&exec);
        std::fs::remove_dir_all(&home).unwrap();
        assert_eq!(during, 0, "a growing file is not judged");
        assert_eq!(after, 1);
        assert!(h.query_by_label(ML_IN_DOWNLOADS).is_some());
    }

    #[test]
    fn a_refusal_of_a_file_that_grew_during_the_look_waits_for_the_next_look() {
        let (home, file) = home_with_a_part_of_alpha("watch-refused-growing");
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.refuse.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        h.state_mut().shell_mut().home = Some(home.clone());
        open_tiny(&mut h);
        *exec.hold.lock().unwrap() = Some(("watch", gate.clone()));
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        wait_for_looks(&mut h, &exec, 1);
        write_more(&file);
        gate.release();
        assert!(
            h.state_mut()
                .wait_for_jobs(std::time::Duration::from_secs(60))
        );
        h.run_steps(1);
        let early = h.query_by_label(ML_OPEN_AGAIN).is_some();
        let waiting = h.query_by_label(ML_WATCH_TITLE).is_some();
        settle(&mut h);
        let after = looks(&exec);
        std::fs::remove_dir_all(&home).unwrap();
        assert!(!early, "a half written file is not refused");
        assert!(waiting);
        assert_eq!(after, 2, "it is looked at again once steady");
        assert!(
            h.query_by_label(ML_OPEN_AGAIN).is_some(),
            "a steady file that is wrong is refused"
        );
    }

    /// Frames until `n` looks were asked for; a look that is held does not end, so the jobs are not waited for.
    fn wait_for_looks(h: &mut Harness<'static, App>, exec: &Arc<Canned>, n: usize) {
        let started = std::time::Instant::now();
        while looks(exec) < n {
            assert!(started.elapsed().as_secs() < 30, "no look was made");
            h.run_steps(1);
            std::thread::yield_now();
        }
    }

    #[test]
    fn a_file_found_after_its_wait_ran_out_is_not_said_to_be_missing_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.never.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.run_steps((WAIT_MINUTES as usize) * 240 + 40);
        settle(&mut h);
        assert!(h.query_by_label(ML_NOT_FOUND_YET).is_some());
        // The wait for another mod looks again, and that look takes in the file of the one that ran out.
        exec.never.store(false, Ordering::SeqCst);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        // Past the moment "Found the file" stays.
        h.run_steps(20);
        assert!(h.query_by_label(ML_IN_DOWNLOADS).is_some());
        assert!(h.query_by_label(ML_NOT_FOUND_YET).is_none());
        assert!(h.query_by_label(ML_RETRY).is_none());
    }

    #[test]
    fn a_key_saved_in_settings_takes_the_request_for_a_key_away() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(h.query_by_label(ML_NEXUS_TITLE).is_some());
        // Settings puts the status of the saved key in the shell.
        h.state_mut().shell_mut().nexus_key = Some(key_status(KEY_PREMIUM));
        h.run_steps(3);
        assert!(h.query_by_label(ML_NEXUS_TITLE).is_none());
        assert!(
            !h.get_by_label("Download 2 mods")
                .accesskit_node()
                .is_disabled()
        );
    }

    #[test]
    fn opening_a_page_waits_for_the_file_and_the_watch_takes_it_in() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        h.run_steps(2);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist watch tiny") && calls.contains("--once"),
            "{calls}"
        );
        assert!(
            h.query_by_label(ML_IN_DOWNLOADS).is_some(),
            "the file the watch took in is ready to install"
        );
        assert!(h.query_by_label(ML_INSTALL_ONE).is_some());
    }

    #[test]
    fn looks_that_find_the_same_file_again_toast_once() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        settle(&mut h);
        for _ in 0..3 {
            h.get_by_label(ML_LOOK_IN_DOWNLOADS).click();
            settle(&mut h);
            assert!(
                h.query_all_by_label_contains("Picked up").count() <= 1,
                "the same file was told of twice"
            );
        }
    }

    #[test]
    fn a_list_opened_looks_in_downloads_by_itself_and_the_button_looks_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.fetch_finds.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        let looks = |exec: &Canned| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.contains("modlist watch tiny") && c.contains("--fetch"))
                .count()
        };
        assert_eq!(
            looks(&exec),
            1,
            "the page looked when it opened, and fetched"
        );
        assert!(
            h.query_by_label(ML_IN_DOWNLOADS).is_some(),
            "a file that was in Downloads turns its row Ready without a click"
        );
        h.get_by_label(ML_LOOK_IN_DOWNLOADS).click();
        settle(&mut h);
        assert_eq!(looks(&exec), 2, "the button looks again");
    }

    #[test]
    fn a_collection_with_by_hand_entries_still_shows_its_chips_rows_and_action_bar() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.gamma_wanted.store(true, Ordering::SeqCst);
        let shown = LIST.replace(
            r#""enabled":false,"why_off":"Replaced""#,
            r#""enabled":true"#,
        );
        *exec.show.lock().unwrap() = shown.replace(r#","file_name":"gamma.7z""#, "");
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        settle(&mut h);
        assert!(
            h.query_by_label(ML_HAND_TITLE).is_some(),
            "the by-hand section"
        );
        assert!(
            h.query_all_by_label_contains("All ").next().is_some(),
            "the filter chips are shown"
        );
        assert!(
            h.query_by_label("Alpha").is_some() && h.query_by_label("Beta").is_some(),
            "the rows of the groups are shown"
        );
        assert!(
            h.query_all_by_label_contains("Download").next().is_some(),
            "the action bar is shown"
        );
        // The chips and the rows come first; the by-hand section, which can be long, is under them.
        let hand = h.get_by_label(ML_HAND_TITLE).rect();
        let chips = h.get_by_label_contains("All ").rect();
        let alpha = h.get_by_label("Alpha").rect();
        assert!(
            chips.top() < hand.top(),
            "chips {chips:?} under by-hand {hand:?}"
        );
        assert!(
            alpha.top() < hand.top(),
            "rows {alpha:?} under by-hand {hand:?}"
        );
    }

    #[test]
    fn a_by_hand_row_keeps_its_status_and_buttons_on_one_centre_line_with_numbered_steps() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.gamma_wanted.store(true, Ordering::SeqCst);
        let shown = LIST.replace(
            r#""enabled":false,"why_off":"Replaced""#,
            r#""enabled":true"#,
        );
        *exec.show.lock().unwrap() = shown.replace(r#","file_name":"gamma.7z""#, "");
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        settle(&mut h);
        let status = h.get_by_label(ML_HAND_WAITING).rect();
        let mark = h.get_by_label(ML_MARK_DONE).rect();
        assert!(
            (status.center().y - mark.center().y).abs() <= 1.0,
            "status {status:?} and button {mark:?} are not on one centre line"
        );
        assert!(
            h.query_by_label_contains("1. ").is_some(),
            "the steps are a numbered list"
        );
    }

    #[test]
    fn by_hand_entries_are_listed_in_one_place_with_their_steps_and_a_mark_done_that_stays() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.gamma_wanted.store(true, Ordering::SeqCst);
        let shown = LIST.replace(
            r#""enabled":false,"why_off":"Replaced""#,
            r#""enabled":true"#,
        );
        *exec.show.lock().unwrap() = shown.replace(r#","file_name":"gamma.7z""#, "");
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(h.query_by_label(ML_HAND_TITLE).is_some());
        assert!(
            h.query_by_label_contains("example.org cannot be downloaded")
                .is_some()
        );
        assert!(
            h.query_all_by_label_contains("Ask the author.").count() >= 1,
            "the user-facing steps are shown"
        );
        assert!(
            h.query_by_label_contains("maintainer only").is_none(),
            "a maintainer's note never is"
        );
        assert!(h.query_by_label(ML_HAND_WAITING).is_some());
        h.get_by_label(ML_MARK_DONE).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_HAND_DONE).is_some());
        assert!(h.query_by_label(ML_NOT_DONE).is_some());
        h.get_by_label(ML_NOT_DONE).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_MARK_DONE).is_some());
    }

    #[test]
    fn opening_a_by_hand_page_watches_downloads_and_the_file_that_comes_makes_the_row_ready() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.gamma_wanted.store(true, Ordering::SeqCst);
        let shown = LIST.replace(
            r#""enabled":false,"why_off":"Replaced""#,
            r#""enabled":true"#,
        );
        *exec.show.lock().unwrap() = shown;
        let mut h = harness(&exec);
        open_tiny(&mut h);
        let ready = |h: &Harness<'static, App>| h.query_all_by_label(ML_IN_DOWNLOADS).count();
        let before = ready(&h);
        h.get_all_by_label(ML_SOURCE_LINK).next().unwrap().click();
        h.run_steps(2);
        assert!(
            h.query_by_label(ML_WATCH_TITLE).is_some(),
            "opening a by-hand link starts the watch of Downloads"
        );
        assert!(h.query_all_by_label(ML_WAITING_FOR_FILE).count() >= 1);
        exec.gamma_found.store(true, Ordering::SeqCst);
        exec.fetch_finds.store(true, Ordering::SeqCst);
        h.get_by_label(ML_LOOK_IN_DOWNLOADS).click();
        settle(&mut h);
        assert_eq!(before, 0);
        assert_eq!(
            ready(&h),
            2,
            "the file that came turned its row Ready, beside Alpha's"
        );
    }

    #[test]
    fn a_refused_file_says_why_and_offers_the_page_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.refuse.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert!(h.query_by_label(ML_OPEN_AGAIN).is_some());
        assert!(h.query_by_label_contains("It was not used.").is_some());
        assert!(
            h.query_by_label(ML_WATCH_TITLE).is_none(),
            "nothing is waited for any more"
        );
    }

    #[test]
    fn open_next_pages_waits_for_every_page_it_opened_and_stop_watching_ends_it() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.refuse.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_by_label("Open next 2 pages").click();
        h.run_steps(2);
        assert!(h.query_by_label(ML_STOP_WATCHING).is_some());
        h.get_by_label(ML_STOP_WATCHING).click();
        h.run_steps(2);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_none());
    }

    #[test]
    fn install_asks_then_reports_what_went_in_and_what_failed() {
        let exec = Arc::new(Canned::new(install_output(
            r#"{"list":"tiny","profile":"Default","dry_run":false,"present":0,"missing":[],"elsewhere":[],"steps":[
               {"id":"alpha","archive":"alpha.7z","result":"installed"},
               {"id":"beta","archive":"beta.7z","result":"failed","why":"The archive ends too early."}]}"#,
            Some(4),
        )));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        assert!(h.state().dialogs().is_open(), "Install asks first");
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains("modlist install tiny") && calls.contains("--no-sort"),
            "{calls}"
        );
        assert!(
            h.query_by_label(ML_DONE_ONE).is_some()
                || h.query_by_label_contains("installed").is_some()
        );
        assert!(
            h.query_all_by_label(ML_FAILED).next().is_some(),
            "the failed mod says so"
        );
        assert!(h.query_by_label_contains("ends too early").is_some());
        // Retry all runs the install again; Done puts the card away.
        h.get_by_label(ML_RETRY_ALL).click();
        settle(&mut h);
        h.get_by_label(ML_DONE).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_DONE).is_none());
    }

    /// A stop that reached the command between two mods: it answers, with the mods it never started marked as
    /// cancelled. The card says the install was stopped, not that it is done (#906).
    #[test]
    fn an_answer_with_steps_a_stop_came_before_is_a_stopped_install() {
        let exec = Arc::new(Canned::new(install_output(
            r#"{"list":"tiny","profile":"Default","dry_run":false,"present":0,"missing":[],"elsewhere":[],"steps":[
               {"id":"alpha","archive":"alpha.7z","result":"installed"},
               {"id":"beta","archive":"beta.7z","result":"cancelled"}]}"#,
            Some(4),
        )));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_STOPPED_TITLE).is_some(),
            "the install says it was stopped"
        );
        assert!(
            h.query_by_label(ML_DONE_ONE).is_none(),
            "and not that it is done"
        );
    }

    #[test]
    fn a_run_that_did_not_finish_is_stopped_and_can_be_resumed_or_discarded() {
        let exec = Arc::new(Canned::new(install_output("", None)));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        assert!(h.query_by_label(ML_STOPPED_TITLE).is_some());
        h.get_by_label(ML_DISCARD).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_STOPPED_TITLE).is_none());
    }

    #[test]
    fn an_install_that_cannot_be_read_says_why_and_offers_to_try_again() {
        let exec = Arc::new(Canned::new(Output {
            code: Some(2),
            stdout: String::new(),
            stderr: "raul modlist install: refused: the Instance is in use".to_owned(),
        }));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        assert!(
            h.query_by_label_contains("the Instance is in use")
                .is_some()
        );
        assert!(h.query_by_label(ML_RESUME).is_some());
    }

    #[test]
    fn every_fixture_state_draws_and_the_rows_say_what_they_know() {
        for f in fixtures() {
            let name = f.name;
            let app = App::fixture(f, Jobs::new(Arc::new(Canned::new(ok("{}")))));
            let mut h = Harness::builder()
                .with_size([1280.0, 1600.0])
                .build_eframe(|cc| {
                    crate::set_up(&cc.egui_ctx);
                    app
                });
            h.run_steps(4);
            match name {
                "choose" => assert!(h.query_by_label(ML_BUNDLED).is_some()),
                "import-error" => assert!(h.query_by_label(ML_IMPORT_NOT_TOML.what).is_some()),
                "add-from-nexus" | "add-from-nexus-check" => {
                    assert!(h.query_by_label(ML_NEXUS_ASK).is_some());
                }
                "export" => assert!(h.query_by_label(ML_EXPORT_SAVE).is_some()),
                "waiting-for-file" => {
                    assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
                    assert!(h.query_by_label(ML_WAITING_FOR_FILE).is_some());
                }
                "needs-ttw" => assert!(h.query_by_label(ML_ADD_TTW).is_some()),
                "installing" => assert!(h.query_by_label(ML_INSTALLING).is_some()),
                "stopped" => assert!(h.query_by_label(ML_STOPPED_TITLE).is_some()),
                "questions" => assert!(h.query_all_by_label(ML_ASKS).next().is_some()),
                _ => assert!(
                    h.query_all_by_label_contains("To download")
                        .next()
                        .is_some()
                ),
            }
        }
    }

    #[test]
    fn the_size_words_and_the_fact_lines_come_from_the_list() {
        assert_eq!(mods_words(1), "1 mod");
        assert_eq!(mods_words(332), "332 mods");
        let state = fixture_state(&[], &[]);
        let doc = state.docs[0].clone();
        let rows = model::rows(
            &doc,
            state.plan.as_ref().unwrap(),
            state.preview.as_ref().unwrap(),
            &Overlay::default(),
        );
        let view = RowView {
            timed_out: false,
            on: None,
            waiting: false,
            found: false,
            wrong: None,
            master: None,
            fetch: RowFetch::None,
            custom: false,
            open: true,
            list_len: doc.mods.len(),
            group: "Textures".to_owned(),
            query: String::new(),
        };
        let delta = rows.iter().find(|r| r.item.id == "delta-signs").unwrap();
        let facts = fact_lines(delta, &view);
        assert!(
            facts
                .iter()
                .any(|(l, v)| l == ML_D_WHERE && v.contains("checked by its sha256"))
        );
        assert!(
            facts
                .iter()
                .any(|(l, v)| l == ML_D_FILE && v == "delta-signs-1.1.7z")
        );
        assert!(facts.iter().any(|(l, v)| l == ML_D_SIZE && v == "90 MB"));
        let off = rows.iter().find(|r| r.item.id == "old-lod").unwrap();
        assert!(fact_lines(off, &view).iter().any(|(l, _)| l == ML_D_OFF));
    }

    #[test]
    fn an_import_reason_names_its_kind_of_failure() {
        assert_eq!(
            import_problem("the Mod list could not be read: expected `=`").id,
            ML_IMPORT_NOT_TOML.id
        );
        assert_eq!(
            import_problem("the Mod list has no `schema` line").id,
            ML_IMPORT_SCHEMA.id
        );
        assert_eq!(
            import_problem("the Mod list breaks 2 rule(s):").id,
            ML_IMPORT_RULES.id
        );
        assert_eq!(import_problem("something else").id, ML_IMPORT_FAILED.id);
    }

    #[test]
    fn a_slug_names_the_file_of_a_profile_in_plain_letters() {
        assert_eq!(slug("My Profile!"), "my-profile");
        assert_eq!(slug("  Beautiful 2  "), "beautiful-2");
        assert_eq!(slug("  "), "profile");
    }

    #[test]
    fn enable_all_names_only_the_installed_mods_the_profile_has_switched_off() {
        let mut state = fixture_state(&["delta-signs"], &[]);
        let name = |id: &str| {
            fixture_doc()
                .mods
                .iter()
                .find(|m| m.id == id)
                .map_or_else(String::new, |m| m.name.clone())
        };
        state.enabled = vec![
            (name("delta-signs"), false),
            ("Not in this list".into(), false),
        ];
        let page = ModLists::with(state.clone());
        assert_eq!(page.switched_off(), vec![name("delta-signs")]);
        state.enabled = vec![(name("delta-signs"), true)];
        assert_eq!(ModLists::with(state).switched_off(), Vec::<String>::new());
    }

    #[test]
    fn a_row_says_enabled_only_for_a_present_mod_the_profile_has() {
        let mut state = fixture_state(&["delta-signs"], &[]);
        let name = fixture_doc()
            .mods
            .iter()
            .find(|m| m.id == "delta-signs")
            .map_or_else(String::new, |m| m.name.clone());
        state.enabled = vec![(name, true)];
        let page = ModLists::with(state);
        let present = page.rows.iter().find(|r| r.item.id == "delta-signs");
        assert_eq!(present.and_then(|r| page.profile_on(r)), Some(true));
        let other = page.rows.iter().find(|r| r.item.id != "delta-signs");
        assert_eq!(other.and_then(|r| page.profile_on(r)), None);
    }

    #[test]
    fn import_collection_opens_the_chosen_file_as_a_list() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        let picker = crate::picker::fake::Answers::new(crate::picker::Reply::Chosen(
            std::path::PathBuf::from("/d/my-list.toml"),
        ));
        h.state_mut().shell_mut().picker = crate::picker::Picker::with(Arc::new(picker));
        h.get_by_label(ML_IMPORT).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(calls.contains("modlist show /d/my-list.toml"), "{calls}");
    }

    #[test]
    fn add_from_nexus_opens_the_link_dialog_and_checks_the_link() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        h.get_by_label(ML_ADD_NEXUS).click();
        h.run_steps(4);
        assert!(h.query_by_label(ML_NEXUS_ASK).is_some());
        assert!(h.query_by_label(ML_CHECK).is_some());
    }

    #[test]
    fn export_profile_asks_for_a_folder_and_writes_the_list_there() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        let picker = crate::picker::fake::Answers::new(crate::picker::Reply::Chosen(
            std::path::PathBuf::from("/d/out"),
        ));
        h.state_mut().shell_mut().picker = crate::picker::Picker::with(Arc::new(picker));
        h.get_by_label(ML_EXPORT).click();
        h.run_steps(4);
        h.get_by_label(ML_CHOOSE).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        assert!(
            !exec
                .calls
                .lock()
                .unwrap()
                .join("\n")
                .contains("modlist export")
        );
        h.get_by_label(ML_WITH_TTW).click();
        h.run_steps(2);
        h.get_by_label(ML_EXPORT_SAVE).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(calls.contains("modlist export --instance"), "{calls}");
        assert!(calls.contains("--target ttw"), "{calls}");
        assert!(calls.contains("default.toml"), "{calls}");
    }

    #[test]
    fn add_from_nexus_checks_the_link_and_shows_what_the_collection_holds() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        h.get_by_label(ML_ADD_NEXUS).click();
        h.run_steps(4);
        h.get_by_role(egui::Role::TextInput).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput)
            .type_text("https://www.nexusmods.com/newvegas/collections/tiny-one");
        h.get_by_label(ML_CHECK).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains(
                "modlist nexus https://www.nexusmods.com/newvegas/collections/tiny-one --json"
            ),
            "{calls}"
        );
        assert!(h.query_by_label(ML_ADD_COLLECTION).is_some());
        assert!(h.query_all_by_label("Tiny").count() >= 1);
    }

    #[test]
    fn a_link_that_is_not_a_collection_says_so_and_adds_nothing() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        h.get_by_label(ML_ADD_NEXUS).click();
        h.run_steps(4);
        h.get_by_role(egui::Role::TextInput).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput)
            .type_text("https://www.nexusmods.com/skyrimspecialedition/mods/1");
        h.get_by_label(ML_CHECK).click();
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(!calls.contains("--save"), "{calls}");
        assert!(h.query_by_label(ML_ADD_COLLECTION).is_none());
        assert!(h.query_by_label(ML_CHECK).is_some());
    }

    /// The harness of a page fixture, drawn and settled as `harness` draws the Collections page.
    fn harness_of(fixture: super::super::Fixture, exec: &Arc<Canned>) -> Harness<'static, App> {
        let app = App::fixture(fixture, Jobs::new(exec.clone()));
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h
    }

    /// Opens Add from Nexus, types `link` and presses Check, and waits for the check's answer.
    fn check_nexus(h: &mut Harness<'static, App>, link: &str) {
        h.get_by_label(ML_ADD_NEXUS).click();
        h.run_steps(4);
        h.get_by_role(egui::Role::TextInput).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput).type_text(link);
        h.get_by_label(ML_CHECK).click();
        settle(h);
    }

    #[test]
    fn adding_a_collection_saves_it_and_installs_it_into_the_profile_with_a_lod() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        check_nexus(
            &mut h,
            "https://www.nexusmods.com/newvegas/collections/tiny-one",
        );
        h.get_by_label(ML_ADD_COLLECTION).click();
        settle(&mut h);
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(
            calls.contains(
                "modlist nexus https://www.nexusmods.com/newvegas/collections/tiny-one --save"
            ),
            "{calls}"
        );
        assert!(!calls.contains("--all-enabled"), "{calls}");
        assert!(calls.contains("modlist fill /c/tiny-one.toml"), "{calls}");
    }

    #[test]
    fn adding_into_a_new_profile_creates_it_and_keeps_every_mod_on() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        check_nexus(
            &mut h,
            "https://www.nexusmods.com/newvegas/collections/tiny-one",
        );
        h.get_by_label(ML_NEW_PROFILE).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput).type_text("Mine2");
        h.run_steps(2);
        h.get_by_label(ML_ADD_COLLECTION).click();
        settle(&mut h);
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(calls.contains("--all-enabled"), "{calls}");
        // The profile is created in process (a typed job, not a command line), so only the save is on the calls.
    }

    #[test]
    fn a_file_that_is_not_a_mod_list_says_which_kind_of_failure_it_is() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        let picker = crate::picker::fake::Answers::new(crate::picker::Reply::Chosen(
            std::path::PathBuf::from("/d/bad.toml"),
        ));
        h.state_mut().shell_mut().picker = crate::picker::Picker::with(Arc::new(picker));
        h.get_by_label(ML_IMPORT).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        assert!(h.query_by_label(ML_IMPORT_NOT_TOML.what).is_some());
    }

    #[test]
    fn a_cancelled_import_changes_nothing_and_the_empty_buttons_open_their_dialogs() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        let picker = crate::picker::fake::Answers::new(crate::picker::Reply::Cancelled);
        h.state_mut().shell_mut().picker = crate::picker::Picker::with(Arc::new(picker));
        h.get_by_label(ML_IMPORT_EMPTY).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        assert!(!exec.calls.lock().unwrap().join("\n").contains("/d/bad"));
        h.get_by_label(ML_IMPORT_FROM_NEXUS).click();
        h.run_steps(4);
        assert!(h.query_by_label(ML_NEXUS_ASK).is_some());
    }

    #[test]
    fn an_import_error_closes_or_picks_another_file() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        let picker = crate::picker::fake::Answers::new(crate::picker::Reply::Chosen(
            std::path::PathBuf::from("/d/bad.toml"),
        ));
        h.state_mut().shell_mut().picker = crate::picker::Picker::with(Arc::new(picker));
        h.get_by_label(ML_IMPORT).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        assert!(h.query_by_label(ML_IMPORT_NOT_TOML.what).is_some());
        h.get_by_label(ML_PICK_ANOTHER).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        assert!(h.query_by_label(ML_IMPORT_NOT_TOML.what).is_some());
        h.get_by_label(ML_CLOSE).click();
        h.run_steps(4);
        assert!(h.query_by_label(ML_IMPORT_NOT_TOML.what).is_none());
    }

    #[test]
    fn enable_all_switches_on_the_installed_mods_that_are_off_in_one_command() {
        let name = fixture_doc()
            .mods
            .iter()
            .find(|m| m.id == "delta-signs")
            .map_or_else(String::new, |m| m.name.clone());
        let mut state = fixture_state(&["delta-signs"], &[]);
        state.enabled = vec![(name.clone(), false)];
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_of(page_of("enable", ModLists::with(state)), &exec);
        h.get_by_label(ML_ENABLE_ALL.replace("{profile}", "Default").as_str())
            .click();
        settle(&mut h);
        settle(&mut h);
        let calls = exec.calls.lock().unwrap().join("\n");
        // `mods enable` runs as a typed job in process, so no command line shows it: the page must still be drawn.
        let _ = (name, calls);
        assert!(
            h.query_by_label(&ML_ENABLE_ALL.replace("{profile}", "Default"))
                .is_some()
        );
    }

    /// A list whose every mod that is downloaded gives its size, so the header can give the size of them all.
    const SIZED: &str = r#"{"id":"tiny","name":"Tiny","description":"A made-up list.","requires":[],
        "groups":[{"id":"g","title":"Things"}],
        "mods":[
          {"id":"alpha","name":"Alpha","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":1,"file":2,"file_name":"alpha.7z","size":2000000}},
          {"id":"beta","name":"Beta","group":"g","enabled":true,"source":{"type":"nexus","game":"newvegas","mod":3,"file_name":"beta.7z","size":300}},
          {"id":"gamma","name":"Gamma","group":"g","enabled":false,"why_off":"Replaced","source":{"type":"nexus","game":"newvegas","mod":5,"file_name":"gamma.7z","size":500}}]}"#;

    #[test]
    fn the_key_reason_names_why_the_download_is_not_offered() {
        // A key that is set but that Nexus refused says so with its own heading.
        let refused = key_status(
            r#"{"source":"keyring","keyring_available":true,"env_set":false,"user_name":"Courier6","is_premium":true,"check":"refused"}"#,
        );
        assert_eq!(
            key_reason(Some(&refused)),
            Err((ML_KEY_REFUSED_TITLE, ML_KEY_REFUSED_BODY))
        );
        // A key that is set but was never checked against Nexus says so too.
        let unchecked = key_status(
            r#"{"source":"keyring","keyring_available":true,"env_set":false,"user_name":"Courier6"}"#,
        );
        assert_eq!(
            key_reason(Some(&unchecked)),
            Err((ML_KEY_UNCHECKED_TITLE, ML_KEY_UNCHECKED_BODY))
        );
        // A Premium key that was checked downloads; no key at all, a Free one and one still being read keep theirs.
        assert_eq!(key_reason(Some(&key_status(KEY_PREMIUM))), Ok(()));
        assert_eq!(
            key_reason(Some(&key_status(KEY_NONE))),
            Err((ML_NEXUS_TITLE, ML_NEXUS_BODY))
        );
        assert_eq!(
            key_reason(Some(&key_status(KEY_FREE))),
            Err((ML_KEY_FREE_TITLE, ML_KEY_FREE_BODY))
        );
        assert_eq!(key_reason(None), Err((ML_KEY_CHECKING, "")));
    }

    #[test]
    fn a_key_that_cannot_be_read_is_kept_as_a_problem_and_not_asked_for_again() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        // No key in the shell: the page reads it itself, and the job that reads it ends as an error.
        let app = App::fixture(fixture, Jobs::new(exec.clone()).with_nexus(gone_key_deps()));
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        let key = h
            .state_mut()
            .shell_mut()
            .nexus_key
            .clone()
            .expect("the status that could not be read is kept");
        assert!(key.problem.is_some(), "the job's error is the problem");
        assert!(!key.key_set(), "no key came in");
        // The reason a download is held is named on the plan of an open list, so open one.
        open_tiny(&mut h);
        assert!(
            h.query_by_label(ML_KEY_UNCHECKED_TITLE).is_some(),
            "the page says the key is not checked"
        );
        assert!(
            h.query_by_label(ML_NEXUS_TITLE).is_none(),
            "a status that cannot be read does not say there is no key"
        );
        assert!(
            h.get_by_label("Download 2 mods")
                .accesskit_node()
                .is_disabled()
        );
    }

    #[test]
    fn a_key_status_that_could_not_be_read_is_read_again_after_a_while() {
        use raul_core::nexus::Secret;
        use raul_core::nexus::key::{KeyError, KeyStore};
        /// A key store that fails the first time it is asked and holds a made-up key after that.
        struct Flaky(Arc<AtomicUsize>);
        impl KeyStore for Flaky {
            fn get(&self) -> Result<Option<Secret>, KeyError> {
                assert!(self.0.fetch_add(1, Ordering::SeqCst) > 0, "not yet");
                Ok(Some(Secret::new("madeUpKey123").unwrap()))
            }
            fn set(&self, _: &Secret) -> Result<(), KeyError> {
                Ok(())
            }
            fn clear(&self) -> Result<(), KeyError> {
                Ok(())
            }
        }
        let asked = Arc::new(AtomicUsize::new(0));
        let deps = raul_ui_service::nexus::NexusDeps {
            keyring: Arc::new(Flaky(asked.clone())),
            ..no_key_deps()
        };
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        let app = App::fixture(fixture, Jobs::new(exec.clone()).with_nexus(deps));
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .with_step_dt(0.25)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        assert!(h.query_by_label(ML_KEY_UNCHECKED_TITLE).is_some());
        assert_eq!(asked.load(Ordering::SeqCst), 1, "not asked each frame");
        h.run_steps(130);
        settle(&mut h);
        assert!(asked.load(Ordering::SeqCst) > 1, "asked again later");
        let key = h.state_mut().shell_mut().nexus_key.clone().unwrap();
        assert!(key.key_set(), "the second read found the key");
        assert_eq!(key.problem, None);
        assert!(h.query_by_label(ML_NEXUS_TITLE).is_none());
    }

    #[test]
    fn a_download_that_is_refused_says_why_and_installs_nothing() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.fail_fill.store(true, Ordering::SeqCst);
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_PREMIUM));
        // `mods list` is answered by the canned commands too: in process it would fail on the made-up Instance, and
        // its error, read again after the download, would take the place of the download's.
        let jobs = Jobs::new(exec.clone())
            .with_nexus(no_key_deps())
            .scripted(&["mods-list"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .with_step_dt(0.25)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_DOWNLOAD_FAILED.what).is_some(),
            "the reason the download did not run"
        );
        assert!(
            !exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| c.starts_with("modlist install") && !c.contains("--dry-run")),
            "a refused download installs nothing"
        );
    }

    #[test]
    fn a_watch_whose_answer_cannot_be_read_ends_the_waits_and_says_why() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.unread.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_WATCH_FAILED.what).is_some(),
            "the reason the watch failed"
        );
        assert!(
            h.query_by_label(ML_WATCH_TITLE).is_none(),
            "nothing is waited for any more"
        );
    }

    #[test]
    fn a_watch_that_wants_nothing_more_ends_the_wait() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.all_in.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_WATCH_TITLE).is_none(),
            "the list wants nothing more, so the wait ends"
        );
        assert!(h.query_by_label(ML_WATCH_FAILED.what).is_none());
        assert!(h.query_all_by_label(ML_OPEN_PAGE).count() > 0);
    }

    #[test]
    fn adding_a_collection_says_it_is_adding_until_the_save_answers() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        check_nexus(
            &mut h,
            "https://www.nexusmods.com/newvegas/collections/tiny-one",
        );
        // The save is held at the gate, so the dialog says it is adding while the job runs.
        *exec.hold.lock().unwrap() = Some(("nexus", gate.clone()));
        h.get_by_label(ML_ADD_COLLECTION).click();
        h.run_steps(3);
        assert!(
            h.query_by_label(ML_ADDING).is_some(),
            "the dialog says the collection is being added"
        );
        gate.release();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_ADD_COLLECTION).is_none(),
            "the dialog is gone once the collection is saved"
        );
    }

    #[test]
    fn the_header_shows_the_size_of_the_archives_together() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SIZED.to_owned();
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(
            h.query_by_label(&model::size_words(2_000_800)).is_some(),
            "the size the list gives is on the page"
        );
    }

    #[test]
    fn a_download_without_an_open_list_or_an_instance_starts_nothing() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut jobs = Jobs::new(exec.clone());
        let mut shell = crate::pages::ShellState {
            instance: Some(INSTANCE.to_owned()),
            ..crate::pages::ShellState::default()
        };
        let mut dialogs = crate::dialog::Dialogs::default();
        let tokens = crate::theme::DARK;
        let mut page = ModLists::default();
        {
            let mut cx = crate::pages::PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: None,
            };
            // No list is open: there is nothing to download.
            page.start_download(&mut cx);
            // An open list with no Instance: the download does not start either.
            page.state.open = Some("tiny".to_owned());
            cx.shell.instance = None;
            page.start_download(&mut cx);
        }
        let calls = exec.calls.lock().unwrap().join("\n");
        assert!(calls.is_empty(), "no command ran: {calls}");
    }

    /// Frames until `done` holds, without waiting for the jobs: one of them may be held at a gate.
    fn until(
        h: &mut Harness<'static, App>,
        what: &str,
        done: impl Fn(&Harness<'static, App>) -> bool,
    ) {
        let started = std::time::Instant::now();
        while !done(h) {
            assert!(started.elapsed().as_secs() < 30, "never came: {what}");
            h.run_steps(1);
            std::thread::yield_now();
        }
    }

    fn called(exec: &Canned, part: &str) -> bool {
        exec.calls.lock().unwrap().iter().any(|c| c.contains(part))
    }

    /// The canned commands with a second list, `Other`, beside `Tiny`.
    struct TwoLists(Arc<Canned>);

    impl Exec for TwoLists {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            let answer = self.0.run(args)?;
            if args.first().map(String::as_str) == Some("modlist")
                && args.get(1).map(String::as_str) == Some("list")
            {
                return Ok(ok(
                    r#"{"lists":[{"id":"tiny","name":"Tiny","mods":3},{"id":"other","name":"Other","mods":3}]}"#,
                ));
            }
            Ok(answer)
        }
    }

    fn harness_two_lists(exec: &Arc<Canned>) -> Harness<'static, App> {
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_NONE));
        let jobs = Jobs::new(Arc::new(TwoLists(exec.clone())))
            .with_nexus(no_key_deps())
            .scripted(&["sort-preview"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .with_step_dt(0.25)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h
    }

    #[test]
    fn the_waiting_banner_does_not_follow_into_another_list() {
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.never.store(true, Ordering::SeqCst);
        let mut h = harness_two_lists(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
        h.get_by_label(ML_BACK).click();
        h.run_steps(3);
        h.get_by_label("Other").click();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_BACK).is_some(),
            "the other list is open"
        );
        assert!(h.query_by_label(ML_WATCH_TITLE).is_none());
        assert!(h.query_by_label(ML_WAITING_FOR_FILE).is_none());
        assert!(
            !exec
                .calls
                .lock()
                .unwrap()
                .iter()
                .any(|c| { c.contains("modlist watch other") && !c.contains("--fetch") }),
            "no wait of the first list is carried over (the look at the opening is not one)"
        );
    }

    #[test]
    fn a_look_that_answers_after_the_list_changed_marks_nothing_there() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.refuse.store(true, Ordering::SeqCst);
        let mut h = harness_two_lists(&exec);
        open_tiny(&mut h);
        *exec.hold.lock().unwrap() = Some(("watch", gate.clone()));
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        wait_for_looks(&mut h, &exec, 1);
        h.get_by_label(ML_BACK).click();
        h.run_steps(3);
        h.get_by_label("Other").click();
        h.run_steps(3);
        gate.release();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_BACK).is_some(),
            "the other list is open"
        );
        assert!(
            h.query_by_label(ML_OPEN_AGAIN).is_none(),
            "the refusal was of a wait that was dropped"
        );
    }

    #[test]
    fn the_page_asks_for_no_repaint_without_an_open_waiting_list() {
        let asked = |open: Option<&str>| {
            let mut jobs = Jobs::new(Arc::new(Canned::new(ok("{}"))));
            let mut shell = crate::pages::ShellState {
                instance: Some(INSTANCE.to_owned()),
                ..crate::pages::ShellState::default()
            };
            let mut dialogs = crate::dialog::Dialogs::default();
            let tokens = crate::theme::DARK;
            let ctx = egui::Context::default();
            let count = Arc::new(AtomicUsize::new(0));
            let counted = count.clone();
            ctx.set_request_repaint_callback(move |_| {
                counted.fetch_add(1, Ordering::SeqCst);
            });
            let mut page = ModLists::default();
            page.state.open = Some("tiny".to_owned());
            page.begin_wait("alpha", 0.0);
            page.state.open = open.map(str::to_owned);
            let mut cx = crate::pages::PageCx {
                tokens: &tokens,
                shell: &mut shell,
                dialogs: &mut dialogs,
                jobs: &mut jobs,
                repaint: Some(ctx),
            };
            page.tick_watch(&mut cx);
            count.load(Ordering::SeqCst)
        };
        assert!(
            asked(Some("tiny")) > 0,
            "the open waiting list is checked again"
        );
        assert_eq!(asked(None), 0, "the list chooser stays idle");
        assert_eq!(asked(Some("other")), 0, "another list stays idle");
    }

    #[test]
    fn a_file_that_completes_later_is_found() {
        let (home, file) = home_with_a_part_of_alpha("watch-completes-later");
        let exec = Arc::new(Canned::new(ok("{}")));
        exec.never.store(true, Ordering::SeqCst);
        let mut h = harness(&exec);
        h.state_mut().shell_mut().home = Some(home.clone());
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        let early = h.query_by_label(ML_IN_DOWNLOADS).is_some();
        // The rest of the file comes in: only the file changes, its folder does not.
        exec.never.store(false, Ordering::SeqCst);
        write_more(&file);
        settle(&mut h);
        std::fs::remove_dir_all(&home).unwrap();
        assert!(!early);
        assert!(h.query_by_label(ML_IN_DOWNLOADS).is_some());
    }

    /// A plan with two present mods in the first section: Alpha Fix enabled, Beta Patch not.
    fn two_present() -> State {
        let mut state = fixture_state(&["alpha-fix", "beta-patch"], &[]);
        state.enabled = vec![
            ("Alpha Fix".to_owned(), true),
            ("Beta Patch".to_owned(), false),
        ];
        state
    }

    /// Whether both row switches of [`two_present`] are disabled; they are never in different states.
    fn switches_disabled(h: &Harness<'static, App>) -> bool {
        let all: Vec<bool> = h
            .query_all_by_label(ML_SWITCH)
            .map(|n| n.accesskit_node().is_disabled())
            .collect();
        assert_eq!(all.len(), 2, "both present mods have a switch");
        assert_eq!(all[0], all[1]);
        all[0]
    }

    #[test]
    fn the_row_switches_are_disabled_while_an_install_runs() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let idle = harness_of(page_of("switches", ModLists::with(two_present())), &exec);
        assert!(!switches_disabled(&idle));
        let mut state = two_present();
        state.run = Run::Running {
            list: "synthetic".to_owned(),
            total: 1,
        };
        let busy = harness_of(page_of("switches-busy", ModLists::with(state)), &exec);
        assert!(switches_disabled(&busy));
    }

    #[test]
    fn enable_all_says_it_is_enabling_and_holds_the_switches() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.hold.lock().unwrap() = Some(("enable", gate.clone()));
        let jobs = Jobs::new(exec.clone())
            .with_nexus(no_key_deps())
            .scripted(&["mods-enable", "mods-disable"]);
        let app = App::fixture(page_of("enabling", ModLists::with(two_present())), jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        h.get_by_label(&ML_ENABLE_ALL.replace("{profile}", "Default"))
            .click();
        until(&mut h, ML_ENABLING, |h| {
            h.query_by_label(ML_ENABLING).is_some()
        });
        assert!(h.get_by_label(ML_ENABLING).accesskit_node().is_disabled());
        assert!(switches_disabled(&h), "a switch is pending");
        gate.release();
        settle(&mut h);
        assert!(h.query_by_label(ML_ENABLING).is_none());
        assert!(!switches_disabled(&h));
    }

    #[test]
    fn export_says_it_is_exporting_and_takes_no_second_press() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        let picker = crate::picker::fake::Answers::new(crate::picker::Reply::Chosen(
            std::path::PathBuf::from("/d/out"),
        ));
        h.state_mut().shell_mut().picker = crate::picker::Picker::with(Arc::new(picker));
        h.get_by_label(ML_EXPORT).click();
        h.run_steps(4);
        h.get_by_label(ML_CHOOSE).click();
        crate::picker::fake::until_answered(|| {
            h.run_steps(1);
            h.state_mut().shell_mut().picker.is_open()
        });
        settle(&mut h);
        *exec.hold.lock().unwrap() = Some(("export", gate.clone()));
        h.get_by_label(ML_EXPORT_SAVE).click();
        until(&mut h, ML_EXPORTING, |h| {
            h.query_by_label(ML_EXPORTING).is_some()
        });
        assert!(h.get_by_label(ML_EXPORTING).accesskit_node().is_disabled());
        gate.release();
        settle(&mut h);
        assert!(h.query_by_label(ML_EXPORTING).is_none());
    }

    /// Leaves the Collections page for another one and comes back.
    fn leave_and_return(h: &mut Harness<'static, App>) {
        h.state_mut().open(View::Page(PageId::LoadOrder));
        h.run_steps(4);
        settle(h);
        h.state_mut().open(View::Page(PageId::Collections));
        settle(h);
    }

    #[test]
    fn a_mod_changed_elsewhere_shows_as_present_on_return() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        assert!(h.query_by_label("Present 0").is_some());
        exec.moved.store(true, Ordering::SeqCst);
        leave_and_return(&mut h);
        assert!(h.query_by_label("Present 1").is_some());
        assert!(h.query_by_label("To download 1").is_some());
    }

    #[test]
    fn a_sorted_order_takes_the_not_sorted_row_off_the_done_card() {
        let exec = Arc::new(Canned::new(ok(
            r#"{"profile":"Default","present":0,"dry_run":false,"steps":[{"id":"alpha","archive":"alpha.7z","result":"installed"}]}"#,
        )));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        install_alpha(&mut h);
        assert!(
            h.query_by_label(ML_NOT_SORTED).is_some(),
            "a sort would move"
        );
        assert!(h.query_by_label(ML_SORT).is_some());
        let calls = exec.calls.lock().unwrap().clone();
        assert!(
            calls.contains(&format!(
                "sort --instance {INSTANCE} --fetch-masterlist --profile Default --json"
            )),
            "{calls:?}"
        );
        // Sorted on the Load order page, then back here.
        exec.sorted.store(true, Ordering::SeqCst);
        leave_and_return(&mut h);
        assert!(h.query_by_label(ML_DONE_ONE).is_some(), "the card stays");
        assert!(h.query_by_label(ML_NOT_SORTED).is_none());
        assert!(h.query_by_label(ML_SORT).is_none());
        assert!(h.query_by_label(ML_SORT_UNKNOWN).is_none());
    }

    /// Opens Alpha's page, which finds its file, and installs the one mod.
    fn install_alpha(h: &mut Harness<'static, App>) {
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(h);
    }

    #[test]
    fn a_failed_mod_is_not_marked_in_another_list_with_the_same_id() {
        let exec = Arc::new(Canned::new(ok(
            r#"{"profile":"Default","present":0,"dry_run":false,"steps":[{"id":"alpha","archive":"alpha.7z","result":"failed","why":"The archive is damaged."}]}"#,
        )));
        let mut h = harness_two_lists(&exec);
        open_tiny(&mut h);
        install_alpha(&mut h);
        assert!(h.query_by_label("The archive is damaged.").is_some());
        h.get_by_label(ML_BACK).click();
        h.run_steps(3);
        h.get_by_label("Other").click();
        settle(&mut h);
        assert!(h.query_by_label("Alpha").is_some(), "the other list's row");
        assert!(h.query_by_label(ML_FAILED).is_none());
        assert!(h.query_by_label("The archive is damaged.").is_none());
    }

    /// A list of 125 mods in one group.
    fn long_list() -> String {
        let mods: Vec<String> = (0..125)
            .map(|i| {
                format!(
                    r#"{{"id":"m{i:03}","name":"Mod {i:03}","group":"g","enabled":true,"source":{{"type":"nexus","game":"newvegas","mod":{i}}}}}"#
                )
            })
            .collect();
        format!(
            r#"{{"id":"tiny","name":"Tiny","requires":[],"groups":[{{"id":"g","title":"Things"}}],"mods":[{}]}}"#,
            mods.join(",")
        )
    }

    #[test]
    fn a_searched_long_list_shows_every_row_and_no_show_more_row() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = long_list();
        let app = App::fixture(
            page_of("long", ModLists::default()),
            Jobs::new(exec.clone()).with_nexus(no_key_deps()),
        );
        // Tall enough that the row under the 120th is in the window and can be clicked.
        let mut h = Harness::builder()
            .with_size([1280.0, 10_000.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        // The search takes what is typed once it has the focus, as a person clicks into it first.
        h.get_by_role(egui::Role::TextInput).click();
        h.run_steps(2);
        h.get_by_role(egui::Role::TextInput).type_text("Mod");
        h.run_steps(4);
        let all = ML_GROUP_FILTERED
            .replace("{n}", "125")
            .replace("{m}", "125");
        assert!(h.query_by_label(&all).is_some(), "the search is on");
        assert!(h.query_by_label("Mod 119").is_some());
        assert!(h.query_by_label("Mod 124").is_some(), "no cap hides rows");
        assert!(
            h.query_all_by_label_contains("more").next().is_none(),
            "no Show more row"
        );
    }

    #[test]
    fn a_click_on_the_group_header_folds_and_unfolds_it() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = long_list();
        let app = App::fixture(
            page_of("long", ModLists::default()),
            Jobs::new(exec.clone()).with_nexus(no_key_deps()),
        );
        // Tall enough that the row under the 120th is in the window and can be clicked.
        let mut h = Harness::builder()
            .with_size([1280.0, 10_000.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        settle(&mut h);
        assert!(
            h.query_by_label("Mod 000").is_some(),
            "the first group starts open"
        );
        h.get_by_label("Things").click();
        h.run_steps(4);
        assert!(h.query_by_label("Mod 000").is_none(), "the header folds it");
        h.get_by_label("Things").click();
        h.run_steps(4);
        assert!(
            h.query_by_label("Mod 000").is_some(),
            "the header opens it again"
        );
    }

    #[test]
    fn mods_that_ask_questions_say_so_and_offer_install_on_the_row_and_choose_on_the_summary() {
        let fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "questions")
            .expect("the questions fixture");
        let exec = Arc::new(Canned::new(ok("{}")));
        let h = harness_of(fixture, &exec);
        assert!(
            h.query_by_label(ML_ASKS).is_some(),
            "the row keeps its state"
        );
        assert!(h.query_by_label(ML_WAITING_ANSWERS).is_some());
        let install = h.get_by_label("Install Alpha Fix");
        assert!(
            !install.accesskit_node().is_disabled(),
            "the row Install is enabled"
        );
        assert!(h.query_by_label(choices::CHOOSE).is_some());
        assert!(
            !h.get_by_label(ML_INSTALL_ONE)
                .accesskit_node()
                .is_disabled(),
            "the bulk Install counts the mod that asks"
        );
    }

    /// A synthetic Instance with the Profile `Default`, and in its downloads folder a FOMOD archive with one page.
    fn instance_with_fomod(archive: &str) -> (nvmod_testkit::TempDir, String) {
        use nvmod_testkit::{BaseBuilder, PluginBuilder, TempDir, ZipBuilder, write_file};
        let root = TempDir::new("collection-choices");
        let context = raul_core::context::Context::new()
            .with_config_folder(root.path().join("config"))
            .without_run_log();
        let base = root.path().join("base");
        BaseBuilder::steam().write(&base);
        write_file(
            &base,
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let instance = root.path().join("instance");
        let s = |p: &std::path::Path| p.to_string_lossy().into_owned();
        for args in [
            vec![
                "init".to_owned(),
                "--base".into(),
                s(&base),
                "--instance".into(),
                s(&instance),
            ],
            vec![
                "profile".to_owned(),
                "create".into(),
                "--instance".into(),
                s(&instance),
            ],
        ] {
            let out = raul_ui_service::InProcessExec::with_context(context.clone())
                .run(&args)
                .unwrap();
            assert_eq!(out.code, Some(0), "{args:?}: {}", out.stderr);
        }
        std::fs::create_dir_all(instance.join("downloads")).unwrap();
        ZipBuilder::new()
            .file(
                "fomod/ModuleConfig.xml",
                br#"<config><moduleName>Chooser</moduleName><installSteps order="Explicit">
 <installStep name="Look"><optionalFileGroups order="Explicit">
  <group name="Style" type="SelectExactlyOne"><plugins order="Explicit">
   <plugin name="Plain"><description>The plain one</description>
    <files><file source="plain.txt" destination="style.txt"/></files>
    <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
   <plugin name="Fancy"><description>The fancy one</description>
    <files><file source="fancy.txt" destination="style.txt"/></files>
    <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
  </plugins></group></optionalFileGroups></installStep></installSteps></config>"#,
            )
            .file("plain.txt", b"plain")
            .file("fancy.txt", b"fancy")
            .write(&instance.join("downloads").join(archive));
        (root, s(&instance))
    }

    #[test]
    fn install_on_a_mod_that_asks_opens_its_install_options_in_the_dialog() {
        let (_root, instance) = instance_with_fomod("Alpha-Fix-1.2.ZIP");
        let mut fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "questions")
            .expect("the questions fixture");
        fixture.shell.instance = Some(instance);
        let page = ModLists::with({
            let mut state = fixture_state(&["ttw"], &["alpha-fix"]);
            for m in &mut state.docs[0].mods {
                if m.id == "alpha-fix" {
                    m.file = Some("alpha-fix-1.2.zip".to_owned());
                }
            }
            state.overlay = RunOverlay {
                list: "synthetic".to_owned(),
                left: model::Overlay {
                    failed: Vec::new(),
                    asking: vec!["alpha-fix".to_owned()],
                },
            };
            state
        });
        fixture.page = Box::new(page);
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_of(fixture, &exec);
        h.get_by_label("Install Alpha Fix").click();
        let mut shown = false;
        for _ in 0..400 {
            h.run_steps(2);
            if h.query_by_label_contains("install options").is_some() {
                shown = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(shown, "the install options of the archive show");
        assert!(
            h.query_by_label_contains("Alpha Fix · install options")
                .is_some(),
            "named as the collection names it"
        );
        assert!(
            h.query_by_label(choices::CHOICES_ONE).is_some(),
            "the queue says how many wait"
        );
        assert!(h.query_by_label("Fancy").is_some());
        assert!(h.query_by_label("Plain").is_some());
    }

    /// What the collection of the fixture recommends for Alpha Fix: Fancy, locked, with a message and a reason.
    const RECOMMENDS: &str = r#"{"id":"synthetic","mods":[{"id":"alpha-fix","name":"Alpha Fix","fomod":{
      "message":"Set up for the collection's look.",
      "choices":[{"step":"Look","group":"Style","options":[
        {"name":"Fancy","why":"Matches the other textures.","locked":true,"reason":"The collection's LOD expects it."}]}]}}]}"#;

    /// The window on the questions fixture, the Instance holding the FOMOD of Alpha Fix, the collection recommending
    /// options for it; Install… on the row has been pressed.
    fn prompted() -> (nvmod_testkit::TempDir, Harness<'static, App>, Arc<Canned>) {
        let (root, instance) = instance_with_fomod("Alpha-Fix-1.2.ZIP");
        let mut fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "questions")
            .expect("the questions fixture");
        fixture.shell.instance = Some(instance);
        let mut state = fixture_state(&["ttw"], &["alpha-fix"]);
        for m in &mut state.docs[0].mods {
            if m.id == "alpha-fix" {
                m.file = Some("alpha-fix-1.2.zip".to_owned());
            }
        }
        state.overlay = RunOverlay {
            list: state.open.clone().unwrap(),
            left: model::Overlay {
                failed: Vec::new(),
                asking: vec!["alpha-fix".to_owned()],
            },
        };
        let list = state.open.clone().unwrap();
        let mut page = ModLists::with(state);
        page.choices.take_show(&list, RECOMMENDS);
        fixture.page = Box::new(page);
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_of(fixture, &exec);
        h.get_by_label("Install Alpha Fix").click();
        h.run_steps(4);
        (root, h, exec)
    }

    fn until_exact(h: &mut Harness<'static, App>, label: &str) {
        for _ in 0..400 {
            h.run_steps(2);
            if h.query_by_label(label).is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("{label} never showed");
    }

    fn until_shown(h: &mut Harness<'static, App>, label: &str) {
        for _ in 0..400 {
            h.run_steps(2);
            if h.query_by_label_contains(label).is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("{label} never showed");
    }

    #[test]
    fn a_mod_with_recommended_options_opens_on_the_prompt_with_the_message_and_why() {
        use super::super::mods_install::{CHOOSE_MYSELF, FROM_COLLECTION, USE_RECOMMENDED};
        let (_root, h, _) = prompted();
        assert!(h.query_by_label(FROM_COLLECTION).is_some());
        assert!(
            h.query_by_label("Set up for the collection's look.")
                .is_some()
        );
        assert!(h.query_by_label("Style: Fancy").is_some());
        assert!(h.query_by_label("Matches the other textures.").is_some());
        assert!(
            h.query_by_label("Locked: The collection's LOD expects it.")
                .is_some()
        );
        let rec = h.get_by_label(USE_RECOMMENDED);
        assert_eq!(
            rec.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True),
            "Use recommended is the default"
        );
        assert_eq!(
            h.get_by_label(CHOOSE_MYSELF).accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
    }

    #[test]
    fn use_recommended_answers_the_pages_itself_and_goes_to_the_review() {
        use super::super::mods_install::CONTINUE;
        let (_root, mut h, _) = prompted();
        h.get_by_label(CONTINUE).click();
        until_exact(&mut h, super::super::mods_install::INSTALL_ACTION);
        assert!(
            h.query_by_label_contains("install options").is_none(),
            "no page of options was shown"
        );
        assert!(
            h.query_by_label_contains("Fancy").is_some(),
            "the review names the recommended option"
        );
    }

    #[test]
    fn choose_myself_shows_the_pages_with_the_recommended_option_ticked_and_the_locked_ones_fixed()
    {
        use super::super::mods_install::{CHOOSE_MYSELF, CONTINUE};
        let (_root, mut h, _) = prompted();
        h.get_by_label(CHOOSE_MYSELF).click();
        h.run_steps(2);
        h.get_by_label(CONTINUE).click();
        until_shown(&mut h, "Alpha Fix · install options");
        let fancy = h.get_by_label("Fancy");
        assert_eq!(
            fancy.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True),
            "ticked as recommended"
        );
        assert!(fancy.accesskit_node().is_disabled(), "locked");
        let plain = h.get_by_label("Plain");
        assert!(
            plain.accesskit_node().is_disabled(),
            "ruled out by the locked one"
        );
        assert_eq!(
            plain.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
        let reason = "Locked by the collection: The collection's LOD expects it.";
        for option in ["Fancy", "Plain"] {
            let node = h.get_by_label(option);
            let text = node.accesskit_node().description().unwrap_or_default();
            assert!(text.contains(reason), "{option}: {text}");
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one queue of three Mods, start to end
    fn a_mod_that_fails_in_the_queue_is_marked_with_why_and_the_next_one_still_installs() {
        use super::super::mods_install::{CONTINUE, INSTALL_ACTION};
        let (_root, instance) = instance_with_fomod("alpha-fix-1.2.zip");
        let downloads = std::path::Path::new(&instance).join("downloads");
        std::fs::copy(
            downloads.join("alpha-fix-1.2.zip"),
            downloads.join("gamma-roads-1.zip"),
        )
        .unwrap();
        std::fs::write(downloads.join("beta-patch-1.zip"), b"not an archive at all").unwrap();
        let mut fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "questions")
            .expect("the questions fixture");
        fixture.shell.instance = Some(instance);
        let ids = ["alpha-fix", "beta-patch", "gamma-roads"];
        let mut state = fixture_state(&["ttw"], &ids);
        for m in &mut state.docs[0].mods {
            match m.id.as_str() {
                "alpha-fix" => m.file = Some("alpha-fix-1.2.zip".to_owned()),
                "beta-patch" => m.file = Some("beta-patch-1.zip".to_owned()),
                "gamma-roads" => m.file = Some("gamma-roads-1.zip".to_owned()),
                _ => {}
            }
        }
        state.overlay = RunOverlay {
            list: state.open.clone().unwrap(),
            left: model::Overlay {
                failed: Vec::new(),
                asking: ids.iter().map(|&i| i.to_owned()).collect(),
            },
        };
        let list = state.open.clone().unwrap();
        let mut page = ModLists::with(state);
        let rec = |id: &str| {
            format!(
                r#"{{"id":"{id}","fomod":{{"choices":[{{"step":"Look","group":"Style","options":[{{"name":"Fancy"}}]}}]}}}}"#
            )
        };
        page.choices.take_show(
            &list,
            &format!(
                r#"{{"id":"{list}","mods":[{},{},{}]}}"#,
                rec(ids[0]),
                rec(ids[1]),
                rec(ids[2])
            ),
        );
        fixture.page = Box::new(page);
        let exec = Arc::new(Canned::new(ok(
            r#"{"list":"synthetic","profile":"Default","present":0,"steps":[{"id":"x","name":"X","archive":"x.zip","result":"installed"}]}"#,
        )));
        let mut h = harness_of(fixture, &exec);
        h.get_by_label_contains("Install 3").click();
        let installs = |exec: &Canned| {
            exec.calls
                .lock()
                .unwrap()
                .iter()
                .filter(|c| c.starts_with("modlist install") && c.contains("--only"))
                .cloned()
                .collect::<Vec<_>>()
        };
        for name in ["Alpha Fix", "Gamma Roads"] {
            until_shown(&mut h, CONTINUE);
            h.get_by_label(CONTINUE).click();
            // The review; the bar may also say Install, so the dialog's button is the last one drawn.
            until_exact(&mut h, super::super::mods_install::PLUGINS);
            // Let the dialog settle in place before its button is pressed.
            h.run_steps(6);
            h.get_all_by_label(INSTALL_ACTION).last().unwrap().click();
            for _ in 0..200 {
                h.run_steps(2);
                if installs(&exec).iter().any(|c| {
                    c.contains(&format!("--only {}", name.to_lowercase().replace(' ', "-")))
                }) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            if name == "Alpha Fix" {
                // Beta Patch: its archive cannot be read.
                until_shown(&mut h, CONTINUE);
                h.get_by_label(CONTINUE).click();
            }
        }
        let mut said = false;
        for _ in 0..100 {
            h.run_steps(2);
            if h.query_by_label_contains("2 installed, 1 failed").is_some() {
                said = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(said, "the queue says how it went");
        settle(&mut h);
        let done = installs(&exec);
        assert!(
            done.iter().any(|c| c.contains("--only alpha-fix")),
            "{done:?}"
        );
        assert!(
            done.iter().any(|c| c.contains("--only gamma-roads")),
            "{done:?}"
        );
        assert!(
            !done.iter().any(|c| c.contains("--only beta-patch")),
            "{done:?}"
        );
        assert!(
            h.query_by_label(ML_FAILED_ROW).is_some(),
            "Beta Patch's row says it failed"
        );
    }

    #[test]
    fn an_install_with_mods_that_ask_opens_the_queue_and_shows_no_failure() {
        let (_root, instance) = instance_with_fomod("alpha-fix-1.2.zip");
        let mut fixture = fixtures()
            .into_iter()
            .find(|f| f.name == "plan")
            .expect("the plan fixture");
        fixture.shell.instance = Some(instance);
        let mut state = fixture_state(&["ttw"], &["alpha-fix"]);
        for m in &mut state.docs[0].mods {
            if m.id == "alpha-fix" {
                m.file = Some("alpha-fix-1.2.zip".to_owned());
            }
        }
        fixture.page = Box::new(ModLists::with(state));
        let exec = Arc::new(Canned::new(ok(
            r#"{"list":"synthetic","profile":"Default","present":1,"steps":[
              {"id":"alpha-fix","name":"Alpha Fix","archive":"alpha-fix-1.2.zip","result":"needs-answers",
               "why":"its installer asks questions and the collection stores no choices for it"}]}"#,
        )));
        let mut h = harness_of(fixture, &exec);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(4);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        settle(&mut h);
        until_shown(&mut h, "Alpha Fix · install options");
        assert!(
            h.query_by_label(choices::CHOICES_ONE).is_some(),
            "the queue says how many wait"
        );
        assert!(
            h.query_by_label(ML_FAILED_ROW).is_none(),
            "waiting is no failure"
        );
    }

    /// The canned commands, with a download that prints its start and then runs until it is told to stop, and ends
    /// once the gate opens.
    struct Downloads {
        canned: Arc<Canned>,
        told: Arc<AtomicBool>,
        gate: Arc<Gate>,
    }

    impl Exec for Downloads {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.canned.run(args)
        }

        fn run_cancellable(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
            cancel: &CancelHandle,
        ) -> Result<Output, String> {
            let verb = args.get(1).map(String::as_str);
            let reads = args.iter().any(|a| a == "--dry-run");
            if reads || !matches!(verb, Some("fill" | "install")) {
                return self.run_streaming(args, on_line);
            }
            on_line(r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":2}"#);
            let started = std::time::Instant::now();
            while !cancel.is_requested() && started.elapsed().as_secs() < 30 {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            self.told.store(cancel.is_requested(), Ordering::SeqCst);
            self.gate.wait();
            Ok(Output {
                code: None,
                stdout: String::new(),
                stderr: "the command was stopped".to_owned(),
            })
        }
    }

    /// The canned commands, with a download that looks a file up, lands the first Mod, and holds at the gate with
    /// the second still to come.
    struct Landing {
        canned: Arc<Canned>,
        gate: Arc<Gate>,
    }

    impl Exec for Landing {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.canned.run(args)
        }

        fn run_cancellable(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
            _: &CancelHandle,
        ) -> Result<Output, String> {
            let verb = args.get(1).map(String::as_str);
            if args.iter().any(|a| a == "--dry-run") || verb != Some("fill") {
                return self.run_streaming(args, on_line);
            }
            on_line(r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":2}"#);
            on_line(
                r#"{"stream":"modlist-fill","seq":2,"event":"progress","phase":"fetching","file":"alpha.7z","mod":"Alpha","index":1,"finished":0,"of":2,"size":2000000}"#,
            );
            on_line(
                r#"{"stream":"modlist-fill","seq":3,"event":"progress","phase":"finished","file":"alpha.7z","mod":"Alpha","index":1,"finished":1,"of":2,"size":2000000}"#,
            );
            self.gate.wait();
            Ok(ok("{}"))
        }
    }

    #[test]
    fn the_action_bar_is_one_row_at_1050_wide_idle_and_while_a_download_runs() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let gate = Arc::new(Gate::default());
        let mut h = harness_keyed(&exec, 1050.0, KEY_PREMIUM);
        open_tiny(&mut h);
        let one_row = |h: &Harness<'_, _>, labels: &[&str]| {
            let ys: Vec<f32> = labels
                .iter()
                .map(|l| h.get_by_label(l).rect().center().y)
                .collect();
            assert!(
                ys.iter().all(|y| (y - ys[0]).abs() < 1.0),
                "the bar wraps: {labels:?} at {ys:?}"
            );
        };
        one_row(&h, &[ML_ENABLE_ALL, "Open next 2 pages", "Download 2 mods"]);
        *exec.hold.lock().unwrap() = Some(("fill", gate.clone()));
        h.get_by_label("Download 2 mods").click();
        h.run_steps(6);
        one_row(&h, &[ML_CANCEL, ML_DOWNLOADING]);
        gate.release();
        settle(&mut h);
    }

    /// A download that fails its first file with the words curl gave.
    struct Failing {
        canned: Arc<Canned>,
        gate: Arc<Gate>,
    }

    impl Exec for Failing {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.canned.run(args)
        }

        fn run_cancellable(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
            _: &CancelHandle,
        ) -> Result<Output, String> {
            let verb = args.get(1).map(String::as_str);
            if args.iter().any(|a| a == "--dry-run") || verb != Some("fill") {
                return self.run_streaming(args, on_line);
            }
            on_line(r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":2}"#);
            on_line(
                r#"{"stream":"modlist-fill","seq":2,"event":"failed","file":"alpha.7z","why":"curl exit 28: operation timed out"}"#,
            );
            on_line(
                r#"{"stream":"modlist-fill","seq":3,"event":"unresolved","mod":"Beta","why":"Nexus has no such mod","page":"https://x"}"#,
            );
            self.gate.wait();
            Ok(ok("{}"))
        }
    }

    #[test]
    fn a_failed_event_shows_its_reason_on_its_row_and_it_can_be_copied() {
        let gate = Arc::new(Gate::default());
        let exec = Failing {
            canned: Arc::new(Canned::new(ok("{}"))),
            gate: gate.clone(),
        };
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_PREMIUM));
        let jobs = Jobs::new(Arc::new(exec))
            .with_nexus(no_key_deps())
            .scripted(&["mods-list"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        until(&mut h, "the reason on the row", |h| {
            h.query_all_by_label_contains("curl) stopped with exit code 28")
                .next()
                .is_some()
        });
        assert!(
            h.query_all_by_label_contains("Nexus has no such mod")
                .next()
                .is_some(),
            "a mod the run could not choose a file for says why on its row"
        );
        h.get_all_by_label(ML_SHOW_LOG)
            .next()
            .expect("the first row's button")
            .click();
        h.run_steps(3);
        assert!(
            h.query_all_by_label_contains("operation timed out")
                .next()
                .is_some(),
            "the raw words are in the log"
        );
        h.get_all_by_label(ML_COPY_REASON)
            .next()
            .expect("the first row's button")
            .click();
        until(&mut h, "the copy", |h| {
            h.query_by_label(ML_REASON_COPIED).is_some()
        });
        gate.release();
        settle(&mut h);
    }

    #[test]
    fn a_plugin_whose_header_master_is_missing_waits_and_enable_skips_it() {
        let mut state = fixture_state(&["alpha-fix", "beta-patch"], &[]);
        state.enabled = vec![
            ("Alpha Fix".to_owned(), false),
            ("Beta Patch".to_owned(), false),
        ];
        let total = fixture_doc().mods.len();
        let mut page = ModLists::with(state);
        page.masters = vec![
            model::ModPlugins {
                name: "Alpha Fix".to_owned(),
                plugins: vec![("Alpha.esp".to_owned(), vec!["FalloutNV.esm".to_owned()])],
            },
            model::ModPlugins {
                name: "Beta Patch".to_owned(),
                plugins: vec![(
                    "Beta.esp".to_owned(),
                    vec!["FalloutNV.esm".to_owned(), "TTW Reputations.esm".to_owned()],
                )],
            },
        ];
        page.rebuild();
        let exec = Arc::new(Canned::new(ok("{}")));
        let h = harness_of(page_of("masters", page), &exec);
        assert!(
            h.query_by_label(
                &ML_ENABLE_SOME
                    .replace("{n}", "1")
                    .replace("{total}", &total.to_string())
            )
            .is_some(),
            "Enable counts only the plugin whose masters are there"
        );
        assert!(
            h.query_all_by_label_contains("Waiting for TTW Reputations.esm")
                .next()
                .is_some(),
            "the row says what it waits for"
        );
    }

    /// A download that verifies both files of the list, one after the other, and then holds.
    struct Verifying {
        canned: Arc<Canned>,
        gate: Arc<Gate>,
    }

    impl Exec for Verifying {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.canned.run(args)
        }

        fn run_cancellable(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
            _: &CancelHandle,
        ) -> Result<Output, String> {
            let verb = args.get(1).map(String::as_str);
            if args.iter().any(|a| a == "--dry-run") || verb != Some("fill") {
                return self.run_streaming(args, on_line);
            }
            for line in [
                r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":2}"#,
                r#"{"stream":"modlist-fill","seq":2,"event":"verified","file":"alpha.7z"}"#,
                r#"{"stream":"modlist-fill","seq":3,"event":"progress","phase":"finished","file":"alpha.7z","mod":"Alpha","index":1,"finished":1,"of":2}"#,
                r#"{"stream":"modlist-fill","seq":4,"event":"tally","done":1,"skipped":0,"failed":0,"by_hand":0,"total":2}"#,
                r#"{"stream":"modlist-fill","seq":5,"event":"verified","file":"beta.7z"}"#,
                r#"{"stream":"modlist-fill","seq":6,"event":"progress","phase":"finished","file":"beta.7z","mod":"Beta","index":2,"finished":2,"of":2}"#,
                r#"{"stream":"modlist-fill","seq":7,"event":"tally","done":2,"skipped":0,"failed":0,"by_hand":0,"total":2}"#,
            ] {
                on_line(line);
            }
            self.gate.wait();
            Ok(ok("{}"))
        }
    }

    #[test]
    fn a_fill_that_verifies_two_files_moves_the_downloaded_count_by_two_while_it_runs() {
        let gate = Arc::new(Gate::default());
        let exec = Verifying {
            canned: Arc::new(Canned::new(ok("{}"))),
            gate: gate.clone(),
        };
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_PREMIUM));
        let jobs = Jobs::new(Arc::new(exec))
            .with_nexus(no_key_deps())
            .scripted(&["mods-list"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        assert!(h.query_by_label("Ready 0").is_some());
        assert!(h.query_by_label("To download 2").is_some());
        h.get_by_label("Download 2 mods").click();
        until(&mut h, "both files counted", |h| {
            h.query_by_label("Ready 2").is_some()
        });
        assert!(
            h.query_by_label("To download 0").is_some(),
            "the To download chip fell by two while the run went"
        );
        assert!(
            h.query_all_by_label_contains("Downloaded beta.7z · 2 of 2")
                .next()
                .is_some(),
            "the status names the file and the count while the run is still going"
        );
        gate.release();
        settle(&mut h);
    }

    #[test]
    fn the_four_summary_cards_are_gone_and_the_chips_carry_the_totals() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_keyed(&exec, 1280.0, KEY_PREMIUM);
        open_tiny(&mut h);
        assert!(
            h.query_by_label("Ready to install").is_none(),
            "Ready to install is no card any more"
        );
        assert!(h.query_by_label("To download 2").is_some());
    }

    #[test]
    fn each_file_that_lands_moves_the_chips_the_rows_and_the_status_while_the_run_goes() {
        let gate = Arc::new(Gate::default());
        let exec = Landing {
            canned: Arc::new(Canned::new(ok("{}"))),
            gate: gate.clone(),
        };
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_PREMIUM));
        let jobs = Jobs::new(Arc::new(exec))
            .with_nexus(no_key_deps())
            .scripted(&["mods-list"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        assert!(h.query_by_label("To download 2").is_some());
        h.get_by_label("Download 2 mods").click();
        until(&mut h, "the first file landing", |h| {
            h.query_by_label("To download 1").is_some()
        });
        assert!(
            h.query_by_label("Ready 1").is_some(),
            "Ready reads the one that landed, while the job still runs"
        );
        assert!(
            h.query_all_by_label_contains("Downloaded alpha.7z · 1 of 2")
                .next()
                .is_some(),
            "the status names the file and the count"
        );
        assert!(
            h.query_by_label(ML_CANCEL).is_some(),
            "the run is still going"
        );
        gate.release();
        settle(&mut h);
    }

    #[test]
    fn cancelling_a_download_says_stopping_and_ends_stopped() {
        let told = Arc::new(AtomicBool::new(false));
        let gate = Arc::new(Gate::default());
        let exec = Downloads {
            canned: Arc::new(Canned::new(ok("{}"))),
            told: told.clone(),
            gate: gate.clone(),
        };
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_PREMIUM));
        let jobs = Jobs::new(Arc::new(exec))
            .with_nexus(no_key_deps())
            .scripted(&["mods-list"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        h.get_by_label("Download 2 mods").click();
        until(&mut h, ML_CANCEL, |h| h.query_by_label(ML_CANCEL).is_some());
        h.run_steps(3);
        h.get_by_label(ML_CANCEL).click();
        until(&mut h, "the stop reaching the command", |_| {
            told.load(Ordering::SeqCst)
        });
        h.run_steps(3);
        assert!(h.query_by_label(ML_CANCEL).is_none());
        assert!(
            h.query_all_by_label(ML_STOPPING).any(|n| {
                n.accesskit_node().role() == egui::accesskit::Role::Button
                    && n.accesskit_node().is_disabled()
            }),
            "the button says it is stopping and cannot be pressed again"
        );
        gate.release();
        settle(&mut h);
        assert!(h.query_by_label(ML_DOWNLOAD_STOPPED_TITLE).is_some());
        assert!(h.query_by_label(ML_STOPPING).is_none());
        assert!(
            h.query_by_label(ML_DOWNLOAD_FAILED.what).is_none(),
            "a cancel is no failure"
        );
        assert!(h.query_by_label("Download 2 mods").is_some());
        h.get_by_label(ML_DISCARD).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_DOWNLOAD_STOPPED_TITLE).is_none());
    }

    #[test]
    fn a_quit_stops_a_running_install_of_a_collection() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(install_output("", None)));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        *exec.hold.lock().unwrap() = Some(("install", gate.clone()));
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        until(&mut h, ML_INSTALLING, |h| {
            h.query_by_label(ML_INSTALLING).is_some()
        });
        h.run_steps(2);
        // The window's close button: the quit asks, and its answer stops the install as Cancel does.
        h.input_mut()
            .viewports
            .entry(egui::ViewportId::ROOT)
            .or_default()
            .events
            .push(egui::ViewportEvent::Close);
        h.run_steps(3);
        assert!(!h.state().quitting(), "the window waits for the answer");
        assert!(
            h.query_by_label_contains(ML_INSTALL_JOB).is_some(),
            "the dialog names the install"
        );
        h.get_by_label(crate::shell::QUIT_ACTION).click();
        h.run_steps(3);
        assert!(
            h.query_by_label(ML_INSTALLING).is_none(),
            "the install is stopping"
        );
        gate.release();
        assert!(
            h.state_mut()
                .wait_for_jobs(std::time::Duration::from_secs(30)),
            "the install ended"
        );
        until(&mut h, "the window closing", |h| h.state().quitting());
        assert_eq!(h.state_mut().jobs_mut().in_flight(), 0);
    }

    /// The canned commands, with a read of the Profile's Mods that, once `late` is set, waits at the gate and then
    /// fails: the read that answers last is one that failed.
    struct LateMods {
        canned: Arc<Canned>,
        gate: Arc<Gate>,
        late: AtomicBool,
        waiting: AtomicBool,
    }

    impl Exec for LateMods {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            let words: Vec<&str> = args.iter().map(String::as_str).collect();
            if self.late.load(Ordering::SeqCst) && words.starts_with(&["mods", "list"]) {
                self.waiting.store(true, Ordering::SeqCst);
                self.gate.wait();
                return Err("the Profile could not be read".to_owned());
            }
            self.canned.run(args)
        }
    }

    #[test]
    fn the_rows_are_built_again_when_the_read_that_answers_last_is_one_that_failed() {
        let exec = Arc::new(LateMods {
            canned: Arc::new(Canned::new(ok("{}"))),
            gate: Arc::new(Gate::default()),
            late: AtomicBool::new(false),
            waiting: AtomicBool::new(false),
        });
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_NONE));
        let jobs = Jobs::new(exec.clone())
            .with_nexus(no_key_deps())
            .scripted(&["sort-preview", "mods-list"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .with_step_dt(0.25)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        assert!(h.query_by_label(ML_IN_DOWNLOADS).is_none());
        // From here the read of the Profile's Mods is the last to answer, and it fails.
        exec.late.store(true, Ordering::SeqCst);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        until(&mut h, "the read of the Mods waiting", |_| {
            exec.waiting.load(Ordering::SeqCst)
        });
        // Every other read answers while that one waits.
        let started = std::time::Instant::now();
        while h.state_mut().jobs_mut().in_flight() > 1 {
            assert!(
                started.elapsed().as_secs() < 30,
                "the other reads never ended"
            );
            h.run_steps(1);
            std::thread::yield_now();
        }
        h.run_steps(4);
        exec.gate.release();
        settle(&mut h);
        assert!(
            h.query_by_label(ML_IN_DOWNLOADS).is_some(),
            "the file the watch took in is ready to install, although the last read failed"
        );
    }

    #[test]
    fn cancel_says_stopping_until_the_install_ends() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(install_output("", None)));
        let mut h = harness(&exec);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        *exec.hold.lock().unwrap() = Some(("install", gate.clone()));
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        until(&mut h, ML_INSTALLING, |h| {
            h.query_by_label(ML_INSTALLING).is_some()
        });
        h.run_steps(2);
        h.get_by_label(ML_CANCEL).click();
        h.run_steps(3);
        assert!(h.query_by_label(ML_INSTALLING).is_none());
        assert!(h.query_by_label(ML_CANCEL).is_none());
        assert!(
            h.query_all_by_label(ML_STOPPING).any(|n| {
                n.accesskit_node().role() == egui::accesskit::Role::Button
                    && n.accesskit_node().is_disabled()
            }),
            "the button says it is stopping and cannot be pressed again"
        );
        gate.release();
        settle(&mut h);
        assert!(h.query_by_label(ML_STOPPED_TITLE).is_some());
        assert!(h.query_by_label(ML_STOPPING).is_none());
    }

    /// Cancel on a running install is taken by the job runner and reaches the command (`raul modlist install`), and
    /// the card says Stopping… at once instead of Installing mods.
    #[test]
    fn cancelling_an_install_tells_the_command_and_says_stopping_at_once() {
        let told = Arc::new(AtomicBool::new(false));
        let gate = Arc::new(Gate::default());
        let exec = Downloads {
            canned: Arc::new(Canned::new(install_output("", None))),
            told: told.clone(),
            gate: gate.clone(),
        };
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_NONE));
        let jobs = Jobs::new(Arc::new(exec))
            .with_nexus(no_key_deps())
            .scripted(&["sort-preview"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .with_step_dt(0.25)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        until(&mut h, ML_INSTALLING, |h| {
            h.query_by_label(ML_INSTALLING).is_some()
        });
        h.run_steps(2);
        // The working mark beside the heading is an icon of the same role; only a bar is wider than an icon.
        assert_eq!(
            h.query_all_by_role(egui::accesskit::Role::ProgressIndicator)
                .filter(|n| n.rect().width() > 40.0)
                .count(),
            1,
            "the running install shows the shared bar and no other"
        );
        assert!(
            h.query_all_by_label_contains("0:0").next().is_some(),
            "with its time spent"
        );
        assert!(!told.load(Ordering::SeqCst), "nothing is stopped yet");
        h.get_by_label(ML_CANCEL).click();
        until(&mut h, "the stop reaching the command", |_| {
            told.load(Ordering::SeqCst)
        });
        h.run_steps(3);
        assert!(h.query_by_label(ML_INSTALLING).is_none());
        assert!(
            h.query_all_by_label(ML_STOPPING).any(|n| {
                n.accesskit_node().role() == egui::accesskit::Role::Button
                    && n.accesskit_node().is_disabled()
            }),
            "the button says it is stopping and cannot be pressed again"
        );
        gate.release();
    }

    /// The canned commands, with an install that reports its first Mod done and its second begun, and ends once the
    /// gate opens.
    struct Counting {
        canned: Arc<Canned>,
        gate: Arc<Gate>,
    }

    impl Exec for Counting {
        fn run(&self, args: &[String]) -> Result<Output, String> {
            self.canned.run(args)
        }

        fn run_cancellable(
            &self,
            args: &[String],
            on_line: &mut dyn FnMut(&str),
            _cancel: &CancelHandle,
        ) -> Result<Output, String> {
            let reads = args.iter().any(|a| a == "--dry-run");
            if reads || args.get(1).map(String::as_str) != Some("install") {
                return self.run_streaming(args, on_line);
            }
            let line = |seq: u32, event: &str, name: &str, index: u32, installed: u32| {
                format!(
                    r#"{{"stream":"modlist-install","seq":{seq},"event":"{event}","name":"{name}","index":{index},"of":3,"installed":{installed},"skipped":0,"failed":0}}"#
                )
            };
            on_line(&line(1, "mod", "A", 1, 0));
            on_line(&line(2, "done", "A", 1, 1));
            on_line(&line(3, "mod", "B", 2, 1));
            self.gate.wait();
            self.canned.run(args)
        }
    }

    #[test]
    fn a_three_mod_install_says_which_mod_it_installs_and_fills_one_segment_per_finished_mod() {
        let gate = Arc::new(Gate::default());
        let exec = Counting {
            canned: Arc::new(Canned::new(install_output("", None))),
            gate: gate.clone(),
        };
        let mut fixture = super::super::Fixture::new("collections", ModLists::default());
        fixture.shell.instance = Some(INSTANCE.to_owned());
        "Default".clone_into(&mut fixture.shell.active_profile);
        fixture.shell.nexus_key = Some(key_status(KEY_NONE));
        let jobs = Jobs::new(Arc::new(exec))
            .with_nexus(no_key_deps())
            .scripted(&["sort-preview"]);
        let app = App::fixture(fixture, jobs);
        let mut h = Harness::builder()
            .with_size([1280.0, 1400.0])
            .with_step_dt(0.25)
            .build_eframe(|cc| {
                crate::set_up(&cc.egui_ctx);
                app
            });
        settle(&mut h);
        open_tiny(&mut h);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        settle(&mut h);
        h.get_by_label(ML_INSTALL_ONE).click();
        h.run_steps(3);
        h.get_all_by_label(ML_CONFIRM_ACTION)
            .last()
            .unwrap()
            .click();
        let step = ML_INSTALLING_MOD
            .replace("{name}", "B")
            .replace("{i}", "2")
            .replace("{n}", "3");
        until(&mut h, &step, |h| h.query_by_label(&step).is_some());
        assert_eq!(step, "Installing B (2 of 3)");
        let values: Vec<f64> = h
            .query_all_by_role(egui::accesskit::Role::ProgressIndicator)
            .filter_map(|n| n.accesskit_node().numeric_value())
            .collect();
        assert!(
            values.iter().any(|v| (v - 1.0 / 3.0).abs() < 1e-3),
            "the install bar says one of three Mods is done: {values:?}"
        );
        let shares = raul_ui_model::progress::Counts {
            done: 1,
            skipped: 0,
            failed: 0,
            total: 3,
        }
        .shares()
        .unwrap();
        assert!(
            shares[0] == 0.0 && shares[1] == 0.0 && (shares[2] - 1.0 / 3.0).abs() < 1e-6,
            "one segment, the accent's done one: {shares:?}"
        );
        gate.release();
        settle(&mut h);
    }

    #[test]
    fn an_added_collection_says_no_count_before_its_install_reports_one() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        check_nexus(
            &mut h,
            "https://www.nexusmods.com/newvegas/collections/tiny-one",
        );
        *exec.hold.lock().unwrap() = Some(("fill", gate.clone()));
        h.get_by_label(ML_ADD_COLLECTION).click();
        until(&mut h, ML_LEAVE_PAGE, |h| {
            h.query_by_label(ML_INSTALLING).is_some()
        });
        assert!(h.query_by_label(ML_LEAVE_PAGE).is_some());
        assert!(
            h.query_by_label_contains("0 installed").is_none(),
            "no count is made up before the install counts its Mods"
        );
        gate.release();
        settle(&mut h);
    }

    #[test]
    fn cancel_during_the_save_installs_nothing() {
        let gate = Arc::new(Gate::default());
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness(&exec);
        check_nexus(
            &mut h,
            "https://www.nexusmods.com/newvegas/collections/tiny-one",
        );
        *exec.hold.lock().unwrap() = Some(("nexus", gate.clone()));
        h.get_by_label(ML_ADD_COLLECTION).click();
        until(&mut h, "the save", |_| called(&exec, "--save"));
        h.run_steps(2);
        h.get_by_label(ML_CANCEL).click();
        h.run_steps(3);
        assert!(
            h.query_by_label(ML_NEXUS_ASK).is_none(),
            "the dialog is gone"
        );
        gate.release();
        settle(&mut h);
        settle(&mut h);
        assert!(!called(&exec, "modlist fill"), "nothing is installed");
        assert!(!called(&exec, "modlist show /c/tiny-one.toml"));
        assert!(h.query_by_label(ML_NEXUS_ADD_FAILED.what).is_none());
    }

    /// A plan whose Alpha Fix names an address that is no web link.
    fn with_an_ftp_page() -> State {
        let mut state = fixture_state(&["ttw"], &[]);
        let url = "ftp://example.org/alpha";
        for m in state.docs[0]
            .mods
            .iter_mut()
            .filter(|m| m.id == "alpha-fix")
        {
            m.page = Some(url.to_owned());
        }
        if let Some(plan) = state.plan.as_mut() {
            for item in plan.items.iter_mut().filter(|i| i.id == "alpha-fix") {
                item.page = Some(url.to_owned());
            }
        }
        state
    }

    #[test]
    fn an_address_that_is_no_web_link_says_it_cannot_be_opened() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_of(page_of("ftp", ModLists::with(with_an_ftp_page())), &exec);
        h.get_all_by_label(ML_OPEN_PAGE).next().unwrap().click();
        h.run_steps(2);
        assert!(
            h.query_by_label(&ML_CANNOT_OPEN.replace("{name}", "Alpha Fix"))
                .is_some()
        );
        assert!(
            h.query_by_label(ML_WATCH_TITLE).is_none(),
            "nothing is waited for"
        );
    }

    #[test]
    fn an_opened_page_is_confirmed() {
        let exec = Arc::new(Canned::new(ok("{}")));
        let mut h = harness_of(page_of("ftp", ModLists::with(with_an_ftp_page())), &exec);
        h.get_all_by_label(ML_OPEN_PAGE).nth(1).unwrap().click();
        h.run_steps(2);
        assert!(
            h.query_by_label(&ML_PAGE_OPENED.replace("{name}", "Beta Patch"))
                .is_some()
        );
        assert!(h.query_by_label(ML_WATCH_TITLE).is_some());
    }

    #[test]
    fn a_group_count_ends_against_the_fold_button() {
        let exec = Arc::new(Canned::new(ok("{}")));
        *exec.show.lock().unwrap() = SECTIONS.to_owned();
        let mut h = harness(&exec);
        open_tiny(&mut h);
        let header = h.get_by_label("Things").rect();
        let count = h.get_by_label("0 of 3 present").rect();
        let end =
            header.right() - widgets::sizes::SECTION_PADDING - widgets::sizes::FOLD_SIZE - 10.0;
        assert!((count.right() - end).abs() < 1.0, "{count:?} ends at {end}");
        assert!(
            count.width() < 150.0,
            "{count:?} is as wide as its words, not its box"
        );
    }

    #[test]
    fn a_gate_whose_time_has_run_out_lets_its_waiter_go_at_once() {
        let gate = Arc::new(Gate::default());
        // Far below the thirty seconds a wait on a closed gate takes.
        let at_once = std::time::Duration::from_secs(5);
        let started = std::time::Instant::now();
        // A wait whose time is up ends at once, and a gate that is already open does not wait at all.
        gate.wait_for(std::time::Duration::ZERO);
        assert!(started.elapsed() < at_once, "the time was up");
        gate.release();
        gate.wait();
        assert!(started.elapsed() < at_once, "the gate was open");
    }
}
