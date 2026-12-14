// SPDX-License-Identifier: GPL-3.0-only
//! Installing a Mod from an archive, the dialog of the Mods page: choose an archive from the ones found (each with its
//! size, whether it has install options and whether it is installed), answer the install options a page at a time,
//! review what the install will add, install it as one job that can be stopped, and tell the page when it is done. A
//! stop or a refusal leaves the mod list as it was, and a stop that came too late to prevent the install takes it
//! back.

use super::PageCx;
use super::shared::{Pending, failure_of, start};
use crate::catalogue::ErrorText;
use crate::picker::{Ask, Reply};
use crate::ui::big_picture::BigPicture;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::choice::{Choice, ChoiceOpt, Mark};
use crate::ui::dialog::{Dialog, Size};
use crate::ui::field::Field;
use crate::ui::kv::{Kv, KvItem};
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::pick_list::{PickItem, PickList};
use crate::ui::picture::SceneKind;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::select::Select;
use crate::ui::text::{Spacing, Text};
use crate::ui::time_bar::{TimeBar, clock_t, eta_text};
use crate::ui::types::{BarSeg, IconName, SegKind};
use crate::ui::zoom::Zoom;
use eframe::egui;
use raul_ui_model::job::JobId;
use raul_ui_model::mod_groups::Groups;
use raul_ui_model::pages::collection_fomod::{Recommended, Use};
use raul_ui_model::pages::mods::in_profile;
use raul_ui_model::pages::mods::undo_command;
use raul_ui_model::pages::mods_install::{
    ARCHIVE_EXTENSIONS, Archive, Failure, Installed, Phase, Plan, State, install_command,
};
use raul_ui_model::wizard::{AnswerError, FomodQuestion, GroupRule, OptionKind};
use raul_ui_service::dto::parse_install_report;
use raul_ui_service::fomod_session::{self, Answers, Ask as Question, Reply as Said, Worker};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::time::Instant;

crate::texts!(TEXTS {
    INSTALL = "Install mod…";
    INSTALL_TITLE = "Install a mod";
    PICK = "Archives in your download folder. Pick one.";
    NONE_FOUND = "No archives in your download folder. Browse to the one you downloaded.";
    LOOKING = "Looking for archives";
    HAS_OPTIONS = "has install options";
    INSTALLED_TAG = "Installed";
    BROWSE = "Browse…";
    PICK_TITLE = "Choose the archive of a Mod";
    HINT = "Path of the archive";
    NEXT = "Next";
    BACK = "Back";
    FULL_SIZE = "Full size";
    PICTURE_OF = "Picture of {name}";
    FULL_PICTURE_OF = "Full size picture of {name}";
    CANCEL_INSTALL = "Cancel";
    CLOSE = "Close";
    PICK_ANOTHER = "Pick another";
    READING_ARCHIVE = "Reading {name}";
    READING_LINE = "Looking at what the archive holds. Nothing is installed yet.";
    OPTIONS_TITLE = "{name} · install options";
    PAGE = "Page {n} · {step}";
    LOCKED = "Settled by the installer: {options}. {reason}";
    CHOOSE_ONE = "Choose one.";
    CHOOSE_ANY = "Choose any.";
    CHOOSE_AT_MOST_ONE = "Choose none or one.";
    CHOOSE_AT_LEAST_ONE = "Choose at least one.";
    CHOOSE_ALL = "All of these are installed.";
    NEEDED = "Needed";
    RECOMMENDED = "Recommended";
    REVIEW_TITLE = "Install {name}";
    VERSION = "Version";
    PLUGINS = "Plugins";
    FILES_ONLY = "None · files only";
    OPTIONS = "Options";
    DEFAULTS = "Defaults";
    GROUP = "Group";
    UNGROUPED = "Ungrouped";
    LOAD_ORDER_NOTE = "Plugins go to the end of the load order. Sort puts them in place.";
    INSTALL_ACTION = "Install";
    INSTALLING = "Installing {name}";
    INSTALLING_LINE = "Adding the files and the plugins. A big archive takes a while.";
    STOPPING = "Stopping. The mod list stays as it was.";
    DAMAGED_TITLE = "This archive is damaged";
    DAMAGED_WHAT = "{file} can’t be opened";
    DAMAGED_HELP = "It may be part of a split download. Download the whole file again, then install it.";
    STOPPED_TITLE = "The install was stopped";
    STOPPED_BODY = "The mod list is as it was.";
    FAILED_TITLE = "The Mod was not installed";
    DONE_STATUS = "Mod installed.";
    TOO_FEW = "Choose at least {n} for {group}.";
    TOO_MANY = "Choose at most {n} for {group}.";
    CANNOT_USE = "{option} cannot be installed here.";
    LEAVE_OUT = "{option} has to stay on.";
    UNKNOWN = "{group} has no choice called {option}.";
    PROMPT_LINE = "The collection recommends these options.";
    FROM_COLLECTION = "From the collection";
    LOCKED_LINE = "Locked: {reason}";
    LOCKED_BY = "Locked by the collection: {reason}";
    USE_RECOMMENDED = "Use recommended";
    USE_RECOMMENDED_SUB = "Installs with the options above.";
    CHOOSE_MYSELF = "Choose myself";
    CHOOSE_MYSELF_SUB = "Opens the install options with the recommended ones ticked.";
    CONTINUE = "Continue";
    SKIP_MOD = "Skip this mod";
    STALE = "The collection recommends {options} for {group}, and this version of the installer does not have it. Choose yourself.";
    UNCOVERED = "The collection has no choice for {group}. Choose yourself.";
    EXPLAINERS = "Recommended options";
    USE_LABEL = "Install with";
    USE_VALUE_RECOMMENDED = "recommended";
    USE_VALUE_MINE = "mine";
    COPY_DETAILS = "Copy details";
    COUNT_LINE = "{done} of {total}";
});

crate::errors!(ERRORS {
    INSTALL_FAILED = (
        "The Mod was not installed",
        "Nothing changed in your mod list. The line below says why."
    );
    ANSWERS_NOT_SAVED = (
        "Your choices could not be saved for the install",
        "Nothing changed in your mod list. The line below says why."
    );
    UNINSTALL_FAILED = (
        "The install could not be taken back",
        "The Mod may be in your mod list. The line below says why."
    );
});

/// What the archive reader says when it cannot open a file as an archive.
/// The picker tag of the Browse… button of the install dialog.
const PICK_TAG: &str = "mods.install.archive";

/// How many answers files this process has made: each dialog's has a name of its own.
static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

const DAMAGED_WORDS: [&str; 5] = [
    "not a readable",
    "not an archive",
    "corrupt",
    "unexpected end",
    "invalid",
];

/// What the dialog is waiting for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The plan without answers.
    Plan,
    /// The install.
    Install,
    /// Taking an install back that a stop came too late for.
    Rollback,
}

/// The pictures of the options read from the archive: question id, option name, and the decoded picture.
type Pictures = Vec<(String, String, egui::ColorImage)>;

/// What failed besides the install.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FailedAt {
    /// The choices could not be saved for the install.
    Answers,
    /// An install that was stopped too late could not be taken back.
    TakingBack,
}

/// The textures of the options' pictures, by question id and option name.
#[derive(Default)]
struct Pics(BTreeMap<(String, String), egui::TextureHandle>);

impl std::fmt::Debug for Pics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} pictures", self.0.len())
    }
}

/// The install dialog of the Mods page.
#[derive(Debug, Default)]
#[allow(clippy::struct_excessive_bools)] // separate states of the dialog, not one choice spread over flags
pub struct Panel {
    /// Its toolkit-free state.
    pub state: State,
    pending: Pending<Step>,
    running: Option<JobId>,
    /// The answers file the install reads.
    answers: Option<PathBuf>,
    /// The open archive the pages come from: one session for the whole dialog, dropped when it closes.
    worker: Option<Worker>,
    /// The archives being looked up.
    scanning: Option<Receiver<Vec<Archive>>>,
    /// The pictures being read from the archive.
    reading_pictures: Option<Receiver<Pictures>>,
    pictures: Pics,
    /// The option whose picture shows, when the person pointed at or chose one.
    shown: Option<(String, String)>,
    /// The picture shows at full size over the dialog.
    zoomed: bool,
    /// The frame the full size picture was opened in: the click that opened it must not also close it.
    zoomed_at: u64,
    /// When the job that runs began.
    started: Option<Instant>,
    /// A stop was asked while the job ran.
    stop_asked: bool,
    /// The typed path field is showing (Browse…).
    typing: bool,
    /// The folders archives are looked for in; the player's Downloads and the Instance's own when `None`.
    folders: Option<Vec<PathBuf>>,
    /// The group the Mod goes into, by name.
    group: Option<String>,
    /// The groups of the list the dialog was shown with when the archive was chosen: where "first in this group" is.
    groups: Groups,
    /// The groups of the list on screen now, which the page hands over every frame.
    groups_now: Groups,
    /// The profile the Mod goes into, taken when the archive was chosen and kept until the install ends, so a
    /// switch of profile while the dialog is open cannot change where it installs.
    profile: Option<String>,
    /// The profile on screen now, which the page hands over every frame.
    profile_now: Option<String>,
    /// The longest side a picture may have: the graphics card's texture limit, and 2048 at most.
    max_side: u32,
    /// What the textures of the pictures of this dialog use, in bytes.
    picture_bytes: usize,
    /// The control that opened the dialog, which gets the focus back when it closes.
    opener: Option<egui::Id>,
    refocus_frames: u8,
    /// The instance the dialog was opened for.
    instance: Option<String>,
    /// What the last frame found about the Mod being installed, for the toast.
    finished: Option<Installed>,
    /// What the failure on show is about, when it is not the install itself.
    failed_at: Option<FailedAt>,
    /// The Mod's folder name when a caller names it (a collection's Mod), else the archive's name is used.
    named: Option<String>,
    /// A line above the title, for a caller that opens the dialog for one Mod of several.
    note: Option<String>,
    /// The collection the Mod is installed for: it goes in through `raul modlist install --only`.
    for_list: Option<ForList>,
    /// The person skipped the Mod at the prompt; the caller goes on with the next.
    skipped: bool,
}

/// The collection a Mod of the dialog belongs to, and what it recommends for its installer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForList {
    /// The list's id.
    pub list: String,
    /// The Mod's id in it.
    pub id: String,
    /// What it recommends, when it does.
    pub rec: Option<Recommended>,
}

/// What the dialog hands the page after a frame.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// A Mod was installed, in the group the person chose for it: read the list again.
    pub installed: Option<Installed>,
}

impl Panel {
    /// A panel in `state`, as a fixture shows it.
    pub fn with(state: State) -> Panel {
        Panel {
            state,
            ..Panel::default()
        }
    }

    /// A panel that looks for archives in `folders` only.
    #[must_use]
    pub fn looking_in(mut self, folders: Vec<PathBuf>) -> Panel {
        self.folders = Some(folders);
        self
    }

    /// Whether the floating bar can open the dialog now: nothing of it is showing.
    pub fn can_open(&self) -> bool {
        self.state.phase == Phase::Closed
    }

    /// Whether the dialog is showing.
    pub fn is_open(&self) -> bool {
        self.state.phase != Phase::Closed
    }

    /// The profile on screen: where an archive chosen from now on is installed.
    pub fn follow_profile(&mut self, profile: Option<String>) {
        self.profile_now = profile;
    }

    /// Remembers the control that opens the dialog, so the focus goes back to it when the dialog closes.
    pub fn opened_by(&mut self, id: egui::Id) {
        self.opener = Some(id);
    }

    /// Whether the focus is to go back to the control that opened the dialog, which is drawn just now (the page's
    /// action bar); true once after the dialog closes.
    pub fn take_refocus(&mut self) -> bool {
        if self.refocus_frames > 0 {
            self.refocus_frames -= 1;
            return true;
        }
        false
    }

    /// Opens the dialog at the archive choice and starts looking for archives.
    pub fn open(&mut self, instance: &str, home: Option<&Path>) {
        self.state.open(Vec::new());
        self.instance = Some(instance.to_owned());
        self.typing = false;
        self.group = None;
        self.failed_at = None;
        self.look_for_archives(instance, home);
    }

    /// Opens the dialog for `archive`, skipping the choice of archive: its install options show at once, and the Mod is
    /// installed as `name` into the profile on screen. `note` is a line above the title (where in a queue this is).
    /// With `for_list` the Mod goes in through the collection; when it recommends options, the prompt shows first.
    pub fn open_archive(
        &mut self,
        instance: &str,
        archive: &str,
        name: &str,
        note: Option<String>,
        for_list: Option<ForList>,
    ) {
        self.state.open(Vec::new());
        self.state.pick(archive);
        self.instance = Some(instance.to_owned());
        self.typing = false;
        self.group = None;
        self.failed_at = None;
        self.named = Some(name.to_owned());
        self.note = note;
        self.skipped = false;
        let rec = for_list.as_ref().and_then(|f| f.rec.clone());
        self.for_list = for_list;
        match rec {
            Some(rec) => {
                self.profile.clone_from(&self.profile_now);
                self.state.prompt(rec);
            }
            None => self.open_session(instance),
        }
    }

    /// Closes the dialog without installing, for a caller that records the failure on show and goes on.
    pub fn dismiss(&mut self) {
        self.close();
    }

    /// Whether the Mod on show was skipped at the prompt; true once.
    pub fn take_skipped(&mut self) -> bool {
        std::mem::take(&mut self.skipped)
    }

    fn look_for_archives(&mut self, instance: &str, home: Option<&Path>) {
        let instance = PathBuf::from(instance);
        let folders = self
            .folders
            .clone()
            .unwrap_or_else(|| raul_ui_service::archives::folders(&instance, home));
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let _ = send.send(raul_ui_service::archives::scan(&instance, &folders, 12));
        });
        self.scanning = Some(receive);
    }

    /// Whether a search for archives or pictures is still running.
    pub fn working(&self) -> bool {
        self.scanning.is_some() || self.reading_pictures.is_some() || !self.pending.is_empty()
    }

    fn close(&mut self) {
        self.worker = None;
        self.named = None;
        self.note = None;
        self.for_list = None;
        self.state.close();
        self.scanning = None;
        self.reading_pictures = None;
        self.pictures.0.clear();
        self.shown = None;
        self.zoomed = false;
        self.drop_answers();
        self.refocus_frames = 3;
    }

    fn run(&mut self, cx: &mut PageCx<'_>, instance: &str, step: Step) {
        let answers = match step {
            Step::Install => self
                .answers
                .as_ref()
                .and_then(|p| p.to_str().map(str::to_owned)),
            Step::Plan | Step::Rollback => None,
        };
        let command = if step == Step::Rollback {
            undo_command(instance)
        } else if let (Step::Install, Some(f)) = (step, &self.for_list) {
            // A collection's Mod goes in at its place in the list, and the run records whether the choices were the
            // recommended ones (ADR-0034).
            let mut words = vec![
                "modlist".to_owned(),
                "install".to_owned(),
                f.list.clone(),
                "--instance".to_owned(),
                instance.to_owned(),
                "--only".to_owned(),
                f.id.clone(),
                "--no-sort".to_owned(),
                "--progress".to_owned(),
            ];
            if let Some(a) = &answers {
                words.extend(["--answers".to_owned(), a.clone()]);
            }
            if let Some(p) = &self.profile {
                words.extend(["--profile".to_owned(), p.clone()]);
            }
            let refs: Vec<&str> = words.iter().map(String::as_str).collect();
            raul_ui_model::pages::settings::Command::write("modlist-install", 2, &refs)
        } else {
            let mut command = install_command(
                instance,
                self.state.archive_path(),
                answers.as_deref(),
                &self.groups.install_in(self.group.as_deref()),
                step == Step::Plan,
            );
            if let Some(name) = &self.named {
                command.words.extend(["--name".to_owned(), name.clone()]);
            }
            in_profile(command, self.profile.as_deref())
        };
        match step {
            Step::Plan => self.state.planning(),
            Step::Install => self.state.installing(),
            Step::Rollback => {}
        }
        self.started = Some(Instant::now());
        self.failed_at = None;
        match start(cx, &command) {
            Ok(id) => {
                self.running = Some(id);
                self.pending.add(step, id);
            }
            Err(e) => self.state.failed(e.what.to_owned(), Failure::Other),
        }
    }

    /// Browse…: the system's file dialog, on a thread of its own. A machine with no dialog shows the field to type
    /// the path in instead.
    fn browse(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        if !cx.shell.picker.available() {
            self.typing = true;
            return;
        }
        let start = raul_ui_service::archives::folders(
            std::path::Path::new(instance),
            cx.shell.home.as_deref(),
        )
        .into_iter()
        .next();
        cx.shell.picker.ask(
            PICK_TAG,
            Ask::file(PICK_TITLE, &ARCHIVE_EXTENSIONS, start),
            cx.repaint.clone(),
        );
    }

    /// Takes in what the file dialog answered, whichever page is open: the archive it chose is the one picked; a
    /// cancel changes nothing; a dialog that could not open shows the typed path.
    fn take_picked(&mut self, cx: &mut PageCx<'_>) {
        match cx.shell.picker.take(PICK_TAG) {
            Some(Reply::Chosen(path)) if self.state.phase == Phase::Choosing => {
                self.state.pick(&path.to_string_lossy());
                self.typing = false;
            }
            Some(Reply::Unavailable) if self.state.phase == Phase::Choosing => self.typing = true,
            _ => {}
        }
    }

    fn write_answers(&mut self) -> Result<(), String> {
        let text = self.state.answers_text().unwrap_or_default();
        // One file for each dialog: two windows of one process never share it.
        let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("raul-answers-{}-{n}.json", std::process::id()));
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
        self.answers = Some(path);
        Ok(())
    }

    fn drop_answers(&mut self) {
        if let Some(path) = self.answers.take() {
            let _ = std::fs::remove_file(path);
        }
    }

    /// Takes in what the archive search, the picture reading and the jobs of the dialog finished. The page calls it
    /// every frame, whichever page is open, so an install that ends elsewhere is not lost.
    pub fn background(&mut self, cx: &mut PageCx<'_>) -> Outcome {
        if let Some(ctx) = &cx.repaint {
            self.max_side = ctx.input(|i| u32::try_from(i.max_texture_side).unwrap_or(2048));
        }
        self.take_picked(cx);
        self.take_archives(cx);
        self.take_pictures(cx);
        let Some(instance) = self.instance.clone() else {
            return Outcome::default();
        };
        self.take_worker(cx, &instance);
        let mut outcome = Outcome::default();
        for (step, result) in self.pending.finished(cx.jobs) {
            self.running = None;
            let out = match result {
                Ok(out) => out,
                Err(why) => {
                    if std::mem::take(&mut self.stop_asked) {
                        self.state.failed(STOPPED_BODY.to_owned(), Failure::Stopped);
                    } else {
                        self.state.failed(why, Failure::Other);
                    }
                    continue;
                }
            };
            if let Some(done) = self.take_job(cx, &instance, step, &out) {
                outcome = done;
            }
        }
        if let Some(done) = self.finished.take() {
            outcome.installed = Some(done);
        }
        outcome
    }

    fn take_archives(&mut self, cx: &PageCx<'_>) {
        let Some(receive) = &self.scanning else {
            return;
        };
        match receive.try_recv() {
            Ok(found) => {
                self.scanning = None;
                if self.state.phase == Phase::Choosing {
                    self.state.found = found;
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                if let Some(ctx) = &cx.repaint {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.scanning = None,
        }
    }

    fn take_pictures(&mut self, cx: &PageCx<'_>) {
        let Some(receive) = &self.reading_pictures else {
            return;
        };
        match receive.try_recv() {
            Ok(found) => {
                self.reading_pictures = None;
                if let Some(ctx) = &cx.repaint {
                    for (id, option, image) in found {
                        self.picture_bytes += image.pixels().len() * 4;
                        let texture = ctx.load_texture(
                            format!("fomod-{id}-{option}"),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.pictures.0.insert((id, option), texture);
                    }
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                if let Some(ctx) = &cx.repaint {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.reading_pictures = None,
        }
    }

    /// Starts reading the pictures the options of a page name from the archive.
    fn read_pictures(&mut self, named: Vec<(String, String, String)>) {
        if named.is_empty() {
            return;
        }
        let archive = PathBuf::from(self.state.archive_path());
        let side = if self.max_side == 0 {
            MAX_PICTURE_SIDE
        } else {
            self.max_side.clamp(64, MAX_PICTURE_SIDE)
        };
        let mut room = PICTURE_BUDGET.saturating_sub(self.picture_bytes);
        let (send, receive) = channel();
        std::thread::spawn(move || {
            let paths: Vec<String> = named.iter().map(|(_, _, p)| p.clone()).collect();
            let bytes = raul_ui_service::images::read(&archive, &paths);
            let found: Pictures = named
                .into_iter()
                .filter_map(|(id, option, path)| {
                    let image = decode(bytes.get(&path)?, side)?;
                    // A picture that would take the dialog past what its pictures may hold is not shown.
                    room = room.checked_sub(image.pixels().len() * 4)?;
                    Some((id, option, image))
                })
                .collect();
            let _ = send.send(found);
        });
        self.reading_pictures = Some(receive);
    }

    /// What one finished job of the dialog means.
    fn take_job(
        &mut self,
        cx: &mut PageCx<'_>,
        instance: &str,
        step: Step,
        out: &raul_ui_service::Output,
    ) -> Option<Outcome> {
        if step == Step::Rollback {
            if out.code == Some(0) {
                self.state.failed(STOPPED_BODY.to_owned(), Failure::Stopped);
            } else {
                self.state.failed(failure_of(out), Failure::Other);
                self.failed_at = Some(FailedAt::TakingBack);
            }
            self.stop_asked = false;
            return None;
        }
        if self.stop_asked {
            self.stop_asked = false;
            // The install ended before the stop could reach it: take it back, so the stop is true.
            if step == Step::Install && out.code == Some(0) {
                self.state.stopping();
                self.run(cx, instance, Step::Rollback);
                self.state.phase = Phase::Stopping;
                self.stop_asked = true;
                return None;
            }
            self.state.failed(STOPPED_BODY.to_owned(), Failure::Stopped);
            return None;
        }
        match (step, out.code) {
            (Step::Plan, Some(0)) => match parse_install_report(&out.stdout) {
                Ok(report) => {
                    let version = self.archive_version();
                    self.state.reviewing(Plan {
                        name: report.mod_name,
                        version,
                        plugins: report.plugins,
                        files: report.files.len(),
                    });
                }
                Err(why) => self.state.failed(why, Failure::Other),
            },
            (Step::Install, Some(0)) if self.for_list.is_some() => {
                match raul_ui_model::pages::mod_lists::parse_install(&out.stdout) {
                    Ok(run) => match run.steps.first().map(|s| &s.result) {
                        Some(raul_ui_model::pages::mod_lists::StepResult::Installed) => {
                            let plan = self.state.plan.clone().unwrap_or_default();
                            let installed = Installed {
                                name: self.mod_name(),
                                files: plan.files,
                                plugins: plan.plugins,
                            };
                            self.close_after_install(installed.clone());
                            cx.shell.status = Some(DONE_STATUS.to_owned());
                            return Some(Outcome {
                                installed: Some(installed),
                            });
                        }
                        Some(raul_ui_model::pages::mod_lists::StepResult::Failed(why)) => {
                            self.state.failed(why.clone(), Failure::Other);
                        }
                        _ => self.fail(out),
                    },
                    Err(why) => self.state.failed(why, Failure::Other),
                }
            }
            (Step::Install, Some(0)) => match parse_install_report(&out.stdout) {
                Ok(report) => {
                    let installed = Installed {
                        name: report.mod_name,
                        files: report.files.len(),
                        plugins: report.plugins,
                    };
                    self.close_after_install(installed.clone());
                    cx.shell.status = Some(DONE_STATUS.to_owned());
                    return Some(Outcome {
                        installed: Some(installed),
                    });
                }
                Err(why) => self.state.failed(why, Failure::Other),
            },
            _ => self.fail(out),
        }
        None
    }

    fn close_after_install(&mut self, installed: Installed) {
        self.close();
        self.state.installed = Some(installed);
    }

    /// The archive's own words for the failure of `out`: damaged when the reader says it cannot read it.
    fn fail(&mut self, out: &raul_ui_service::Output) {
        let why = failure_of(out);
        let lower = why.to_lowercase();
        let damaged = out.code == Some(3) || DAMAGED_WORDS.iter().any(|w| lower.contains(w));
        let kind = if damaged {
            Failure::Damaged
        } else {
            Failure::Other
        };
        self.state.failed(why, kind);
    }

    /// The version the archive's file name carries, by the rule nvmod writes a Mod's `meta.ini` with.
    fn archive_version(&self) -> Option<String> {
        let name = std::path::Path::new(self.state.archive_path())
            .file_name()?
            .to_str()?
            .to_owned();
        raul_ui_service::mod_facts::version_of_archive(&name)
    }

    fn cancel(&mut self, cx: &mut PageCx<'_>) {
        if self.worker.take().is_some() {
            // The session ends after the call it is in, and its files go with it.
            self.state.failed(STOPPED_BODY.to_owned(), Failure::Stopped);
            return;
        }
        if let Some(id) = self.running
            && cx.jobs.cancel(id).is_ok()
        {
            self.stop_asked = true;
            self.state.stopping();
        }
    }

    /// Opens the archive on a thread of its own: the session that asks every page, and gives the plan. A plain
    /// archive, with no install options, is planned the way it always was.
    fn open_session(&mut self, instance: &str) {
        self.profile.clone_from(&self.profile_now);
        self.groups = self.groups_now.clone();
        self.state.planning();
        self.started = Some(Instant::now());
        self.failed_at = None;
        self.worker = Some(Worker::open(
            std::path::Path::new(instance),
            self.profile.as_deref(),
            std::path::Path::new(self.state.archive_path()),
        ));
    }

    /// Takes in what the session said: a page, the plan, or why it could not go on.
    fn take_worker(&mut self, cx: &mut PageCx<'_>, instance: &str) {
        while let Some(said) = self.worker.as_ref().and_then(Worker::poll) {
            match said {
                Said::Opened { fomod: true } => {
                    let previous = self
                        .state
                        .collection
                        .as_ref()
                        .map_or_else(Answers::new, |c| c.rec.answers());
                    self.state.previous.clone_from(&previous);
                    if let Some(w) = &self.worker {
                        w.ask(Question {
                            answers: Answers::new(),
                            previous,
                        });
                    }
                }
                Said::Opened { fomod: false } => {
                    self.worker = None;
                    self.run(cx, instance, Step::Plan);
                }
                Said::Event(event) => self.take_event(&event),
                Said::Failed(why) => {
                    self.worker = None;
                    let lower = why.to_lowercase();
                    let kind = if DAMAGED_WORDS.iter().any(|w| lower.contains(w)) {
                        Failure::Damaged
                    } else {
                        Failure::Other
                    };
                    self.state.failed(why, kind);
                }
            }
        }
        if self.worker.is_some()
            && self.state.phase == Phase::Planning
            && let Some(ctx) = &cx.repaint
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
    }

    /// A page to answer, or the plan to review.
    fn take_event(&mut self, event: &nvmod_modinstall::FomodEvent) {
        match event {
            nvmod_modinstall::FomodEvent::Step(step) => {
                let page = fomod_session::page_of(step);
                self.read_pictures(page.images);
                self.state.asking(page.info, page.questions, &page.ticked);
                // "Use recommended": a page the recommendation answers fully is answered without showing it.
                if self.state.auto_ready() {
                    self.next();
                }
            }
            nvmod_modinstall::FomodEvent::Plan(plan) => {
                let summary = fomod_session::plan_of(plan);
                self.state.plan_answers = Some(summary.answers.clone());
                if !summary.answers.is_empty()
                    && let Err(why) = self.write_answers()
                {
                    self.state.failed(why, Failure::Other);
                    self.failed_at = Some(FailedAt::Answers);
                    return;
                }
                let version = self.archive_version();
                self.state.reviewing(Plan {
                    name: self.mod_name(),
                    version,
                    plugins: summary.plugins,
                    files: summary.files,
                });
            }
        }
    }

    /// Checks the page's choices and goes on: the session is asked for the page after the answers of the pages that
    /// are shown, which is the next page or the plan.
    fn next(&mut self) {
        match self.state.confirm_page() {
            Err((group, e)) => self.state.refused = Some(refusal(&e, &group)),
            Ok(answers) => {
                let previous = self.state.previous.clone();
                self.state.planning();
                self.started = Some(Instant::now());
                if let Some(w) = &self.worker {
                    w.ask(Question { answers, previous });
                }
            }
        }
    }

    /// What the dialog calls the Mod: the archive's file name without its extension.
    fn mod_name(&self) -> String {
        if let Some(name) = &self.named {
            return name.clone();
        }
        let name = std::path::Path::new(self.state.archive_path())
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        name.to_owned()
    }

    /// The option whose picture shows: the one pointed at or chosen last, else the first that has one.
    fn picture_key(&self, questions: &[FomodQuestion]) -> Option<(String, String)> {
        let first = questions.iter().find_map(|q| {
            q.options.iter().find_map(|o| {
                let key = (q.id.clone(), o.name.clone());
                self.pictures.0.contains_key(&key).then_some(key)
            })
        });
        self.shown
            .clone()
            .filter(|k| self.pictures.0.contains_key(k))
            .or(first)
    }

    /// The options chosen, as one line: the names of the options ticked, or `Defaults` when the archive asked
    /// nothing. `None` for an archive with no questions.
    fn chosen_options(&self) -> Option<String> {
        if self.state.done.is_empty() {
            return None;
        }
        let names: Vec<String> = self
            .state
            .done
            .iter()
            .flat_map(|p| p.answers.values().flatten().cloned())
            .collect();
        Some(if names.is_empty() {
            DEFAULTS.to_owned()
        } else {
            names.join(" · ")
        })
    }
}

/// The room a dialog's list of archives may take before it scrolls is the pick list's own; the label of the list.
const ARCHIVES_LABEL: &str = "Archives";

/// How the install dialog's progress bar counts: a percentage of the run, the time it has run and the time left.
#[derive(Debug, Clone)]
struct Clock {
    start: f64,
    eta: raul_ui_model::progress::Smoother,
}

impl Panel {
    /// Draws the dialog over the window when it is open: the step the person is at, in a dialog of the components.
    pub fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, instance: &str, groups: &Groups) {
        if self.state.phase == Phase::Closed {
            return;
        }
        self.groups_now = groups.clone();
        // The dialog is drawn before the picture over it, so it would take Escape first: the key goes to the picture,
        // which closes alone, before the dialog sees it.
        if self.zoomed
            && ui.ctx().cumulative_frame_nr() > self.zoomed_at + 1
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.zoomed = false;
        }
        let zoom_was_open = self.zoomed;
        if let Some(note) = self.note.clone() {
            // A caller that opens the dialog for one Mod of several says which, above the step.
            ui.push_id("mods-install-note", |ui| {
                Text::new().text(note).spacing(Spacing::Tight).show(ui);
            });
        }
        let closed = match self.state.phase {
            Phase::Closed => false,
            Phase::Choosing => self.choosing(ui, cx, instance),
            Phase::Prompt => self.prompt(ui, instance),
            Phase::Planning => self.busy_ui(ui, cx, READING_ARCHIVE, READING_LINE),
            Phase::Installing => self.busy_ui(ui, cx, INSTALLING, INSTALLING_LINE),
            Phase::Stopping => self.busy_ui(ui, cx, INSTALLING, STOPPING),
            Phase::Asking => self.asking(ui),
            Phase::Reviewing => self.reviewing(ui, cx, instance),
            Phase::Failed => self.failed(ui, cx),
        };
        // The full-size picture is over the dialog: Escape and a click outside close only the picture.
        if self.zoomed {
            self.zoom_ui(ui);
        }
        // Escape and a click outside close the dialog, as Cancel does, except while a job runs: Cancel stops that.
        if closed && !zoom_was_open && !self.state.busy() && self.state.phase != Phase::Closed {
            self.close();
        }
    }

    /// Step one: the archives found, and Browse… for the one that is not in the list.
    fn choosing(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, instance: &str) -> bool {
        let can_start = self.state.can_start();
        let (go, close, browse) = (Cell::new(false), Cell::new(false), Cell::new(false));
        let items: Vec<PickItem> = self
            .state
            .found
            .iter()
            .map(|a| {
                let item = PickItem::new(a.path.clone(), IconName::Archive, a.name.clone())
                    .sub(archive_sub(a))
                    .dis(a.installed);
                if a.installed {
                    item.meta(INSTALLED_TAG)
                } else {
                    item
                }
            })
            .collect();
        let mut sel = self
            .state
            .found
            .iter()
            .find(|a| a.path == self.state.archive_path() && !a.installed)
            .map(|a| a.path.clone());
        let scanning = self.scanning.is_some();
        let none = self.state.found.is_empty();
        let typing = self.typing;
        let mut picked = None;
        let out = Dialog::new(INSTALL_TITLE)
            .size(Size::Wide)
            .actions(|ui| {
                browse.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .icon(IconName::Folder)
                        .label(BROWSE)
                        .show(ui)
                        .clicked(),
                );
                close.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(CANCEL_INSTALL)
                        .show(ui)
                        .clicked(),
                );
                go.set(
                    Button::new()
                        .kind(ButtonKind::Primary)
                        .label(NEXT)
                        .dis(!can_start)
                        .show(ui)
                        .clicked(),
                );
            })
            .show(ui, |ui| {
                Text::new().text(PICK).spacing(Spacing::Block).show(ui);
                if scanning {
                    Notice::new(NoticeKind::Acc, LOOKING).spin(true).show(ui);
                } else if none {
                    Text::new()
                        .text(NONE_FOUND)
                        .spacing(Spacing::Block)
                        .show(ui);
                }
                let list = PickList::new(&mut sel, &items, ARCHIVES_LABEL)
                    .scroll(true)
                    .show(ui);
                if list.response.changed() {
                    picked.clone_from(&sel);
                }
                if list.choose.is_some() {
                    go.set(true);
                }
                if typing {
                    let out = Field::new(
                        egui::Id::unique("mods-install-path"),
                        &mut self.state.archive,
                        HINT,
                    )
                    .hint(HINT)
                    .show(ui);
                    if self.state.archive.is_empty() && !out.response.has_focus() {
                        out.response.request_focus();
                    }
                }
            });
        if let Some(p) = picked {
            self.state.pick(&p);
        }
        if browse.get() {
            self.browse(cx, instance);
        }
        if go.get() && self.state.can_start() {
            self.open_session(instance);
        }
        if close.get() {
            self.close();
        }
        out.close
    }

    /// The prompt of a collection's recommended options: its message, each option with why and whether it is locked,
    /// and "Use recommended" (the default) or "Choose myself". Continue reads the archive; Skip goes on to the next Mod.
    fn prompt(&mut self, ui: &mut egui::Ui, instance: &str) -> bool {
        let Some(c) = self.state.collection.clone() else {
            return false;
        };
        let (go, skip) = (Cell::new(false), Cell::new(false));
        let mut using = c.using;
        let title = OPTIONS_TITLE.replace("{name}", &self.mod_name());
        let out = Dialog::new(title)
            .size(Size::Wide)
            .actions(|ui| {
                skip.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(SKIP_MOD)
                        .show(ui)
                        .clicked(),
                );
                go.set(
                    Button::new()
                        .kind(ButtonKind::Primary)
                        .label(CONTINUE)
                        .show(ui)
                        .clicked(),
                );
            })
            .show(ui, |ui| {
                Text::new()
                    .text(PROMPT_LINE)
                    .spacing(Spacing::Block)
                    .show(ui);
                if let Some(message) = &c.rec.message {
                    Notice::new(NoticeKind::Info, FROM_COLLECTION)
                        .inline(true)
                        .details(message.clone())
                        .show(ui);
                }
                Rows::new().spaced(true).label(EXPLAINERS).show(ui, |ui| {
                    for (group, option, why, locked) in c.rec.explainers() {
                        let mut lines = Vec::new();
                        lines.extend(why);
                        if let Some(reason) = locked {
                            lines.push(LOCKED_LINE.replace("{reason}", &reason));
                        }
                        ui.push_id(("mods-install-explain", &group, &option), |ui| {
                            Row::new()
                                .name(format!("{group}: {option}"))
                                .sub(lines.join(" · "))
                                .show(ui);
                        });
                    }
                });
                let opts = [
                    ChoiceOpt::new(USE_VALUE_RECOMMENDED, USE_RECOMMENDED, USE_RECOMMENDED_SUB),
                    ChoiceOpt::new(USE_VALUE_MINE, CHOOSE_MYSELF, CHOOSE_MYSELF_SUB),
                ];
                let mut value = (if using == Use::Recommended {
                    USE_VALUE_RECOMMENDED
                } else {
                    USE_VALUE_MINE
                })
                .to_owned();
                if Choice::new(&mut value, &opts, USE_LABEL)
                    .show(ui)
                    .response
                    .changed()
                {
                    using = if value == USE_VALUE_RECOMMENDED {
                        Use::Recommended
                    } else {
                        Use::Mine
                    };
                }
            });
        self.state.using(using);
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        if go.get() || enter {
            self.open_session(instance);
        } else if skip.get() {
            self.close();
            self.skipped = true;
        }
        out.close
    }

    /// A step that runs: what is going on, how long it has been, and Cancel.
    fn busy_ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, title: &str, line: &str) -> bool {
        let title = title.replace("{name}", &self.mod_name());
        // One Mod is a run of one: the bar fills as it ends, and the times run from the start. A collection's Mod
        // reports how it ended and says which it is.
        let job = self.running.and_then(|id| cx.jobs.table().get(id));
        let counts = job.and_then(|j| j.tally);
        let fraction = job.and_then(raul_ui_model::job::JobView::progress_fraction);
        let run = self.running.map_or(0, |id| id.0);
        let stopping = self.state.phase == Phase::Stopping;
        let cancel = Cell::new(false);
        let out = Dialog::new(title)
            .size(Size::Wide)
            .actions(|ui| {
                cancel.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(CANCEL_INSTALL)
                        .dis(stopping)
                        .show(ui)
                        .clicked(),
                );
            })
            .show(ui, |ui| {
                clock_bar(ui, run, fraction, line, counts.map(|t| (t.done, t.total)));
            });
        if cancel.get() {
            self.cancel(cx);
        }
        out.close
    }

    /// One page of the archive's install options: which page, the big picture of the option pointed at, and the
    /// options of the page, two side by side.
    #[allow(clippy::too_many_lines)] // the page of options, part by part
    fn asking(&mut self, ui: &mut egui::Ui) -> bool {
        let title = OPTIONS_TITLE.replace("{name}", &self.mod_name());
        let questions: Vec<FomodQuestion> =
            self.state.page_questions().into_iter().cloned().collect();
        let info = self.state.page.clone().unwrap_or_default();
        let line = PAGE
            .replace("{n}", &self.state.page_number().to_string())
            .replace("{step}", &info.step);
        let (next, back) = (Cell::new(false), Cell::new(false));
        let mut touched = None;
        let mut zoom = false;
        let picture = self.picture_key(&questions);
        let out = Dialog::new(title)
            .size(Size::Xl)
            .actions(|ui| {
                back.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(BACK)
                        .show(ui)
                        .clicked(),
                );
                next.set(
                    Button::new()
                        .kind(ButtonKind::Primary)
                        .label(NEXT)
                        .show(ui)
                        .clicked(),
                );
            })
            .show(ui, |ui| {
                Text::new().text(line).spacing(Spacing::Tight).show(ui);
                for l in &info.locked {
                    Text::new()
                        .text(format!(
                            "{}. {}",
                            l.group,
                            LOCKED
                                .replace("{options}", &l.selected.join(" · "))
                                .replace("{reason}", &l.reason)
                        ))
                        .spacing(Spacing::Tight)
                        .show(ui);
                }
                if let Some(c) = &self.state.collection {
                    for st in &c.rules.stale {
                        Notice::new(
                            NoticeKind::Warn,
                            STALE
                                .replace("{options}", &st.missing.join(", "))
                                .replace("{group}", &st.group),
                        )
                        .inline(true)
                        .show(ui);
                    }
                    if c.using == Use::Recommended {
                        for id in &c.rules.uncovered {
                            let group = questions
                                .iter()
                                .find(|q| &q.id == id)
                                .map_or(id.as_str(), |q| q.group.as_str());
                            Text::new()
                                .text(UNCOVERED.replace("{group}", group))
                                .spacing(Spacing::Tight)
                                .show(ui);
                        }
                    }
                }
                if let Some(key) = &picture {
                    let texture = &self.pictures.0[key];
                    let response =
                        BigPicture::new(SceneKind::Town, PICTURE_OF.replace("{name}", &key.1))
                            .texture(texture.id(), texture.resolution_vec2())
                            .show(ui);
                    zoom = response.clicked();
                }
                for q in &questions {
                    if let Some(o) = self.group_ui(ui, q) {
                        touched = Some(o);
                    }
                }
                if let Some(why) = &self.state.refused {
                    Notice::new(NoticeKind::Warn, why.clone())
                        .inline(true)
                        .show(ui);
                }
            });
        if let Some(o) = touched {
            self.shown = Some(o);
        }
        if zoom {
            // The picture shown by default (no option pointed at yet) is the one that opens.
            self.shown = picture;
            self.zoomed = true;
            self.zoomed_at = ui.ctx().cumulative_frame_nr();
        }
        if next.get() {
            self.next();
        }
        if back.get() && self.state.back_page() {
            self.worker = None;
            if self.state.collection.is_some() {
                self.state.phase = Phase::Prompt;
            }
        }
        out.close
    }

    /// One group of options: a choice of cards. Returns the option that was pointed at, focused or chosen, to show
    /// its picture.
    fn group_ui(&mut self, ui: &mut egui::Ui, q: &FomodQuestion) -> Option<(String, String)> {
        let one = matches!(
            q.rule,
            GroupRule::SelectExactlyOne | GroupRule::SelectAtMostOne
        );
        let name = if q.group.is_empty() {
            OPTIONS
        } else {
            &q.group
        };
        Text::new()
            .text(format!("{name}. {}", rule_text(q.rule)))
            .spacing(Spacing::Tight)
            .show(ui);
        let mut opts = Vec::new();
        let mut marks = BTreeMap::new();
        let mut locks = BTreeMap::new();
        for o in &q.options {
            let usable = o.kind != Some(OptionKind::NotUsable) && q.rule != GroupRule::SelectAll;
            let locked = self.state.fixed(&q.id, &o.name).map(|f| f.reason.clone());
            let fixed = o.kind == Some(OptionKind::Required) || locked.is_some();
            let description = match &locked {
                Some(reason) if o.description.is_empty() => LOCKED_BY.replace("{reason}", reason),
                Some(reason) => format!(
                    "{}\n{}",
                    o.description,
                    LOCKED_BY.replace("{reason}", reason)
                ),
                None => o.description.clone(),
            };
            let mut mark = Mark::new().lock(!usable || fixed);
            match o.kind {
                Some(OptionKind::Required) => mark = mark.tag(NEEDED),
                Some(OptionKind::Recommended) => mark = mark.tag(RECOMMENDED),
                _ => {}
            }
            marks.insert(o.name.clone(), mark);
            locks.insert(o.name.clone(), !usable || fixed);
            opts.push(ChoiceOpt::new(o.name.clone(), o.name.clone(), description));
        }
        let chosen: Vec<String> = q
            .options
            .iter()
            .filter(|o| self.state.is_chosen(&q.id, &o.name))
            .map(|o| o.name.clone())
            .collect();
        let keys = format!("mods-install-{}", q.id);
        let choice = if one {
            let mut value = chosen.first().cloned().unwrap_or_default();
            Choice::new(&mut value, &opts, name.to_owned())
                .marks(&marks)
                .cols(2)
                .keys(keys.clone())
                .show(ui)
        } else {
            let mut ticked = chosen;
            Choice::multi(&mut ticked, &opts, name.to_owned())
                .marks(&marks)
                .cols(2)
                .keys(keys.clone())
                .show(ui)
        };
        let mut touched = None;
        let focus = ui.memory(egui::Memory::focused);
        for o in &q.options {
            let id = Choice::id_of(&keys, &o.name);
            let pointed = ui.ctx().read_response(id).is_some_and(|r| r.hovered());
            if pointed || focus == Some(id) {
                touched = Some((q.id.clone(), o.name.clone()));
            }
        }
        if let Some(value) = choice.pick
            && !locks.get(&value).copied().unwrap_or(true)
        {
            let on = self.state.is_chosen(&q.id, &value);
            self.state.choose(&q.id, &value, !on || one);
            touched = Some((q.id.clone(), value));
        }
        touched
    }

    /// The picture at full size over the dialog: as large as the window allows, with its name. Escape or a click
    /// outside closes it.
    fn zoom_ui(&mut self, ui: &mut egui::Ui) {
        let Some(key) = self
            .shown
            .clone()
            .filter(|k| self.pictures.0.contains_key(k))
        else {
            self.zoomed = false;
            return;
        };
        let texture = self.pictures.0[&key].clone();
        let out = Zoom::new(SceneKind::Town, FULL_PICTURE_OF.replace("{name}", &key.1))
            .texture(texture.id(), texture.resolution_vec2())
            .show(ui);
        if out.close && ui.ctx().cumulative_frame_nr() > self.zoomed_at + 1 {
            self.zoomed = false;
        }
    }

    /// What the install will add, and the group the Mod goes into.
    fn reviewing(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, instance: &str) -> bool {
        let plan = self.state.plan.clone().unwrap_or_default();
        let mut items = Vec::new();
        if let Some(v) = &plan.version {
            items.push(KvItem::new(VERSION, v.clone()));
        }
        if plan.plugins.is_empty() {
            items.push(KvItem::new(PLUGINS, FILES_ONLY));
        } else {
            items.push(KvItem::lines(PLUGINS, plan.plugins.clone()).mono(true));
        }
        if let Some(options) = self.chosen_options() {
            items.push(KvItem::new(OPTIONS, options));
        }
        items.push(KvItem::new(GROUP, ""));
        let names: Vec<String> = std::iter::once(UNGROUPED.to_owned())
            .chain(self.groups.list().iter().map(|g| g.name.clone()))
            .collect();
        let mut group = self.group.clone().unwrap_or_else(|| UNGROUPED.to_owned());
        let (install, back) = (Cell::new(false), Cell::new(false));
        let out = Dialog::new(REVIEW_TITLE.replace("{name}", &plan.name))
            .size(Size::Wide)
            .actions(|ui| {
                back.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(BACK)
                        .show(ui)
                        .clicked(),
                );
                install.set(
                    Button::new()
                        .kind(ButtonKind::Primary)
                        .icon(IconName::Dl)
                        .label(INSTALL_ACTION)
                        .show(ui)
                        .clicked(),
                );
            })
            .show(ui, |ui| {
                Kv::new(items)
                    .value(GROUP, |ui| {
                        Select::new(&mut group, names.clone(), GROUP).show(ui);
                    })
                    .show(ui);
                Text::new()
                    .text(LOAD_ORDER_NOTE)
                    .spacing(Spacing::Block)
                    .show(ui);
            });
        self.group = (group != UNGROUPED).then_some(group);
        if install.get() {
            // The archive is read again by the install; the session and its extracted files are let go first.
            self.worker = None;
            self.run(cx, instance, Step::Install);
        }
        if back.get() {
            self.state.back_from_review();
            if self.state.phase == Phase::Choosing {
                self.worker = None;
                if self.state.collection.is_some() {
                    self.state.phase = Phase::Prompt;
                }
            }
        }
        out.close
    }

    /// An install that did not happen: what is wrong, and the ways on.
    fn failed(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) -> bool {
        let file = std::path::Path::new(self.state.archive_path())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_owned();
        let said = self.state.problem.clone().unwrap_or_default();
        let (title, what, details) = match self.state.failure {
            Some(Failure::Damaged) => (
                DAMAGED_TITLE.to_owned(),
                DAMAGED_WHAT.replace("{file}", &file),
                DAMAGED_HELP.to_owned(),
            ),
            Some(Failure::Stopped) => (
                STOPPED_TITLE.to_owned(),
                STOPPED_BODY.to_owned(),
                String::new(),
            ),
            _ => {
                let what = match self.failed_at {
                    Some(FailedAt::TakingBack) => &UNINSTALL_FAILED,
                    Some(FailedAt::Answers) => &ANSWERS_NOT_SAVED,
                    None => &INSTALL_FAILED,
                };
                (
                    FAILED_TITLE.to_owned(),
                    what.what.to_owned(),
                    format!("{}\n{said}", what.detail),
                )
            }
        };
        let (again, close, copy) = (Cell::new(false), Cell::new(false), Cell::new(false));
        let out = Dialog::new(title)
            .size(Size::Wide)
            .actions(|ui| {
                copy.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .icon(IconName::Copy)
                        .label(COPY_DETAILS)
                        .show(ui)
                        .clicked(),
                );
                again.set(
                    Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(PICK_ANOTHER)
                        .show(ui)
                        .clicked(),
                );
                close.set(
                    Button::new()
                        .kind(ButtonKind::Primary)
                        .label(CLOSE)
                        .show(ui)
                        .clicked(),
                );
            })
            .show(ui, |ui| {
                let kind = if self.state.failure == Some(Failure::Stopped) {
                    NoticeKind::Info
                } else {
                    NoticeKind::Err
                };
                let mut notice = Notice::new(kind, what.clone()).inline(true);
                if !details.is_empty() {
                    notice = notice.details(details.clone());
                }
                notice.show(ui);
            });
        if copy.get() {
            ui.ctx().copy_text(format!("{what}\n{details}"));
        }
        if again.get() {
            let instance = self.instance.clone().unwrap_or_default();
            self.open(&instance, cx.shell.home.as_deref());
        }
        if close.get() {
            self.close();
        }
        out.close
    }
}

/// The progress bar of a step that runs: how far it is, how long it has run and how long it has left.
fn clock_bar(
    ui: &mut egui::Ui,
    run: u64,
    fraction: Option<f32>,
    line: &str,
    counts: Option<(u64, u64)>,
) {
    let id = egui::Id::unique(("mods-install-clock", run));
    let now = ui.input(|i| i.time);
    let mut clock = ui
        .data(|d| d.get_temp::<Clock>(id))
        .unwrap_or_else(|| Clock {
            start: now,
            eta: raul_ui_model::progress::Smoother::new(),
        });
    let elapsed = (now - clock.start).max(0.0);
    clock.eta.observe(elapsed, fraction);
    let left = match clock.eta.left(elapsed) {
        raul_ui_model::progress::Left::Seconds(n) => {
            Some(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))
        }
        raul_ui_model::progress::Left::Over => Some(0.0),
        raul_ui_model::progress::Left::Estimating => None,
    };
    ui.data_mut(|d| d.insert_temp(id, clock));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(250));
    let pct = fraction.map_or(0.0, |f| (f * 100.0).round().clamp(0.0, 100.0));
    let mut bar = TimeBar::new()
        .label(line)
        .segs(vec![BarSeg::new(SegKind::Ok, pct)])
        .total(100.0)
        .pct(pct)
        .left(clock_t(elapsed))
        .right(eta_text(left))
        .ind(fraction.is_none());
    if let Some((done, total)) = counts {
        bar = bar.centre(
            COUNT_LINE
                .replace("{done}", &done.to_string())
                .replace("{total}", &total.to_string()),
        );
    }
    bar.show(ui);
}

/// The sub line of an archive's row: its size, and that it has install options when it does.
fn archive_sub(a: &Archive) -> String {
    let mut line = raul_ui_model::pages::mods::size_text(a.size);
    if a.options == Some(true) {
        line.push_str(" · ");
        line.push_str(HAS_OPTIONS);
    }
    line
}

/// What a rule asks of the person, in plain words.
fn rule_text(rule: GroupRule) -> &'static str {
    match rule {
        GroupRule::SelectAny => CHOOSE_ANY,
        GroupRule::SelectAll => CHOOSE_ALL,
        GroupRule::SelectExactlyOne => CHOOSE_ONE,
        GroupRule::SelectAtMostOne => CHOOSE_AT_MOST_ONE,
        GroupRule::SelectAtLeastOne => CHOOSE_AT_LEAST_ONE,
    }
}

/// What a refused choice says, in plain words.
fn refusal(e: &AnswerError, group: &str) -> String {
    match e {
        AnswerError::TooFew { min } => TOO_FEW
            .replace("{n}", &min.to_string())
            .replace("{group}", group),
        AnswerError::TooMany { max } => TOO_MANY
            .replace("{n}", &max.to_string())
            .replace("{group}", group),
        AnswerError::NotUsable(o) => CANNOT_USE.replace("{option}", o),
        AnswerError::MissingRequired(o) => LEAVE_OUT.replace("{option}", o),
        AnswerError::UnknownOption(o) => UNKNOWN.replace("{option}", o).replace("{group}", group),
        AnswerError::UnknownQuestion(id) => {
            UNKNOWN.replace("{option}", id).replace("{group}", group)
        }
    }
}

/// The longest side a picture of an option is shown with, whatever its file says.
const MAX_PICTURE_SIDE: u32 = 2048;

/// The most a file may claim, in either direction, before it is decoded at all.
const MAX_PICTURE_CLAIM: u32 = 8192;

/// The most memory the decoder may use for one picture.
const MAX_PICTURE_ALLOC: u64 = 192 * 1024 * 1024;

/// What the textures of all the pictures of the dialog may use together, in bytes.
const PICTURE_BUDGET: usize = 128 * 1024 * 1024;

/// Decodes a picture of an option within limits and fits it into `side` (and the card's texture limit) with its
/// proportions kept; `None` for a file that is not a picture this reads, is damaged, or claims more than the limits.
fn decode(bytes: &[u8], side: u32) -> Option<egui::ColorImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::no_limits();
    limits.max_image_width = Some(MAX_PICTURE_CLAIM);
    limits.max_image_height = Some(MAX_PICTURE_CLAIM);
    limits.max_alloc = Some(MAX_PICTURE_ALLOC);
    reader.limits(limits);
    let mut image = reader.decode().ok()?;
    if image.width() > side || image.height() > side {
        image = image.resize(side, side, image::imageops::FilterType::Triangle);
    }
    let image = image.to_rgba8();
    let sides = [image.width() as usize, image.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        sides,
        image.as_flat_samples().as_slice(),
    ))
}

/// The errors of the panel, for the page's catalogue.
pub const PANEL_ERRORS: &[ErrorText] = ERRORS;

/// The strings of the panel, for the page's catalogue.
pub const PANEL_TEXTS: &[(&str, &str)] = TEXTS;

#[cfg(test)]
mod tests {
    use super::*;

    /// A valid picture of `w` x `h`, written here.
    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255]))
            .write_to(&mut bytes, image::ImageFormat::Png)
            .unwrap();
        bytes.into_inner()
    }

    fn crc(data: &[u8]) -> u32 {
        let mut crc = 0xffff_ffff_u32;
        for b in data {
            crc ^= u32::from(*b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xedb8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    /// The first bytes of a PNG that claims `w` x `h`, with a header that is right and no picture behind it.
    fn claims(w: u32, h: u32) -> Vec<u8> {
        let mut header = b"IHDR".to_vec();
        header.extend(w.to_be_bytes());
        header.extend(h.to_be_bytes());
        header.extend([8, 6, 0, 0, 0]);
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend(13_u32.to_be_bytes());
        bytes.extend(&header);
        bytes.extend(crc(&header).to_be_bytes());
        bytes
    }

    #[test]
    fn a_picture_longer_than_the_limit_is_scaled_down_with_its_proportions() {
        let image = decode(&png(5000, 10), 2048).expect("a valid picture");
        assert_eq!(image.resolution()[0], 2048, "no side longer than the limit");
        assert!(
            image.resolution()[1] >= 1 && image.resolution()[1] <= 10,
            "{:?}",
            image.resolution()
        );
        let small = decode(&png(40, 30), 2048).unwrap();
        assert_eq!(
            small.resolution(),
            [40, 30],
            "a small picture is left as it is"
        );
        // The card's own texture limit counts when it is the smaller one.
        let tight = decode(&png(400, 200), 100).unwrap();
        assert_eq!(tight.resolution(), [100, 50]);
    }

    #[test]
    fn a_header_that_claims_a_huge_picture_is_refused_without_reading_it() {
        assert!(decode(&claims(60_000, 60_000), 2048).is_none());
        assert!(
            decode(&claims(9_000, 10), 2048).is_none(),
            "more than a side may claim"
        );
    }

    #[test]
    fn a_damaged_or_unknown_file_is_no_picture() {
        assert!(decode(b"not a picture", 2048).is_none());
        let mut cut = png(20, 20);
        cut.truncate(cut.len() / 2);
        assert!(decode(&cut, 2048).is_none());
        assert!(decode(&[], 2048).is_none());
    }
}
